"""Dungeon completion, rank calculation, card rewards, floor loot drops and pickups."""
from typing import Dict, List, Mapping, Optional, Sequence, Tuple, TYPE_CHECKING, Union
import random
import struct

from darkblood.core.hashing import jhash
from darkblood.core.serialization.jser import JSerBufferReader, WireError, event
from darkblood.games import loot
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.dungeon.service_base import DungeonRunMember, DungeonServiceBase
from darkblood.games.entities.items import Item, UPDATE_OWNER
from darkblood.games.game_data.client_dict import (
    dungeon_maps,
    money_drops,
    quest_dungeon_objectives,
)
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.player_management.characters import (
    add_gold,
    add_reward_items,
    free_bag_slots,
    gold_of,
    spend_gold,
    slots_needed,
    next_item_uid,
)
from darkblood.games.game_data.world import Monster, dungeon_entry_rule
from darkblood.games.progression import refresh_dungeon_entry_limits
from darkblood.games.handlers.commerce.stores import add_roulette_points
from darkblood.player_management.character_record import StoredCharacter

if TYPE_CHECKING:
    from darkblood.games.handlers.dungeon.rooms import DungeonRoom
    from darkblood.games.session import GameSession

# DictDungeonReward:LoadDungeonReward Exp_Reward bonus rates per rank (0=D..6=SSS).
_RANK_EXP_BONUS = {0: 0.065, 1: 0.07, 2: 0.075, 3: 0.10, 4: 0.13, 5: 0.17, 6: 0.20}
# DictDungeonReward:LoadDungeonReward BoxGrade: D/C/B->0, A->1, S->2, SS->3, SSS->4.
_RANK_BOX_GRADE = {0: 0, 1: 0, 2: 0, 3: 1, 4: 2, 5: 3, 6: 4}
# DictDungeonReward:LoadDungeonReward ItemBoxNum (extra chests shown in 0x0071FB90): D->0, C/B/A->1, S/SS->2, SSS->3.
_RANK_EXTRA_BOXES = {0: 0, 1: 1, 2: 1, 3: 1, 4: 2, 5: 2, 6: 3}


def _ratio_to_rank(ratio: float) -> int:
    # Client rank enum (0x007101F0 / 0x00720000:530 Lua_OnChecked_5) and
    # DictMap:LoadDungeonRank (dungeonrank.lua):
    # 0=D (0.0), 1=C (0.1), 2=B (0.225), 3=A (0.375), 4=S (0.625), 5=SS (0.75), 6=SSS (0.9).
    if ratio >= 0.9:
        return 6
    if ratio >= 0.75:
        return 5
    if ratio >= 0.625:
        return 4
    if ratio >= 0.375:
        return 3
    if ratio >= 0.225:
        return 2
    if ratio >= 0.1:
        return 1
    return 0


def _fallback_rank_from_stats(score: int, kill_count: int) -> int:
    if score >= 50000 or kill_count >= 25:
        return 6
    if score >= 30000 or kill_count >= 20:
        return 5
    if score >= 15000 or kill_count >= 15:
        return 4
    if score >= 8000 or kill_count >= 10:
        return 3
    if score >= 3000 or kill_count >= 5:
        return 2
    if score >= 1000 or kill_count >= 2:
        return 1
    return 0


def _member_rank(uid: int, party_scores: Mapping[int, int], total_monster_hp: int, fallback_rank: int) -> int:
    """Individual rank 0..6 (D..SSS) from the member's share of the monster HP."""
    if total_monster_hp > 0 and uid in party_scores:
        return _ratio_to_rank(party_scores[uid] / total_monster_hp)
    return fallback_rank


def _party_rank(party_scores: Mapping[int, int], total_monster_hp: int, member_ranks: Sequence[int], fallback_rank: int) -> int:
    """Party rank on the same 0..6 scale; in solo runs it equals the member's rank."""
    if total_monster_hp > 0 and party_scores:
        return _ratio_to_rank(sum(party_scores.values()) / total_monster_hp)
    return round(sum(member_ranks) / len(member_ranks)) if member_ranks else fallback_rank


def _parse_finish_game_tail(tail: bytes) -> Tuple[Dict[int, int], int]:
    """Parse optional mapPartyScoreList, mapPartyDPS, nTotalMosterHP from 5017 tail."""
    if not tail:
        return {}, 0
    try:
        reader = JSerBufferReader(tail)
        party_scores = reader.read_tagged_map(JSerBufferReader.read_i64, JSerBufferReader.read_i32)
        reader.read_tagged_map(JSerBufferReader.read_i64, JSerBufferReader.read_i32)  # mapPartyDPS
        total_monster_hp = reader.read_i32() if reader.remaining >= 4 else 0
        return party_scores, total_monster_hp
    except (WireError, struct.error, IndexError):
        return {}, 0


class DungeonRewardsHandlers(DungeonServiceBase):
    async def _update_quest_dungeon_clear(self, map_code: str, char: StoredCharacter) -> None:
        """Advance dungeon-clear objectives (mission types 2 and 3) on 5017 clear."""
        if not map_code:
            return
        by_dungeon, by_map = quest_dungeon_objectives()
        info = dungeon_maps().get(map_code)
        dungeon_id = info[0] if info else ''

        candidates = list(by_map.get(map_code, ()))
        if dungeon_id:
            candidates.extend(by_dungeon.get(dungeon_id, ()))
        if not candidates:
            return

        active = char['quests_active']
        seen = set()
        for q_hash, obj_idx, target_count in candidates:
            key = (q_hash, obj_idx)
            if key in seen:
                continue
            seen.add(key)
            q_key = str(q_hash)
            if q_key in active:
                q_record = active[q_key]
                counters = q_record.setdefault('counters', [])
                while len(counters) <= obj_idx:
                    counters.append(0)
                if counters[obj_idx] < target_count:
                    counters[obj_idx] += 1
                    await self.send_msg(
                        proto.QuestUpdateNot(updates=[proto.QuestObjective(q_hash, obj_idx, counters[obj_idx])]),
                        note=f'quest dungeon clear not ({q_key} map={map_code} obj={obj_idx} count={counters[obj_idx]}/{target_count})',
                    )

    @packet_handler(proto.FinishGameReq)
    async def handle_finish_game(self, correlation: int, req: proto.FinishGameReq) -> None:
        # eERC_FINISH_GAME_REQ (sender 0x007AD380) -> 5018 eERC_FINISH_GAME_ACK (handler 0x007ADB60).
        self.transport.record('finish-game-req', req, is_clear=req.is_clear)
        run_char_id = self.char_id if self.in_dungeon else None
        if run_char_id and self._finish_game_reply is not None:
            finished_char_id, finished_ack = self._finish_game_reply
            if finished_char_id == run_char_id:
                await self.transport.send_event(event(5018, finished_ack, correlation),
                                                note='repeat finish game ack')
                return

        map_code = self.map_code
        members = self._finish_members()
        party_scores, total_monster_hp = _parse_finish_game_tail(req.tail)
        fallback_rank = _fallback_rank_from_stats(self.dungeon_score, self.dungeon_kill_count)

        # The player's UID is the character id (2007 details +0x1C, copied to
        # player +0x10 by 0x0095A150). Characters have no 'char_uid' key, so
        # mapSingleReward used to go out empty and the result screen froze.
        rewards, member_ranks, extra_box_cost = {}, [], 0
        for member, char in members:
            uid = int(char.get('id', 0))
            rank = _member_rank(uid, party_scores, total_monster_hp, fallback_rank)
            member_ranks.append(rank)
            rewards[uid], member_extra_cost = await self._settle_member(member, char, map_code, rank, req.is_clear)
            extra_box_cost = max(extra_box_cost, member_extra_cost)
        if members and req.is_clear:
            self.store().save_chars([(member.account, member.char_id) for member, _ in members])
        party_rank = _party_rank(party_scores, total_monster_hp, member_ranks, fallback_rank)

        rule = dungeon_entry_rule(map_code)
        include_rewards = bool(req.is_clear or (rule and rule.get('is_citadel')))
        ack = proto.FinishGameAck(
            result=0,
            is_clear=req.is_clear,
            map_code=map_code,
            rewards={uid: reward for uid, reward in rewards.items() if uid} if include_rewards else {},
            rank_first=party_rank,
            rank_final=party_rank,
            box_grade=_RANK_BOX_GRADE.get(party_rank, 0),
            extra_box_cost=extra_box_cost if include_rewards else 0,
        ).encode()
        if run_char_id:
            self._finish_game_reply = (run_char_id, ack)
        await self.transport.send_event(
            event(5018, ack, correlation),
            note=f'finish game ack ({map_code} clear={req.is_clear} rank={party_rank})',
        )
        await self.send_to(
            [member for member, _ in members if member is not self.session],
            event(5018, ack),
            f'finish game (party, {map_code} rank={party_rank})',
        )

    def _finish_members(self) -> List[DungeonRunMember]:
        """(session, char) pairs that receive this 5018.

        Only the host's client sends 5017 in a party run (live 2026-11-21): its
        result goes to every member. A member's own 5017 stays a solo result.
        """
        room = self._shared_run()
        if room is not None and room.host is self.session:
            return self._run_members()
        char = self._current_char()
        return [(self.session, char)] if char is not None else []

    async def _settle_member(self, member: 'GameSession', char: StoredCharacter,
                             map_code: str, rank: int, is_clear: bool) -> Tuple[proto.SingleReward, int]:
        """Record one member's clear and rewards; returns (SingleReward, extra box cost)."""
        dungeon = member.dungeon
        dungeon.dungeon_cleared = bool(is_clear)
        uid = int(char.get('id', 0))
        gained = dungeon.dungeon_exp
        extra_boxes = _RANK_EXTRA_BOXES.get(rank, 0) if is_clear else 0
        extra_cost = max(500, int(char['level']) * 200) if is_clear else 0
        bonus_exp = round(gained * _RANK_EXP_BONUS.get(rank, 0.0)) if (is_clear and gained > 0) else 0
        if is_clear:
            dungeon._record_dungeon_clear(char, map_code)
            await dungeon._update_quest_dungeon_clear(map_code, char)
            await self._count_daily_clear(member, char, map_code)
            if dungeon.in_dungeon and dungeon.reward_card is None:
                dungeon.reward_card = (uid, map_code, extra_boxes, extra_cost)
                dungeon.reward_cards_claimed = set()
        if bonus_exp > 0:
            await member.quests.grant_exp(char, bonus_exp)
        if is_clear:
            new_pts = add_roulette_points(char, 1)
            await self.send_to([member], proto.RoulettePointInsertNot(roulette_points=new_pts),
                               f'roulette point not (clear, pts={new_pts:.1f})')
        reward = proto.SingleReward(total=gained, exp=gained, bonus_exp=bonus_exp, final_total_exp=gained + bonus_exp,
                              extra_box_count=extra_boxes, rank=rank)
        return reward, extra_cost

    async def _count_daily_clear(self, member: 'GameSession', char: StoredCharacter, map_code: str) -> None:
        """Clear-limited dungeons (rule clear_limit > 0) count today's clears and push
        the whole map with 2443 (handler 0x0079D0A0 -> 0x00964A00, the map 2007 fills at
        +0x3DD). Daily reset: progression.refresh_dungeon_entry_limits."""
        rule = dungeon_entry_rule(map_code)
        if not rule or int(rule.get('clear_limit', 0)) <= 0:
            return

        refresh_dungeon_entry_limits(char)
        counts = char.setdefault('daily_dun_clear_counts', {})
        counts[map_code] = int(counts.get(map_code, 0)) + 1
        notice = proto.DailyDunClearCountUpdateNot(clear_counts={jhash(k): int(v) for k, v in counts.items()})
        await self.send_to([member], notice, f'daily dun clear count ({map_code}={counts[map_code]})')

    async def _drop_loot(self, source_id: int, monster: Monster, char: StoredCharacter) -> None:
        """Roll itemlooting.lua drops for a kill and announce them with 5064.

        source_id is the 5063 instance id: 0x0078A870 looks the monster up by
        it (0x00859C60) and spawns the drops there. In a party run the drops
        are rolled once, kept in the room and shown to every member; the first
        to pick one up gets it (free for all; random looting is not applied yet).
        """
        codes = loot.roll_drops(self.map_code, monster, int(char['char_class']),
                                all_drop=getattr(self.session, 'gm_all_drop', False))
        if not codes:
            return
        holder = self._loot_holder()
        entries = []
        for code in codes:
            holder.next_drop_uid += 1
            uid = holder.next_drop_uid
            holder.floor_drops[uid] = code
            count = 1
            money = money_drops().get(code)
            if money:
                # Roll the AR now so the floor label (count, passed to
                # 0x004C8CA0 as the amount) matches what 5114 awards.
                low = int(money[0])
                count = min(0xFFFF, random.randint(low, max(low, int(money[1]))))
                holder.floor_gold[uid] = count
            entries.append(proto.ItemDropEntry(drop_uid=uid, item_id=jhash(code), count=count))
        packet = event(5064, proto.DropItemNot(source_id=source_id, drops=entries).encode())
        await self.send_to([member for member, _ in self._run_members()], packet,
                           'drop item not (%s: %s)' % (monster['id'], ', '.join(codes)))

    @packet_handler(proto.ChoiceRewardPartyRankReq)
    async def handle_choice_reward_party_rank(self, correlation: int, req: proto.ChoiceRewardPartyRankReq) -> None:
        # eERC_CHOICE_REWARD_PARTYRANK_REQ (0x0078D5C0) -> 5091 eERC_CHOICE_REWARD_PARTYRANK_ACK (0x0078D660).
        # card_index: 0 = basic free chest, 1 = VIP/PC-bang chest, 2..(2 + extra_boxes - 1) = extra chests (0x007208D0).
        char = self._current_char()
        idx = int(req.card_index)
        refusal = self._reward_card_refusal(char, idx)
        if refusal:
            result, note = refusal
            await self.reply(proto.ChoiceRewardPartyRankAck(result=result), correlation, note=note)
            return
        assert char is not None  # _reward_card_refusal refuses a missing character
        assert self.reward_card is not None

        char_id, map_code, extra_boxes, extra_box_cost = self.reward_card
        cost = extra_box_cost if 2 <= idx < 2 + extra_boxes else 0
        reward_code, reward_count = loot.roll_dungeon_reward(map_code, int(char['char_class']))
        grant = [(reward_code, reward_count)]
        free = free_bag_slots(char)
        bag_full = free is not None and free < slots_needed(grant, char)
        spend_gold(char, cost)   # affordability checked by _reward_card_refusal
        stored_items = [] if bag_full else add_reward_items(char, grant)
        if bag_full:
            self._mail_reward(char_id, char, reward_code, reward_count)
        self.save_char()
        self.reward_cards_claimed.add(idx)

        ack = proto.ChoiceRewardPartyRankAck(
            char_uid=char_id,
            item_id=jhash(reward_code) & 0xFFFFFFFF,
            count=reward_count,
            box_type=idx,
            box_cost=cost,
            items=[Item(owner=UPDATE_OWNER, **item) for item in stored_items],
            gold=gold_of(char),
        )
        note = f'choice reward partyrank ack (card={idx} cost={cost} item={reward_code} x{reward_count})'
        peers = [member for member, _ in self._run_members() if member is not self.session]
        peer_ack = proto.ChoiceRewardPartyRankAck(
            result=0,
            char_uid=char_id,
            item_id=jhash(reward_code) & 0xFFFFFFFF,
            count=reward_count,
            box_type=idx,
            box_cost=cost,
            items=[],
            gold=0,
        )
        if not bag_full:
            await self.reply(ack, correlation, note=note)
        else:
            # 0x0078D660 accepts result 0x126 (294 JERI_DUN_REWARD_00) with the full chest payload,
            # opens the chest visually, and shows UI_3329 ("Send via mail as there is not enough
            # space in the inventory."); the schema keeps the body for that result (full=294).
            ack.result = results.DUN_REWARD_SENT_MAIL
            await self.reply(ack, correlation, note=note + ' -> mail')
            await self.send_msg(proto.PostNewArrivalNot(), note='dungeon reward mail arrival')
        if peers:
            # 0x0078D660 skips items/gold when char_uid != local UID and calls 0x00560A20
            # to reveal the picked chest for every party member on the result screen.
            await self.send_to(peers, peer_ack, f'choice reward partyrank (party sync, card={idx})')

    def _reward_card_refusal(self, char: Optional[StoredCharacter], idx: int) -> Optional[Tuple[int, str]]:
        """(result, note) when card `idx` cannot be claimed now, else None.

        card_index: 0 = basic free chest, 1 = VIP/PC-bang chest,
        2..(2 + extra_boxes - 1) = paid extra chests (0x007208D0).
        """
        card = self.reward_card
        if (char is None or card is None or card[0] != char['id']
                or not self.in_dungeon or not self.dungeon_cleared):
            return results.INVALID_STATE, 'reward card unavailable'
        _, _, extra_boxes, extra_box_cost = card
        claimed = self.reward_cards_claimed
        valid_extra = 2 <= idx < 2 + extra_boxes
        if idx in claimed or (idx not in (0, 1) and not valid_extra):
            return results.INVALID_STATE, f'reward card {idx} unavailable (claimed={sorted(claimed)}, extra={extra_boxes})'
        cost = extra_box_cost if valid_extra else 0
        if cost > gold_of(char):
            return results.NOT_ENOUGH_AR, f'extra reward card {idx} refused (need {cost} AR, have {gold_of(char)})'
        return None

    def _mail_reward(self, char_id: int, char: StoredCharacter, code: str, count: int) -> None:
        """Send a chest reward that does not fit in the bags to the character's mailbox."""
        self.store().send_mail(
            sender_char_id=0, sender_name='System', recipient_char_id=char_id, title='Dungeon Reward',
            content='', gold=0, extra=0, items=[{'code': code, 'uid': next_item_uid(char), 'count': count}],
            post_type=1,
        )

    @packet_handler(proto.PickUpItemReq)
    async def handle_pick_up_item(self, correlation: int, req: proto.PickUpItemReq) -> None:
        # eERC_PICK_UP_ITEM_REQ (prefix + u32 drop uid). 5066 has no client
        # handler; 5068 (global 0x0078AD80) removes the drop and prints the
        # message, and an unsolicited 2037 puts the item into the bag.
        holder = self._loot_holder()
        drops = holder.floor_drops
        code = drops.get(req.drop_uid)
        char = self._current_char()
        self.transport.record('pick-up-item-req', req, drop_uid=req.drop_uid, code=code or '')
        if not code or char is None:
            return
        run = self._run_members()
        room = self._shared_run()
        is_random = room is not None and room.loot_mode == 0 and bool(run)
        money = money_drops().get(code)
        if money:
            await self._pickup_gold_drop(req.drop_uid, code, money, holder, drops, run, is_random, char)
            return
        await self._pickup_item_drop(req.drop_uid, code, drops, run, is_random, char)

    async def _pickup_gold_drop(self, drop_uid: int, code: str, money: Tuple[float, float],
                                holder: Union['DungeonRoom', DungeonServiceBase], drops: Dict[int, str], run: List[DungeonRunMember], is_random: bool, char: StoredCharacter) -> None:
        # AR drop: 5114 eERC_GET_DROP_AR_NOT (0x00792700) removes the drop
        # (0x0086AFF0) and plays the picker's pickup before it checks the
        # result; only result 0 adds the amount to the *local* player +0x70.
        # The other members get the same notice with a nonzero result.
        if is_random:
            winner, char = random.choice(run)
        else:
            winner = self.session
        others = [member for member, _ in run if member is not winner]
        del drops[drop_uid]
        amount = holder.floor_gold.pop(drop_uid, None)
        if amount is None:
            amount = random.randint(int(money[0]), max(int(money[0]), int(money[1])))
        add_gold(char, amount)
        self.store().save_char(winner.account, winner.char_id)
        ack = proto.GetDropArNot(result=0, gold=amount, drop_id=drop_uid, picker_uid=char['id']).encode()
        await winner.transport.send_event(
            event(5114, ack),
            note='picked AR (%s: +%d, total %d)' % (code, amount, char['gold']),
        )
        seen = proto.GetDropArNot(result=1, gold=amount, drop_id=drop_uid, picker_uid=char['id']).encode()
        await self.send_to(others, event(5114, seen), 'AR picked by %s' % char.get('name'))

    async def _pickup_item_drop(self, drop_uid: int, code: str, drops: Dict[int, str],
                                run: List[DungeonRunMember], is_random: bool, char: StoredCharacter) -> None:
        reward = [(code, 1)]
        if is_random:
            # A player can accept the drop in a free cell or an existing stack.
            eligible = []
            for member, record in run:
                free_slots = free_bag_slots(record)
                if free_slots is None or slots_needed(reward, record) <= free_slots:
                    eligible.append((member, record))
            if not eligible:
                await self.send_msg(
                    proto.PickUpItemResultAck(result=results.INVEN_FULL, picker_uid=char['id']),
                    note='pick up item refused (all party bags full, drop %d)' % drop_uid,
                )
                return
            winner, char = random.choice(eligible)
        else:
            winner = self.session
            free = free_bag_slots(char)
            if free is not None and slots_needed(reward, char) > free:
                await self.send_msg(
                    proto.PickUpItemResultAck(result=results.INVEN_FULL, picker_uid=char['id']),
                    note='pick up item refused (bag full, drop %d)' % drop_uid,
                )
                return
        others = [member for member, _ in run if member is not winner]
        del drops[drop_uid]
        stored = add_reward_items(char, reward)
        self.store().save_char(winner.account, winner.char_id)
        entry = proto.ItemDropEntry(drop_uid=drop_uid, item_id=jhash(code))
        result = event(5068, proto.PickUpItemResultAck(result=0, picker_uid=char['id'], drop=entry).encode())
        await winner.transport.send_event(result, note='pick up item result (drop %d: %s)' % (drop_uid, code))
        # The bag update (2037) goes to the winner only; 5068 removes the drop for all.
        await self.send_to(others, result, 'item picked by %s' % char.get('name'))
        await winner.transport.send_event(
            event(2037, proto.DragItemAck(result=0, items=[Item(owner=UPDATE_OWNER, **i) for i in stored]).encode()),
            note='picked item into bag (%s)' % code,
        )
        await winner.quests.check_quest_item_objectives(char)
