"""GM cheats on quests, missions, dungeons, achievements and titles."""
from darkblood.core.hashing import jhash
from darkblood.games.game_data.client_dict import quest_mission_objectives
from darkblood.games.game_data.world import dungeon_maps
from darkblood.player_management.characters import gold_of
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network.messages.gm import (
    CheatAchieveCompleteReq,
    CheatDungeonCountClearReq,
    CheatDungeonMasterReq,
    CheatMissionCompleteReq,
    CheatExploreCompleteAck,
    CheatExploreCompleteReq,
    CheatQuestCompleteReq,
    CheatQuestResetAck,
    CheatQuestResetReq,
    CheatQuestStartReq,
    CheatTitleChangeReq,
    CheatTitleGetAllReq,
)
from darkblood.games.network.messages import (
    QuestObjective,
    QuestUpdateNot,
    QuestCompleteAck,
    QuestStartAck,
)


class GmQuestHandlers:
    @packet_handler(CheatQuestCompleteReq)
    async def handle_cheat_quest_complete(self, correlation: int, body: bytes):
        # questclear <quest_id> (2093 -> 2077): the quest leaves the active set and
        # counts as done, without rewards.
        req = CheatQuestCompleteReq.decode(body)
        quest_id = jhash(req.quest_code)
        char = self.current_char()
        total = 0
        if char is not None:
            char.setdefault('quests_active', {}).pop(str(quest_id), None)
            done = char.setdefault('quests_done', [])
            if quest_id not in done:
                done.append(quest_id)
            total = gold_of(char)
            self.save_char()
        await self.reply(QuestCompleteAck(result=0, quest_id=quest_id, total=total), correlation,
                         note=f'cheat quest complete ack ({req.quest_code})')

    @packet_handler(CheatQuestResetReq)
    async def handle_cheat_quest_reset(self, correlation: int, body: bytes):
        # questcancel <quest_id> (2096 -> 2097): forget the quest's completion and
        # progress so it can be taken again.
        req = CheatQuestResetReq.decode(body)
        quest_id = jhash(req.quest_code)
        char = self.current_char()
        if char is not None:
            char.setdefault('quests_active', {}).pop(str(quest_id), None)
            char['quests_done'] = [q for q in char.get('quests_done', []) if q != quest_id]
            self.save_char()
        await self.reply(CheatQuestResetAck(result=0, quest_id=quest_id), correlation,
                         note=f'cheat quest reset ack ({req.quest_code})')

    @packet_handler(CheatQuestStartReq)
    async def handle_cheat_quest_start(self, correlation: int, body: bytes):
        # queststart <quest_id> (2099 -> 2074, as a normal quest start).
        req = CheatQuestStartReq.decode(body)
        quest_id = req.quest_id & 0xFFFFFFFF
        uid = self.session.quests._activate_quest(quest_id) if self.current_char() is not None else 1
        await self.reply(QuestStartAck(result=0, quest_id=quest_id, quest_uid=uid), correlation,
                         note=f'cheat quest start ack ({quest_id:#010x})')

    @packet_handler(CheatMissionCompleteReq)
    async def handle_cheat_mission_complete(self, correlation: int, body: bytes):
        # missionclear <quest>,<index> (2412): fill the mission's objective like 2113 does.
        # The client has no 2413 handler.
        req = CheatMissionCompleteReq.decode(body)
        char = self.current_char()
        active = char.get('quests_active', {}) if char else {}
        updates = []
        for q_hash, idx, target in quest_mission_objectives().get(req.mission_code, []):
            record = active.get(str(q_hash))
            if record is None:
                continue
            counters = record.setdefault('counters', [])
            while len(counters) <= idx:
                counters.append(0)
            counters[idx] = target
            updates.append(QuestObjective(q_hash, idx, target))
        if updates:
            self.save_char()
            await self.send_msg(QuestUpdateNot(updates=updates), note=f'cheat mission clear {req.mission_code}')

    @packet_handler(CheatDungeonCountClearReq)
    async def handle_cheat_dungeon_count_clear(self, correlation: int, body: bytes):
        # dungeonenterinit (2375): reset the daily dungeon entry/clear counts (2007 sends them).
        char = self.current_char()
        if char is not None:
            char['daily_dun_enter_counts'] = {}
            char['daily_dun_clear_counts'] = {}
            self.save_char()
        self.transport.record('cheat-dungeon-count-clear', body)

    @packet_handler(CheatDungeonMasterReq)
    async def handle_cheat_dungeon_master(self, correlation: int, body: bytes):
        # dungeonmaster (2430): record every dungeon as cleared at its highest
        # difficulty, which opens all difficulties at the gate (5052 history).
        char = self.current_char()
        if char is None:
            return
        best = {}
        for map_code, (dungeon, diff, flag) in dungeon_maps().items():
            if flag:
                continue
            if dungeon not in best or diff > best[dungeon][1]:
                best[dungeon] = (map_code, diff)
        history = char.setdefault('dungeon_history', {})
        for dungeon, (map_code, diff) in best.items():
            history[dungeon] = {'map': map_code, 'diff': diff}
        self.save_char()
        self.transport.record('cheat-dungeon-master', body, dungeons=len(best))

    @packet_handler(CheatExploreCompleteReq)
    async def handle_cheat_explore_complete(self, correlation: int, body: bytes):
        await self.reply(CheatExploreCompleteAck(result=0), correlation, note='cheat explore complete ack')

    @packet_handler(CheatAchieveCompleteReq)
    async def handle_cheat_achieve_complete(self, correlation: int, body: bytes):
        req = CheatAchieveCompleteReq.decode(body)
        self.transport.record('cheat-achieve-complete', body, achieve_id=req.achieve_id)

    @packet_handler(CheatTitleGetAllReq)
    async def handle_cheat_title_get_all(self, correlation: int, body: bytes):
        self.transport.record('cheat-title-get-all', body)

    @packet_handler(CheatTitleChangeReq)
    async def handle_cheat_title_change(self, correlation: int, body: bytes):
        req = CheatTitleChangeReq.decode(body)
        self.transport.record('cheat-title-change', body, title_id=req.title_id)
