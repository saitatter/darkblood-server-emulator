"""Quest completion (2076): rewards, EXP and level-ups, roulette points and the class promotion."""
from typing import Optional

from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.quests.service_base import QuestServiceBase
from darkblood.games.entities.character import mark_base_count
from darkblood.games.entities.items import Item, UPDATE_OWNER
from darkblood.games.game_data.client_dict import char_level_stat, quest_rewards
from darkblood.games.handlers.commerce.stores import add_roulette_points, contribute_roulette_jackpot
from darkblood.games.handlers.quests.objectives import take_quest_items
from darkblood.games.handlers.quests.wire import parse_quest_complete_body
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.games.progression import MAX_LEVEL, advance_level, level_up_not, rune_slate_notices
from darkblood.player_management.characters import add_reward_items, free_cells, gold_of, slots_needed
from darkblood.player_management.character_record import StoredCharacter


class QuestCompleteHandlers(QuestServiceBase):
    async def grant_exp(self, char: Optional[StoredCharacter], exp: int) -> None:
        """Add EXP, carry excess across levels, and publish the updated progress.

        Shared by quest completion (2076) and monster kills (5063). Level
        thresholds come from charstat.lua (upexp per class and level).
        """
        if not char or exp <= 0:
            return
        char_class = int(char['char_class'])
        level = char['level']
        char_exp = char['exp'] + exp
        level_notifications = []
        while level < MAX_LEVEL:
            req_exp = char_level_stat(char_class, level)['upexp']
            if req_exp <= 0 or char_exp < req_exp:
                break
            char_exp -= req_exp
            level += 1
            advance_level(char, level, char_exp)
            level_notifications.append(level_up_not(char))
        char['exp'] = char_exp
        for level_not in level_notifications:
            await self.send_msg(level_not,
                                note=f'level up not (level={level_not.new_level})')
        if level_notifications and level >= 30:
            new_base = max(int(char['mark_base_cnt']), mark_base_count(level))
            if not char.get('mark_active') or new_base > int(char['mark_base_cnt']):
                char['mark_active'] = True
                char['mark_base_cnt'] = new_base
                for notice in rune_slate_notices(char, new_base):
                    await self.send_msg(notice, note=f'rune slate {notice.OPCODE} (lv={level}, base={new_base})')
        # The client displays the gained XP from jGainExp +0x08.
        exp_ack = proto.ChangeExpNot(exp_total=char_exp, total_gain_exp=exp)
        await self.send_msg(exp_ack, note=f'change exp not (+{exp}, total={char_exp})')

    @packet_handler(proto.QuestCompleteReq, raw=True)
    async def handle_quest_complete(self, correlation: int, body: bytes) -> None:
        """Opcode 2076 (eEGS_QUEST_COMPLETE_REQ) -> 2077 (eEGS_QUEST_COMPLETE_ACK).

        Client handler: A client routine.
        Calculates quest rewards (experience, gold, game points, reward items) from client
        dictionaries, applies level-up progression if EXP threshold reached, moves quest
        from active to completed set, and saves state.
        """
        quest_id, select = parse_quest_complete_body(body)
        exp, gold, gp, items = quest_rewards(quest_id, select)
        char = self.store().get(self.account, self.char_id)
        already = quest_id in char.get('quests_done', []) if char else False
        if already:
            exp = gold = gp = 0
        inventory: Optional[StoredCharacter] = None
        if char and not already:
            inventory = char.copy()
            inventory['items'] = [item.copy() for item in char['items']]
            take_quest_items(inventory, quest_id)
            if slots_needed(items, inventory) > len(free_cells(inventory)):
                await self.reply(proto.QuestCompleteAck(result=results.INVEN_FULL, quest_id=quest_id,
                                                  total=gold_of(char)), correlation,
                                 note=f'quest complete refused ({quest_id:08x}, bags full)')
                return
        total = gold_of(char) + gold
        if char:
            char.setdefault('quests_active', {}).pop(str(quest_id), None)
            done = char.setdefault('quests_done', [])
            if quest_id not in done:
                done.append(quest_id)
            char['gold'] = total
            reward_items = []
            if inventory is not None:
                char['items'] = inventory['items']
                reward_items = add_reward_items(char, items)
            await self.grant_exp(char, exp)
            self.save_char()
        else:
            reward_items = []
        self.transport.record('quest-rewards', b'', quest='%08x' % quest_id, exp=str(exp),
                              gold=str(gold), gp=str(gp), items=repr(items))
        ack = proto.QuestCompleteAck(quest_id=quest_id, total=total, exp=exp, gp=gp,
                               items=[Item(owner=UPDATE_OWNER, **i) for i in reward_items])
        await self.reply(ack, correlation, note='quest complete ack (%08x)' % quest_id)
        if char and not already:
            await self._quest_roulette_points(char, gold)
            await self._promote_after_quest(char, quest_id)

    async def _quest_roulette_points(self, char: StoredCharacter, gold: int) -> None:
        """A first completion adds 2 roulette points and feeds the quest gold to the jackpot."""
        new_pts = add_roulette_points(char, 2)
        if gold > 0:
            contribute_roulette_jackpot(gold)
        self.save_char()
        await self.send_msg(proto.RoulettePointInsertNot(roulette_points=new_pts),
                            note=f'roulette point not (quest, pts={new_pts:.1f})')
