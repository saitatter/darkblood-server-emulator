"""Quest NPC services: Kairo (Act/Making), NPC item sealing and quest item drops."""
from darkblood.games.entities.items import Item, UPDATE_OWNER
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.quests.service_base import QuestServiceBase
from darkblood.games.game_data.life_skills import gathering_kairo, making_kairo
from darkblood.player_management.characters import gold_of, find_by_uid


class QuestNpcHandlers(QuestServiceBase):
    @packet_handler(proto.ActKairoReq)
    async def handle_act_kairo(self, correlation: int, req: proto.ActKairoReq) -> None:
        """Opcode 2177 (eEGS_ACT_KAIRO_REQ) -> 2178 (eEGS_ACT_KAIRO_ACK): execute Kairo box/action."""
        self.transport.record('act-kairo-req', req, kairo_id=req.kairo_id, param=req.param)
        if req.kairo_id in gathering_kairo():
            await self.session.life.handle_gathering(correlation, req)
            return
        if req.kairo_id in making_kairo():
            await self.session.life.handle_making(correlation, req.kairo_id, proto.ActKairoAck)
            return
        char = self.current_char()
        gold = gold_of(char)
        await self.reply(
            proto.ActKairoAck(result=0, kairo=proto.KairoResult(kairo_id=req.kairo_id), remain_gold=gold),
            correlation, note=f'act kairo ack ({req.kairo_id})',
        )

    @packet_handler(proto.NpcMakingKairoReq)
    async def handle_npc_making_kairo(self, correlation: int, req: proto.NpcMakingKairoReq) -> None:
        """Opcode 2496 (eEGS_NPC_MAKING_KAIRO_REQ) -> 2497 (eEGS_NPC_MAKING_KAIRO_ACK): NPC Kairo crafting."""
        self.transport.record('npc-making-kairo-req', req, kairo_id=req.kairo_id)
        if req.kairo_id in making_kairo():
            await self.session.life.handle_making(correlation, req.kairo_id, proto.NpcMakingKairoAck)
            return
        char = self.current_char()
        gold = gold_of(char)
        await self.reply(
            proto.NpcMakingKairoAck(result=0, kairo=proto.KairoResult(kairo_id=req.kairo_id), remain_gold=gold),
            correlation, note=f'npc making kairo ack ({req.kairo_id})',
        )

    @packet_handler(proto.NpcSealItemReq)
    async def handle_npc_seal_item(self, correlation: int, req: proto.NpcSealItemReq) -> None:
        """Opcode 2728 (eEGS_NPC_SEAL_ITEM_REQ) -> 2729 (eEGS_NPC_SEAL_ITEM_ACK): seal an equipment item at NPC."""
        self.transport.record('npc-seal-item-req', req, item_uid=req.item_uid)
        char = self.current_char()
        items = char['items'] if char else []
        target = find_by_uid(items, req.item_uid)
        if not target:
            await self.reply(proto.NpcSealItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note=f'npc seal item fail (uid={req.item_uid} not found)')
            return
        gold = gold_of(char)
        await self.reply(
            proto.NpcSealItemAck(result=0, items=[Item(owner=UPDATE_OWNER, **target)], remain_gold=gold),
            correlation, note=f'npc seal item ack (uid={req.item_uid})',
        )

    @packet_handler(proto.QuestItemDropReq)
    async def handle_quest_item_drop(self, correlation: int, req: proto.QuestItemDropReq) -> None:
        """Opcode 5382 (eERC_QUESTITEM_DROP_REQ) -> 5383 (eERC_QUESTITEM_DROP_ACK): spawn quest item floor drop."""
        self.transport.record('quest-item-drop-req', req, mission_id=req.mission_id, layer_id=req.layer_id)
        await self.reply(
            proto.QuestItemDropAck(
                result=0,
                mission_id=req.mission_id,
                layer_id=req.layer_id,
                pos_x=req.pos_x,
                pos_y=req.pos_y,
                jump=req.jump,
                drops=[],
            ),
            correlation, note=f'quest item drop ack (mission={req.mission_id:#010x})',
        )
