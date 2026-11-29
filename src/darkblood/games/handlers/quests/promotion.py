"""Class-promotion trial quests: temporary skills on start, removal on give-up, class switch on completion."""
from __future__ import annotations

from typing import Callable, Iterable, List, Optional, Tuple
from darkblood.games.game_data.client_dict import quest_promotion_class, quest_temp_skill_index
from darkblood.games.handlers.quests.wire import to_i32
from darkblood.games.handlers.skills import LIFE_SKILL_TO_PROFICIENCY, learned_skill_map
from darkblood.games.network import messages as proto
from darkblood.games.progression import total_ap
from darkblood.player_management.characters import gold_of
from darkblood.games.handlers.quests.service_base import QuestServiceBase
from darkblood.player_management.character_record import StoredCharacter


class QuestPromotionHandlers(QuestServiceBase):
    async def _grant_temp_skills(self, char: Optional[StoredCharacter], quest_id: int,
                                 target_class: int, skill_hashes: Iterable[int]) -> proto.QuestSpecialInfo:
        """Grant the two tempSkills chosen for a promotion trial (PromotionLv=1) at level 1.

        Resolves the client's skill jhashes to skill indices, sends 2009 per skill,
        and returns QuestSpecialInfo(action_type=1) for 2074 so the HUD TempSkillSet
        activates. Returns an empty QuestSpecialInfo for ordinary quests.
        """
        temp_indices = [
            idx for h in skill_hashes
            for idx in (quest_temp_skill_index(h),)
            if idx is not None
        ]
        if not char or not temp_indices:
            return proto.QuestSpecialInfo()
        skills_map = char.setdefault('skills', {})
        previous = char.get('temp_skills') or {}
        granted = list(previous.get('granted', [])) if previous.get('quest_id') == quest_id else []
        for idx in temp_indices[:2]:
            key = str(idx)
            if key not in skills_map:
                skills_map[key] = 1
                if idx not in granted:
                    granted.append(idx)
        char['temp_skills'] = {
            'quest_id': quest_id,
            'target_class': target_class,
            'skills': temp_indices[:2],
            'granted': granted,
        }
        self.save_char()
        sp = int(char['sp'])
        gold = gold_of(char)
        for idx in temp_indices[:2]:
            await self.send_msg(
                proto.LearnSkillAck(
                    result=0,
                    skill_index=idx,
                    level=int(skills_map.get(str(idx), 1)),
                    remain_sp=sp,
                    remain_gold=gold,
                ),
                note=f'promotion trial temp skill ({idx})',
            )
        return proto.QuestSpecialInfo(
            action_type=1,
            skill_1_index=target_class & 0xFFFF,
            skill_1_value=temp_indices[0],
            skill_2_index=temp_indices[1] if len(temp_indices) > 1 else -1,
            skill_2_value=to_i32(quest_id),
        )

    def _clear_temp_skills_for_quest(self, char: Optional[StoredCharacter], quest_id: int) -> Tuple[proto.QuestSpecialInfo, List[Tuple[int, int]]]:
        """Remove promotion trial temporary skills if `quest_id` owns them."""
        if not char:
            return proto.QuestSpecialInfo(), []
        ts = char.get('temp_skills')
        if not isinstance(ts, dict) or ts.get('quest_id') != quest_id:
            return proto.QuestSpecialInfo(), []
        skills_map = char['skills'] or {}
        removed = {str(idx) for idx in ts.get('granted', ts.get('skills', []))}
        for idx in removed:
            skills_map.pop(idx, None)
        cleared = self._drop_skill_quickslots(char, lambda ref_id: ref_id in removed)
        t_skills = ts.get('skills') or []
        info = proto.QuestSpecialInfo(
            action_type=3,
            skill_1_index=int(ts.get('target_class', 0xFFFF)) & 0xFFFF,
            skill_1_value=t_skills[0] if len(t_skills) > 0 else -1,
            skill_2_index=t_skills[1] if len(t_skills) > 1 else -1,
            skill_2_value=to_i32(quest_id),
        )
        char.pop('temp_skills', None)
        return info, cleared

    async def _promote_after_quest(self, char: StoredCharacter, quest_id: int) -> None:
        """Final class-promotion quests switch the class, reset combat skills and refund AP (2283).

        Life skills (professions) are kept and sent back in the learned-skill map.
        """
        promo_class = quest_promotion_class(quest_id)
        cur_class = int(char['char_class'])
        if promo_class is None or (cur_class & 0x0F) != (promo_class & 0x0F) or cur_class == promo_class:
            return
        new_sp = total_ap(char)
        life_skills = {key: level for key, level in char['skills'].items()
                       if int(key) in LIFE_SKILL_TO_PROFICIENCY}
        char.update({
            'char_class': promo_class,
            'sp': new_sp,
            'total_ap': new_sp,
            'skills': life_skills,
            'locked_skills': [],
            'skill_show_cooltime': [],
        })
        char.pop('dual_skill_sets', None)
        char.pop('temp_skills', None)
        cleared = self._drop_skill_quickslots(char, lambda ref_id: ref_id not in life_skills)
        self.save_char()
        await self.send_msg(proto.PromotionNot(result=0, new_class=promo_class, sp=new_sp,
                                         skills=learned_skill_map(life_skills)),
                            note=f'promotion not (class {cur_class:#x} -> {promo_class:#x}, sp={new_sp})')
        await self._send_cleared_skill_quickslots(cleared)

    async def _send_cleared_skill_quickslots(self, cleared: List[Tuple[int, int]]) -> None:
        for slot_type, slot_num in cleared:
            await self.send_msg(
                proto.AssignQuickslotAck(result=0, slot_type=slot_type, slot_num=slot_num, ref_id=-1, ref_uid=-1),
                note=f'clear removed skill quickslot (slot={slot_num})',
            )
        if cleared:
            # 2045 alone does not redraw the bar; an empty 2037 refreshes UI 7 (Quickslot),
            # as after 2041 item deletion (0x0077F570).
            await self.send_msg(proto.DragItemAck(result=0, items=[]), note='refresh quickslot ui after skill removal')

    @staticmethod
    def _drop_skill_quickslots(char: StoredCharacter, should_remove: Callable[[str], bool]) -> List[Tuple[int, int]]:
        """Remove matching skill slots; return their (type, slot) pairs for the UI."""
        quickslots = char['quickslots']
        if not isinstance(quickslots, dict):
            return []
        cleared = []
        for key, entry in list(quickslots.items()):
            if entry.get('type') == 1 and should_remove(str(entry.get('ref_id'))):
                cleared.append((1, int(entry.get('slot', 0))))
                quickslots.pop(key)
        return sorted(cleared, key=lambda pair: pair[1])
