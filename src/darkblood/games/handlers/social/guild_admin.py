"""Guild bank, level, notice, name, grades, skills and fallout/dismissal handlers."""
import time

from darkblood.games import guilds
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network.messages import (
    CurrentGuildSkillNot,
    GuildAllSkillInitAck,
    GuildAllSkillInitReq,
    GuildDismissalStartAck,
    GuildDismissalStopAck,
    GuildFalloutStartAck,
    GuildFalloutStopAck,
    GuildGradeDelegationAck,
    GuildGradeDelegationReq,
    GuildLearnSkillAck,
    GuildLearnSkillReq,
    GuildLevelUpAck,
    GuildLevelUpReq,
    GuildMoneyInAck,
    GuildMoneyInReq,
    GuildMoneyOutAck,
    GuildMoneyOutReq,
    GuildNameChangeAck,
    GuildNameChangeReq,
    GuildNoticeDeleteAck,
    GuildNoticeDeleteReq,
    GuildNoticeModifyAck,
    GuildNoticeModifyReq,
    GuildPersonGradeModifyAck,
    GuildPersonGradeModifyReq,
    GuildPersonIntroductionAck,
    GuildPersonIntroductionReq,
    GuildSkillChangeUseStateAck,
    GuildSkillChangeUseStateReq,
    GuildSkillEntry,
    GuildSkillNot,
    GuildViewedNoticeNot,
)
from darkblood.games.network import results
from darkblood.player_management.characters import add_gold, gold_of, spend_gold


class GuildAdminHandlers:
    @packet_handler(2179)
    async def handle_guild_money_in(self, correlation, body):
        # eEGS_GUILD_MONEY_IN_REQ (0x00790000.c:3031) -> 2180 eEGS_GUILD_MONEY_IN_ACK (0x00794250).
        req = GuildMoneyInReq.decode(body)
        self.transport.record('guild-money-in-req', body, amount=req.amount)
        char = self.current_char()
        guild = self._guild_of(char)
        deposit = max(0, req.amount)
        if guild is None:
            await self.reply(GuildMoneyInAck(result=results.INVALID_STATE), correlation,
                             note='guild money in refused (no guild)')
            return
        if not spend_gold(char, deposit):
            await self.reply(GuildMoneyInAck(result=results.NOT_ENOUGH_AR), correlation,
                             note=f'guild money in refused (need {deposit} AR, have {gold_of(char)})')
            return
        guild['money'] = guild_money = int(guild.get('money', 0)) + deposit
        self.store().save_guild(guild)
        self.save_char()
        # remain_gold is the player's own AR: 0x00794250 writes it to player +0x70.
        ack = GuildMoneyInAck(result=0, remain_gold=gold_of(char))
        await self.reply(ack, correlation, note=f'guild money in ack (deposited={req.amount} guild_money={guild_money})')

    @packet_handler(2181)
    async def handle_guild_money_out(self, correlation, body):
        # eEGS_GUILD_MONEY_OUT_REQ (0x00790000.c:3141) -> 2182 eEGS_GUILD_MONEY_OUT_ACK (0x00794470).
        req = GuildMoneyOutReq.decode(body)
        self.transport.record('guild-money-out-req', body, amount=req.amount)
        char = self.current_char()
        guild = self._guild_of(char)
        if guild is None:
            await self.reply(GuildMoneyOutAck(result=results.INVALID_STATE), correlation,
                             note='guild money out refused (no guild)')
            return
        if req.amount > int(guild.get('money', 0)):
            await self.reply(GuildMoneyOutAck(result=results.GUILD_FUNDS_EXCEEDED), correlation,
                             note=f'guild money out refused ({req.amount} > {guild.get("money", 0)})')
            return
        withdraw = max(0, req.amount)
        guild['money'] = guild_money = int(guild.get('money', 0)) - withdraw
        add_gold(char, withdraw)
        self.store().save_guild(guild)
        self.save_char()
        # remain_gold is the player's own AR: 0x00794470 writes it to player +0x70.
        ack = GuildMoneyOutAck(result=0, remain_gold=gold_of(char))
        await self.reply(ack, correlation, note=f'guild money out ack (withdrawn={req.amount} remain_guild_money={guild_money})')

    @packet_handler(2183)
    async def handle_guild_level_up(self, correlation, body):
        # eEGS_GUILD_LEVEL_UP_REQ (0x00790000.c:3250) -> 2184 eEGS_GUILD_LEVEL_UP_ACK (0x00753380).
        req = GuildLevelUpReq.decode(body)
        self.transport.record('guild-level-up-req', body)
        guild = self._guild_of(self.current_char())
        new_level = 1
        if guild is not None:
            guild['level'] = new_level = int(guild.get('level', 1)) + 1
            self.store().save_guild(guild)
        ack = GuildLevelUpAck(result=0, new_level=new_level)
        await self.reply(ack, correlation, note=f'guild level up ack (new_level={new_level})')

    @packet_handler(2185)
    async def handle_guild_notice_modify(self, correlation, body):
        # eEGS_GUILD_NOTICE_MODIFY_REQ (0x00790000.c:3278) -> 2186 eEGS_GUILD_NOTICE_MODIFY_ACK (0x0075A120).
        req = GuildNoticeModifyReq.decode(body)
        self.transport.record('guild-notice-modify-req', body, notice=req.notice)
        guild = self._guild_of(self.current_char())
        if guild is not None:
            guild['notice'] = req.notice
            guild['notice_time'] = int(time.time())
            self.store().save_guild(guild)
        ack = GuildNoticeModifyAck(result=0)
        await self.reply(ack, correlation, note='guild notice modify ack')

    @packet_handler(2188)
    async def handle_guild_notice_delete(self, correlation, body):
        # eEGS_GUILD_NOTICE_DELETE_REQ (0x00790000.c:3388) -> 2189 eEGS_GUILD_NOTICE_DELETE_ACK (0x0074B830).
        req = GuildNoticeDeleteReq.decode(body)
        self.transport.record('guild-notice-delete-req', body)
        guild = self._guild_of(self.current_char())
        if guild is not None:
            guild['notice'] = ''
            guild['notice_time'] = 0
            self.store().save_guild(guild)
        ack = GuildNoticeDeleteAck(result=0)
        await self.reply(ack, correlation, note='guild notice delete ack')

    @packet_handler(2187)
    async def handle_guild_viewed_notice(self, correlation, body):
        # eEGS_GUILD_VIEWED_NOTICE_NOT (0x00794700): fire-and-forget.
        req = GuildViewedNoticeNot.decode(body)
        self.transport.record('guild-viewed-notice-not', body, notice_time=req.notice_time)

    @packet_handler(2314)
    async def handle_guild_name_change(self, correlation, body):
        # eEGS_GUILD_NAME_CHANGE_REQ -> 2315 eEGS_GUILD_NAME_CHANGE_ACK (0x00780590).
        req = GuildNameChangeReq.decode(body)
        new_name = req.new_name.strip()
        self.transport.record('guild-name-change-req', body, new_name=new_name)
        char = self.current_char()
        if char is None or not new_name:
            result = results.NO_EXIST_CHAR if char is None else results.INVALID_STATE
            await self.reply(GuildNameChangeAck(result=result), correlation, note='guild name change refused')
            return
        char['guild_name'] = new_name
        self.save_char()
        ack = GuildNameChangeAck(result=0, items=[], new_name=new_name)
        await self.reply(ack, correlation, note=f'guild name change ack ({new_name})')

    @packet_handler(2164)
    async def handle_guild_person_grade_modify(self, correlation, body):
        # eEGS_GUILD_PERSON_GRADE_MODIFY_REQ -> 2165 eEGS_GUILD_PERSON_GRADE_MODIFY_ACK (0x00753170).
        req = GuildPersonGradeModifyReq.decode(body)
        member_uid = req.member_uids[0] if req.member_uids else 0
        self.transport.record('guild-person-grade-modify-req', body, member_uids=req.member_uids, new_grade=req.new_grade)
        ack = GuildPersonGradeModifyAck(result=0, member_uid=member_uid, new_grade=req.new_grade)
        await self.reply(ack, correlation, note=f'guild person grade modify ack (member={member_uid})')

    @packet_handler(2173)
    async def handle_guild_grade_delegation(self, correlation, body):
        # eEGS_GUILD_GRADE_DELEGATION_REQ (0x00794020) -> 2174 eEGS_GUILD_GRADE_DELEGATION_ACK (0x0074B830).
        req = GuildGradeDelegationReq.decode(body)
        self.transport.record('guild-grade-delegation-req', body, target_uid=req.target_uid)
        await self.reply(GuildGradeDelegationAck(result=0), correlation,
                         note=f'guild grade delegation ack (target={req.target_uid})')

    @packet_handler(2674)
    async def handle_guild_person_introduction(self, correlation, body):
        # eEGS_GUILD_PERSON_INTRODUTION_REQ (0x007A67D0) -> 2675 eEGS_GUILD_PERSON_INTRODUTION_ACK (0x0075CCA0).
        req = GuildPersonIntroductionReq.decode(body)
        char = self.current_char()
        if char is not None:
            char['guild_greeting'] = req.greeting
            char['guild_memo'] = req.memo
            self.save_char()
        await self.reply(GuildPersonIntroductionAck(result=0, greeting=req.greeting, memo=req.memo), correlation,
                         note='guild person introduction ack')

    @packet_handler(2166)
    async def handle_guild_fallout_start(self, correlation, body):
        # eEGS_GUILD_FALLOUT_START_REQ (0x00793EA0) -> 2167 eEGS_GUILD_FALLOUT_START_ACK (0x00759D60).
        char = self.current_char()
        if char is not None:
            char['guild_fallout'] = True
            self.save_char()
        await self.reply(GuildFalloutStartAck(result=0), correlation, note='guild fallout start ack')

    @packet_handler(2168)
    async def handle_guild_fallout_stop(self, correlation, body):
        # eEGS_GUILD_FALLOUT_STOP_REQ (0x00793FA0) -> 2169 eEGS_GUILD_FALLOUT_STOP_ACK (0x0074B830).
        char = self.current_char()
        if char is not None:
            char.pop('guild_fallout', None)
            self.save_char()
        await self.reply(GuildFalloutStopAck(result=0), correlation, note='guild fallout stop ack')

    @packet_handler(2190)
    async def handle_guild_dismissal_start(self, correlation, body):
        # eEGS_GUILD_DISMISSAL_START_REQ (0x007947A0) -> 2191 eEGS_GUILD_DISMISSAL_START_ACK (0x0074B830).
        char = self.current_char()
        if char is not None:
            char['guild_dismissal'] = True
            self.save_char()
        await self.reply(GuildDismissalStartAck(result=0), correlation, note='guild dismissal start ack')

    @packet_handler(2192)
    async def handle_guild_dismissal_stop(self, correlation, body):
        # eEGS_GUILD_DISMISSAL_STOP_REQ (0x00794820) -> 2193 eEGS_GUILD_DISMISSAL_STOP_ACK (0x0074B830).
        char = self.current_char()
        if char is not None:
            char.pop('guild_dismissal', None)
            self.save_char()
        await self.reply(GuildDismissalStopAck(result=0), correlation, note='guild dismissal stop ack')

    @packet_handler(2214)
    async def handle_guild_all_skill_init(self, correlation, body):
        # eEGS_GUILD_ALL_SKILL_INIT_REQ -> 2215 eEGS_GUILD_ALL_SKILL_INIT_ACK (0x00752D80).
        req = GuildAllSkillInitReq.decode(body)
        self.transport.record('guild-all-skill-init-req', body)
        char = self.current_char()
        if char:
            char['guild_skills'] = {}
            self.save_char()
        ack = GuildAllSkillInitAck(result=0, param=0)
        await self.reply(ack, correlation, note='guild all skill init ack')

    @packet_handler(2206)
    async def handle_guild_learn_skill(self, correlation, body):
        # eEGS_GUILD_LEARN_SKILL_REQ (0x00794B10) -> 2207 eEGS_GUILD_LEARN_SKILL_ACK (0x0074B820).
        req = GuildLearnSkillReq.decode(body)
        char = self.current_char()
        entries = []
        if char is not None:
            skills = char.setdefault('guild_skills', {})
            skills[str(req.skill_id)] = {'level': req.skill_level, 'is_used': False}
            self.save_char()
            entries = [
                GuildSkillEntry(skill_id=int(sid) & 0xFFFF, skill_level=int(info.get('level', 1)),
                                is_used=bool(info.get('is_used', False)))
                for sid, info in skills.items()
            ]
        await self.reply(GuildLearnSkillAck(result=0), correlation,
                         note=f'guild learn skill ack (skill={req.skill_id} lv={req.skill_level})')
        await self.send_msg(GuildSkillNot(flag=True, skills=entries), note='guild skill not')

    @packet_handler(2208)
    async def handle_guild_skill_change_use_state(self, correlation, body):
        # eEGS_GUILD_SKILL_CHANGE_USE_STATE_REQ (0x00794BC0) -> 2209 eEGS_GUILD_SKILL_CHANGE_USE_STATE_ACK (0x0074B820).
        req = GuildSkillChangeUseStateReq.decode(body)
        char = self.current_char()
        active = []
        guild_uid = 0
        if char is not None:
            guild_uid = guilds.guild_uid_of(char)
            skills = char.setdefault('guild_skills', {})
            entry = skills.setdefault(str(req.skill_id), {'level': 1, 'is_used': False})
            entry['is_used'] = not bool(entry.get('is_used', False))
            self.save_char()
            active = [
                GuildSkillEntry(skill_id=int(sid) & 0xFFFF, skill_level=int(info.get('level', 1)), is_used=True)
                for sid, info in skills.items() if info.get('is_used')
            ]
        await self.reply(GuildSkillChangeUseStateAck(result=0), correlation,
                         note=f'guild skill use state ack (skill={req.skill_id})')
        await self.send_msg(
            CurrentGuildSkillNot(guild_uid=guild_uid, send_char_uid=self.char_id or 0, use_skills=active),
            note='current guild skill not',
        )
