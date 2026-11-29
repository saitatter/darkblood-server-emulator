"""Quest request bodies (schemas/quests.jsch) decoded with defaults for malformed bodies."""
from typing import List, Tuple
from darkblood.games.network import messages as proto


def quest_id_after_tag(body: bytes) -> int:
    """2346 body: J-wstring tag, then u32 quest id (0 if malformed)."""
    req = proto.TutorialQuestStartReq.try_decode(body)
    return req.quest_id if req is not None else 0


def parse_quest_start_body(body: bytes) -> Tuple[int, int, List[int]]:
    """Parse 2073 body -> (quest_id, target_class, [skill_hash_1, skill_hash_2]).

    J-wstring tag + u32 quest_id, then for promotion trial quests (PromotionLv=1)
    an 18-byte QuestStartSpecial with the target class and the jhashes of the two
    chosen temp skills.
    """
    req = proto.QuestStartReq.try_decode(body)
    if req is None:
        return 0, 0xFFFF, []
    special = proto.QuestStartSpecial.try_decode(req.special) if len(req.special) >= 18 else None
    if special is None:
        return req.quest_id, 0xFFFF, []
    return req.quest_id, special.target_class, [special.skill_1, special.skill_2]


def parse_quest_complete_body(body: bytes) -> Tuple[int, int]:
    """Parse 2076 body -> (quest_id, selected reward index); (0, -1) if malformed."""
    req = proto.QuestCompleteReq.try_decode(body)
    return (req.quest_id, req.select_index) if req is not None else (0, -1)


def parse_mission_id(body: bytes) -> str:
    """2113 body: 0x7FFFFFFF prefix + J-wstring mission id ('' if malformed)."""
    req = proto.QuestUpdateMissionReq.try_decode(body)
    return req.mission_id if req is not None else ''


def to_i32(val: int) -> int:
    """Reinterpret an unsigned 32-bit value (e.g. a quest hash) as a signed int."""
    val &= 0xFFFFFFFF
    return val - 0x100000000 if val >= 0x80000000 else val
