"""Guild bank, level, notice, name, grades, skills and fallout/dismissal handlers."""
import time

from darkblood.games import guilds
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network import messages as proto
from darkblood.games.network import results
from darkblood.player_management.characters import add_gold, gold_of, spend_gold
from darkblood.games.handlers.social.service_base import SocialServiceBase


class GuildAdminHandlers(SocialServiceBase):
    @packet_handler(proto.GuildMoneyInReq)
    async def handle_guild_money_in(self, correlation: int, req: proto.GuildMoneyInReq) -> None:
        # eEGS_GUILD_MONEY_IN_REQ (0x00790000.c:3031) -> 2180 eEGS_GUILD_MONEY_IN_ACK (0x00794250).
        self.transport.record('guild-money-in-req', req, amount=req.amount)
        char = self.current_char()
        guild = self._guild_of(char)
        deposit = req.amount
        if char is None or guild is None or deposit <= 0 or int(guild.get('money', 0)) + deposit >= 1 << 63:
            await self.reply(proto.GuildMoneyInAck(result=results.INVALID_STATE), correlation,
                             note='guild money in refused (invalid amount or guild)')
            return
        if not spend_gold(char, deposit):
            await self.reply(proto.GuildMoneyInAck(result=results.NOT_ENOUGH_AR), correlation,
                             note=f'guild money in refused (need {deposit} AR, have {gold_of(char)})')
            return
        guild['money'] = guild_money = int(guild.get('money', 0)) + deposit
        entry = guilds.append_history(guild, guilds.HISTORY_DEPOSIT, char['name'], value=deposit)
        self.store().save_chars([(self.account, char['id'])], guild=guild)
        # remain_gold is the player's own AR: 0x00794250 writes it to player +0x70.
        ack = proto.GuildMoneyInAck(result=0, remain_gold=gold_of(char))
        await self.reply(ack, correlation, note=f'guild money in ack (deposited={req.amount} guild_money={guild_money})')
        await self._send_to_members(guild, proto.GuildInfoNot(guild=guilds.guild_info(guild)), note='guild funds updated')
        await self._send_history(guild, [entry])

    @packet_handler(proto.GuildMoneyOutReq)
    async def handle_guild_money_out(self, correlation: int, req: proto.GuildMoneyOutReq) -> None:
        # eEGS_GUILD_MONEY_OUT_REQ (0x00790000.c:3141) -> 2182 eEGS_GUILD_MONEY_OUT_ACK (0x00794470).
        self.transport.record('guild-money-out-req', req, amount=req.amount)
        char = self.current_char()
        guild = self._guild_of(char)
        if char is None or guild is None or req.amount <= 0 or gold_of(char) + req.amount >= 1 << 63:
            await self.reply(proto.GuildMoneyOutAck(result=results.INVALID_STATE), correlation,
                             note='guild money out refused (invalid amount or guild)')
            return
        if req.amount > int(guild.get('money', 0)):
            await self.reply(proto.GuildMoneyOutAck(result=results.GUILD_FUNDS_EXCEEDED), correlation,
                             note=f'guild money out refused ({req.amount} > {guild.get("money", 0)})')
            return
        withdraw = req.amount
        guild['money'] = guild_money = int(guild.get('money', 0)) - withdraw
        add_gold(char, withdraw)
        entry = guilds.append_history(guild, guilds.HISTORY_WITHDRAW, char['name'], value=withdraw)
        self.store().save_chars([(self.account, char['id'])], guild=guild)
        # remain_gold is the player's own AR: 0x00794470 writes it to player +0x70.
        ack = proto.GuildMoneyOutAck(result=0, remain_gold=gold_of(char))
        await self.reply(ack, correlation, note=f'guild money out ack (withdrawn={req.amount} remain_guild_money={guild_money})')
        await self._send_to_members(guild, proto.GuildInfoNot(guild=guilds.guild_info(guild)), note='guild funds updated')
        await self._send_history(guild, [entry])

    @packet_handler(proto.GuildLevelUpReq)
    async def handle_guild_level_up(self, correlation: int, req: proto.GuildLevelUpReq) -> None:
        # eEGS_GUILD_LEVEL_UP_REQ (0x00790000.c:3250) -> 2184 eEGS_GUILD_LEVEL_UP_ACK (0x00753380).
        self.transport.record('guild-level-up-req', req)
        guild = self._guild_of(self.current_char())
        new_level = 1
        if guild is not None:
            guild['level'] = new_level = int(guild.get('level', 1)) + 1
            self.store().save_guild(guild)
        ack = proto.GuildLevelUpAck(result=0, new_level=new_level)
        await self.reply(ack, correlation, note=f'guild level up ack (new_level={new_level})')

    @packet_handler(proto.GuildNoticeModifyReq)
    async def handle_guild_notice_modify(self, correlation: int, req: proto.GuildNoticeModifyReq) -> None:
        # eEGS_GUILD_NOTICE_MODIFY_REQ (0x00790000.c:3278) -> 2186 eEGS_GUILD_NOTICE_MODIFY_ACK (0x0075A120).
        self.transport.record('guild-notice-modify-req', req, notice=req.notice)
        guild = self._guild_of(self.current_char())
        if guild is not None:
            guild['notice'] = req.notice
            guild['notice_time'] = int(time.time())
            self.store().save_guild(guild)
        ack = proto.GuildNoticeModifyAck(result=0)
        await self.reply(ack, correlation, note='guild notice modify ack')
        if guild is not None:
            # 0x0075A120 only displays errors; 2157 refreshes the notice on all members.
            await self._send_to_members(guild, proto.GuildInfoNot(guild=guilds.guild_info(guild)),
                                        note='guild notice updated')

    @packet_handler(proto.GuildNoticeDeleteReq)
    async def handle_guild_notice_delete(self, correlation: int, req: proto.GuildNoticeDeleteReq) -> None:
        # eEGS_GUILD_NOTICE_DELETE_REQ (0x00790000.c:3388) -> 2189 eEGS_GUILD_NOTICE_DELETE_ACK (0x0074B830).
        self.transport.record('guild-notice-delete-req', req)
        guild = self._guild_of(self.current_char())
        if guild is not None:
            guild['notice'] = ''
            guild['notice_time'] = 0
            self.store().save_guild(guild)
        ack = proto.GuildNoticeDeleteAck(result=0)
        await self.reply(ack, correlation, note='guild notice delete ack')
        if guild is not None:
            await self._send_to_members(guild, proto.GuildInfoNot(guild=guilds.guild_info(guild)),
                                        note='guild notice deleted')

    @packet_handler(proto.GuildViewedNoticeNot)
    async def handle_guild_viewed_notice(self, correlation: int, req: proto.GuildViewedNoticeNot) -> None:
        # eEGS_GUILD_VIEWED_NOTICE_NOT (0x00794700): fire-and-forget.
        self.transport.record('guild-viewed-notice-not', req, notice_time=req.notice_time)

    @packet_handler(proto.GuildNameChangeReq)
    async def handle_guild_name_change(self, correlation: int, req: proto.GuildNameChangeReq) -> None:
        # eEGS_GUILD_NAME_CHANGE_REQ -> 2315 eEGS_GUILD_NAME_CHANGE_ACK (0x00780590).
        new_name = req.new_name.strip()
        self.transport.record('guild-name-change-req', req, new_name=new_name)
        char = self.current_char()
        if char is None or not new_name:
            result = results.NO_EXIST_CHAR if char is None else results.INVALID_STATE
            await self.reply(proto.GuildNameChangeAck(result=result), correlation, note='guild name change refused')
            return
        char['guild_name'] = new_name
        self.save_char()
        ack = proto.GuildNameChangeAck(result=0, items=[], new_name=new_name)
        await self.reply(ack, correlation, note=f'guild name change ack ({new_name})')

    @packet_handler(proto.GuildPersonGradeModifyReq)
    async def handle_guild_person_grade_modify(self, correlation: int, req: proto.GuildPersonGradeModifyReq) -> None:
        # eEGS_GUILD_PERSON_GRADE_MODIFY_REQ -> 2165 eEGS_GUILD_PERSON_GRADE_MODIFY_ACK (0x00753170).
        self.transport.record('guild-person-grade-modify-req', req, member_uids=req.member_uids, new_grade=req.new_grade)
        guild = self._guild_of(self.current_char())
        ids = dict.fromkeys(self.char_id_from_uid(uid) for uid in req.member_uids)
        grade = req.new_grade
        if (guild is None or guild['master_id'] != self.char_id or not ids or self.char_id in ids
                or grade not in (guilds.GRADE_MEMBER, guilds.GRADE_LEADER, guilds.GRADE_ASSISTANT)):
            await self.reply(proto.GuildPersonGradeModifyAck(result=results.INVALID_STATE), correlation,
                             note='guild grade refused (invalid member, grade or permission)')
            return
        members = guild['members']
        contexts = [(cid, *self._member_context(cid)[:2]) for cid in ids if str(cid) in members]
        if len(contexts) != len(ids) or any(account is None or char is None for _, account, char in contexts):
            await self.reply(proto.GuildPersonGradeModifyAck(result=results.NO_EXIST_CHAR), correlation,
                             note='guild grade refused (unknown member)')
            return
        # DictGuild:LoadLvData has one leader slot per guild level, up to seven.
        limit = 1 if grade == guilds.GRADE_ASSISTANT else min(7, int(guild['level']))
        if grade != guilds.GRADE_MEMBER and len(ids) + sum(
                row['grade'] == grade for cid, row in members.items() if int(cid) not in ids) > limit:
            await self.reply(proto.GuildPersonGradeModifyAck(result=results.INVALID_STATE), correlation,
                             note='guild grade refused (grade capacity)')
            return
        changed = []
        entries = []
        for cid, account, char in contexts:
            assert account is not None and char is not None
            previous = members[str(cid)]['grade']
            if previous != grade:
                members[str(cid)]['grade'] = char['guild_grade'] = grade
                changed.append((account, cid))
                entries.append(guilds.append_history(guild, guilds.HISTORY_GRADE, char['name'],
                                                    value=previous, target=grade))
        self.store().save_chars(changed, guild=guild)
        await self.reply(proto.GuildPersonGradeModifyAck(member_uid=next(iter(ids)), new_grade=grade),
                         correlation, note=f'guild grade changed (members={list(ids)}, grade={grade})')
        if changed:
            roster = [entry for entry in self._roster(guild) if entry.char_uid in ids]
            await self._send_to_members(guild, proto.GuildPersonListNot(members=roster), note='guild grades updated')
            await self._send_history(guild, entries)

    @packet_handler(proto.GuildGradeDelegationReq)
    async def handle_guild_grade_delegation(self, correlation: int, req: proto.GuildGradeDelegationReq) -> None:
        # eEGS_GUILD_GRADE_DELEGATION_REQ (0x00794020) -> 2174 eEGS_GUILD_GRADE_DELEGATION_ACK (0x0074B830).
        self.transport.record('guild-grade-delegation-req', req, target_uid=req.target_uid)
        char = self.current_char()
        guild = self._guild_of(char)
        target_id = self.char_id_from_uid(req.target_uid)
        if (char is None or guild is None or int(guild['master_id']) != int(char['id'])
                or target_id == int(char['id']) or str(target_id) not in guild['members']):
            await self.reply(proto.GuildGradeDelegationAck(result=results.INVALID_STATE), correlation,
                             note='guild grade delegation refused (invalid member or permission)')
            return
        target_account, target_char, _ = self._member_context(target_id)
        if target_account is None or target_char is None:
            await self.reply(proto.GuildGradeDelegationAck(result=results.NO_EXIST_CHAR), correlation,
                             note='guild grade delegation refused (unknown member)')
            return
        old_master_id = int(char['id'])
        prev_target_grade = guild['members'][str(target_id)]['grade']
        guild['master_id'] = target_id
        guild['members'][str(old_master_id)]['grade'] = char['guild_grade'] = guilds.GRADE_MEMBER
        guild['members'][str(target_id)]['grade'] = target_char['guild_grade'] = guilds.GRADE_MASTER
        entries = [
            guilds.append_history(guild, guilds.HISTORY_GRADE, target_char['name'],
                                  value=prev_target_grade, target=guilds.GRADE_MASTER),
            guilds.append_history(guild, guilds.HISTORY_GRADE, char['name'],
                                  value=guilds.GRADE_MASTER, target=guilds.GRADE_MEMBER),
        ]
        self.store().save_chars([(self.account, old_master_id), (target_account, target_id)], guild=guild)
        await self.reply(proto.GuildGradeDelegationAck(result=0), correlation,
                         note=f'guild grade delegation ack (new_master={target_id})')
        await self._send_to_members(guild, proto.GuildInfoNot(guild=guilds.guild_info(guild)),
                                    note='guild master delegated')
        roster = [e for e in self._roster(guild) if e.char_uid in (old_master_id, target_id)]
        await self._send_to_members(guild, proto.GuildPersonListNot(members=roster),
                                    note='guild master grades updated')
        await self._send_history(guild, entries)

    @packet_handler(proto.GuildPersonIntroductionReq)
    async def handle_guild_person_introduction(self, correlation: int, req: proto.GuildPersonIntroductionReq) -> None:
        # eEGS_GUILD_PERSON_INTRODUTION_REQ (0x007A67D0) -> 2675 eEGS_GUILD_PERSON_INTRODUTION_ACK (0x0075CCA0).
        char = self.current_char()
        if char is not None:
            char['guild_greeting'] = req.greeting
            char['guild_memo'] = req.memo
            self.save_char()
        await self.reply(proto.GuildPersonIntroductionAck(result=0, greeting=req.greeting, memo=req.memo), correlation,
                         note='guild person introduction ack')

    @packet_handler(proto.GuildFalloutStartReq)
    async def handle_guild_fallout_start(self, correlation: int, req: proto.GuildFalloutStartReq) -> None:
        # eEGS_GUILD_FALLOUT_START_REQ (0x00793EA0) -> 2167 eEGS_GUILD_FALLOUT_START_ACK (0x00759D60).
        char = self.current_char()
        if char is not None:
            char['guild_fallout'] = True
            self.save_char()
        await self.reply(proto.GuildFalloutStartAck(result=0), correlation, note='guild fallout start ack')

    @packet_handler(proto.GuildFalloutStopReq)
    async def handle_guild_fallout_stop(self, correlation: int, req: proto.GuildFalloutStopReq) -> None:
        # eEGS_GUILD_FALLOUT_STOP_REQ (0x00793FA0) -> 2169 eEGS_GUILD_FALLOUT_STOP_ACK (0x0074B830).
        char = self.current_char()
        if char is not None:
            char.pop('guild_fallout', None)
            self.save_char()
        await self.reply(proto.GuildFalloutStopAck(result=0), correlation, note='guild fallout stop ack')

    @packet_handler(proto.GuildDismissalStartReq)
    async def handle_guild_dismissal_start(self, correlation: int, req: proto.GuildDismissalStartReq) -> None:
        # eEGS_GUILD_DISMISSAL_START_REQ (0x007947A0) -> 2191 eEGS_GUILD_DISMISSAL_START_ACK (0x0074B830).
        char = self.current_char()
        if char is not None:
            char['guild_dismissal'] = True
            self.save_char()
        await self.reply(proto.GuildDismissalStartAck(result=0), correlation, note='guild dismissal start ack')

    @packet_handler(proto.GuildDismissalStopReq)
    async def handle_guild_dismissal_stop(self, correlation: int, req: proto.GuildDismissalStopReq) -> None:
        # eEGS_GUILD_DISMISSAL_STOP_REQ (0x00794820) -> 2193 eEGS_GUILD_DISMISSAL_STOP_ACK (0x0074B830).
        char = self.current_char()
        if char is not None:
            char.pop('guild_dismissal', None)
            self.save_char()
        await self.reply(proto.GuildDismissalStopAck(result=0), correlation, note='guild dismissal stop ack')

    @packet_handler(proto.GuildAllSkillInitReq)
    async def handle_guild_all_skill_init(self, correlation: int, req: proto.GuildAllSkillInitReq) -> None:
        # eEGS_GUILD_ALL_SKILL_INIT_REQ -> 2215 eEGS_GUILD_ALL_SKILL_INIT_ACK (0x00752D80).
        self.transport.record('guild-all-skill-init-req', req)
        char = self.current_char()
        if char:
            char['guild_skills'] = {}
            self.save_char()
        ack = proto.GuildAllSkillInitAck(result=0, param=0)
        await self.reply(ack, correlation, note='guild all skill init ack')

    @packet_handler(proto.GuildLearnSkillReq)
    async def handle_guild_learn_skill(self, correlation: int, req: proto.GuildLearnSkillReq) -> None:
        # eEGS_GUILD_LEARN_SKILL_REQ (0x00794B10) -> 2207 eEGS_GUILD_LEARN_SKILL_ACK (0x0074B820).
        char = self.current_char()
        entries = []
        if char is not None:
            skills = char.setdefault('guild_skills', {})
            skills[str(req.skill_id)] = {'level': req.skill_level, 'is_used': False}
            self.save_char()
            entries = [
                proto.GuildSkillEntry(skill_id=int(sid) & 0xFFFF, skill_level=int(info.get('level', 1)),
                                is_used=bool(info.get('is_used', False)))
                for sid, info in skills.items()
            ]
        await self.reply(proto.GuildLearnSkillAck(result=0), correlation,
                         note=f'guild learn skill ack (skill={req.skill_id} lv={req.skill_level})')
        await self.send_msg(proto.GuildSkillNot(flag=True, skills=entries), note='guild skill not')

    @packet_handler(proto.GuildSkillChangeUseStateReq)
    async def handle_guild_skill_change_use_state(self, correlation: int, req: proto.GuildSkillChangeUseStateReq) -> None:
        # eEGS_GUILD_SKILL_CHANGE_USE_STATE_REQ (0x00794BC0) -> 2209 eEGS_GUILD_SKILL_CHANGE_USE_STATE_ACK (0x0074B820).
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
                proto.GuildSkillEntry(skill_id=int(sid) & 0xFFFF, skill_level=int(info.get('level', 1)), is_used=True)
                for sid, info in skills.items() if info.get('is_used')
            ]
        await self.reply(proto.GuildSkillChangeUseStateAck(result=0), correlation,
                         note=f'guild skill use state ack (skill={req.skill_id})')
        await self.send_msg(
            proto.CurrentGuildSkillNot(guild_uid=guild_uid, send_char_uid=self.char_id or 0, use_skills=active),
            note='current guild skill not',
        )
