"""StoredCharacter: the type of a stored character record (a JSON document per
character in the `characters` table).

Keys the store fills in on load and create (CHARACTER_DEFAULTS in characters.py)
are typed precisely; the rest are optional fields set by the features that own
them. A type checker then rejects misspelt keys (char['quest_done']) and wrong
value types on the canonical fields. A new field goes here (and, if it needs a
default, into CHARACTER_DEFAULTS).
"""
from typing import Any, Dict, List

try:  # Python 3.8 has TypedDict in typing
    from typing import TypedDict
except ImportError:  # pragma: no cover
    from typing_extensions import TypedDict  # type: ignore[assignment]


class StoredCharacter(TypedDict, total=False):
    # Identity (set at creation).
    id: int
    name: str
    char_class: int
    face: int
    hair: int
    body: List[int]
    extra: Any

    # CHARACTER_DEFAULTS (always present on a stored record).
    level: int
    exp: int
    gold: int
    sp: int
    stress: int
    items: List[Dict[str, Any]]
    bags: List[Dict[str, Any]]
    pets: List[Dict[str, Any]]
    skills: Dict[str, int]
    skill_speeches: Dict[str, Any]
    skill_show_cooltime: List[Any]
    locked_skills: List[Any]
    quickslots: Dict[str, Dict[str, Any]]
    quests_active: Dict[str, Any]
    quests_done: List[int]
    mark_base_cnt: int
    mark_bonus_cnt: int
    depot_extend_remain: List[int]

    # Optional fields owned by individual features.
    achieve_best: Dict[str, int]
    achieve_divisions: Dict[str, int]
    achievements: Dict[str, int]
    arena_exp: int
    arena_level: int
    bag_sell_enabled: Any
    beauty_style_slots: Any
    blocked_friends: Any
    cash: int
    citadel_last_day: Any
    citadel_play_count: int
    citadel_week: Any
    custom_keys: str
    daily_dun_clear_counts: Dict[str, int]
    daily_dun_enter_counts: Dict[str, int]
    daily_rebirth_day: Any
    daily_rebirth_recv: int
    delete_time: float
    depot_extend_expires: Any
    depot_gold: int
    depot_slots: Any
    dual_skill_expire: int
    dual_skill_index: int
    dual_skill_sets: Any
    dun_enter_day: Any
    dungeon_history: Any
    fishing_licenses: Dict[str, Dict[str, Any]]
    friend_memos: Any
    friends: Any
    gm_hidden: bool
    guide_donelist: List[int]
    guide_waitlist: List[int]
    guild_dismissal: bool
    guild_fallout: bool
    guild_grade: int
    guild_greeting: str
    guild_level: int
    guild_memo: str
    guild_name: str
    guild_points: int
    guild_skills: Dict[str, Dict[str, Any]]
    guild_uid: int
    join_layer_net_id: int
    league_arena: Any
    league_points: int
    league_season_stat: Any
    league_stat_exp: Any
    learned_proficiencies: Any
    main_spirit_item: str
    mark_active: bool
    max_hp: int
    max_mp: int
    monster_card_deck: Any
    mounted_ride_id: Any
    next_item_uid: int
    personal_store_expire_at: Any
    pet_cash_food_uid: Any
    pet_depot_extend: Any
    pet_depot_extend_expires: Any
    play_option: Any
    proficiencies: Any
    pvp_points: int
    quests: Any
    rebirth_coins: int
    ridings: Any
    roulette_points: float
    sale_by_bulk_custom: Any
    sale_by_bulk_options: Any
    share_depot_expire: Any
    leave_penalty_count: int
    leave_penalty_started_at: float
    leave_penalty_step: int
    wipeout_penalty_count: int
    wipeout_penalty_started_at: float
    wipeout_penalty_step: int
    stress_date: str
    stress_pcb: int
    stress_updated_at: float
    stress_week: int
    summoned_pet: Any
    tamed_monsters: Any
    teach_novice: Any
    teach_request: Any
    temp_skills: Any
    today_cronos_stress: int
    total_ap: int
    tutorial_cleared: bool
    waypoints: Any
    hair_dye: Any
    skin_dye: Any
    u09: Any
    u2e: Any
    s49: Any
    s53: Any
    b5d: Any
    u5e: Any
    u6e: Any
    b72: Any
    b73: Any
    blocked: Any
    mark_slots: Any


class GuildMemberRecord(TypedDict, total=False):
    grade: int
    join_time: int


class GuildRecord(TypedDict, total=False):
    uid: int
    name: str
    master_id: int
    level: int
    money: int
    notice: str
    notice_time: int
    created: int
    members: Dict[str, GuildMemberRecord]
    history: List[Dict[str, Any]]
