"""Town GTargets and life skills: target list (5124/5125/5126), gathering and crafting (2177/2496) and fishing (2523-2529)."""
import asyncio
import time
from random import Random
from typing import Any, Callable, Dict, Iterable, List, Mapping, Optional, Tuple, TYPE_CHECKING

from darkblood.core import options
from darkblood.core.hashing import jhash
from darkblood.core.serialization.wire import WireMessage
from darkblood.games.dispatcher import packet_handler
from darkblood.games.entities.items import DEPOT_CONTAINER, EQUIPPED, UPDATE_OWNER, Item
from darkblood.games.game_data.life_skills import (
    FISHING_PERMIT_DURATION_SEC,
    FISHING_PROFICIENCY,
    FishingKairo,
    MakingRecipe,
    bait_time_reduction,
    fishing_boost_bonus,
    fishing_permit_hole,
    fishing_proficiency_gain,
    fish_group,
    fishing_kairo,
    gathering_kairo,
    making_kairo,
    max_proficiency,
    target_kinds,
)
from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.handlers.skills import PROFICIENCY_TO_LIFE_SKILL, proficiency_values_for_char
from darkblood.games.life_targets import LifeTargetState, square_of_layer
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.games.world import GameWorldManager
from darkblood.player_management.characters import (
    add_gold,
    add_reward_items,
    bag_item_count,
    free_cells,
    gold_of,
    slots_needed,
    take_bag_items,
)
from darkblood.player_management.character_record import StoredCharacter

if TYPE_CHECKING:
    from darkblood.games.session import GameSession

GATHERING_COLLECTED = 5      # JERI_GATHERING_00 "This item has been collected by another player."
FISHING_NEED_BAIT = 417      # JERI_FISHING_04 "You need more bait."
FISHING_NOTHING = 418        # JERI_FISHING_05 "You didn't catch anything."

# Scale applied to the cast time (MaxTime - bait AdjValue); tests shorten it.
FISHING_TIME_SCALE = 1.0


def _i32_hash(text: str) -> int:
    value = jhash(text) & 0xFFFFFFFF
    return value - 0x100000000 if value >= 0x80000000 else value


class LifeSkillHandlers(BaseDomainService):
    """Town GTargets (fishing holes, gathering nodes, crafting stations) and their life skills."""

    def __init__(self, session: 'GameSession') -> None:
        super().__init__(session)
        self._fishing_task: Optional[asyncio.Task[None]] = None

    @property
    def targets(self) -> LifeTargetState:
        """Server-wide GTarget state (LifeTargetState) owned by the BootstrapServer."""
        return self.transport.server.life_targets

    @property
    def rng(self) -> Random:
        return self.targets.rng

    def _square(self) -> Optional[str]:
        return square_of_layer(self.session.square._town_layer())

    # ------------------------------------------------------------------ targets

    @packet_handler(5124)
    async def handle_get_gtarget_list(self, correlation: int, body: bytes) -> None:
        """Opcode 5124 (eERC_GTARGET_LIST_REQ) -> 5125 (eERC_GTARGET_LIST_ACK).

        Client handler: 0x00873490 -> 0x0085E150 -> JGTarget::Update 0x007F8CD0.
        Sent once a town has loaded: every fishing hole, gathering node and crafting
        station of the square with its active flag.
        """
        square = self._square()
        targets = self.targets.states(square) if square else []
        await self.reply(proto.GTargetListAck(result=0, targets=targets), correlation,
                         note=f'gtarget list ack ({square}: {sum(t.is_active for t in targets)}/{len(targets)} active)')
        # Sent once the town has loaded: show the players already there.
        await GameWorldManager.get().player_ready(self.session)
        await self.session.pets.restore_cash_food()
        # Guild membership (2157 jGuild sets player +0x210) and roster (2158).
        await self.session.social.send_guild_state()
        await self.send_fishing_licenses()

    async def broadcast_targets(self, square: str, states: List[proto.TargetState]) -> None:
        """5126 eERC_CHANGE_GTARGET_NOT to every player in the town `square`."""
        if not states:
            return
        sessions = [p.session for p in list(GameWorldManager.get().players.values())
                    if p.session is not None and square_of_layer(p.layer_id) == square]
        await self.send_to(sessions, proto.ChangeGTargetNot(result=0, targets=states),
                           note=f'change gtarget not ({square}: {len(states)})')

    async def tick_regeneration(self, now: Optional[float] = None) -> None:
        """Return depleted gathering nodes whose regeneration is due and announce them."""
        for square, states in self.targets.regenerate(now).items():
            await self.broadcast_targets(square, states)

    # ---------------------------------------------------------------- gathering

    def _skill_level(self, char: StoredCharacter, skill_index: int) -> int:
        return int((char['skills'] or {}).get(str(skill_index), 0))

    def _raise_proficiency(self, char: StoredCharacter, proficiency_type: int, amount: float) -> Tuple[bool, float]:
        """Add proficiency, capped by the skill's MaxProficiency; returns (changed, new value).

        `amount` is scaled by the launcher's life_proficiency_rate option (1 = table value).
        """
        amount = amount * options.number('life_proficiency_rate')
        values = proficiency_values_for_char(char)
        skill = PROFICIENCY_TO_LIFE_SKILL.get(proficiency_type)
        cap = max_proficiency(skill, self._skill_level(char, skill)) if skill else 0.0
        new = min(cap, values[proficiency_type] + amount)
        if new <= values[proficiency_type]:
            return False, values[proficiency_type]
        values[proficiency_type] = new
        char['proficiencies'] = values
        return True, new

    async def handle_gathering(self, correlation: int, req: proto.ActKairoReq) -> None:
        """Opcode 2177 for a gathering Kairo (ge000NN) -> 2178 ActKairoAck.

        Sent by the gathering mini game on success (0x007EAE90 -> 0x007AEE00): the
        Kairo id and an i32 taken from the mini game (param_1[0x16]), read here as
        the node's GTarget UID (assumption; -1 or an unknown UID gathers without
        depleting a node). The ack's KairoResult is read by 0x0080BC30.
        """
        kairo = gathering_kairo()[req.kairo_id]
        char = await self.require_char(correlation, proto.ActKairoAck)
        if char is None:
            return
        square = self._square()
        target = self.targets.target(square, req.param) if square and req.param not in (-1, None) else None
        node = target if target is not None and target['id'] == kairo['target'] else None
        if square is not None and node is not None and not self.targets.is_active(square, req.param):
            await self.reply(proto.ActKairoAck(result=GATHERING_COLLECTED, remain_gold=gold_of(char)), correlation,
                             note=f'gathering refused ({req.kairo_id}: node {req.param} already collected)')
            return
        kind = node or next((t for t in target_kinds().values() if t['id'] == kairo['target']), None)
        if kind and (self._skill_level(char, kind['req_skill']) < kind['req_skill_lv']
                     or proficiency_values_for_char(char)[kairo['proficiency_type']] < kind['req_proficiency']):
            await self.reply(proto.ActKairoAck(result=results.INVALID_STATE, remain_gold=gold_of(char)), correlation,
                             note=f'gathering refused ({req.kairo_id}: skill {kind["req_skill"]} too low)')
            return
        jackpot = self.rng.random() < kairo['jackpot_prob']
        rolled = [(code, count) for code, count, prob in (kairo['jackpot_items'] if jackpot else kairo['items'])
                  if self.rng.random() < prob]
        if len(free_cells(char)) < slots_needed(rolled, char):
            await self.reply(proto.ActKairoAck(result=results.INVEN_FULL, remain_gold=gold_of(char)), correlation,
                             note=f'gathering refused ({req.kairo_id}: bags full)')
            return
        stored = add_reward_items(char, rolled)
        changed, proficiency = self._raise_proficiency(char, kairo['proficiency_type'], kairo['proficiency_up'])
        depleted = self.targets.deplete(square, req.param) if square is not None and node is not None else None
        self.save_char()
        result = proto.KairoResult(
            kairo_id=req.kairo_id,
            proficiency_changed=changed,
            jackpot=jackpot,
            proficiency=proficiency,
            notices=[proto.AddedItemNotice(item_id=jhash(code), count=count) for code, count in rolled],
            items=[Item(owner=UPDATE_OWNER, **item) for item in stored],
        )
        await self.reply(proto.ActKairoAck(result=0, kairo=result, remain_gold=gold_of(char)), correlation,
                         note=f'gathering ack ({req.kairo_id} node={req.param} items={rolled} '
                              f'jackpot={jackpot} proficiency={proficiency:.2f})')
        if square is not None and depleted is not None:
            await self.broadcast_targets(square, [depleted])

    # ----------------------------------------------------------------- crafting

    def _pick(self, entries: Iterable[Tuple[str, int, float]]) -> Optional[Tuple[str, int]]:
        """One (code, count) from [(code, count, weight)] by weight (ItemIN/FailIN sum to 1), or None."""
        entries = [(code, count, prob) for code, count, prob in entries if prob > 0]
        total = sum(prob for _, _, prob in entries)
        if not entries or total <= 0:
            return None
        roll = self.rng.random() * total
        for code, count, prob in entries:
            roll -= prob
            if roll < 0:
                return code, count
        return entries[-1][0], entries[-1][1]

    def making_refusal(self, char: Optional[StoredCharacter], recipe: MakingRecipe) -> Optional[Tuple[int, str]]:
        """Result code and note when `recipe` cannot be crafted now, else None."""
        if char is None:
            return results.NO_EXIST_CHAR, 'no char'
        if self._skill_level(char, recipe['req_skill']) < recipe['req_skill_lv']:
            return results.INVALID_STATE, f'recipe skill {recipe["req_skill"]} not learned'
        if proficiency_values_for_char(char)[recipe['proficiency_type']] < recipe['req_proficiency']:
            return results.INVALID_STATE, f'proficiency below {recipe["req_proficiency"]:g}'
        if gold_of(char) < recipe['buy_price']:
            return results.NOT_ENOUGH_AR, f'needs {recipe["buy_price"]} AR'
        missing = [code for code, count in recipe['req_items'] if bag_item_count(char, code) < count]
        if missing:
            return results.INVALID_STATE, f'missing materials {missing}'
        return None

    async def handle_making(self, correlation: int, kairo_id: str, ack_cls: Callable[..., WireMessage]) -> None:
        """Craft one DictKairo:LoadMaking recipe: 2177 -> 2178 (station) or 2496 -> 2497 (NPC).

        Client (static, 0x0080BC30 / 0x005C60C0, Kairo kind 1): KairoResult +0x1C set =
        success ("Congrats! You've successfully crafted %s!" per notice, GAME_299) and
        the new proficiency at +0x1E is applied; +0x1C clear = failure ("Failed to make
        item and acquired %s!", GAME_300, or GAME_365 "all materials have disappeared"
        without notices). Materials and BuyPrice are consumed either way; ItemIN and
        FailIN weights each sum to 1, so one entry is rolled. Failure proficiency
        (FailProficiencyUp) is sent with 2529, whose handler 0x00776400 calls the same
        JProficiencyMgr setter 0x0073A730 for any proficiency type.
        """
        recipe = making_kairo()[kairo_id]
        char = self.current_char()
        refusal = self.making_refusal(char, recipe)
        if refusal is not None:
            code, why = refusal
            await self.reply(ack_cls(result=code, remain_gold=gold_of(char)), correlation,
                             note=f'making refused ({kairo_id}: {why})')
            return
        success = self.rng.random() < recipe['success_rate']
        product = self._pick(recipe['items'] if success else recipe['fail_items'])
        produced = [product] if product else []
        assert char is not None  # making_refusal refuses a missing character
        inventory: Any = dict(char, items=[dict(item) for item in char['items']])
        updates = []
        for item_code, count in recipe['req_items']:
            updates.extend(take_bag_items(inventory, item_code, count))
        if len(free_cells(inventory)) < slots_needed(produced, inventory):
            await self.reply(ack_cls(result=results.INVEN_FULL, remain_gold=gold_of(char)), correlation,
                             note=f'making refused ({kairo_id}: bags full)')
            return
        char['items'] = inventory['items']
        add_gold(char, -recipe['buy_price'])
        stored = add_reward_items(char, produced)
        changed, proficiency = self._raise_proficiency(
            char, recipe['proficiency_type'], recipe['success_up'] if success else recipe['fail_up'])
        self.save_char()
        by_uid = {u['uid']: u for u in updates}
        by_uid.update({s['uid']: s for s in stored})   # a product may land in a just-emptied cell
        result = proto.KairoResult(
            kairo_id=kairo_id,
            proficiency_changed=success,
            proficiency=proficiency,
            notices=[proto.AddedItemNotice(item_id=jhash(code), count=count) for code, count in produced],
            items=[Item(owner=UPDATE_OWNER, **item) for item in by_uid.values()],
        )
        await self.reply(ack_cls(result=0, kairo=result, remain_gold=gold_of(char)), correlation,
                         note=f'making ack ({kairo_id} success={success} product={product} '
                              f'proficiency={proficiency:.2f})')
        if changed and not success:
            await self.send_msg(proto.FishingProficiencyNot(result=0, proficiency=proficiency,
                                                      proficiency_type=recipe['proficiency_type']),
                                note=f'making fail proficiency not ({kairo_id}: {proficiency:.2f})')

    # ------------------------------------------------------------------ fishing

    def _find_item(self, char: StoredCharacter, item_id: int) -> Optional[Dict[str, Any]]:
        """The inventory item whose ItemID hash is `item_id`, or None."""
        wanted = int(item_id) & 0xFFFFFFFF
        return next((i for i in char['items']
                     if i.get('container') not in (DEPOT_CONTAINER, EQUIPPED)
                     and jhash(i.get('code', '')) & 0xFFFFFFFF == wanted and i.get('count', 1) > 0), None)

    def _cancel_fishing(self) -> None:
        task, self._fishing_task = self._fishing_task, None
        if task is not None and not task.done() and task is not asyncio.current_task():
            task.cancel()

    @packet_handler(proto.FishingStartReq)
    async def handle_fishing_start(self, correlation: int, req: proto.FishingStartReq) -> None:
        """Opcode 2523 (eEGS_FISHING_START_REQ, 0x007A1FF0) -> 2524 (0x0075B0B0), then a cast loop.

        Live: the fishing page (Space at a hole) sends the hole id, its hash and the
        Bait slot's ItemID once; 2524 starts the cast motion and the page shows
        "Stop Fishing". The client does not resend 2523 after a catch, so the server
        keeps casting: each cast takes MaxTime minus the bait's AdjValue ("Casting
        time reduced by N s"), uses one bait and ends with 2527. Without bait the
        loop ends with 2528 JERI_FISHING_04; 2525 stops it.
        """
        self.transport.record('fishing-start-req', req, hole=req.fishing_hole_id,
                              bait=req.bait_item_id, boost=req.boost_item_id)
        char = self.current_char()
        kairo = fishing_kairo().get(req.fishing_hole_id)
        hole = next((t for t in target_kinds().values() if t['id'] == req.fishing_hole_id), None)
        if char is None or kairo is None or hole is None:
            await self.reply(proto.FishingStartAck(result=results.INVALID_STATE), correlation,
                             note=f'fishing start refused (unknown hole {req.fishing_hole_id!r})')
            return
        if int(char['level']) < hole['demand_lv']:
            await self.reply(proto.FishingStartAck(result=results.INVALID_STATE), correlation,
                             note=f'fishing start refused (level below {hole["demand_lv"]})')
            return
        # DictTarget:LoadFishing ReqSkillIdx/ReqSkillLv/ReqProficiency (e.g. Fish_ACT1_S1:
        # DictTarget:LoadFishing ReqSkillIdx/ReqSkillLv/ReqProficiency/ReqItemID.
        if (self._skill_level(char, hole['req_skill']) < hole['req_skill_lv']
                or proficiency_values_for_char(char)[FISHING_PROFICIENCY] < hole['req_proficiency']):
            await self.reply(proto.FishingStartAck(result=results.INVALID_STATE), correlation,
                             note=f'fishing start refused ({req.fishing_hole_id}: skill/proficiency too low)')
            return
        if hole['req_item'] and self.active_fishing_license_ms(char, hole['id']) <= 0:
            await self.reply(proto.FishingStartAck(result=results.INVALID_STATE), correlation,
                             note=f'fishing start refused ({req.fishing_hole_id}: missing permit {hole["req_item"]})')
            return
        if self._bait(char, req.bait_item_id) is None:
            await self.reply(proto.FishingStartAck(result=FISHING_NEED_BAIT), correlation,
                             note='fishing start refused (no bait)')
            return
        self._cancel_fishing()
        await self.reply(proto.FishingStartAck(result=0), correlation, note=f'fishing start ack ({req.fishing_hole_id})')
        self._fishing_task = asyncio.get_running_loop().create_task(
            self._fish(kairo, req.bait_item_id, req.boost_item_id, self.char_id, hole_req_item=hole['req_item']))

    def _bait(self, char: StoredCharacter, bait_item_id: int) -> Optional[Dict[str, Any]]:
        """The inventory bait (fishing.lua Type 45) with ItemID hash `bait_item_id`, or None."""
        item = self._find_item(char, bait_item_id)
        return item if item is not None and bait_time_reduction(item.get('code', '')) is not None else None

    def active_fishing_license_ms(self, char: StoredCharacter, hole_id: str, now: Optional[float] = None) -> int:
        """Remaining milliseconds on a Type 47 fishing permit for `hole_id`, or 0 if absent/expired."""
        licenses = char.get('fishing_licenses')
        if not isinstance(licenses, dict):
            return 0
        entry = licenses.get(hole_id)
        if not isinstance(entry, dict):
            return 0
        now_ts = time.time() if now is None else now
        remain_ms = int((float(entry.get('expires_at', 0.0)) - now_ts) * 1000)
        return max(0, remain_ms)

    async def send_fishing_licenses(self) -> None:
        """Push active Type 47 fishing permits (2541) to the client on town entry."""
        char = self.current_char()
        if char is None:
            return
        licenses = char.get('fishing_licenses')
        if not isinstance(licenses, dict) or not licenses:
            return
        now_ts = time.time()
        expired = []
        for hole_id, entry in list(licenses.items()):
            if not isinstance(entry, dict):
                expired.append(hole_id)
                continue
            remain_ms = int((float(entry.get('expires_at', 0.0)) - now_ts) * 1000)
            if remain_ms <= 0:
                expired.append(hole_id)
                continue
            item_code = str(entry.get('item', ''))
            await self.send_msg(
                proto.FishingLicenseChangeNot(
                    result=0,
                    fishing_hole_id=_i32_hash(hole_id),
                    remain_time=remain_ms,
                    item_id=_i32_hash(item_code) if item_code else 0,
                ),
                note=f'fishing license sync ({hole_id}: {remain_ms}ms)',
            )
        if expired:
            for hole_id in expired:
                licenses.pop(hole_id, None)
            self.save_char()

    async def use_fishing_permit_item(self, char: StoredCharacter, code: str, use_count: int) -> None:
        """Type 47 permit items (`ILicR5`..`7`): unlock/extend a special fishing hole and send 2541."""
        hole_id = fishing_permit_hole(code)
        if not hole_id:
            return
        now_ts = time.time()
        licenses = char.setdefault('fishing_licenses', {})
        prev = licenses.get(hole_id)
        base = max(now_ts, float(prev.get('expires_at', 0.0))) if isinstance(prev, dict) else now_ts
        expires_at = base + FISHING_PERMIT_DURATION_SEC * max(1, int(use_count))
        licenses[hole_id] = {'item': code, 'expires_at': expires_at}
        self.save_char()
        remain_ms = max(1, int((expires_at - now_ts) * 1000))
        await self.send_msg(
            proto.FishingLicenseChangeNot(
                result=0,
                fishing_hole_id=_i32_hash(hole_id),
                remain_time=remain_ms,
                item_id=_i32_hash(code),
            ),
            note=f'fishing license change not ({code} -> {hole_id}, {remain_ms}ms)',
        )

    def cast_seconds(self, kairo: FishingKairo, bait: Mapping[str, Any]) -> float:
        """MaxTime of the hole minus the bait's casting time reduction (at least 1 s)."""
        return max(1.0, kairo['max_time'] - (bait_time_reduction(bait.get('code', '')) or 0)) * FISHING_TIME_SCALE

    def stop_fishing(self) -> None:
        """End the cast loop (2525, disconnect)."""
        self._cancel_fishing()

    async def _expire_fishing_permit(self, char: StoredCharacter, hole_id: str) -> bool:
        if self.active_fishing_license_ms(char, hole_id) > 0:
            return False
        licenses = char.get('fishing_licenses')
        if isinstance(licenses, dict) and hole_id in licenses:
            del licenses[hole_id]
            self.save_char()
        await self.send_to(
            [self.session], proto.FishingLicenseExpireNot(expire_fishing_hole_id=_i32_hash(hole_id)),
            note=f'fishing license expired ({hole_id})',
        )
        return True

    async def _fish(
        self,
        kairo: FishingKairo,
        bait_item_id: int,
        boost_item_id: int,
        char_id: int,
        *,
        hole_req_item: str = '',
    ) -> None:
        """Cast until the bait runs out, permit expires, or the player stops (2525)."""
        while True:
            char = self.current_char() if self.char_id == char_id else None
            if char is None:
                return
            if hole_req_item and await self._expire_fishing_permit(char, kairo['target']):
                return
            bait = self._bait(char, bait_item_id)
            if bait is None:
                await self.send_to([self.session], proto.FishingFailedNot(result=FISHING_NEED_BAIT),
                                   note='fishing stopped (no bait)')
                return
            await asyncio.sleep(self.cast_seconds(kairo, bait))
            if self.char_id != char_id:
                return
            if hole_req_item and await self._expire_fishing_permit(char, kairo['target']):
                return
            if not await self._finish_cast(kairo, bait_item_id, boost_item_id):
                return

    async def _finish_cast(self, kairo: FishingKairo, bait_item_id: int, boost_item_id: int = -1) -> bool:
        """One cast: use a bait (and optional boost item), roll catch, send 2527. False ends the loop."""
        char = self.current_char()
        bait = self._bait(char, bait_item_id) if char is not None else None
        if bait is None:
            return True  # the loop reports the missing bait
        assert char is not None  # no character -> no bait above
        catches: List[Tuple[str, int]] = []
        caught = self._roll_catch(kairo)
        if caught is not None:
            catches.append(caught)

        boost: Optional[Dict[str, Any]] = None
        if boost_item_id not in (0, -1):
            candidate = self._find_item(char, boost_item_id)
            if candidate is not None:
                bonus = fishing_boost_bonus(kairo, candidate.get('code', ''))
                if bonus is not None:
                    boost = candidate
                    bonus_group, bonus_prob = bonus
                    if self.rng.random() < bonus_prob:
                        extra = self._roll_group(bonus_group)
                        if extra is not None:
                            catches.append(extra)

        remaining_bait = bait.get('count', 1) - 1
        remaining_boost = (boost.get('count', 1) - 1) if boost is not None else None
        if catches:
            freed = {id(bait)} if remaining_bait <= 0 else set()
            if boost is not None and remaining_boost is not None and remaining_boost <= 0:
                freed.add(id(boost))
            inventory: Any = char if not freed else dict(char, items=[i for i in char['items'] if id(i) not in freed])
            if len(free_cells(inventory)) < slots_needed(catches, inventory):
                await self.send_to([self.session], proto.FishingFailedNot(result=results.INVEN_FULL),
                                   note='fishing failed (bags full)')
                return False

        bait['count'] = remaining_bait
        if bait['count'] <= 0:
            char['items'].remove(bait)
        updates = [Item(owner=UPDATE_OWNER, **dict(bait, count=max(0, bait['count'])))]
        if boost is not None and remaining_boost is not None:
            boost['count'] = remaining_boost
            if boost['count'] <= 0:
                char['items'].remove(boost)
            updates.append(Item(owner=UPDATE_OWNER, **dict(boost, count=max(0, boost['count']))))

        if not catches:
            self.save_char()
            await self.send_to([self.session], proto.FishingResultNot(result=FISHING_NOTHING, items=updates),
                               note=f'fishing result (nothing, {kairo["target"]})')
            return True
        # A catch itself adds no proficiency: DictKairo:LoadFishing has no gain field
        # (gathering has SuccessProficiencyUp). Fishing proficiency comes from using
        # the caught Type 46 items (use_fishing_proficiency_item).
        updates += [Item(owner=UPDATE_OWNER, **item) for item in add_reward_items(char, catches)]
        self.save_char()
        await self.send_to([self.session], proto.FishingResultNot(result=0, items=updates),
                           note=f'fishing result ({kairo["target"]}: {catches})')
        return True

    def fishing_proficiency_item_at_cap(self, char: StoredCharacter, code: str) -> bool:
        if not fishing_proficiency_gain(code):
            return False
        skill = PROFICIENCY_TO_LIFE_SKILL[FISHING_PROFICIENCY]
        cap = max_proficiency(skill, self._skill_level(char, skill))
        return proficiency_values_for_char(char)[FISHING_PROFICIENCY] >= cap

    async def use_fishing_proficiency_item(self, char: StoredCharacter, code: str, use_count: int) -> None:
        """Type 46 items: "Increases the proficiency of the fisher by N when used" (AdjValue).

        2529 FishingProficiencyNot carries the new total: its handler 0x00776400 passes
        it to JProficiencyMgr 0x0073A730, which stores the value and shows UI
        "Fishing Experience has increased (N)" with the new whole number.
        """
        gain = fishing_proficiency_gain(code)
        if not gain:
            return
        changed, proficiency = self._raise_proficiency(char, FISHING_PROFICIENCY, gain * max(1, int(use_count)))
        if not changed:
            return
        self.save_char()
        await self.send_msg(proto.FishingProficiencyNot(result=0, proficiency=proficiency,
                                                  proficiency_type=FISHING_PROFICIENCY),
                            note=f'fishing proficiency not ({code}: {proficiency:.0f})')

    def _roll_group(self, group_id: str) -> Optional[Tuple[str, int]]:
        entries = fish_group(group_id)
        if not entries:
            return None
        code, count, _ = self.rng.choices(entries, weights=[w for _, _, w in entries])[0]
        return code, count

    def _roll_catch(self, kairo: FishingKairo) -> Optional[Tuple[str, int]]:
        """(ItemID, count) from the hole's weighted catch groups, or None (the weights sum below 1)."""
        roll, total = self.rng.random(), 0.0
        for group_id, weight in kairo['groups']:
            total += weight
            if roll < total:
                return self._roll_group(group_id)
        return None

    @packet_handler(proto.FishingStopReq)
    async def handle_fishing_stop(self, correlation: int, req: proto.FishingStopReq) -> None:
        """Opcode 2525 (eEGS_FISHING_STOP_REQ, 0x007A21E0) -> 2526 (0x0075B1C0): cancel the pending cast."""
        self.transport.record('fishing-stop-req', req)
        self._cancel_fishing()
        await self.reply(proto.FishingStopAck(result=0), correlation, note='fishing stop ack')
