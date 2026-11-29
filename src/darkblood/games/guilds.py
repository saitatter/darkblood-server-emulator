"""Guild records shared by every member, stored in the `guilds` table.

A guild is one record (uid, name, master, level, money, notice, members); each
member's character keeps guild_uid / guild_name / guild_grade, which the
character details (+0x24 guild UID), the lobby entry (+0x3F UID, +0x47 grade)
and 5027 / 5096 carry to the client.

Founding rules mirror the client's own check 0x00929C50 (TryCreateGuild) and
DictGuild:LoadLvData level 1 (data/dict/guild.lua): a party of 4 on the same
server, everyone level >= ClassDemandLv 20 and in no guild, the party leader
founds it and pays DemandMoney 1,000,000 AR.
"""
import time
from typing import Any, Iterable, List, Optional, TYPE_CHECKING

from darkblood.core.network.proudnet import SQUARE_UID_MASK
from darkblood.games.network import results
from darkblood.games.network import messages as proto

if TYPE_CHECKING:
    from darkblood.player_management.character_record import GuildMemberRecord, GuildRecord, StoredCharacter

# Grades: 4 master (lobby delete check 0x006F1DD0), 3 assistant master (at most one,
# Lua_TryChangeGrade 0x005A5C30), 2 leader (LeaderMemberMax per guild level).
# 1 for ordinary members is inferred (the lowest grade TryChangeGrade does not limit).
GRADE_MASTER = 4
GRADE_ASSISTANT = 3
GRADE_LEADER = 2
GRADE_MEMBER = 1
NO_GUILD = -1
# 0x0092B490 removes a roster entry whose grade is -1.
GRADE_REMOVED = 0xFFFF

FOUND_PARTY_SIZE = 4
FOUND_MIN_LEVEL = 20
FOUND_COST = 1_000_000
NAME_MAX_LEN = 12
HISTORY_LIMIT = 100
HISTORY_GRADE = 0
HISTORY_JOIN = 1
HISTORY_LEAVE = 2
HISTORY_DEPOSIT = 4
HISTORY_WITHDRAW = 5
HISTORY_FOUND = 9
HISTORY_EXPULSION = 11

ALREADY_IN_GUILD = results.GUILD_ALREADY_IN_GUILD
NAME_IN_USE = results.GUILD_NAME_IN_USE
MEMBER_IN_GUILD = results.GUILD_MEMBER_IN_GUILD
MASTER_CANNOT_LEAVE = results.GUILD_MASTER_LOCKED


def guild_uid_of(char: Optional['StoredCharacter']) -> int:
    uid = (char or {}).get('guild_uid', NO_GUILD)
    return NO_GUILD if uid is None else int(uid)


def in_guild(char: Optional['StoredCharacter']) -> bool:
    return guild_uid_of(char) > 0


def found_refusal(leader: 'StoredCharacter', members: List['StoredCharacter'], name: str, store: Any) -> int:
    """Result code refusing a founding request, or 0 when it is allowed."""
    if not name or len(name) > NAME_MAX_LEN or not name.isalnum():
        return results.NICK_INVALID
    if in_guild(leader):
        return ALREADY_IN_GUILD
    if any(in_guild(m) for m in members):
        return MEMBER_IN_GUILD
    if any(int(m.get('level', 1)) < FOUND_MIN_LEVEL for m in [leader, *members]):
        return results.LEVEL_NOT_MET
    if int(leader.get('gold', 0) or 0) < FOUND_COST:
        return results.NOT_ENOUGH_AR
    if store.guild_name_taken(name):
        return NAME_IN_USE
    return 0


def new_guild_record(name: str, master: 'StoredCharacter', now: Optional[int] = None) -> 'GuildRecord':
    now = int(time.time()) if now is None else int(now)
    return {
        'name': name,
        'master_id': int(master['id']),
        'level': 1,
        'money': 0,
        'notice': '',
        'notice_time': 0,
        'created': now,
        'members': {},
    }


def add_member(guild: 'GuildRecord', char: 'StoredCharacter', grade: int, now: Optional[int] = None) -> None:
    now = int(time.time()) if now is None else int(now)
    guild['members'][str(int(char['id']))] = {'grade': int(grade), 'join_time': now}
    char['guild_uid'] = int(guild['uid'])
    char['guild_name'] = guild['name']
    char['guild_grade'] = int(grade)


def remove_member(guild: Optional['GuildRecord'], char: 'StoredCharacter') -> None:
    if guild is not None:
        guild['members'].pop(str(int(char['id'])), None)
    char.pop('guild_uid', None)
    char.pop('guild_name', None)
    char.pop('guild_grade', None)


def guild_info(guild: 'GuildRecord') -> proto.GuildInfo:
    """2157 jGuild: state 1 keeps the leader UID (0x0092A2A0)."""
    return proto.GuildInfo(
        guild_uid=int(guild['uid']),
        name=guild['name'],
        guild_state=1,
        level=int(guild.get('level', 1)),
        funds=int(guild.get('money', 0)),
        notice=guild.get('notice', '') or '',
        notice_time=int(guild.get('notice_time', 0) or 0),
        leader_uid=int(guild['master_id']),
    )


def roster_entry(char: 'StoredCharacter', record: 'GuildMemberRecord', online_square: Optional[int]) -> proto.GuildMember:
    level = int(char['level'])
    return proto.GuildMember(
        char_uid=int(char['id']),
        name=char.get('name', ''),
        grade=int(record.get('grade', GRADE_MEMBER)),
        char_class=int(char['char_class']) & 0xFF,
        level=min(level, 0xFF),
        join_time=int(record.get('join_time', 0)),
        # The list uses the channel ID advertised in 2022 (0x0062D540).
        square_uid=online_square & SQUARE_UID_MASK if online_square is not None else -1,
        memo=char.get('guild_memo', '') or '',
    )


def removed_entry(char_id: int) -> proto.GuildMember:
    return proto.GuildMember(char_uid=int(char_id), grade=GRADE_REMOVED)


def member_ids(guild: 'GuildRecord') -> Iterable[int]:
    return [int(cid) for cid in guild.get('members', {})]


def append_history(guild: 'GuildRecord', kind: int, name: str, *, value: int = 0,
                   target: int = 0, when: Optional[int] = None) -> proto.GuildHistoryEntry:
    entries = guild.setdefault('history', [])
    row = proto.GuildHistoryEntry(
        history_uid=entries[-1]['history_uid'] + 1 if entries else (1 if kind == HISTORY_FOUND else 2),
        guild_uid=guild['uid'], history_type=kind,
        actor_uid=value, target_uid=target, actor_name=name,
        timestamp=int(time.time()) if when is None else when,
    )
    entries.append(vars(row))
    del entries[:-HISTORY_LIMIT]
    return row


def full_history(guild: 'GuildRecord', master_name: str) -> proto.GuildHistoryNot:
    entries = guild.get('history', [])
    rows = [proto.GuildHistoryEntry(**entry) for entry in entries]
    if master_name and len(rows) < HISTORY_LIMIT and (not rows or rows[0].history_uid == 2):
        # Existing records retain their founding date and founder.
        rows.insert(0, proto.GuildHistoryEntry(
            history_uid=1, guild_uid=guild['uid'], history_type=HISTORY_FOUND,
            actor_name=master_name, timestamp=int(guild['created']),
        ))
    return proto.GuildHistoryNot(full_history=True, entries=rows)
