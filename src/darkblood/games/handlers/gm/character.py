"""GM cheats on the character (eEGS_CHEAT_* / eERC_CHEAT_*): level, AP/AR, skills, stress, proficiency and pets.

See docs/GM_COMMANDS.md for the full list of 123 native in-game console commands
and their syntax. Enabled when `[server] gm_mode = 1` (sets nAuthLevel = 1 in 5020)."""
from darkblood.games.game_data import client_dict
from darkblood.player_management.characters import find_by_uid
from darkblood.games.network import results
from darkblood.games.dispatcher import packet_handler
from darkblood.games.entities.character import Character
from darkblood.games.gm_commands import (
    apply_ap_delta,
    apply_ar_delta,
    apply_learn_skill,
    apply_level_up,
    apply_rebirth_coins_delta,
    apply_skill_reset,
    apply_stress,
)
from darkblood.games.network.messages.gm import (
    CheatInitProficiencyAck,
    CheatInitProficiencyReq,
    CheatInitSkillReq,
    CheatLeagueSeasonArenaStatExpReq,
    CheatPetLevelAck,
    CheatPetLevelReq,
    CheatChangeStressReq,
    CheatInsertApReq,
    CheatInsertArReq,
    CheatInsertCoinReq,
    CheatLearnAllSkillAck,
    CheatLearnAllSkillReq,
    CheatLearnSkillAck,
    CheatLearnSkillReq,
    CheatLevelUpAck,
    CheatLevelUpReq,
    CheatPetEvolutionAck,
    CheatPetEvolutionReq,
    CheatPetSatietyAck,
    CheatPetSatietyReq,
    CheatPleaseAck,
    CheatPleaseReq,
    CheatProficiencyChangeAck,
    CheatProficiencyChangeReq,
    CheatPromotionAck,
    CheatPromotionReq,
)
from darkblood.games.progression import level_up_not, rune_slate_notices
from darkblood.games.network.messages import (
    CheatInsertApAck,
    InitSkillNot,
    CheatInsertArAck,
    CheatInsertCoinAck,
    RebirthCoinChangeNot,
    StressChangedNot,
)
from darkblood.games.handlers.pets.feeding import PetFeedingHandlersMixin
from darkblood.games.handlers.pets.pets import consume_pet_energy, pet_max_energy
from darkblood.games.handlers.skills import learned_skill_map, reset_proficiency


class GmCharacterHandlers:
    """GM cheats on the character: level, AP/AR, skills, stress, proficiency and pets."""

    @packet_handler(CheatLevelUpReq)
    async def handle_cheat_level_up(self, correlation: int, body: bytes):
        # 2057 -> 2058 (0x004EC120): lv <level>
        req = CheatLevelUpReq.decode(body)
        char = self.current_char()
        if not char:
            await self.reply(CheatLevelUpAck(result=results.NO_EXIST_CHAR), correlation, note='cheat lv fail (no char)')
            return
        target, mark_base = apply_level_up(char, req.target_level)
        self.save_char()
        await self.reply(
            CheatLevelUpAck(result=0, character=Character.from_dict(char)),
            correlation,
            note=f'cheat level up ack (lv={target})',
        )
        await self.send_msg(level_up_not(char), note=f'cheat levelup not (lv={target})')
        if mark_base is not None:
            for notice in rune_slate_notices(char, mark_base):
                await self.send_msg(notice, note=f'rune slate {notice.OPCODE} (lv={target}, base={mark_base})')


    @packet_handler(CheatLearnAllSkillReq)
    async def handle_cheat_learn_all_skill(self, correlation: int, body: bytes):
        # 2061 -> 2062 (0x004EC950): allskill
        CheatLearnAllSkillReq.decode(body)
        await self.reply(CheatLearnAllSkillAck(result=0), correlation, note='cheat learn all skill ack')

    @packet_handler(CheatLearnSkillReq)
    async def handle_cheat_learn_skill(self, correlation: int, body: bytes):
        # 2063 -> 2064 (0x004EC950): skill <id> <lv>
        req = CheatLearnSkillReq.decode(body)
        char = self.current_char()
        if char is not None:
            apply_learn_skill(char, req.skill_id, req.skill_level)
            self.save_char()
        skills = learned_skill_map(char.get('skills', {}) if char else {})
        await self.reply(CheatLearnSkillAck(result=0, skills=[s for i, s in skills.items() if i == req.skill_id]),
                         correlation,
                         note=f'cheat learn skill ack (id={req.skill_id} lv={req.skill_level})')

    @packet_handler(CheatPleaseReq)
    async def handle_cheat_please(self, correlation: int, body: bytes):
        # 2088 -> 2089 (0x004ED150): generic GM cheat router
        req = CheatPleaseReq.decode(body)
        self.transport.record('cheat-please-req', body, index=req.cheat.cheat_index,
                              s1=req.cheat.str_arg1, i1=req.cheat.int_arg1)
        await self.reply(CheatPleaseAck(result=0, cheat=req.cheat), correlation,
                         note=f'cheat please ack (idx={req.cheat.cheat_index})')


    @packet_handler(CheatInsertCoinReq)
    async def handle_cheat_insert_coin(self, correlation: int, body: bytes):
        # 2101 -> 2102 (0x004ECD30: u32 result, i16 sTotalRebirthCoin) + 2286
        req = CheatInsertCoinReq.decode(body)
        char = self.current_char()
        total = max(0, int(req.coins))
        if char is not None:
            total = apply_rebirth_coins_delta(char, req.coins)
            self.save_char()
        await self.reply(CheatInsertCoinAck(total_coins=min(total, 32767)), correlation,
                         note=f'cheat insert coin ack (total={total})')
        await self.send_msg(RebirthCoinChangeNot(result=0, coins=min(total, 32767)),
                            note=f'cheat rebirth coin not ({total})')

    @packet_handler(CheatInsertArReq)
    async def handle_cheat_insert_ar(self, correlation: int, body: bytes):
        # 2103 -> 2104 (0x004ECEA0: u32 result, i64 nCurAr): ar <amount>
        req = CheatInsertArReq.decode(body)
        char = self.current_char()
        cur_ar = 0
        if char is not None:
            cur_ar = apply_ar_delta(char, req.amount)
            self.save_char()
        await self.reply(CheatInsertArAck(cur_ar=cur_ar), correlation,
                         note=f'cheat insert ar ack (ar={cur_ar})')

    @packet_handler(CheatInsertApReq)
    async def handle_cheat_insert_ap(self, correlation: int, body: bytes):
        # 2105 -> 2106 (0x004CE620: u32 result): ap <amount>
        req = CheatInsertApReq.decode(body)
        char = self.current_char()
        if char is not None:
            apply_ap_delta(char, req.amount)
            self.save_char()
        await self.reply(CheatInsertApAck(), correlation,
                         note=f'cheat insert ap ack (added={req.amount})')


    @packet_handler(CheatPromotionReq)
    async def handle_cheat_promotion(self, correlation: int, body: bytes):
        # 2124 -> 2125 (0x004ED2E0)
        req = CheatPromotionReq.decode(body)
        char = self.current_char()
        if char is not None:
            char['char_class'] = int(req.target_job) & 0xFF
            self.save_char()
        await self.reply(CheatPromotionAck(result=0, job=req.target_job), correlation,
                         note=f'cheat promotion ack (job={req.target_job})')

    @packet_handler(CheatChangeStressReq)
    async def handle_cheat_change_stress(self, correlation: int, body: bytes):
        # 2130 -> 2023 StressChangedNot: stress
        req = CheatChangeStressReq.decode(body)
        char = self.current_char()
        if char is not None:
            msg = apply_stress(char, req.stress, req.stress_pcb, req.stress_week)
            self.save_char()
        else:
            msg = StressChangedNot(stress=req.stress, stress_pcb=req.stress_pcb, stress_week=req.stress_week)
        await self.send_msg(msg, note=f'cheat stress changed not ({msg.stress})')


    @packet_handler(CheatProficiencyChangeReq)
    async def handle_cheat_proficiency_change(self, correlation: int, body: bytes):
        req = CheatProficiencyChangeReq.decode(body)
        char = self.current_char()
        if char is not None and 0 <= int(req.prof_type) < 10:
            profs = list(char.get('proficiencies', []))
            while len(profs) < 10:
                profs.append(0.0)
            profs[int(req.prof_type)] = float(req.value)
            char['proficiencies'] = profs
            self.save_char()
        await self.reply(CheatProficiencyChangeAck(result=0, prof_type=req.prof_type, value=req.value),
                         correlation, note=f'cheat proficiency ack (type={req.prof_type} val={req.value})')

    @packet_handler(CheatPetSatietyReq)
    async def handle_cheat_pet_satiety(self, correlation: int, body: bytes):
        # petsatiety <satiety> [cash_flag] (2488 -> 2489 sSatiety >> bCashFood): stored on the
        # active pet (summoned, else the nurture slot) so it survives a relog.
        req = CheatPetSatietyReq.decode(body)
        satiety = max(0, min(pet_max_energy(), int(req.satiety)))
        is_cash_food = bool(req.is_cash_food)
        char = self.current_char()
        pet = PetFeedingHandlersMixin._pet_for_feeding(char) if char else None
        summoned = pet is not None and char.get('summoned_pet') == pet.get('uid')
        if pet is not None:
            pet['satiety'] = satiety
            pet['is_cash_food'] = is_cash_food
            self.save_char()
        await self.reply(CheatPetSatietyAck(result=0, satiety=satiety, is_cash_food=is_cash_food),
                         correlation, note=f'cheat pet satiety ack ({satiety}, cash_food={is_cash_food}, '
                                           f'stored={pet is not None})')
        if summoned and satiety <= 0:
            # Same as running out of energy: 2479 with 0 makes the client unsummon (0x0079F980).
            pet['satiety'] = 1
            await consume_pet_energy(self.session, char, 1)
            self.save_char()

    @packet_handler(CheatPetEvolutionReq)
    async def handle_cheat_pet_evolution(self, correlation: int, body: bytes):
        req = CheatPetEvolutionReq.decode(body)
        await self.reply(CheatPetEvolutionAck(result=0, pet_uid=1, new_pet_id=req.pet_id), correlation,
                         note=f'cheat pet evolution ack (id={req.pet_id})')


    # ---- Cheats recovered from the client's command table (JAppPageCheat 0x004EF790) ----


    @packet_handler(CheatInitSkillReq)
    async def handle_cheat_init_skill(self, correlation: int, body: bytes):
        # skillinit (2279 -> 2280 eEGS_INIT_SKILL_NOT: refunded AP and the skill map).
        char = self.current_char()
        sp = 0
        if char is not None:
            sp = apply_skill_reset(char)
            self.save_char()
        await self.send_msg(InitSkillNot(result=0, sp=sp, skills={}), note=f'cheat skill init (sp={sp})')

    @packet_handler(CheatInitProficiencyReq)
    async def handle_cheat_init_proficiency(self, correlation: int, body: bytes):
        # proficiencyinit <index> (2281 -> 2282), same reset as the 2384 item.
        req = CheatInitProficiencyReq.decode(body)
        char = self.current_char()
        skills = {}
        if char is not None:
            skills = reset_proficiency(char, int(req.pf_index))
            self.save_char()
        await self.reply(CheatInitProficiencyAck(result=0, pf_index=req.pf_index, skills=skills), correlation,
                         note=f'cheat proficiency init ack (pf={req.pf_index})')


    @packet_handler(CheatPetLevelReq)
    async def handle_cheat_pet_level(self, correlation: int, body: bytes):
        # petlv <level> (2486 -> 2487 nPetUID >> ucLv >> nExp) on the summoned pet.
        req = CheatPetLevelReq.decode(body)
        char = self.current_char() or {}
        pet_uid = char.get('summoned_pet')
        pet = find_by_uid(char.get('pets') or [], pet_uid)
        if pet is None:
            await self.reply(CheatPetLevelAck(result=results.INVALID_STATE), correlation,
                             note='cheat pet level refused (no summoned pet)')
            return
        pet['level'] = max(1, min(client_dict.pet_max_level(), int(req.level)))
        pet['exp'] = 0
        self.save_char()
        await self.reply(CheatPetLevelAck(result=0, pet_uid=int(pet_uid), level=pet['level'], exp=0),
                         correlation, note=f'cheat pet level {pet["level"]}')

    @packet_handler(CheatLeagueSeasonArenaStatExpReq)
    async def handle_cheat_league_stat_exp(self, correlation: int, body: bytes):
        # statexp <exp> (2560): stored; no ACK in the client.
        req = CheatLeagueSeasonArenaStatExpReq.decode(body)
        char = self.current_char()
        if char is not None:
            char['league_stat_exp'] = int(req.exp)
            self.save_char()
