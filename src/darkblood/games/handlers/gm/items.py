"""GM cheats on items, depots, personal shops and Monster Cards."""
import time

from darkblood.player_management.characters import find_by_uid
from darkblood.games.network import results
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.entities.items import Item, UPDATE_OWNER
from darkblood.games.gm_commands import (
    apply_clear_bag,
    apply_depot_expand,
    apply_item_call,
    resolve_item_code_by_hash,
)
from darkblood.games.network import messages as proto
from darkblood.games.handlers.pets.cards import monster_card_code


class GmItemHandlers(BaseDomainService):
    @packet_handler(proto.CheatItemDropReq)
    async def handle_cheat_item_drop(self, correlation: int, req: proto.CheatItemDropReq) -> None:
        # 2059 -> 2060 (0x004EC5D0): itemdrop <item_id>
        await self.reply(
            proto.CheatItemDropAck(result=0, drop_char_uid=self.char_id or 0),
            correlation,
            note=f'cheat item drop ack (item_id={req.item_id})',
        )

    @packet_handler(proto.CheatDeleteAllInvenItemReq)
    async def handle_cheat_delete_all_inven_item(self, correlation: int, req: proto.CheatDeleteAllInvenItemReq) -> None:
        # 2107 -> 2108 (0x004E4430): clearbag
        char = self.current_char()
        deleted = []
        if char is not None:
            deleted = apply_clear_bag(char)
            self.save_char()
        await self.reply(proto.CheatDeleteAllInvenItemAck(result=0, items=deleted), correlation,
                         note=f'cheat clearbag ack (deleted={len(deleted)})')

    @packet_handler(proto.CheatItemUpgradeReq)
    async def handle_cheat_item_upgrade(self, correlation: int, req: proto.CheatItemUpgradeReq) -> None:
        # 2123 -> 2116 (ItemUpgradeAck): forceupgrade
        char = self.current_char()
        if char is not None:
            target = find_by_uid(char['items'], req.upg_item_uid)
            if target is not None:
                target['upgrade'] = int(target.get('upgrade', 0)) + 1
                self.save_char()
        await self.reply(proto.ItemUpgradeAck(result=0), correlation,
                         note=f'cheat item upgrade ack (uid={req.upg_item_uid})')

    @packet_handler(proto.CheatItemCallReq)
    async def handle_cheat_item_call(self, correlation: int, req: proto.CheatItemCallReq) -> None:
        # 2137 -> 2138 (0x004E3F90): itemcall <item_id> <count>
        char = await self.require_char(correlation, proto.CheatItemCallAck)
        if char is None:
            return
        code = resolve_item_code_by_hash(req.item_id)
        granted = []
        if code:
            granted = apply_item_call(char, code, req.count, owner=char['id'])
            self.save_char()
        await self.reply(
            proto.CheatItemCallAck(result=results.OK if code else results.INVALID_STATE, char_uid=char['id'], items=granted),
            correlation,
            note=f'cheat itemcall ack (id={req.item_id} code={code} count={req.count})',
        )

    @packet_handler(proto.CheatChangeItemQualityReq)
    async def handle_cheat_change_item_quality(self, correlation: int, req: proto.CheatChangeItemQualityReq) -> None:
        # 2141 -> 2142 (0x004E46F0): quality
        char = self.current_char()
        updated = []
        if char is not None:
            target = find_by_uid(char['items'], req.item_uid)
            if target is not None:
                target['quality'] = int(req.quality)
                self.save_char()
                updated.append(Item(owner=char['id'], **target))
        await self.reply(proto.CheatChangeItemQualityAck(result=0, items=updated), correlation,
                         note=f'cheat item quality ack (uid={req.item_uid} q={req.quality})')

    @packet_handler(proto.CheatDepotSizeIncreaseReq)
    async def handle_cheat_depot_size_increase(self, correlation: int, req: proto.CheatDepotSizeIncreaseReq) -> None:
        char = self.current_char()
        if char is not None:
            apply_depot_expand(char, days=30)
            self.save_char()
        await self.reply(proto.CheatDepotSizeIncreaseAck(result=0), correlation, note='cheat depot size increase ack')

    @packet_handler(proto.CheatForceItemDropNot)
    async def handle_cheat_force_item_drop(self, correlation: int, req: proto.CheatForceItemDropNot) -> None:
        # forcedrop: every monster runs its drop logic (client side); nothing to store.
        self.transport.record('cheat-force-drop', req)

    @packet_handler(proto.CheatDepotShareExpireTimeAddReq)
    async def handle_cheat_depot_share_expire_add(self, correlation: int, req: proto.CheatDepotShareExpireTimeAddReq) -> None:
        # sharedepot <days> (2240). The client has no 2241 handler; 2400 announces the
        # new expiry (field semantics inferred: absolute expiry and per-character map).
        char = self.current_char()
        if char is None:
            return
        now = int(time.time())
        expire = max(now, int(char.get('share_depot_expire', 0))) + max(0, int(req.days)) * 86400
        char['share_depot_expire'] = expire
        self.save_char()
        await self.send_msg(proto.DepotShareExpireTimeAddNot(cur_expire_time=expire, add_day=req.days,
                                                       share_expire_times={int(self.char_id): expire}),
                            note=f'cheat share depot +{req.days}d')

    @packet_handler(proto.CheatPersonalShopExpireTimeUpdateReq)
    async def handle_cheat_personal_shop_time(self, correlation: int, req: proto.CheatPersonalShopExpireTimeUpdateReq) -> None:
        # pstoretime <value> (2378): extend the personal store time by <value> days
        # (unit inferred); 2007 sends the remaining seconds (+0x40C).
        char = self.current_char()
        if char is not None:
            now = int(time.time())
            base = max(now, int(char.get('personal_store_expire_at', 0)))
            char['personal_store_expire_at'] = base + max(0, int(req.value)) * 86400
            self.save_char()

    @packet_handler(proto.CheatPersonalShopExpireTimeClearReq)
    async def handle_cheat_personal_shop_time_clear(self, correlation: int, req: proto.CheatPersonalShopExpireTimeClearReq) -> None:
        # pstoreinit (2379): reset the personal store time.
        char = self.current_char()
        if char is not None:
            char.pop('personal_store_expire_at', None)
            self.save_char()

    @packet_handler(proto.CheatForceItemUpgradeReq)
    async def handle_cheat_force_item_upgrade(self, correlation: int, req: proto.CheatForceItemUpgradeReq) -> None:
        # forceupgrade <weapon|cloth>,<level> (2414 per item -> 2415 vecItemOut).
        char = self.current_char()
        target = find_by_uid((char or {}).get('items', []), req.item_uid)
        if target is None:
            await self.reply(proto.CheatForceItemUpgradeAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note=f'cheat force upgrade refused (uid={req.item_uid})')
            return
        target['upgrade'] = max(0, min(20, int(req.level)))
        self.save_char()
        await self.reply(proto.CheatForceItemUpgradeAck(result=0, items=[Item(owner=UPDATE_OWNER, **target)]),
                         correlation, note=f'cheat force upgrade {target.get("code")} +{target["upgrade"]}')

    @packet_handler(proto.CheatFullItemDropNot)
    async def handle_cheat_full_item_drop(self, correlation: int, req: proto.CheatFullItemDropNot) -> None:
        # alldrop (5115): every drop group drops one item in this session's dungeon rolls.
        self.session.gm_all_drop = True
        self.transport.record('cheat-all-drop', req)

    @packet_handler(proto.CheatViewItemDropNot)
    async def handle_cheat_view_item_drop(self, correlation: int, req: proto.CheatViewItemDropNot) -> None:
        # viewdrop (5116): drop probabilities are logged by the client; nothing to store.
        self.transport.record('cheat-view-drop', req)

    @packet_handler(proto.CheatMonsterCardClearReq)
    async def handle_cheat_monster_card_clear(self, correlation: int, req: proto.CheatMonsterCardClearReq) -> None:
        char = self.current_char()
        if char is not None:
            char['monster_card_deck'] = []
            self.save_char()
        await self.reply(proto.CheatMonsterCardClearAck(result=0), correlation, note='cheat monster card clear ack')

    @packet_handler(proto.CheatMonsterCardInsertReq)
    async def handle_cheat_monster_card_insert(self, correlation: int, req: proto.CheatMonsterCardInsertReq) -> None:
        # moncard <card> <grade> (2612): add the card to the account's card book.
        code = monster_card_code(req.card_id)
        if code is None:
            self.transport.record('cheat-moncard-unknown', req, card_id=req.card_id)
            return
        await self.session.pets.grant_monster_card(code, note='cheat moncard')
