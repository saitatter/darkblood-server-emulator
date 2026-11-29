"""Player character entity and its wire encodings (lobby entry, world details)."""
from dataclasses import dataclass, field
from enum import IntEnum
from typing import TYPE_CHECKING, Any, List, Mapping, Optional, Sequence, Tuple
import struct
import time

from darkblood.core.hashing import jhash

if TYPE_CHECKING:  # the messages package imports this module
    from darkblood.games.network.messages.character import CharacterWorldDetails, LobbyCharacterEntry


# SquareIDs declared by DictMap:LoadSquare in Data/Dict/maplist.lua.
SQUARE_IDS = ('Act1', 'Act2', 'ArenaLobby', 'Act4')


DEFAULT_SQUARE = 'Act1'


# Low dword of nJoinLayerNetID: the town layer (zone) id. Entering SquarePlay,
# 0x008EC230 takes it through 0x005DDD10 (returns the low dword) and asks
# 0x008B59F0 for the start-point dood whose layer (0x008A0AB0) matches; after
# GamePlay it looks up the layer's waypoint through 0x0098BE00 instead. Act1
# layers observed in client 5030 requests: 0, 2, 5, 7. The old default 1 put
# every player on the same start point regardless of where they left town.
# 0 (the first layer) is assumed to be the main town; live check pending.
DEFAULT_LAYER = 0


def layer_net_id(square: str = DEFAULT_SQUARE, layer: int = DEFAULT_LAYER) -> int:
    """u64 nJoinLayerNetID: high dword = jhash(SquareID), low dword = layer id.

    0x006FA540 converts it with 0x00A45380 (returns the high dword) and looks
    it up in DictMap+0x3C through 0x00990030. The low dword selects the town
    layer and its start point (see DEFAULT_LAYER).
    """
    return (jhash(square) << 32) | (layer & 0xffffffff)


class CharacterClass(IntEnum):
    """Player character classes in Dark Blood Online (client lookup 0x00AC7130)."""
    WARRIOR = 0
    KNIGHT = 1
    HUNTER = 2
    MAGE = 3
    THIEF = 4
    FIGHTER = 5
    WHUNTER = 6
    # First promotion subclasses (low nibble = base class, high nibble = 0x10 or 0x50)
    BERSERKER = 0x10
    CRUSADER = 0x11
    SHOOTER = 0x12
    MAGICIAN = 0x13
    ASSASSIN = 0x14
    SPEEDER = 0x15
    WSHOOTER = 0x16
    BREAKER = 0x50
    PALADIN = 0x51
    TRICKSTER = 0x52
    SORCERER = 0x53
    OUTSIDER = 0x54
    BALANCER = 0x55
    WTRICKSTER = 0x56



def delete_seconds_left(delete_time: float) -> int:
    """Seconds until a pending deletion completes (never negative)."""
    return max(0, int(delete_time) - int(time.time()))


def mark_base_count(level: int) -> int:
    """Unlocked base Rune Slate slots by level (DictMark:LoadSlot in mark.lua)."""
    lv = int(level)
    if lv >= 50:
        return 5
    if lv >= 40:
        return 4
    if lv >= 30:
        return 3
    return 0

@dataclass
class CharacterVisuals:
    """Cosmetic and appearance parameters for a character."""
    face: int = 0
    hair: int = 0
    body_sliders: List[int] = field(default_factory=lambda: [100, 100, 100, 100, 100])
    extra: int = 0


def mark_base_wire(open_count: int) -> int:
    """sBaseCnt to send (2007 +0x1C1, 2620) for `open_count` open Type 1 Rune Slate slots.

    The slate (0x00723E20: player+0x384 + 2) opens sBaseCnt + 2 slots, so
    Lv 30/40/50 (3/4/5 slots, DictMark:LoadSlot ActiveValue) send 1/2/3.
    """
    return max(0, int(open_count) - 2)


@dataclass
class Character:
    """High-level representation of a player character."""
    id: int = 1
    name: str = "Tester"
    char_class: CharacterClass = CharacterClass.WARRIOR
    visuals: CharacterVisuals = field(default_factory=CharacterVisuals)
    level: int = 1

    # Low-level fields mapped by offset in client object 0x00A4AB30
    u09: int = 0
    u2e: int = 7
    # +0x37 nJoinLayerNetID: character select resolves its high dword through
    # 0x00990030 (DictMap+0x3C) for "Text_Town"; unknown ids show "default town"
    # (0x00704278).
    join_layer_net_id: int = field(default_factory=layer_net_id)
    sp: int = 0  # remaining AP: details u32 array +0x51 -> player +0x8C
    total_ap: int = 0  # details +0x4D -> player +0x88
    s49: Tuple[int, int, int] = (23, 25, 27)
    s53: Tuple[int, int, int] = (29, 31, 33)
    # Lobby +0x5D / +0x5E: pending deletion and seconds left, shown by
    # character select (0x00703EB0) as "Deleted in %s" (UI_1531, RemainTime).
    b5d: bool = False
    u5e: int = 9
    # Lobby +0x3F guild UID (-1 = none) and +0x47 guild grade: the delete
    # check 0x006F1DD0 refuses a guild master (grade 4) with
    # MB_DeleteCharacter_GuildMaster. The old placeholders put every
    # character in guild 19.
    guild_uid: int = -1
    guild_grade: int = 0
    guild_name: str = ''       # 5027 / 5096 trailing guild name shown above the character
    # 2007 details +0x41 EXP and +0x45 gold (player +0x78 / +0x70). Not part
    # of the lobby entry, whose +0x62 / +0x66 are the bonus fields below.
    exp: int = 0
    gold: int = 0              # +0x45 u64, stored as char['gold'] (single source of truth)
    # Lobby +0x62 f32 rate and +0x66 i64: when +0x66 > 0, character select
    # shows a "bonus" of (rate - 1.0) (0x007045B4). Meaning of the amount
    # (rest EXP?) not recovered; sent as no bonus.
    lobby_bonus_rate: float = 1.0
    lobby_bonus: int = 0
    u6e: int = 15
    b72: bool = False
    b73: bool = False
    blocked: bool = False  # lobby +0x74: "Block Status" (UI_3087)
    tutorial_cleared: bool = False
    # Details +0x59 / +0x5B, copied by 0x0095A150 to player +0x7C / +0x7E:
    # rebirth coins owned and daily rebirth coins already received (the
    # daily-claim sender refuses when either is >= 3).
    rebirth_coins: int = 3
    daily_rebirth_recv: int = 0
    # Details +0x67 / +0x71 (2 x 0x00A49BB0: u16, i32, i32), copied by
    # 0x0095A150 to the blocks behind player +0xCC / +0xD4. The 2211 apply
    # (0x00515B40) writes hair dyes (stain Type 2) to +0xCC and skin dyes
    # (Type 3) to +0xD4. Values are the 2210 dye block; None = undyed.
    hair_dye: Optional[tuple] = None
    skin_dye: Optional[tuple] = None
    # Details +0x7C / +0x7E / +0x80 (i16 x 3), applied by 0x0095A150 -> 0x009460A0 (SetStress).
    stress: int = 0
    stress_week: int = 0
    stress_pcb: int = 0
    # Details +0x18A (u16 cur_dual_skill_index -> skill_mgr+0x18) and +0x194 (u64 remain_sec -> 0x00945C60).
    dual_skill_index: int = 0
    dual_skill_remain_sec: int = 0
    mark_active: bool = False
    mark_base_cnt: int = 0
    mark_bonus_cnt: int = 0
    # Details +0x84 (0x00A488F0): 24-byte PlayOption block persisted via 2216 PlayOptionUpdateReq.
    play_option: Optional[bytes] = None
    # Details +0x1A4: cash-paint duration passed to 0x005DE5D0, as in 2623.
    cash_paint_remain_sec: int = 0

    @classmethod
    def from_dict(cls, data: Mapping[str, Any]) -> 'Character':
        """Instantiate a Character from storage JSON dictionary."""
        from darkblood.games.progression import total_ap  # import cycle: progression -> network.messages -> lobby -> this module
        visuals = CharacterVisuals(
            face=data.get('face', 0),
            hair=data.get('hair', 0),
            body_sliders=list(data.get('body', [100] * 5)[:5]),
            extra=data.get('extra', 0)
        )
        raw_class = data.get('char_class', 0)
        try:
            char_class = CharacterClass(raw_class)
        except ValueError:
            char_class = raw_class

        play_option = None
        saved_options = data.get('play_option')
        if isinstance(saved_options, str) and len(saved_options) == 48:
            try:
                decoded_options = bytes.fromhex(saved_options)
            except ValueError:
                decoded_options = b''
            if len(decoded_options) == 24:
                play_option = decoded_options

        return cls(
            id=data.get('id', 1),
            name=data.get('name', 'Tester'),
            char_class=char_class,
            visuals=visuals,
            level=data.get('level', 1),
            u09=data.get('u09', 0),
            u2e=data.get('u2e', 7),
            join_layer_net_id=data.get('join_layer_net_id', layer_net_id()),
            sp=data.get('sp', 0),
            total_ap=total_ap(data),
            s49=tuple(data.get('s49', (23, 25, 27))),
            s53=tuple(data.get('s53', (29, 31, 33))),
            # +0x5D / +0x5E: pending deletion flag and seconds left
            # (0x006F02E0 sets both from 2015 / clears them on 2247; the
            # list shows +0x5E through the duration formatter 0x0074F1D0
            # as "Deleted in %s"). Stored as an absolute Unix time.
            b5d=bool(data.get('delete_time')),
            u5e=(delete_seconds_left(data['delete_time']) if data.get('delete_time')
                 else data.get('u5e', 9)),
            guild_uid=data.get('guild_uid', -1),
            guild_grade=data.get('guild_grade', 0),
            guild_name=data.get('guild_name', '') or '',
            exp=data.get('exp', 0),
            gold=int(data.get('gold', 0)),
            u6e=data.get('u6e', 15),
            b72=data.get('b72', False),
            b73=data.get('b73', False),
            blocked=data.get('blocked', False),
            tutorial_cleared=data.get('tutorial_cleared', False),
            rebirth_coins=data.get('rebirth_coins', 3),
            daily_rebirth_recv=data.get('daily_rebirth_recv', 0),
            hair_dye=tuple(data['hair_dye']) if data.get('hair_dye') else None,
            skin_dye=tuple(data['skin_dye']) if data.get('skin_dye') else None,
            stress=int(data.get('stress', 0)),
            stress_week=int(data.get('stress_week', 0)),
            stress_pcb=int(data.get('stress_pcb', 0)),
            dual_skill_index=int(data.get('dual_skill_index', 0)),
            dual_skill_remain_sec=(
                max(0, int(data['dual_skill_expire']) - int(time.time()))
                if data.get('dual_skill_expire') else 0
            ),
            mark_active=bool(data.get('mark_active', False)),
            mark_base_cnt=int(data.get('mark_base_cnt', 0)),
            mark_bonus_cnt=int(data.get('mark_bonus_cnt', 0)),
            play_option=play_option,
        )

    def to_dict(self) -> dict:
        """Convert to JSON-serializable dictionary for character storage."""
        return {
            'id': self.id,
            'name': self.name,
            'char_class': int(self.char_class),
            'face': self.visuals.face,
            'hair': self.visuals.hair,
            'body': self.visuals.body_sliders,
            'extra': self.visuals.extra,
            'level': self.level,
            'u09': self.u09,
            'u2e': self.u2e,
            'join_layer_net_id': self.join_layer_net_id,
            'sp': self.sp,
            'total_ap': self.total_ap,
            's49': list(self.s49),
            's53': list(self.s53),
            'b5d': self.b5d,
            'u5e': self.u5e,
            'guild_uid': self.guild_uid,
            'guild_grade': self.guild_grade,
            'guild_name': self.guild_name,
            'exp': self.exp,
            'gold': self.gold,
            'u6e': self.u6e,
            'b72': self.b72,
            'b73': self.b73,
            'blocked': self.blocked,
            'tutorial_cleared': self.tutorial_cleared,
            'rebirth_coins': self.rebirth_coins,
            'daily_rebirth_recv': self.daily_rebirth_recv,
            'hair_dye': list(self.hair_dye) if self.hair_dye else None,
            'skin_dye': list(self.skin_dye) if self.skin_dye else None,
            'stress': self.stress,
            'stress_week': self.stress_week,
            'stress_pcb': self.stress_pcb,
        }

    # Character select default GameOption block (0x00A488F0), client constructor
    # 0x0045FD50: +0xBE=1 AllowPartyInvite, +0xCB=1 AllowTrade/Guild, +0xCC=1
    # AllowWhisper, +0xCD/+0xD1=0.5f, +0xD5=0 ShowHelmet. 24 zero bytes disabled
    # party invites (+0xBE==0) and the social options.
    DEFAULT_PLAY_OPTION = struct.pack('<15BffB', 1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, 0.5, 0.5, 0)

    def lobby_entry(self) -> 'LobbyCharacterEntry':
        """Character select entry (reader 0x00A4AB30; schemas/character.jsch)."""
        from darkblood.games.network.messages.character import LobbyCharacterEntry  # messages import this module
        return LobbyCharacterEntry(
            body_sliders=list(self.visuals.body_sliders[:5]), char_id=self.id, level=self.level,
            char_class=int(self.char_class), name=self.name, face=self.visuals.face, hair=self.visuals.hair,
            u2e=self.u2e, join_layer_net_id=self.join_layer_net_id,
            s49_a=self.s49[0], s49_b=self.s49[1], s49_c=self.s49[2],
            s53_a=self.s53[0], s53_b=self.s53[1], s53_c=self.s53[2],
            pending_delete=bool(self.b5d), delete_seconds_left=self.u5e,
            guild_uid=self.guild_uid, guild_grade=self.guild_grade,
            bonus_rate=self.lobby_bonus_rate, bonus=self.lobby_bonus, u6e=self.u6e,
            b72=bool(self.b72), b73=bool(self.b73), blocked=bool(self.blocked),
        )

    def encode_lobby_entry(self) -> bytes:
        return self.lobby_entry().encode()

    def world_details(self) -> 'CharacterWorldDetails':
        """Character details (reader 0x00A52630; schemas/character.jsch)."""
        from darkblood.games.network.messages.character import CharacterWorldDetails  # messages import this module
        from darkblood.games.network.messages.inventory import DyeBlock
        # Rune Slate: open base slots by level, at least 3 once the tab is active.
        base_cnt = max(int(self.mark_base_cnt), mark_base_count(self.level))
        active_mark = bool(self.mark_active or self.level >= 30)
        if active_mark and base_cnt == 0:
            base_cnt = 3

        def dye(block: Optional[Sequence[int]]) -> DyeBlock:
            part, color, effect = block or (0, 0, 0)
            return DyeBlock(part=part & 0xFFFF, color=color & 0xFFFFFFFF, effect=effect & 0xFFFFFFFF)

        play_option = self.play_option if self.play_option and len(self.play_option) == 24 else self.DEFAULT_PLAY_OPTION
        return CharacterWorldDetails(
            body_sliders=list(self.visuals.body_sliders[:5]), sp_values=[self.sp, self.sp], name=self.name,
            char_id=self.id, guild_uid=self.guild_uid, char_id_2c=self.id, char_class=int(self.char_class),
            face=self.visuals.face, hair=self.visuals.hair, u2e=self.u2e, level=self.level,
            exp=self.exp, gold=self.gold, total_ap=self.total_ap,
            stress=self.stress, stress_week=self.stress_week, stress_pcb=self.stress_pcb,
            play_option=play_option, join_layer_net_id=self.join_layer_net_id,
            tutorial_cleared=bool(self.tutorial_cleared),
            rebirth_coins=self.rebirth_coins & 0xFFFF, daily_rebirth_recv=self.daily_rebirth_recv & 0xFFFF,
            hair_dye=dye(self.hair_dye), skin_dye=dye(self.skin_dye),
            dual_skill_index=self.dual_skill_index & 0xFFFF, dual_skill_remain_sec=self.dual_skill_remain_sec,
            cash_paint_remain_sec=self.cash_paint_remain_sec,
            active_mark=active_mark, mark_base_count=mark_base_wire(base_cnt) & 0xFFFF,
            mark_bonus_count=int(self.mark_bonus_cnt) & 0xFFFF,
        )

    def encode_world_details(self) -> bytes:
        return self.world_details().encode()


def default_world_details() -> 'CharacterWorldDetails':
    """World details of a default Character (the schema default for message fields)."""
    return Character().world_details()
