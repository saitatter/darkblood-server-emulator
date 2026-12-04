"""Quest log changes: give up (2078), fail (2080), discard (2090), tracker checkbox (2098) and quest tag (2126)."""
from __future__ import annotations

from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.quests.service_base import QuestServiceBase
from darkblood.games.network import messages as proto


class QuestJournalHandlers(QuestServiceBase):
    def _drop_active_quest(self, quest_id: int) -> tuple[proto.QuestSpecialInfo, list[tuple[int, int]]]:
        """Remove `quest_id` from the active quests, undo its promotion-trial skills and save.

        Returns the special info and quickslots cleared when trial skills were removed.
        """
        char = self.current_char()
        info = proto.QuestSpecialInfo()
        cleared: list[tuple[int, int]] = []
        if char and str(quest_id) in char['quests_active']:
            del char['quests_active'][str(quest_id)]
            info, cleared = self._clear_temp_skills_for_quest(char, quest_id)
            self.save_char()
        return info, cleared

    @packet_handler(proto.QuestGiveupReq)
    async def handle_quest_giveup(self, correlation: int, req: proto.QuestGiveupReq) -> None:
        """Opcode 2078 (eEGS_QUEST_GIVEUP_REQ) -> 2079 (eEGS_QUEST_GIVEUP_ACK).

        Client handler: A client routine.
        Removes active quest from character's tracked log upon abandonment.
        """
        special_info, cleared = self._drop_active_quest(req.quest_id)
        self.transport.record('quest-giveup', req, quest_id=req.quest_id)
        ack = proto.QuestGiveupAck(
            result=0,
            quest_ids=[req.quest_id] if req.quest_id else [],
            info=special_info,
        )
        await self.reply(ack, correlation, note=f'quest giveup ack ({req.quest_id:#010x})')
        await self._send_cleared_skill_quickslots(cleared)

    @packet_handler(proto.QuestFailReq)
    async def handle_quest_fail(self, correlation: int, req: proto.QuestFailReq) -> None:
        """Opcode 2080 (eEGS_QUEST_FAIL_REQ) -> 2081 (eEGS_QUEST_FAIL_ACK).

        Client handler: A client routine.
        Processes quest objective expiration or failure condition.
        """
        special_info, cleared = self._drop_active_quest(req.quest_id)
        self.transport.record('quest-fail', req, quest_id=req.quest_id)
        ack = proto.QuestFailAck(result=0, quest_ids=[req.quest_id] if req.quest_id else [], info=special_info)
        await self.reply(ack, correlation, note=f'quest fail ack ({req.quest_id:#010x})')
        await self._send_cleared_skill_quickslots(cleared)

    @packet_handler(proto.QuestDiscardReq)
    async def handle_quest_discard(self, correlation: int, req: proto.QuestDiscardReq) -> None:
        """Opcode 2090 (eEGS_QUEST_DISCARD_REQ) -> 2091 (eEGS_QUEST_DISCARD_ACK): discard an active quest."""
        special_info, cleared = self._drop_active_quest(req.quest_id)
        self.transport.record('quest-discard', req, quest_id=req.quest_id)
        await self.reply(
            proto.QuestDiscardAck(result=0, quest_ids=[req.quest_id] if req.quest_id else [], info=special_info),
            correlation, note=f'quest discard ack ({req.quest_id:#010x})',
        )
        await self._send_cleared_skill_quickslots(cleared)

    @packet_handler(proto.QuestAlimiChangeNot)
    async def handle_quest_alimi_change(self, correlation: int, req: proto.QuestAlimiChangeNot) -> None:
        """Opcode 2098 (eEGS_QUEST_ALIMI_CHANGE_NOT): persist quest tracker (Alimi) checkbox state."""
        self.transport.record('quest-alimi-change', req, quest_id=req.quest_id, tracked=req.tracked)
        char = self.current_char()
        if char:
            record = char['quests_active'].get(str(req.quest_id))
            if isinstance(record, dict):
                record['tracked'] = bool(req.tracked)
                self.save_char()

    @packet_handler(proto.GetQuestTagReq)
    async def handle_get_quest_tag(self, correlation: int, req: proto.GetQuestTagReq) -> None:
        """Opcode 2126 (eEGS_GET_QUEST_TAG_REQ) -> 2127 (eEGS_GET_QUEST_TAG_ACK): return quest tag string."""
        await self.reply(proto.GetQuestTagAck(result=0, tag=''), correlation, note='get quest tag ack')
