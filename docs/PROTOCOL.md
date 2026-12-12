# Recovered client protocol

Citadel round rewards use 770 weighted entries across five maps and seven level bands. The server interprets regular counts as cumulative, box type 0 as regular and 1 as completion. Active runs pay sequential round differences once per character. The 5346 item vector is populated, but the display map remains empty. Verify the panel, party delivery and box timing on desktop.

Updated 2026-11-16 (second session: encrypted handshake through character creation). These findings refer to the client hash in [STATUS.md](STATUS.md). Addresses are x86 VAs, image base `0x00400000`.

Confidence labels: **observed** in a process/capture; **static** from assembly/decompilation; **experimental** for emulator choices not established as original-server behavior.

## Arena channel selection (2026-11-29)

**Observed:** the Arena button sends `2304` with an empty body. The client
dispatches `2305` and renders both channels from the vector.
Selecting the first channel sends compressed `5137` with body
`ffffff7f 6500000000000000` (request header and channel UID 101).

**Rust server:** `2305` advertises channels 101 and 102. For a selected
character and a listed channel, `5135` announces the relay endpoint before
`5138` echoes the requested UID. An unavailable channel or no selected
character yields only a correlated `5138` with `JERI_INVALID_STATE` (12).

## Offline Cash Shop purchases

The client sends product IDs in 2712. The emulator resolves each ID to an
item code and quantity from `assets/cash_shop.tsv` or a local server override.
A successful purchase sends 2037 with the granted items and 2714 to finalize
the purchase.
Result 24 reports an unavailable server catalog. Result 442 reports an
unknown product ID. The product list visible in the original client comes
from its own data. Opening the last box in a stack counts the slot that will
become free when checking whether the rewards fit.

### Crafting capacity

Recipe output is checked against the inventory after the required materials
are provisionally consumed. A successful craft can use a cell freed by one
of several stacks of the same material. A capacity refusal preserves the
materials and AR. Headless coverage includes a full-bag weapon recipe.

### Consumed quantities

Use-item replies and effects use the quantity actually removed from the
stack. Headless verification covers a fishing proficiency item when the
requested quantity exceeds the quantity remaining in the bag.

### Fishing catch capacity

A catch (`2527`) can occupy the inventory slot that the last bait frees. When
bait remains in its slot and no other cell is free, fishing reports `2528` and
keeps the bait in the bag.

## 1. ProudNet framing

Observed format:

```text
13 57 | scalar_signed(payload_length) | payload
```

A scalar contains a width byte (`1`, `2`, `4`, or `8`) followed by a signed little-endian integer of that width. The writer chooses the smallest signed width that holds the value. Length counts payload bytes, not the complete frame.

First captured frame:

```text
13 57 01 05 30 0F 00 00 40
------ ----- --------------
magic  len=5 payload: type=0x30, u32=0x4000000F
```

| Function | Address | Role |
| --- | --- | --- |
| Frame writer | — | Writes magic `0x5713`, scalar length, and payload |
| Frame reader | — | Checks magic, length, and body availability |
| Scalar writer | — | Signed representation, widths 1/2/4/8 |
| Scalar reader | — | Same widths with sign extension |
| Scalar writer wrapper | — | Used by CMessage |
| Scalar reader wrapper | — | Used by CMessage |
| Client dispatcher | — | Switch over message types 1..51 |

`src/darkblood/core/network/proudnet.py` implements this framing. Its 1 MiB frame limit is a local implementation limit.

## 2. Handshake (observed, complete for TCP)

| Direction | Payload | Notes |
| --- | --- | --- |
| C → S | `30 0F 00 00 40` | Initial report, writer |
| S → C | `05` + bool + ServerSettings + blob(RSA public key) | Handler |
| C → S | `06` + blob(RSA-OAEP(session key)) + blob(AES(fast key)) | Built |
| S → C | `07` | Session key accepted; handler emits type 8 |
| C → S | `08` + blob(user data) + GUID + u32 | Connection request |
| S → C | `0B` + u32 host ID + GUID + blob + wstr address + u16 port | Handler |
| S → C | `02` + JEvent 5020 | Application welcome; plaintext user messages are accepted |

Type 5 body (fixed-width little-endian fields, read):

```text
u8   bool (stored at client+0x1660)
ServerSettings (reader, defaults, copied to client+0x638):
  u8  fallback method          i32 server message max length (0x10000)
  i32 client message max len   i32 default timeout ms (60000)
  u8  direct-P2P start cond.   i32 over-send threshold
  u8  Nagle                    i32 AES key length in bits (+0x1C; 128 used)
  i32 fast key length in bits (+0x20; 512 used)
  u8 +0x24, u8 +0x25, u8 +0x26, u8 +0x27, u8 +0x2C, u8 +0x2D, u8 +0x2E, i32 +0x28
blob RSA public key            ProudNet scalar length + PKCS#1 DER RSAPublicKey
```

The client checks that the message was consumed exactly. The emulator's values are in `src/darkblood/frontend/server.py:server_settings`; only the key lengths are known to matter.

## 3. Session crypto (static, verified by live decryption)

- RSA: libtomcrypt `rsa_import` and `rsa_encrypt_key_ex` with padding 2 = OAEP, hash `sha1`, PRNG `fortuna`. The emulator generates a 1024-bit key on first start (`logs/server_rsa.key`).
- The client draws a random AES session key (settings +0x1C bits) and a fast key (+0x20 bits). Type 6 carries RSA-OAEP(session key) and AES(fast key).
- AES: CRijndael (key setup, block 16) in ECB mode (mode 0). Envelope before encryption:

```text
plaintext | pad filler (pad bytes) | u32 CRC-32(plaintext) | u8 pad      pad = 16 - (len + 5) % 16
```

  CRC-32 is the standard table. The server checks the CRC of every decrypted message; the fast key in type 6 decrypts with a valid CRC, which confirms the reconstruction.
- Fast encryption is mode 2 in the reliable `0x26` and unreliable `0x27`
  envelopes. Key setup a client routine sizes the schedule from the negotiated key
  length. Dispatch a client routine accepts 512, 1024 or 2048 bits. Live town
  peer sends failed in mode 2 with the former 128-bit setting. The relay
  supplies 64-byte Fast keys and forwards encrypted peer payloads opaquely.
  The server's own application endpoint still decodes mode 1 (AES).

### Encrypted messages (type 0x26)

Game requests use RmiContext a client routine with encryption mode 1. Without a session key a client routine aborted the send, which was the first session's blocker.

```text
u8 0x26 | u8 encryption mode (1) | scalar length | AES envelope
decrypted: u16 encryption counter (reliable sends, writer) | inner ProudNet message (02 + JEvent)
```

Server → client messages are currently sent unencrypted (`02` + JEvent) and are accepted.

### Control messages

| Type | Information |
| --- | --- |
| `0x01` | RMI. Observed IDs `0xFA01` (8+4 bytes) and `0xFA13`; not handled |
| `0x1C` | Ping: u64 client timer + u32; reply `0x1E` + echoed timer + server time |
| `0x1D` | Periodic, about every 0.59 s; emulator replies `0x1F` (exploratory) |
| `0x28` | Compressed envelope before redispatch; static only |

## 4. JSerBuffer and JEvent

JSerBuffer varints use little-endian seven-bit groups, but **setting bit 7 terminates the value**: zero = `80`, 100 = `E4`, 128 = `00 81`. Reader, writer. Application wide strings use this length in **bytes**, followed by UTF-16LE. ProudNet wide strings use a scalar count of UTF-16 code units.

JEvent:

```text
u32 opcode
u64 session value            # 1 after welcome; echoed by the server
J-varuint body_length
if body_length != 0:
    u8 flag                  # 0 in server messages; client 2203 sets 1 with a plain body
    body bytes
```

Handlers such as a client routine reject an ACK whose u64 differs from the client's stored value, so the emulator echoes the request's value. Client decompression exists.

**Body cursor:** a client routine reads the leading u32 result; with `peek = 0` the shared cursor stays after it, and readers created continue from there.

**Request header word (corrected 2026-11-20):** many client bodies start with the 4-byte word `ffffff7f` (2219 = `ffffff7f 00`). Its source is not recovered. An earlier note credited a client routine, but that function only initialises the writer state (copied) and writes nothing. Senders build the event with a client routine, where the two `-1` are the u64 correlation. Senders that never and write no fields send an empty body (2131, 2390, 2402, 5045). That matches the captures.

The word's presence is not a property of the sender. In the decompressed captures in `logs/wire.jsonl`, 45 opcodes always carry it and 2036, 2073, 2076, 2078, 2210, 2216, 2346, 2446, 5017, 5040 and 5386 never do, although several of their senders are built like 2219. The same sender produced both forms for 2143 (148 with, 17 without), 2406, 5001 and 5093. So the word depends on runtime state. Testing the hypothesis that it follows a client routine pending-request registration matched only 11 of 47 opcodes. The schemas therefore use `header` when every capture (at least two) has the word, no flag when captures never have it, and `header?` (accepted when present) for mixed or uncaptured opcodes.

Sender writer widths, calibrated on captures (2036 = 8 + 8 + 4 bytes, 2210 = 8 + 8 + 2 + 4 + 4 + 1): A client routine u8, a client routine 2 bytes, a client routine 4 bytes, a client routine 8 bytes, a client routine bool, a client routine J-wstring, a client routine container tag. Decompiled senders for the 134 handled request senders listed in `research/opcode_xrefs.tsv` were used to correct the request schemas.

**Container tags:** a client routine validates a tag byte only for tags 15..26 (`0x0F`..`0x1A`). Observed: `0x0F` map entry, `0x10` vector, `0x13` set-like container, `0x17` map. Struct tag `0x1E` is outside the range and is *not* written. Vectors and maps start with a J-varuint count; fixed arrays are a J-varuint count ≤ capacity followed by elements.

Reader widths: A client routine u8, a client routine bool, a client routine u16, a client routine u32, a client routine 4 bytes, a client routine 8 bytes, a client routine J-wstring.

## 5. Application flow (observed in the live client)

Opcode names come from the client's table (`assets/opcodes.tsv`, `tools/codegen/extract_opcodes.py`). Handlers come from the runtime map (lookup), dumped by the shim to `research/client/handler_map.txt`.

| Step | Client request | Server response | Handler / schema | Status |
| --- | --- | --- | --- | --- |
| Connect | — | 2 `eE_ACCEPT_NOT` (empty) | a client routine sends 5386 | Verified live |
| Login | 5386 `eERC_AUTHENTICATE_STEAM_GAMEUSER_REQ` (SteamID from SteamUser `+8`, ticket from `+0x34`; live `00 88 "DBACC:<account>;" …`) | 5020 `eERC_AUTHENTICATE_GAMEUSER_ACK` (`u32 result, u64 account uid, wstring account, …`) | a client routine, body a client routine; result 0 → success | Verified live (two accounts) |
| Startup | 2203 `eEGS_COMPUTER_STAT_NOT` | none | hardware report | Logged |
| Startup, title | 2402 `eEGS_DB_LIST_GET_REQ` | 2403 `eEGS_DB_LIST_GET_ACK` | a client routine: u32 result, `0x17` map of {`0x0F`, u32 key, a client routine: wstr name, u16, u64, bool ×3} | Verified: Server List "Offline / None" |
| Server Ok | 2001 `eEGS_KNOCK_SQUARELIST_REQ` (i32, u32 server key) | 2002 | a client routine: u32 result; 0 proceeds. 2003 queue NOT (u16, u16) unused | Verified |
| automatic | 2021 `eEGS_SQUARELIST_REQ` (i32, u32) | 2022 | a client routine: u32 result, `0x10` vector of {u64 id, wstr name, u32, u32, u32} | Verified: "Channel 1 · Normal · [Good]" |
| Channel Ok | 5028 `eERC_JOIN_SQUARE_REQ` (i32, u64 square) | 5029 | a client routine: u32 result, u64 | Verified |
| after 5029 | — | 5134 `eERC_SQUARE_CHANGE_RELAY_ADDRESS_NOT` | a client routine: no result word; implicit `0x1E` struct = 6 raw bytes written to the relay buffer at `[owner+0x6C]`: IPv4 bytes in network order + u16 LE port. Handler then calls `JP2PClient::Connect` | Verified: client connects to `127.0.0.1:9401` |
| automatic | 2008 `eEGS_GET_CHARLIST_REQ` | 2009 | a client routine: u32 result, `0x10` vector of character, `0x10` vector of worn Item records owned by their character (copied by into the character-select item list; empty = bare class models), u8 slots, u8, bool, `0x17` map, `0x13` | Verified: "N SLOT" = first u8 |
| Creation | 2012 `eEGS_CREATE_CHARACTER_REQ` (i32 prefix, u8 class, J-wstring name, u32 face, u32 hair, five slider bytes, u8 trailer) | 2013, followed by 2009 on success | `CreateCharacterReq` in `schemas/lobby.jsch` preserves the observed payload. A client routine reads u32 result, character and u8. The following 2009 uses the same correlation and supplies the worn items for the lobby preview. | Native layout observed, schema verified headlessly |
| Ok on character | 2006 `eEGS_SELECT_CHAR_REQ` (i32, u64 char id) | 2007 `eEGS_SELECT_CHAR_ACK` | a client routine: u32 result, struct (651 bytes, full stats/visuals/skills), `0x10` vector a client routine | Verified |
| World layer | 5030 `eERC_JOIN_LAYER_REQ` (i32 prefix, u64 layer ID, bool) | 5031 `eERC_JOIN_LAYER_ACK` | a client routine: u32 result, i64 square ID, i64 layer ID, empty vector, bool, i64. A waypoint trip with insufficient AR preserves the current layer and balance. | Layer change verified |
| Enter map | 2016 `eEGS_ENTER_MAPTOOL_REQ` | 2017 `eEGS_ENTER_MAPTOOL_ACK` | a client routine: u32 result (0 triggers Scene 5) | Verified |
| Dungeon entrance (walk into town exit) | 2010 → 5001 `_singleplay` → 5043 `eERC_SELECT_DUNGEON_REQ` (i32, J-wstring gate id `Act1_G1`) | 5044 `eERC_SELECT_DUNGEON_ACK` | a client routine: u32 result, `0x17` history map (dungeon id → J-wstring map id, u8 m_ucDiff = highest cleared difficulty, u8 cleared flag; allows d when d-1 < m_ucDiff or d-1 == m_ucDiff with the flag), `0x13` set, untagged J-wstring gate id (looked up, "Invalidation in m_pjGateProp" if unknown), `0x13` set of active quest ids (gate `+0x218`; quest-variant map slots 4+ are offered and auto-selected by only when the JHashString of the map's QuestLink (+0x44) is present). Then app state → dungeon gate (world map table) | Verified live: Gnogue Haram gate map shown |
| Click dungeon on gate map | 5009 `eERC_CHANGE_MAPCODE_REQ` (i32, J-wstring map code `Act1_G1_A10`, bool) | 5010 `eERC_CHANGE_MAPCODE_ACK` | No JUserClient handler; JAppStateDungeonGate vf20 → a client routine (app state 8): u32 result, untagged J-wstring map code, bool (meaning unknown; echoed) | Verified live |
| Start game | 5013 `eERC_START_GAME_REQ` (i32, J-wstring map code) | 5014 `eERC_START_GAME_ACK` | a client routine: u32 result, u16, u32, untagged J-wstring **map code**, 3 × `0x17` map, `0x10` vector. An empty code crashed: A client routine returns NULL and a client routine reads `+0x28` | Verified live: Lucid Forest Entrance loaded, monsters spawned, character moves |
| Character deletion | 2014 `eEGS_DELETE_CHARACTER_REQ` (i64 char_uid) | 2015 `eEGS_DELETE_CHARACTER_ACK` | a client routine: i32 result, i64 char_uid, i32 complete_time (0 = instant) | Verified |
| Bag reorder | 2030 `eEGS_SWITCH_BAG_REQ` (u16 from, u16 to) | 2031 `eEGS_SWITCH_BAG_ACK` | a client routine: i32 result, u16 from, u16 to. Reordering persists the bags' UI slot indices (`w2a`), including moves into empty slots. | Verified |
| Inventory drag | 2036 `eEGS_DRAG_ITEM_REQ` (i64 uid, i64 container, i32 slot) | 2037 `eEGS_DRAG_ITEM_ACK` | a client routine: i32 result, tag `0x10` vector of Item structs | Verified |
| Use item | 2038 `eEGS_USE_ITEM_REQ` (i64 uid, i32 count) | 2039 `eEGS_USE_ITEM_ACK` | a client routine: i32 result, tag `0x10` vector, i32 item_id, i32 use_count | Verified |
| Delete item | 2040 `eEGS_DELETE_ITEM_REQ` (i64 uid, i32 count) | 2041 `eEGS_DELETE_ITEM_ACK` | a client routine: i32 result, i64 uid, i32 del_amount | Verified |
| Clear hotbar slot | 2044 `eEGS_ASSIGN_QUICKSLOT_REQ`, reference ID and UID both -1 | 2045 `eEGS_ASSIGN_QUICKSLOT_ACK` | Removes the saved binding from the hotbar. | Headless verified |
| Equip item | 2042 `eEGS_EQUIP_ITEM_REQ` (i64 uid, i32 slot) | 2043 `eEGS_EQUIP_ITEM_ACK` | a client routine: i32 result, tag `0x10` vector of items. Unequip uses the first free cell in bag UI order and refuses when all bags are full. | Verified |
| Quickslot assign | 2044 `eEGS_ASSIGN_QUICKSLOT_REQ` (u8 type, u8 slot, i32 ref_id, i64 ref_uid) | 2045 `eEGS_ASSIGN_QUICKSLOT_ACK` | a client routine: i32 result, echoes slot/ref parameters | Verified |
| Quickslot switch | 2046 `eEGS_SWITCH_QUCIKSLOT_REQ` (ffffff7f prefix, u8 type, u8 from, u8 to) | 2047 `eEGS_SWITCH_QUCIKSLOT_ACK` | a client routine: i32 result, u8 type, u8 from, u8 to | Verified |
| Learn skill | 2050 `eEGS_LEARN_SKILL_REQ` (u16 skill_index, u8 level) | 2051 `eEGS_LEARN_SKILL_ACK` | a client routine: i32 result, u16 skill_index, u8 level, i32 remain_sp, i64 remain_gold | Verified |
| Learn skill list | 2697 `eEGS_LEARN_SKILL_LIST_REQ` (prefix, tag 0x10 vector: tag 0x0F, u16 sidx, u8 lvl) | 2698 `eEGS_LEARN_SKILL_LIST_ACK` | a client routine: i32 result, tag 0x17 map (0x0F, u16 key, u16 sidx, u8 lvl, wstring speech, bool lock, bool unk), i32 remain_sp, i64 remain_gold | Verified |
| Http notice check | 2594 `eEGS_HTTPNOTICE_CHECK_REQ` | 2595 `eEGS_HTTPNOTICE_CHECK_ACK` | a client routine: i32 result, bool bWatch | Verified |
| Play option update | 2216 `eEGS_PLAY_OPTION_UPDATE_REQ` (i64 char_uid, tag `0x1E` struct) | — | Fire-and-forget; consumed by server | Verified |
| Invite list | 2024 `eEGS_GET_INVITELIST_REQ` | 2025 `eEGS_GET_INVITELIST_ACK` | a client routine: i32 result, tag `0x10` empty vector | Verified |
| Finish game / dungeon clear | 5017 `eERC_FINISH_GAME_REQ` (bool is_clear) | 5018 `eERC_FINISH_GAME_ACK` | a client routine: u32 result, bool bVictory, wstring strPlayMapID, bool bSamePerson, tag 0x17 mapGuildPersonCnt; if victory: tag 0x17 mapSingleReward (0x0F, i64 uid, 40 raw bytes → JResultDirect `+0x74`: +4 num_total, +8/+0xC rates ×100 shown as "X", +0x10 EXP text, +0x20 extra-box count looped, +0x24 extra-box price; +0, +0x14..+0x1C unknown), i32 nPartyRankFirst, i32 nPartyRankFinal, i32 nBoxGrade, i32 nExtraBoxCost, tag 0x10 vecBonusMonster | Verified |
| Dyeing | 2210 `eEGS_USE_DYEING_ITEM_REQ`: i64 dye item uid, i64 target item uid (-1 skin), u16, i32, u32 ARGB color, bool | 2211 `eEGS_USE_DYEING_ITEM_ACK` | coloring page a client routine: i32 result, 10-byte dye block (u16, i32, i32), tag 0x10 Item vector. No reply = client disconnects after the wait Hair (stain Type 2) and skin (Type 3) dyes persist in 2007 details `+0x67`/`+0x71` (player `+0xCC`/`+0xD4`, apply) | Verified live 2026-11-20 (persistence headless only) |
| Party invite by nickname | 5092 `eERC_INVITE_USE_NICK_REQ`: ffffff7f + J-wstring nickname | 5050 `eERC_INVITE_ACK` | No dedicated ack; the sender waits for none. The server resolves the name and reuses the 5049 path | Headless |
| Frame-rate telemetry | 2204 `eEGS_FRAME_STAT_NOT` (ffffff7f + 5 bytes) | none | Recorded only | Observed |
| Return to square | 5045 `eERC_BACK_TO_SQUARE_REQ` | 5046 `eERC_BACK_TO_SQUARE_ACK` | a client routine: i32 result, i64 square_uid, i64 layer_net_id, tag `0x10` vector, bool use_waypoint, i64 iCurAr (current AR; 0 reset the town display after a dungeon, also used by 5031) | Verified |
| Dungeon rank reward | 5090 `eERC_CHOICE_REWARD_PARTYRANK_REQ` (i32 prefix, i32 card) | 5091 `eERC_CHOICE_REWARD_PARTYRANK_ACK` | a client routine reads the i32 result first. The server sends only that field when the claim is unavailable (12) or the bag is full (67). Success adds i64 char_uid, 12 raw bytes (u32 item code, u16 unknown, u16 count, u32 unknown), i32 box_type and i32 box_cost. The local player also reads a tag `0x10` Item vector and i64 gold. | Refusals verified in assembly and headless tests |
| Player death | 5093 `eERC_GAMEPLAY_DIE_CHAR_REQ` | 5094 `eERC_GAMEPLAY_DIE_CHAR_ACK` | a client routine: i32 result, i64 from, i64 to, bool bDie, i32 dmg, i32 cur_hp, i32 max_hp, u16 die_cnt, u16 coins | Verified |
| Daily rebirth coin | 2448 `eEGS_DAILY_REBIRTH_COIN_USE_REQ` | 2449 `eEGS_DAILY_REBIRTH_COIN_USE_ACK` | a client routine: i32 result, u16 daily_count, i32 remain_pcbang | Verified |
| Level up notification | — | 5087 `eERC_LEVEL_UP_NOT` | a client routine: tag `0x1E` + tag `0x0D` (count 0) + i64 char_uid + u8 level + i32 hp + i32 mp + bool flag | Verified |
| Exp notification | — | 5086 `eERC_CHANGE_EXP_NOT` | a client routine: i32 nExpTotal (player `+0x78`) + jGainExp a client routine (8 x i32 + J-wstring; a 4-byte float there made every 5086 fail to parse) | Verified |
| Town layer membership | 5030 `eERC_JOIN_LAYER_REQ` (i32 prefix, u64 layer UID) | 5031 `eERC_JOIN_LAYER_ACK` | Layer changes confirmed on two live clients. Position updates use peer messages. | Layer change verified |
| Square presence join | — | 5021 `eERC_USER_JOIN_SQUARE_NOT` | `i64 char_id, i32 square_id, 4 × f32 x/y/z/angle, u8 class, u8 level, wstr name`: broadcast to square occupants | Verified |
| Square presence leave | — | 5022 `eERC_USER_LEAVE_SQUARE_NOT` | `i64 char_id, i32 reason`: broadcast to square occupants upon departure or disconnect | Verified |
| Party invite | 5049 `eERC_INVITE_REQ` (i64 target_uid) / 5092 `eERC_INVITE_USE_NICK_REQ` (wstr name) | 5050 `eERC_INVITE_ACK` (refusals only) | a client routine: i32 result | Verified |
| Party invite notice | — | 5051 `eERC_INVITE_NOT` | a client routine: bool, host summary, i64 room UID, J-wstring room name, u32 gate, u32 map, u16 difficulty | Static + headless |
| Party accept | 5054 `eERC_ACCEPT_INVITE_REQ` (i64 square UID, i64 host UID) | 5055 / room join (5002, 5004) | joins or opens the host's party room | Verified |
| Party member joined | — | 5056 `eERC_ACCEPT_INVITE_NOT` | i32 party_id, i64 member_uid, bool is_leader, wstr member_name | Verified |
Opcodes 2100-2107 are client cheat messages (`eEGS_CHEAT_*`); the party invite/join/leave/kick handlers once registered there were invented and removed on 2026-11-29. Leaving and kicking go through the party room (5005 leave, 5007/5008 banish).

Create request (observed): `i32 0x7FFFFFFF, u8 class, wstr name, u32 face, u32 hair, 5 × u8 body sliders (head, arms, chest, torso, legs), u8`.

Character struct:

```text
array<u8, <=5> +0x32 body sliders (J-varuint count + bytes)
u64 +0x00 id     u8 +0x08 class     u8 +0x09 index (12 crashed the client)
wstr +0x0A name
u32 +0x26 face   u32 +0x2A hair     u32 +0x2E      u64 +0x37
{u16,u32,u32} +0x49 {u16,u32,u32} +0x53
bool +0x5D  u32 +0x5E  u64 +0x3F  u16 +0x47  4 bytes +0x62  u64 +0x66  u32 +0x6E  bool +0x72 +0x73 +0x74
```

Meanings recovered from character select a client routine and the delete check:
`+0x08` level ("Level %d", Text_Level), `+0x09` class (Text_Job; also the max-level lookup), `+0x37` nJoinLayerNetID (Text_Town),
`+0x5D`/`+0x5E` pending deletion + seconds left ("Deleted in %s", RemainTime), `+0x3F` guild UID (-1 none) and `+0x47` guild grade
(4 = master: deletion refused with MB_DeleteCharacter_GuildMaster), `+0x62` f32 rate and `+0x66` i64: "bonus" of rate - 1.0 shown
when `+0x66 > 0`, `+0x74` "Block Status" (UI_3087). Still unknown: `+0x2E`, `+0x49`/`+0x53`, `+0x6E`, `+0x72`, `+0x73`.

Location on character select: A client routine resolves the high dword of `u64 +0x37` (nJoinLayerNetID, same encoding as `layer_net_id`: jhash(SquareID) << 32 | layer) (DictMap+0x3C) and shows its name in `Text_Town`; an unknown id (the old placeholder 17) shows "default town". Level on character select is read from `+0x09`.

Correction to the first handoff: the pushes (`0x951`, `0x95E`, `0x95F`, `0x963`, `0x965`, `0x967`) are not login or server-list opcodes. The client names them `eEGS_INIT_PROFICIENCY_ACK`, `eEGS_BROKER_CHANGE_REGIST_COUNT`, `eEGS_POST_DAILY_SEND_RECOVER_NOT`, `eEGS_DB_LIST_GET_ACK`, `eEGS_EVENT_DELETE_CHARACTER_ACK`, `eEGS_CHAR_VERIFY_STAT_ACK`.

### Relay connection and world entry (local pass, 2026-11-16)

Handler 2007 ends with `JP2PClient::Connect(0, [owner+0x6C])`
(`JP2PFactory::Connect` a client routine creates a new `CNetClient` and calls its
vtable `+0x34`, which reaches a client routine). The 6-byte buffer is filled only by
5134. Without 5134 it is zero, a client routine throws Proud error 14 ("Unknown
Internet address") and the 30 s selection wait times out. The tracer confirmed the
zero buffer and the filled buffer `7F000001 B924` after 5134.

With 5134 sent after 5029 and a second ProudNet listener on 9401 (role `relay`,
same handshake, no welcome), the selection completed and the client rendered the
town: character "Lv.0 Tester", NPC dialogue "Scarlet Harrow" advancing with Space
(screenshots `research/relay1.png`, `relay2.png`, local only). In this run the
client did **not** send 5030/2016/5013; after 2007 it sent 2219, 2131
`eEGS_FRIEND_LIST_REQUEST_REQ`, 2569 (unnamed) and periodic opcode 0. The relay
connection completed the handshake but carried no game events yet. Movement,
NPC interaction beyond the dialogue, and persistence are not verified.

### Dungeon start correction (Cristian, 2026-11-16; static + headless)

In 5014 handler, calls,
A client routine read u16, u32 and J-wstring. There is no string type tag on the
wire. Three maps follow. the handler checks tag `0x10`, then
calls vector reader. The former serializer wrote
`0B 00` for the string, `17 00` for empty maps, and a trailing zero; these
are invalid empty-container encodings and omit the required vector tag.

Correct default success body (19 bytes):
`00000000 0000 00000000 80 1780 1780 1780 1080`.
This fixes framing only. Zero scalar fields, the empty name and collections
are provisional; required dungeon identifiers and nonempty state still need
recovery. The call accesses an app-page object and does not
prove a transition to town. Do not infer gameplay from the ACK alone.

Evidence: matching executable hash in STATUS.md; local mapped image
`research/session.bin`, focused output `research/dungeon-start.c`. Assembly
confirms the reader calls independently of inferred decompiler signatures.
Headless flow checks the complete default body; live acceptance is pending.

### Player visibility across town layers (Cristian, 2026-11-18)

The local capture has live `5030` bodies of `ffffff7f` followed by the
u64 layer ID and a trailing bool. `5031` stores the
confirmed layer at local player `+0xF0` and refreshes the scene. `5027`
 passes each peer summary and the recipient's current
layer. That routine looks up the summary's first i64
as the peer UID and creates a `JUser` entry when needed. `5096` at
A client routine looks up an existing peer by UID before applying details.
`5039` reads a u32 result and i64 peer UID on success,
then to remove the peer.

The emulator keeps the selected `5028` channel during `2006`. On a
`5030` layer change, it sends the acknowledgment, tells the old layer
to remove the mover, and sends reciprocal `5027` then `5096` announcements
within the destination channel and layer. Two-client headless tests verify
the routing and peer UIDs. Two live clients verified that town positions
travel through the ProudNet peer relay.
Local static evidence is in `research/town-peer-*.c`.

Disconnect, return to character select (`5037`), leave square (`5032`) and
channel changes also announce `5039` to old layer viewers. Removal checks that
the departing session owns the world registration. After `5037`, a new `5028`
chooses a channel and leaves the character list off-world until selection.

### Town party invitation notice (Cristian, 2026-11-18, static + headless)

The `5051` client handler requires SquarePlay and sends the payload
. The previous two-ID/name payload stopped before the fields
required by this reader. The bool and two structs do not carry a struct tag.

Host summary a client routine reads i64 square UID, i64 character UID, u32,
J-wstring nickname, u8, u16, u8, two i64, 74 opaque bytes,
and bool. The UI assigns the first two values to `nSquareUID` and `nCharUID`
. The notice uses the registered square and
the inviter's character ID and nickname. Other host and room fields use the
defaults, including room UID zero for a town
invite. The server's internal party ID is not a room UID.

`5050` uses the result reader. No `5055`
or `5056` handler was found in the captured global table or the room-page
dispatcher. This is a bounded search. The existing headless
fixtures for those replies do not establish live client behavior.

Evidence is in ignored `research/dungeon-invite-*.c` and x86 instructions
from the same local dump used for the `5014` analysis. The headless tests
check the full notice bytes and the multi-client party workflow. The in-game
dialog remains to be verified.

### Dungeon room join (Cristian, 2026-11-18, static analysis)

- `JAppPageGameRoom::JoinRoomREQ` sends `5003` when the
  room UID is positive. Writer writes the i64 room UID.
  Without a positive room UID, it sends `5054` with two i64 values. The caller
   identifies them as host square UID and host UID.
  The server accepts this form and the older host-only fixture, both with
  an optional four-byte prefix.
- The game-room dispatcher routes `5004`.
  A nonzero u32 result ends the reply. On success the handler reads untagged
  `jRoomInfo` (shared with `5002`), i64 host UID, a `0x10`
  `vecNetChar`, six-byte relay address, `bFreeItemObtain`, and
  `bIsAllCharSameRate`. The diagnostic string names the fields.
- `vecNetChar` is read
  → a client routine. Each record begins with the client routine character details
  used by `2007`, followed by i64, 20 raw bytes, i64,
  eight bytes, u32, and struct (two groups of
  six 16-bit fields followed by u32). The `0x1E` checks consume no wire byte.
  The handler looks up its own UID in the list.
- Local evidence is in ignored `research/dungeon-5003-sender.c`,
  `research/dungeon-5004-reader.c`, and `research/dungeon-5004-member.c`.
  Successful room entry still needs the meanings of the nested member fields, room
  membership, and relay routing.

A normal invite from a room member leaves a pending join request available
for the host. The host's later 5049 acceptance still completes the original
5047 request (headless).

### Dungeon room host handover (2026-11-26, static analysis + headless)

- `JAppPageGameRoom::ChangeHostREQ` sends `5021` only while
  `m_bExistRoom` (+0xAC) is set; the body is one i64 new host UID (writer
  a client routine). The server accepts it with or without the request header word.
- The game-room dispatcher routes `5022`: u32 result; a nonzero
  result shows its text and stops. Otherwise it reads i64
  `nChangeNewHostUID`, stores it as the room host and announces the
  member's name. The server sends it to every member, and also when the host leaves.
- jNetChar tail (`RoomMember`): `+0x217` is the VIP block read
  (`DateTime6` start, `DateTime6` end, i32 grade), the same layout `2711`
  stores. `SetUser_InParty/InArena/InSiege` copy `+0x207` (i64) to
  `JNetUser +0x100` and `+0x233` (u32) to a protected value at `JNetUser +0x90`
. Their meanings, and those of `+0x1EB`, `+0x1F3`
  and `+0x20F`, remain open.

### Party stress revenue multiplier (2026-11-29)

The native member-joined handler reads the float at
`RoomMember.character +0x1C5` and formats `CN_DEV_001`
when the factor is below 1.0. Zero had advertised a 0% rate for unstressed
players. The emulator applies no stress revenue reduction, so it sends 1.0.

### Arena Ready update (2026-11-29)

The success branch of the `5183` handler looks up the
player by character UID, writes the Ready flag at player
`+0x2B8` and refreshes the room view. Sending that update to the other
current room members keeps their view synchronized. An unattached session
gets a result-only failure. Verified with headless room participants.

### 5014 scalars and RoomMemberInfo stress (2026-11-26, static analysis + headless)

- The 5014 u16 and u32 are read into `[esp+0x54]` and
  `[esp+0x58]`. The u16 is the player count: A client routine compares it with 1 and
  plays `Loading_Single.mp3` or `Loading_Party.mp3`. The u32 goes to
  `AppPage(9)+0xB8`; `JAppStateGamePlay::vf04` copies it to `+0x174`, and the 5050
  pickup handler adds it to a value passed to the CRT seed/random
  imports, so it is a run random seed. A client routine writes a time value there otherwise.
- In state 8 the first map's nested records go for every peer
  except the local UID; the assertion `pr2.first == pr2.second` ties each nested key
  to the record's skill index. The second map's value reader chain ends in
  a client routine, the `PetInfo` record.
- `RoomMemberInfo`: the party row filler with the
  stress gauge and the member. Max stress is property `0x67`, plus `0x68` when
  a client routine holds, plus `0x69` when `+0x10 & 2`, plus a bonus when the `+0x8E`
  bool is set. `+0x31` (i16) is the current stress (gauge `stress/max`); at or above
  the max the row text turns grey and `UI_2356` is shown.

### Dungeon start collection readers (Cristian, 2026-11-18, static analysis)

The three outer maps and the trailing vector use these reader chains:

| Field | Client readers | Observed structure or use |
| --- | --- | --- |
| First `0x17` map | — | Each pair starts with `0x0F`, then a 64-bit key and a nested `0x17` map. In state 8 the key selects a peer and the client applies the nested skill records to peers other than itself. |
| Second `0x17` map | — | `0x0F` pair, 64-bit key, structure. The `0x1E` check consumes no wire byte. The value's role remains open. |
| Third `0x17` map | — | `0x0F` pair, 64-bit key, nested `0x10` vector. In state 8 the key selects a peer and the vector is passed. |
| Final `0x10` vector | — | Standard `Item` records. The handler applies them to the local inventory. The `0x1E` check consumes no wire byte. |

The second map's value starts with an array reader (maximum two
elements), followed by i64, u32, u8, u32, u16, J-wstring, a `0x10` vector
, bool, and u16. The field meanings still need confirmation.

A client routine reads the result first and skips the success fields when it is
nonzero. The emulator sends result 12 (`JERI_INVALID_STATE`) for an empty or malformed 5013 map code.
Valid single-player replies retain the existing map code and empty collections.
The headless test checks both replies. Live verification of the error remains open.

Evidence comes from Ghidra 12.2 focused decompilation and x86 instructions in
`research/session.bin`. The derived PE hashes to
`f5defbc15c68a3c90641b1f02a200a7f3ae64d7e866248db4dd83a3d1f9a3e88`.
The dumps and generated output remain under ignored `research/`.

### Dungeon layer, warflag, monster kill, and drop schemas (2026-11-16; static + headless)

1. **5095 eERC_CHANGE_DUNGEON_LAYER_NOT:**
   Sent by JAppStateGamePlay::Initialize (.c:10234).
   Payload: i32 0x7FFFFFFF + i64 layer_net_id.
   layer_net_id encodes (jhash(map_code) << 32) | layer_id.
   For Lucid Forest Entrance (Act1_G1_A10), jhash('Act1_G1_A10') = 0x32ADCD46, layer is 4.
   The observed payload ffffff7f 04000000 46cdad32 is exactly this.

2. **2422 eEGS_ACTIVE_WARFLAG_REQ:**
   Sent with active war flag id (i32 0x7FFFFFFF + u32 war_flag_id).
   Observed value 31 (0x1F). No client-side ACK handler is registered in handler_map.txt.

3. **2358 eEGS_GUIDE_BEGINNER_UPDATE_REQ:**
   JUserClient::GuideBeginnerListUpdateREQ: i32 0x7FFFFFFF + vector (tag 0x10) of u32 guide IDs.

4. **5063 eERC_MONSTER_DEAD_REQ:**
   JUserClient::MonsterDeadREQ: i32 0x7FFFFFFF + u32 monster_id + u32 param.

5. **5064 eERC_DROP_ITEM_NOT:**
   JUserClient::On_eERC_DROP_ITEM_NOT: u32 source_id + vector (tag 0x10) of 26-byte item drop structs
   (tag 0x1E, u32 drop_uid, u32 item_id, u16 count, u16 drop_type, tag 0x13, 3x float coordinates, u16 flags).

6. **Bag cell display:**
   In the 2007 bag vector:
   - bag_id: must have high dword < 0x80000000 (positive int64) to be considered active.
   - code: item hash from DictItem (jhash('Ibaga0004')); must not be -1.
   - +0x28 (b28): item category tab filter (0 matches any item type). Setting 0xFF prevented matching.
   - +0x29 (b29): cell capacity (BagSize = 5 for Ibaga0004). Setting 0 displayed zero cells.
   - +0x2A (w2a): UI bag slot index (0..4). UI slot 0 is 0.

The server checks pickup capacity against each recipient's existing stacks.
A full bag can accept a compatible drop, including when choosing between
party members in random looting mode. Stack merging is covered headless.

### Death, revive and rebirth coins (2026-11-16; static + headless)

- 5093 request (no prefix): `u64 own_uid, bool bDie, u32, u32, u32`.
- 5094 ack: `u32 result, i64 char_uid, i64 other, bool bDie, u32, u32, u32, u16`, plus `u16 rebirth_coins` only when `bDie == 0`
  and `char_uid` is the player's own UID. When `bDie` is set and the UID is the player's own, the handler opens the revive page 0x6B.
- 2448 request: `i32 prefix, bool pcbang`. Sent only while player `+0x7E < 3` and `+0x7C < 3`.
- 2449 ack: `u32 result, u16 -> player +0x7E, u32` (page 0x12). Character selection refreshes the same daily free-coin counter before sending it. Already owned coins are preserved.
- 2286 not: `u32 result, u16 -> player +0x7C` (owned coins; a gain shows UI_2653).
- 2007 details `+0x59`/`+0x5B` initialise player `+0x7C`/`+0x7E`.

### Inventory bulk-sale preference

The client sends a bag UID and boolean in 2592 (event construction at
A client routine). The server persists the preference and replies on 2593 with
the bag UID and boolean read by the inventory handler.
Both flag values pass headless tests.

### Premium inventory transfer durability

The transfer from Premium inventory (2394) commits the account product list
and character bag in one SQLite transaction. A storage error rolls back both
views so the client can retry. The headless test simulates an account write
failure after the bag write and verifies both state and retry.

### Item durability and reserved container 2 (2026-11-16; static)

Item base field names come: `+0` Amount, `+2` UpgStep, `+4` Quality, `+6` RCHold, `+7` Durability (f32).
If durability is <= 0 while the prop's max (`+0xBE`) is > 0, the item is broken, and a client routine leaves it out of the stat sum.
A client routine ignores items whose container is 2, so bag ids must avoid 2 (as well as 1, which is the equipment).

### ACK result codes and client error texts (saita machine, 2026-11-19; static + live)

A nonzero `result` in 2039, 2043, 2045
 and 5068 is passed.
A client routine looks the code up in the std::map
(code → `JERI_*` key, filled, inserts up to
A client routine) and the key is resolved through
`Data/Localization_ST/error_st.dat` (UTF-16, `key<TAB>text`) and shown as
system message type `0xD`. Unknown codes show `Invalid value.`.

- `assets/result_codes.tsv` lists all 497 codes (-2..494, no gaps), with
  English text for 154. Regenerate with `tools/codegen/extract_result_codes.py`.
- Code 1 is `JERI_NO_EXIST_CHAR` ("Unavailable character."). The server had
  sent 1 as a generic failure. Live: a full bag on 2038 showed that text.
- Checks: 206 (`0xCE`) = `JERI_ROUTER_00` "cannot find this character.", and
  421 (`0x1A5`) = `JERI_FRIEND_BLOCK_00` "Currently blocked.", matching
  meanings already used for 2140/2222.
- Inventory: 62 `JERI_INVEN_00` no space for a bag, 63 `JERI_INVEN_01` item
  not found, 67 `JERI_INVEN_05` "Not enough space in inventory.". The server
  now sends 67 for a full bag (2039, 5068) and 63 for a missing item (2039,
  2043). Constants: `src/darkblood/games/network/results.py`.
- 2037 and 2070 do not
  directly. Their failure codes are unchanged and not verified.
- Error-message display for the new codes is not live-verified yet.

## 6. Instrumentation and continuation addresses

| Address / slot | Role |
| --- | --- |
| A client routine / slot | OnJoinServerComplete (shim traces it and dumps the handler map) |
| A client routine / slot | OnReceiveUserMessage |
| — | Application-event dispatcher; A client routine handler lookup |
| — | `JUserClient::SendREQ`; vtable `+0xC8` → a client routine |
| — | Send options; `[ctx+0x1C]` encryption mode; A client routine = no session key |
| — | Main loop / frame tick (Sleep frame limiter) |
| — | Startup: waits 5020, sends 2402, waits 2403 |
| — | Title-scene login-result handling (results 0, 9, 0xB, 0x1EA) |

All patches and addresses are specific to the analysed hash.

## Town duel dialogs (2026-11-29)

**Static:** success in `5101` handler formats `GAME_058` at
A client routine (“[%s] has asked you for a duel.”). The payload describes
the challenger and goes to the challenged player. Success in `5113` at
A client routine formats `ERROR_015` with the refusing player's name, so that
message goes to the challenger. Both require online players in the same town
layer in the emulator. Invalid targets return a correlated failure.

**Refusal evidence:** native recipients returned `5112` within one frame
after receiving the earlier `5101`. A client routine checks the alarm UID with
A client routine. A failed town lookup,
which sends the refusal. Duel dialogs now carry raw
character IDs. The request reader reads level before job. The countdown
and shared combat still require a native check and session field recovery.

## Local serializer correction (2026-11-16)

Ghidra 12.2 analysis of a mapped image from the matching client confirms that
A client routine returns success without consuming bytes for tags outside
`0x0F..0x1A`. In particular, struct tag `0x1E` must not be emitted in
`Character.encode_world_details` or `SelectCharacterAck.encode`. Explicit
struct tags shifted subsequent fields in the previous serializers. Container
tags remain present. Static output is retained locally in
`research/select-fields.c` and `research/select-character.c`.

Local live validation reached character selection (2008/2009), but Enter did
not emit request 2006 during that run. Acceptance of the corrected 2007 and
world entry remain unverified on this machine.

Depot rentals granted by `2461` or the GM command store an absolute expiry. The character selection reply derives remaining rental time from that deadline.

### World-details trailer correction (local live verification)

The end consumes `bool +1C9`, `u8 +1CA`,
`u16 +1CB`, `bool +1CD`, `bool +1CE`, then a J-wstring. The serializer
previously omitted the u8. After adding it, a local 2006/2007 exchange
reached return site with reader success byte 1 and cursor
`0x15D` (349), matching the 10-byte record prefix plus 339-byte
world-details payload for the local Tester character. This verifies the
world-details substructure, not the complete 2007 record or world entry.
The client still stays at character selection; remaining fields of reader
A client routine need tracing. Local diagnostics: `research/raw-read.c`,
`research/select-fields.c`, and the latest client hook log (not published).

### Selection defaults and mailbox continuation (local pass)

Complete 2007 parsing was observed
with AL=1; execution reached success-path site. The prior
selection failure therefore occurred after parsing. Assembly at
A client routine and constructor identify world
details offsets +A6/+AA as signed lookup inputs initialized to -1. Sending
zero invokes a client routine; absence of a matching entry takes the failure
branch. Preserve the client defaults `0xFFFFFFFF` for the empty state.
Their domain meaning is not yet established.

With those defaults the local client emitted 2219
`eEGS_POST_REQUEST_LIST_REQ` (body `ffffff7f00`). ACK 2220 handler
A client routine reads u32 result, two 0x17 maps, u32 count, bool notification.
The server now encodes an empty mailbox and echoes correlation. This ACK
was checked structurally, but has not yet been accepted in a live client
test. The observed client run exited with access violation C0000005 at
8EC5997B after requesting 2219; this does not establish a cause or a stable
code address. The mapped crash image and hook log remain local. World
entry remains unverified on this machine.

### Canonical 2007 result prefix (local pass)

Unlike handlers that, handler 2007 calls it with 1,
which resets the shared body cursor to zero after peeking the result.
Reader then consumes the same leading u32. Do not emit a
second result/field-zero word. The canonical success body starts with
`00 00 00 00 80 80` (result and two empty fixed-array counts). The
previous duplicate word was accidentally tolerated as an overlong zero
J-varuint. Local Tester ACK length is now 636 bytes; other names vary.
The updated body was sent in a live selection exchange, followed by
request 2219 and reply 2220. World entry is still not verified.

A later diagnostic reached `JUserClient::Shutdown` from
return site, after mailbox handling.
The SteamUser slot-16 stub was called with argument 0 and no new exception
was logged. This is an application shutdown path, not proof that mailbox
parsing failed. The next investigation should identify the UI/error event
that invokes a client routine and capture the shutdown message. Static outputs
are local `research/event-result.c` and `research/dispatch-failure.c`.

## 5. Square Relay Architecture & Relay PIDL

Upon character selection (2006/2007), the client attempts to establish a P2P/relay
connection (`JP2PClient::Connect`).
If unconfigured, this triggers ProudNet error 14 ("Unknown Internet address").

### Square Relay Announcement (Opcode 5134)
- **Opcode**: `5134` (`eERC_SQUARE_CHANGE_RELAY_ADDRESS_NOT`)
- **Handler**: A client routine -> Reader
- **Format**: 6 raw bytes: 4-byte IPv4 in network byte order (`127.0.0.1`) + 2-byte little-endian port (`9401`).
- The emulator announces `127.0.0.1:9401` immediately following opcode `5029` (`eERC_JOIN_SQUARE_ACK`).

### Relay PIDL Protocol (Port 9401)
The relay service uses game-defined ProudNet RMI messages rather than standard JEvents:
- **JoinGroup (RMI 1001)**: Client → Server.
  `u32` group type, two `i64` group identifiers, and a trailing
  `i64` character UID. `LeaveGroup` (1002) uses the same
  layout. Live town captures matched the last field to the selected character
  UID on both accounts. The group identifiers were the square and layer UIDs.
  Initial joins sometimes send square UID `-1`, resolved against the game-world
  channel or the default channel when the registration is unavailable.
- **JoinGroupACK (RMI 3001)**: Server → Client.
  - Prefix: ProudNet message type `0x01` + `u16` RMI ID (`3001`).
  - Body: `u32` group HostID + ProudNet scalar byte length + JSerBuffer vector (`0x10`) of member entries (`u64` character UID + `u32` HostID). The pair check consumes no byte.
- **Peer departure (`0xF61E`)**: Two consecutive 32-bit HostIDs, member then
  group. ProudS2C dispatch entry calls vtable slot `+0x30` at
  a client routine, which resolves. That routine looks up the first
  value as the remote peer and the second as the group.

The relay keeps a roster per `(group type, first identifier, second identifier)`
and forwards reliable peer frames only within the sender's current group.
Switching groups or disconnecting tells the previous group that a peer left.
A `LeaveGroup` must match both the current group key and character UID.
A join with a different character UID removes the earlier membership before
announcing the replacement. A three-connection headless test covers these
transitions and relay isolation.

The two live relay clients exchange matching `0x32`/ `0x33` control payloads
inside `0x15` / `0x19` reliable relay envelopes. In the disassembly, the
client send path through vtable slot `+0x30` after encryption and
returns its send status. Receipt of control messages
establishes reliable peer transport.

With 512-bit Fast keys, both live clients emitted reliable `0x26` mode-2
envelopes via `0x15` and unreliable `0x27` mode-2 envelopes via `0x16`.
The latter decode to a type-2 user message starting with game P2P event
`0x53`. The local decoder verified the Fast CRC on both senders.

- C → S `0x16`: `u8 priority, scalar unique ID, scalar destination count,
  i32 destination HostIDs[count], blob(message)`.
- S → C `0x1A`: `i32 sender HostID, blob(message)`.
  The blob holds one unframed ProudNet message. The client resolves the
  peer using the sender HostID and dispatches the blob.
  The relay preserves the message and forwards only within the current group.
  Two live clients reached the dispatch, passed the Fast
  CRC check, and displayed each other's movement.

The unreliable `0x53` bundle carries the town position revision `0x4D`.
The stock client passes a recipient budget and clamps
each peer's revision rate to one per 2000 ms. The
loopback shim replaces that throttle with 100 ms.

The final `i64` of each 5027 player entry (reader destination `+0x41`)
contains the server key in bits 54–58. A client routine copies it to the
peer's `+0x100`, and the overhead name renderer extracts it via
A client routine. With key 0 the local server list lookup falls back to
`GAME_434` (“Other server”). The emulator sends the same key as 2403.

## 6. Town & Tutorial Flow (Decompiled & Implemented)

Following character selection and relay attachment, the client interacts with tutorial and town systems:

| Request Opcode | Handler | Response Opcode | Binary Layout & Behavior |
| --- | --- | --- | --- |
| `2131` (`eEGS_FRIEND_LIST_REQUEST_REQ`) | — | `2132` (`eEGS_FRIEND_LIST_REQUEST_ACK`) | `u32 result` (0) + tag `0x17` map (`\x17\x00` empty map) |
| `2569` | — | `2570` | `u32 result` (0) + tag `0x17` map (`\x17\x00` empty map) |
| `2082` (`eEGS_CLEAR_TUTORIAL_REQ`) | — | `2083` (`eEGS_CLEAR_TUTORIAL_ACK`) | `u32 result` (0) + tag `0x10` Item vector applied (empty = `10 80`). The client then enters town without a new 2007, so the server sends the whole inventory (worn gear included) plus the rewards. A client routine is a state **getter** (JAppStateTutorial), not a transition; its method sends 2084, sets SquarePlay `+0x75` and fades into `g_jAS_Tutorial:On_Tutorial_FadeOut` → `ChangeState(eAS_SquarePlay)`. See §7. |
| `2346` (`eEGS_TUTORIAL_QUEST_START_REQ`) | TalkBox a client routine | `2347` + `2074` | Request: J-wstring tag + u32 quest id. 2347 is `u32 result` only. The server also sends 2074 to add the quest to the client's active list (hypothesis; see STATUS). |
| `2390` (`eEGS_ROULETTE_MANAGER_INFO_REQ`) | — | `2391` (`eEGS_ROULETTE_MANAGER_INFO_ACK`) | `u32 result` (0) + untagged 21 zero bytes |
| `2353` (`eEGS_TUTORIAL_MONSTER_DEAD_NOT`) | Sender | None | Notification sent on tutorial mob defeat |
| `2352` (`eEGS_IP_ADDRESS_NOT`) | Sender `0x00930` | None | Notification broadcasting client network IP |

All responses are modeled as Python dataclasses in `src/darkblood/games/network/messages.py` and validated by automated end-to-end tests in `tests/test_headless_flow.py`.

## Protocol map tooling (2026-11-16, saitatter machine)

- `assets/opcodes.tsv`: 1,458 names with no gaps in any block, from the
  client's name map (`tools/codegen/extract_opcodes.py`). Earlier
  extractions missed every opcode containing a `0x0A` byte (e.g. 2594/2595
  `eEGS_HTTPNOTICE_CHECK_REQ/ACK`, 2712/2713 Steam billing) and 2007.
- `assets/opcode_pairs.tsv`: the client's own request→response map
  a client routine (491 pairs). Cross pairs are real: cheat requests answer with
  the normal ACK, and every regional authenticate request (Steam 5386, CYOU,
  WAYI, ...) answers with 5020.
- `assets/opcode_flags.tsv`: map, values 0/16/17/33/41/64/129;
  meaning not recovered.
- `tools/reverse/opcode_xrefs.py` → `research/opcode_xrefs.tsv`: per opcode, client
  senders (push + event constructor), switch
  dispatchers, and registered handlers (` registrations plus
  the runtime map). 620 of 910 ACK/NOT opcodes have a receiver.
- `tools/codegen/extract_schemas.py` → `research/schemas.txt`: draft read schemas for
  298 registered handlers and 37 dispatcher cases, from the JSerBuffer reader
  calls (type codes 0..10 = i8,u8,i16,u16,i32,u32,i64,u64,f32,f64,bool;
  `0x0B` wstring, `0x0C` string, `0x1B` varint, `0x0E` raw bytes). Validated on
  5046: it reproduces the hand-recovered schema and adds the `vecTargetState`
  element `{i32, bool, bool}`. Tag `0x1E` is implicit on the wire. Loops and
  branches are flattened; confirm before use.

Implemented from these drafts (headless-tested): 5124 → 5125
`eERC_GTARGET_LIST_ACK` (result + empty vector of `{i32,bool,bool}`), 2369 →
2370 `eEGS_BILLING_GET_CURRENT_CASH_ACK` (result + 12 raw bytes, zero).

A stacked Type 58 booster request (`2038`) rolls one card reward for each pack
opened. The card entries arrive together in `2603`.

### Store, Skills & Social Opcodes (2026-11-16)

- `2032 eEGS_CHANGE_BAG_NAME_REQ` -> `2033 eEGS_CHANGE_BAG_NAME_ACK`: `bag_uid: i64, name: wstring` -> `result: i32, bag_uid: i64, name: wstring`. The saved name is in the bag entry of `2007`.
- `2117 eEGS_UPDATE_SKILL_LOCKED_REQ` (.c:1390`) -> `2118 eEGS_UPDATE_SKILL_LOCKED_ACK`: `skill_index: i16, locked: bool` -> `result: i32, skill_index: i16, locked: bool`.
- `2145 eEGS_DURABILITY_REPAIR_REQ` (.c:2123`) -> `2146 eEGS_DURABILITY_REPAIR_ACK`: tag 0x17 map -> `result: i32, b'\x17\x80' (empty map), remain_gold: i64`. An unaffordable repair returns `NOT_ENOUGH_AR` (`168`) and leaves the item unchanged. Repair by kit (`2154`) leaves durability unchanged if the selected kit is gone.
- `2115 eEGS_ITEM_UPGRADE_REQ` (.c:296`) -> `2116 eEGS_ITEM_UPGRADE_ACK`: `target: i64, catalyst: i64, protect: i64` -> `result: i32` (1 rejection).
- `2086 eEGS_BUY_LIFE_WATER_REQ` (.c:11036`) -> `2087 eEGS_BUY_LIFE_WATER_ACK`: `flag: bool` -> `result: i32, flag: bool, remain_currency: i64`. An unaffordable purchase returns `NOT_ENOUGH_AR` and keeps the penalty active.
- `2128 eEGS_USE_SPEAKER_ITEM_REQ` (.c:1992`) -> `2129 eEGS_USE_SPEAKER_ITEM_ACK`: `speaker_uid: i64, message: wstring, target_uid: i64` -> `result: i32, speaker_uid: i64, b'\x10\x80'`.
- Guild founding. NPC Alonzo's TryCreateGuild shows the requirement page when
  a client routine returns any bit: `0x01` party of 4 on one server, `0x02` party leader, `0x04` leader
  AR >= DemandMoney (1,000,000, `guild.lua` level 1), `0x08` every member level >= 20, `0x10` a
  member's player `+0x210` guild UID is not -1. `+0x210` comes from character details `+0x24`
  or 2157 jGuild; it must be -1 for a guildless character.
- `5121 eERC_GUILD_CREATE_PROPOSAL_REQ` (`JUserClient::CreateGuildREQ`): `guild_name: wstring`.
  A refusal answers `5122 eERC_GUILD_CREATE_PROPOSAL_ACK` with a JERI code; 5122 with
  result 0 only logs "Never get here~!". Success answers `2151 eEGS_GUILD_CREATE_ACK` (a client routine:
  `result: i32, nNewGuildUID: i64, strGuildName: wstring, nCurAr: i64` -> player `+0x70`) to the founder,
  `5123 eERC_GUILD_CREATE_COMPLETE_NOT` (a client routine: `nNewGuildUID: i64, strGuildName: wstring`,
  prints GAME_262) to the other members, then 2157 jGuild and 2158 roster to all. 2151 drops the UID;
  2157 sets player `+0x210`, the name and guild level (`+0x29`); guild state must be 1
  or the leader UID is cleared. The server resends guild info, roster and history
  after each town load (5124).
- The roster reader copies GuildMember `+0x6C` to row `+0x08`.
  a client routine displays Offline for `-1` or an unsuccessful lookup in
  a client routine. The latter compares the complete UID against the channel list
  populated by `2022`. The emulator advertises channel key 1.
- GuildInfo `+0x43` maps to JGuildManager `+0x78`.
  a client routine formats it as AR for Funds. `2180` and `2182` update only
  the player's AR at `+0x70`. The server sends refreshed `2157` to members.
- `2159` uses the vector reader and element reader
  a client routine. The UI formatter a client routine recognizes grade change
  (0), join (1), leave (2), deposit (4), withdrawal (5), founding (9)
  and expulsion (11). For bank events the `+0x12` field is the AR amount.
  The grade event reads the old and new grades at `+0x12` and `+0x1A`.
  The emulator stores the latest 100 events and sends incremental notices.
  An existing guild's founding row comes from its stored founder and date.
- `2150 eEGS_GUILD_CREATE_REQ` (no client sender recovered) is kept as a solo, free founding answered by 2151.
- Guild grades: 4 master, 3 assistant master (one), 2 leader (LeaderMemberMax), 1 member (inferred).
  `2164` carries a vector of member IDs. The server checks the master's
  authority and grade slots, saves the change and broadcasts `2158`.
- `2121 eEGS_CONTRACT_UPDATE_REQ` -> `2122 eEGS_CONTRACT_UPDATE_ACK`: `contract_id: i32` -> `result: i32, contract_id: i32`.
- `2143 eEGS_DURABILITY_CHANGE_REQ` (.c:2049`) -> `2144 eEGS_DURABILITY_CHANGE_ACK`: tag 0x17 map -> `result: i32, b'\x10\x80'`.
- `2133 eEGS_FRIEND_LIST_UPDATE_REQ` (.c:1735`) -> `2134 eEGS_FRIEND_LIST_UPDATE_ACK`: `friend_uid: i64, memo: wstring` -> `result: i32, friend_uid: i64, memo: wstring`.
- `2155 eEGS_GUILD_PERSON_JOIN_REQ` (.c:2837`) -> `2156 eEGS_GUILD_PERSON_JOIN_ACK`: `guild_uid: i64` -> `result: i32` (0).
- `2160 eEGS_GUILD_INVITE_REQ` -> `2161 eEGS_GUILD_INVITE_ACK`: `target: wstring` -> `result: i32` (0).
- `2162 eEGS_GUILD_PERSON_LEAVE_REQ` (.c:2761`) -> `2163 eEGS_GUILD_PERSON_LEAVE_ACK`: empty -> `result: i32` (0).
- `2048 eEGS_CHANGE_BAG_PROPERTY_REQ` (.c:676`) -> `2049 eEGS_CHANGE_BAG_PROPERTY_ACK`:
  `nBagUID: i64, ucProperty: u8` -> `result: i32, nBagUID: i64, ucProperty: u8`. Updates bag tab filter `+0x28`.
- `2053 eEGS_MODIFY_SKILL_SPEECH_REQ` (.c:9674`) -> `2054 eEGS_MODIFY_SKILL_SPEECH_ACK`:
  `sKindNameIndex: u16, speech: wstring` -> `result: i32, sKindNameIndex: u16, speech: wstring`. Sets shout text for skill invocation.
- `2055 eEGS_DELETE_SKILL_SPEECH_REQ` (.c:9708`) -> `2056 eEGS_DELETE_SKILL_SPEECH_ACK`:
  `sKindNameIndex: u16` -> `result: i32, sKindNameIndex: u16`. Clears shout text.
- `2067 eEGS_BUY_ITEM_REQ` (.c:10667`) -> `2068 eEGS_BUY_ITEM_ACK`:
  `store_id: i32, item_id: i32, count: u16` -> On success: `result: i32 (0), tag 0x1e store record (32 bytes), prefix: i32, gold: i64, tag 0x10 items vector, u32, u16, i64, u32`. Deducts gold, adds items to inventory, and saves player state.
  Unresolved item hashes receive a result-only error and leave the balance and inventory untouched (headless).
- `2069 eEGS_SELL_ITEM_REQ` (.c:10700`) -> `2070 eEGS_SELL_ITEM_ACK`:
  `npc_id: i32, item_uid: i64, count: i32` -> On success: `result: i32 (0), tag 0x10 items vector, gold: i64, tag 0x1e repurchase record (Item struct + i32 + i64), tag 0x13 map`. Removes item count, adds gold, and saves player state.
- `2590 eEGS_SELL_ITEM_ALL_REQ` -> `2591`: bulk sale in the emulator includes only positive-value items in explicitly enabled inventory bags. The reply carries the cleared cells, updated AR, new buyback entries and deleted UIDs. The client reads these fields. Headless tests verify the sale, unchanged items in the other containers and buyback. Live behavior is unverified.
- `2071 eEGS_REPURCHASE_ITEM_REQ` (.c:10735`) -> `2072 eEGS_REPURCHASE_ITEM_ACK`:
  `item_uid: i64` -> On success: `result: i32 (0), tag 0x10 items vector, gold: i64`.
  The returned equipment keeps the durability, upgrade step and quality it had when sold.
- `2179 eEGS_GUILD_MONEY_IN_REQ` (.c:3031`) -> `2180 eEGS_GUILD_MONEY_IN_ACK`:
  `amount: i64` -> `result: i32 (0), remain_gold: i64`. Deposits gold into guild bank and updates player gold.
- `2181 eEGS_GUILD_MONEY_OUT_REQ` (.c:3141`) -> `2182 eEGS_GUILD_MONEY_OUT_ACK`:
  `amount: i64` -> `result: i32 (0), remain_gold: i64`. Withdraws gold from guild bank and updates player gold.
- `2183 eEGS_GUILD_LEVEL_UP_REQ` (.c:3250`) -> `2184 eEGS_GUILD_LEVEL_UP_ACK`:
  empty / i32 prefix -> `result: i32 (0), new_level: i16`. Increments guild level.
- `2185 eEGS_GUILD_NOTICE_MODIFY_REQ` (.c:3278`) -> `2186 eEGS_GUILD_NOTICE_MODIFY_ACK`:
  `notice: wstring` -> `result: i32 (0)`. Sets guild notice.
- `2188 eEGS_GUILD_NOTICE_DELETE_REQ` (.c:3388`) -> `2189 eEGS_GUILD_NOTICE_DELETE_ACK`:
  empty / i32 prefix -> `result: i32 (0)`. Clears guild notice.
- `2314 GuildNameChangeReq` -> `2315 GuildNameChangeAck`: the server stores the new guild name in the selected character's guild data before acknowledging the change.
- `2214 eEGS_GUILD_ALL_SKILL_INIT_REQ` -> `2215 eEGS_GUILD_ALL_SKILL_INIT_ACK`:
  empty / i32 prefix -> `result: i32 (0), param: i32 (0)`. Resets guild skills.
- `5087 eERC_LEVEL_UP_NOT` & `5086 eERC_CHANGE_EXP_NOT`:
  Triggered when EXP overflows `UPExp` from `charstat.lua`. Emits level up (new_level, max_hp, max_mp) and 5086 exp details, granting 3 SP per level.
- `2139 eEGS_FRIEND_LIST_ADD_REQ` (.c:1595`) -> `2140 eEGS_FRIEND_LIST_ADD_ACK`:
  `char_name: wstring` -> `result: i32` (0xCE player offline / not found).
- `2310 CharNickChangeReq` -> `2311 CharNickChangeAck`: an occupied nickname returns `NICK_ALREADY_EXISTS` and preserves the current name.
- `2135 eEGS_FRIEND_LIST_DELETE_REQ` (.c:1824`) -> `2136 eEGS_FRIEND_LIST_DELETE_ACK`:
  `char_uid: i64` -> `result: i32, char_uid: i64`. Removing a friend clears the memo associated with that entry.
- `2221 eEGS_POST_SEND_REQ` -> `2222 eEGS_POST_SEND_ACK`:
  Sends mail: `result: i32 (0), items: tag 0x10 vector`.
- `2223 eEGS_POST_READ_REQ` -> `2224 eEGS_POST_READ_ACK`:
  `mail_uid: i64` -> `result: i32 (0), mail_uid: i64`.
- `2225 eEGS_POST_GET_APPEND_ITEM_REQ` -> `2226 eEGS_POST_GET_APPEND_ITEM_ACK`:
  `mail_uid: i64` -> `result: i32 (0), mail_uid: i64, gold: i64, items: tag 0x10 vector`.
- `2236 eEGS_POST_DELETE_REQ` -> `2237 eEGS_POST_DELETE_ACK`:
  `mail_uids: tag 0x10 vector` -> `result: i32 (0), mail_uids: tag 0x10 vector`.
- `5069 eERC_REQUEST_TRADE_REQ` -> `5070 eERC_REQUEST_TRADE_ACK`:
  `target_uid: i64` -> `result: i32, requester_uid: i64, requester_name: wstring, level: u8, job: u8`.
  On success the invitation goes to the recipient. A busy or missing player
  yields a result-only reply to the requester.
- `5071 eERC_ACCEPT_REQUEST_TRADE_REQ` -> `5072 eERC_ACCEPT_REQUEST_TRADE_ACK`:
  `source_uid: i64` -> `result: i32, source_uid: i64, target_uid: i64`. Both
  clients receive the success. A client routine compares the local raw UID
  and looks the partner up in the town character table.
- `5073 eERC_CANCEL_TRADE_REQ` -> `5074 eERC_CANCEL_TRADE_ACK`:
  empty -> `result: i32, items: vector<Item>, current_ar: i64`.
- `5075 eERC_INSERT_TRADE_ITEM_REQ` -> `5076 eERC_INSERT_TRADE_ITEM_ACK`:
  `item_uid: i64, slot: u16` -> `result: i32, items: vector<Item>`. The
  traded item uses container 3 in the diff, paired with an empty bag slot.
- `5077 eERC_DELETE_TRADE_ITEM_REQ` -> `5078 eERC_DELETE_TRADE_ITEM_ACK`:
  `item_uid: i64, destination_bag_id: i64` -> `result: i32, items: vector<Item>`.
- `5079 eERC_UPDATE_TRADE_AR_REQ` -> `5080 eERC_UPDATE_TRADE_AR_ACK`:
  `gold: i64` -> `result: i32, gold: i64, sender_uid: i64`.
- `5081 eERC_ACCEPT_TRADE_REQ` -> `5082 eERC_ACCEPT_TRADE_ACK`:
  empty -> `result: i32, char_uid: i64, both_locked: bool`, followed by the
  local confirmation UID when both are locked.
- `5083 eERC_FINALLY_ACCEPT_TRADE_REQ` -> `5084 eERC_FINALLY_ACCEPT_TRADE_ACK`:
  empty -> `result: i32`. Final success goes to both clients through
  `6010` with `result, vector<Item>, current_ar`.
  Both confirmations are required before inventory and AR commit.
- `5049 eERC_INVITE_REQ` -> `5050 eERC_INVITE_ACK`:
  `target_uid: i64` -> `result: i32 (0)`.
- `5054 eERC_ACCEPT_INVITE_REQ` -> `5055 eERC_ACCEPT_INVITE_ACK`:
  `host_square_uid: i64, host_uid: i64` -> `result: i32 (0)`.
  The host-only request remains supported for headless callers.
- `5015 eERC_CHANGE_TEAM_REQ` -> `5016 eERC_CHANGE_TEAM_ACK`:
  `team_id: i32` -> `result: i32 (0), team_id: i32`.
- `5040 eERC_CHAT_REQ` -> `5041 eERC_CHAT_ACK`:
  Tag `0x1E` chat struct (`channel: u8, sender: wstring, target: wstring, message: wstring`).
- A quest that grants an item on acceptance (`2073`) stays available when the bags are full. Retrying with space activates the quest and grants its item.
- Repeating an acknowledged quest completion (`2076`) leaves collection items acquired after the first turn-in in the bag.
- `2078 eEGS_QUEST_GIVEUP_REQ` -> `2079 eEGS_QUEST_GIVEUP_ACK`:
  observed request `J-wstring (timestamp text, meaning unknown), u32 quest_id` (same shape as 2073) -> `result: i32 (0)`, tag `0x10` i32 quest-id vector, 18-byte jInfo, tag `0x10` i32 vector, tag `0x10` item vector. Removes quest from active storage. The client looks each id up and drops the ack if it is unknown.
  2078 is owned by the quest handler. Stall open uses 2340. Verified live with a 42-byte timestamp and a subsequent 2073 accept for the abandoned quest.
- `2080 eEGS_QUEST_FAIL_REQ` -> `2081 eEGS_QUEST_FAIL_ACK`:
  The request shares the 2078 J-wstring prefix. Failure and discard (`2090` -> `2091`) return the quest ID vector and include `QuestSpecialInfo` action 3 when removing temporary promotion-trial skills.
- `2254 eEGS_MAGICENCHANT_ENCHANT_REQ` -> `2255 eEGS_MAGICENCHANT_ENCHANT_ACK`:
  `item_uid: i64, catalyst_uid: i64, scroll_uid: i64` -> `result: i32 (0), items: tag 0x10 vector, gold: i64`.
- `2256 eEGS_MAGICENCHANT_ERASE_OPTION_REQ` -> `2257 eEGS_MAGICENCHANT_ERASE_OPTION_ACK`:
  `item_uid: i64, enchant_id: i32` -> `result: i32 (0), items: tag 0x10 vector, gold: i64`.
- `2258 eEGS_MAGICENCHANT_EXPEND_SLOT_REQ` -> `2259 eEGS_MAGICENCHANT_EXPEND_SLOT_ACK`:
  `item_uid: i64, stone_uid: i64` -> `result: i32 (0), items: tag 0x10 vector`.
- **Item sockets** (named fields of the client's item loader): `+0x20 MagicSlotNum` (u16) is the
  number of magic enchant slots of equipment or gem sockets of a costume; the tooltip socket
  section and the enchant (equipment) and gem (costume, dict type `0x17`) pages only open when it is
  above 0, and expansion stops at 4 (`GAME_322`). `+0x22 MagicEnchantOpt` is a tag `0x10` vector of
  8-byte `{u32 enchant id hash, f32 value}`; `+0x53 AvatarZamID` a tag `0x10` vector of the inserted
  gems' item hashes; `+0x63 AvatarOpt`, `+0x67 LookItemID`. Costumes take `ZamSlotNum` from
  `dict/item_avatar.lua`; gems are `Cmag*` items (type 26) with costume-part flags (`Body_B` = belt);
  magic stones map `AdjValue` to a `MagicEnchantID` row (value range, insertion/removal price,
  equipment-part flags). Equipment defaults to 2 slots (tester screenshot; not in the client data).
- `2284 eEGS_RANDOM_ITEM_UPGRADE_REQ` -> `2285 eEGS_RANDOM_ITEM_UPGRADE_ACK`:
  `item_uid: i64, stone_uid: i64` -> `result: i32 (0), items: tag 0x10 vector`.
- `2672 eEGS_FIX_ITEM_UPGRADE_REQ` -> `2673 eEGS_FIX_ITEM_UPGRADE_ACK`:
  `item_uid: i64, stone_uid: i64` -> `result: i32 (0), items: tag 0x10 vector`.
- `5065 eERC_PICK_UP_ITEM_REQ` -> `5066 eERC_PICK_UP_ITEM_ACK` & `5068 eERC_PICK_UP_ITEM_RESULT_ACK`:
  `drop_uid: i64` -> `5066: result: i32 (0)` and `5068: result: i32 (0), picker_uid: i64` + Tag `0x1E` Item struct.
- `5114 eERC_GET_DROP_AR_NOT`:
  Emits monster gold drop pickup on screen: `result: i32 (0), gold: i32, drop_id: i32, picker_uid: i64`.
- `5118 eERC_FRIEND_MY_CONNECTION_NOT`:
  `char_uid: i64, is_online: bool, param1: i64, param2: i64`.
- `5119 eERC_FRIEND_MY_DISCONNECTION_NOT`:
  `char_uid: i64, notify: bool`.
- `5096 eERC_UPDATE_CHAR_INFO_NOT`:
  Tag `0x1E` Character Details struct + layer_net_id: real-time visual and stat synchronization.
- `2310 eEGS_CHAR_NICK_CHANGE_REQ` -> `2311 eEGS_CHAR_NICK_CHANGE_ACK`:
  `new_name: wstring, item_uid: i64` -> `result: i32 (0), items: tag 0x10 vector, new_name: wstring`.
- `2314 eEGS_GUILD_NAME_CHANGE_REQ` -> `2315 eEGS_GUILD_NAME_CHANGE_ACK`:
  `new_name: wstring, item_uid: i64` -> `result: i32 (0), items: tag 0x10 vector, new_name: wstring`.
- `2319 eEGS_KEYBOARD_SET_CUSTOM_KEY_REQ` -> `2320 eEGS_KEYBOARD_SET_CUSTOM_KEY_ACK`:
  `keys_blob: bytes` -> `result: i32 (0), keys_blob: wstring`.
- Spirit stones (`ISPR30R161..163`, `ISPR30R173..175`, Type 55) are used through 2038. After
  the 2039 ACK the server sends `2582 eEGS_CHANGE_MAINSPIRIT_NOT`:
  `nMainSpiritStoneItemID: i32` (item hash), stored at character `+0x134`; the client then
  prints UI_3139 "The main attribute has been set as %s attribute.". The server keeps it as
  `main_spirit_item`; where the login character data carries it is not recovered yet.
- `2338 eEGS_ITEM_SPIRIT_CHANGE_REQ` -> `2339 eEGS_ITEM_SPIRIT_CHANGE_ACK`:
  `item_uid: i64, spirit_item_uid: i64` -> `result: i32 (0), spirit_uid: i64, items: tag 0x10 vector`.
- `5351 eERC_REQUEST_TEACHING_REQ` -> `5352 eERC_REQUEST_TEACHING_ACK`:
  `target_uid: i64` -> `result: i32 (0), target_uid: i64, target_name: wstring`.
- `5353 eERC_ACCEPT_REQUEST_TEACHING_REQ` -> `5354 eERC_ACCEPT_REQUEST_TEACHING_ACK`:
  `mentor_uid: i64` -> `result: i32 (0), accepted: bool, mentor_uid: i64, mentor_name: wstring`.
- `5355 eERC_TEACHING_GET_INFO_NOT`:
  Teaching / mentoring status payload (Tag `0x1E` struct).
- `5344 eERC_TREASURE_START_NOT` & `5345 eERC_TREASURE_END_NOT`:
  Treasure instance round notifications.
- `5346 eERC_CITADEL_REWARD_NOT`:
  Citadel round settlement: `result: i32 (0), tag 0x17 map, tag 0x10 items vector`.
- `5362 eERC_GOLDGOBLIEN_APPEAR_NOT`:
  Gold goblin spawns in dungeon: `goblin_id: i32, tag 0x10 items vector`.
- `5363 eERC_GOLDGOBLIEN_ATTACK_REQ` -> `5364 eERC_GOLDGOBLIEN_ATTACK_ACK`:
  `goblin_id: i32, damage: i32` -> `result: i32 (0)`.
- `5365 eERC_GOLDGOBLIEN_DEAD_REQ` -> `5366 eERC_GOLDGOBLIEN_DEAD_ACK`:
  `goblin_id: i32` -> `result: i32 (0), goblin_id: i32, tag 0x10 items vector`.
- `5367 eERC_GOLDGOBLIEN_DISAPPEAR_NOT`:
  `goblin_id: i32`.
- `2335 eEGS_TITLE_CHANGE_REQ` -> `2336 eEGS_TITLE_CHANGE_ACK`:
  `title_id: i32` -> `result: i32 (0), title_id: i32`.
- `2327 eEGS_ACHIEVE_GET_LIST_REQ` -> `2328 eEGS_ACHIEVE_GET_LIST_ACK`:
  `result: i32`, struct {tag `0x17` map (0x0F, u32 division, i64 counter),
  tag `0x17` map (0x0F, u32 JHashString(AchieveID), entry: i32 id, bool, i32,
  time64), bool}, tag `0x10` vector of 13-byte completion blocks (a client routine:
  u32 achievement hash + 9 unrecovered bytes).
- `2444 eEGS_ACHIEVE_UPDATE_REQ`: tag `0x10` vector of u32 achievement hashes
  the client completed itself (hidden/group types) -> `2445` (u32 result). Not yet
  observed live.
- `2446 eEGS_ACHIEVE_DIV_UPDATE_REQ` -> `2447` (u32 result): tag `0x17` map (0x0F, u32 division,
  i64 per-run amount), sent after a dungeon run. Type 0 achievements (`achieve.lua`) complete when the
  summed (Accumulate 1) or best single (Accumulate 0) amount reaches GoalAmount.
- `2329 eEGS_ACHIEVE_CHANGE_NOT`:
  3x Tag `0x17` map: real-time achievement progress updates (not sent yet).
- `2330 eEGS_ACHIEVE_COMPLETE_NOT`:
  tag `0x10` vector entries (applied to the achievement page), tag `0x10` vector of
  13-byte completion blocks: the handler looks each first u32 up and prints the
  completion message. All 37 `LoadRewardInfo` rewards are titles (RewardType 0); granting them is not
  implemented (the owned-title list is not recovered; the 2007 vector holds i64 values).
- `2362 eEGS_AVATAR_ZAM_INSERT_REQ` -> `2363 eEGS_AVATAR_ZAM_INSERT_ACK`:
  `avatar_item_uid: i64, zam_item_uid: i64` -> `result: i32 (0), items: tag 0x10 vector`.
- `2364 eEGS_AVATAR_ZAM_ERASE_REQ` -> `2365 eEGS_AVATAR_ZAM_ERASE_ACK`:
  `avatar_item_uid: i64, zam_item_id: u32` -> `result: i32 (0), items: tag 0x10 vector`.
- `2348 eEGS_TAMEING_MONSTER_INSERT_REQ` -> `2349 eEGS_TAMEING_MONSTER_INSERT_ACK`:
  Tag `0x1E` monster struct -> `result: i32 (0), tag 0x10 vector`.
- `2350 eEGS_TAMEING_MONSTER_DELETE_REQ` -> `2351 eEGS_TAMEING_MONSTER_DELETE_ACK`:
  `monster_id: i32, slot: i32` -> `result: i32 (0), tag 0x10 vector, deleted_slot: i32`.
- `2280 eEGS_INIT_SKILL_NOT`:
  `result: i32 (0), sp: i32, tag 0x17 skill map`.
- `2283 eEGS_PROMOTION_NOT`:
  `result: i32 (0), new_class: u8, sp: i32, tag 0x17 skill map`.
- `2286 eEGS_REBIRTH_COIN_CHANGE_NOT`:
  `result: i32 (0), coins: i16`.
- `2709 eEGS_USE_ARENA_SP_ITEM_REQ` -> `2710 eEGS_USE_ARENA_SP_ITEM_ACK`:
  `item_uid: i64` -> `result: i32 (0), consumed_items: tag 0x10 vector, arena_sp: i32`.
- `5271 ArenaTeamJoinReq` -> `5272 ArenaTeamJoinAck`: joining the current team keeps its member count. Switching teams removes the player from the previous team's count.
- `5165 eERC_ARENA_BACK_TO_SQUARE_REQ` -> `5166 eERC_ARENA_BACK_TO_SQUARE_ACK`:
  empty -> `result: i32 (0)`.
- `5256 eERC_SECOND_PASS_CREATE_REQ` -> `5257 eERC_SECOND_PASS_CREATE_ACK`:
  raw PIN blob -> `result: i32 (0)`.
- `5258 eERC_SECOND_PASS_MODIFY_REQ` -> `5259 eERC_SECOND_PASS_MODIFY_ACK`:
  raw PIN blob -> `result: i32 (0)`.
- `5260 eERC_SECOND_PASS_AUTH_REQ` -> `5261 eERC_SECOND_PASS_AUTH_ACK`:
  raw PIN blob -> `result: i32 (0)`.
- `6011 eERT_REQUEST_CHAR_INFO_REQ` -> `6012 eERT_REQUEST_CHAR_INFO_ACK`:
  `char_uid: i64` -> `result: i32 (0), flag: bool, tag 0x1E summary, 2x tag 0x10 item vectors`. The equipment list contains worn items with their saved stats.
  The reply also builds its guild skill entries from the stored skill ID,
  learned level and use flag. The headless inspection test checks a saved skill.
- `6028 eERT_REQUEST_ITEM_INFO_REQ` -> `6029 eERT_REQUEST_ITEM_INFO_ACK`:
  `item_uid: i64` -> `result: i32 (0), item_uid: i64, tag 0x1E item struct`.
- `2250 eEGS_DIVIDE_ITEM_REQ` -> `2251 eEGS_DIVIDE_ITEM_ACK`:
  `source_item_uid: i64, dest_item_uid: i64, count: i32, slot: i16` -> `result: i32 (0), items: tag 0x10 vector`.
- `2111 eEGS_USE_LEARN_SKILL_ITEM_REQ` -> `2112 eEGS_USE_LEARN_SKILL_ITEM_ACK`:
  `item_uid: i64, skill_id: i16` -> `result: i32 (0), skill_id: i16, level: u8, item_code: i32, count: i32, items: tag 0x10 vector, sp: i32`.
- `2092 eEGS_INVENTORY_UPDATED_NOT`:
  Tag `0x10` deleted_items + Tag `0x10` added_items: live bag refresh.
- `2321 eEGS_ITEM_REMAIN_TIME_NOT`:
  `item_uid: i64, remain_seconds: i64`.
- `2322 eEGS_ITEM_DELETE_NOT`:
  `item_uid: i64`.
- `2179 eEGS_GUILD_MONEY_IN_REQ` -> `2180 eEGS_GUILD_MONEY_IN_ACK`:
  `amount: i64` -> `result: i32 (0), remain_gold: i64`.
- `2181 eEGS_GUILD_MONEY_OUT_REQ` -> `2182 eEGS_GUILD_MONEY_OUT_ACK`:
  `amount: i64` -> `result: i32 (0), remain_gold: i64`.
- `2157 eEGS_GUILD_INFO_NOT` & `2158 eEGS_GUILD_PERSON_LIST_NOT`:
  Guild summary (Tag `0x1E`) and guild roster (Tag `0x10`).
- `2164 eEGS_GUILD_PERSON_GRADE_MODIFY_REQ` -> `2165 eEGS_GUILD_PERSON_GRADE_MODIFY_ACK`:
  `member_uid: i64, new_grade: i16` -> `result: i32 (0), member_uid: i64, new_grade: i16`.
- `2183 eEGS_GUILD_LEVEL_UP_REQ` -> `2184 eEGS_GUILD_LEVEL_UP_ACK`:
  empty -> `result: i32 (0), new_level: i16`.
- `2185 eEGS_GUILD_NOTICE_MODIFY_REQ` -> `2186 eEGS_GUILD_NOTICE_MODIFY_ACK`:
  `notice: wstring` -> `result: i32 (0)`.
- `2205 eEGS_GUILD_SKILL_NOT`:
  `flag: bool, tag 0x10 vector`.
- Deposits into and withdrawals from another character's depot save both AR balances in one transaction.
- `2228 eEGS_DEPOT_SAVE_AR_REQ` -> `2229 eEGS_DEPOT_SAVE_AR_ACK`:
  `gold: i64` -> `result: i32 (0), tag 0x17 map, new_gold: i64`.
- `2230 eEGS_DEPOT_LOAD_AR_REQ` -> `2231 eEGS_DEPOT_LOAD_AR_ACK`:
  `gold: i64` -> `result: i32 (0), tag 0x17 map, new_gold: i64`.
- `2227 eEGS_POST_NEW_ARRIVAL_NOT`:
  empty -> HUD mail notification icon.
- `2234 eEGS_POST_RETURN_REQ` -> `2235 eEGS_POST_RETURN_ACK`:
  `mail_id: i64` -> `result: i32 (0), tag 0x10 vector`. The original sender receives unread mail attributed to the character who returned it.
- `2109 eEGS_INSERT_AP_NOT`:
  `current_ap: i32, total_ap: i32`.
- `2085 eEGS_CHANGE_DUNGEON_PENALTY_NOT`:
  `in_dungeon: bool, is_penalty: bool, penalty_level: i16, penalty_id: i32, duration: i32`.
- `2196 eEGS_RANDOMBOX_RESULT_ITEM_NOT`:
  `result: i32 (0), item_code: i32, count: i16, is_jackpot: bool`. The emulator now sends this after
  the `2037` inventory delta for successful `DictRandomBox` rolls; `is_jackpot` remains false until its
  client meaning is recovered. Live confirmation of the success UI is pending.

An arena room join (`5145`) returns `JOIN_FAIL_ROOM_FULL` if the advertised
capacity is occupied. Retrying after a member leaves can use the freed seat.

## 7. App states and tutorial exit (static, 2026-11-16, saitatter machine)

App-state enum (registered at as `eAS_* = %d`): 0 SelectChar,
1 Lobby, 2 GamePlay, 3 GameDuel, 4 SquarePlay, 5 MapTool, 6 CharTool, 7 Logo,
8 DungeonGate, 9 Tutorial (the table continues). State objects sit at
`JAppStateMgr+4+idx*8`; RTTI gives the vtables, e.g. `JAppStateTutorial`
A client routine and `JAppStateSquarePlay` a client routine.

`JAppStateMgr` (request, update) commits a requested
state only when the previous state's vtable slot `0x2C` (can leave) and the next
state's slot `0x30` (can enter) both return true. Otherwise, after 5000 ms it
logs `change state fail!, time over` and falls back, i.e. the
previous state (`+0x5CC`). **This is why "skip tutorial" restarted the
tutorial:** SquarePlay could not be entered, so the client returned to Tutorial.

`JAppStateSquarePlay` can-enter reads the player object
 `+0xF0`, u64 `nJoinLayerNetID`. `-1` fails. The
high dword must be a square key in `DictMap+0x3C`
, otherwise it shows "invalid layer netid" and fails. Squares come
from `DictMap:LoadSquare` in `Data/Dict/maplist.lua`; their
`SquareID` strings (`Act1`, `Act2`, `ArenaLobby`, `Act4`) are keyed with
JHashString: DJB2, seed 5381, `h = h*33 + (signed byte)` over the UTF-16LE bytes
. `jhash("Act1") = 0x5F98AFAE`.

A client routine copies the 2007 character details into the
player object. Fields relevant here:

| Details offset | Player offset | Meaning (evidence) |
| --- | --- | --- |
| `+0x5F` u64 | `+0xF0` | `nJoinLayerNetID`, checked by SquarePlay can-enter |
| `+0x9C` bool | `+0x80` | After selection a client routine runs `ChangeState(eAS_Tutorial)` when 0 and `ChangeState(eAS_SquarePlay)` otherwise |

The emulator previously sent 0 at `+0x5F`. It now sends
`jhash("Act1") << 32 | 1`; the low dword is a local default whose meaning is not
recovered.

Tutorial exit: `g_jAS_Tutorial:On_Tutorial_Exit` sends 2082
(i32 + bool, observed `ffffff7f 00`). 2083 leads to
`On_Tutorial_FadeOut` and `ChangeState(eAS_SquarePlay)`.

### 5045 → 5046 `eERC_BACK_TO_SQUARE_ACK`

Field names come from the handler's read-failure message:
`u32 result, u64 nJoinSquareUID, u64 nJoinLayerNetID, tag 0x10 vecTargetState
, bool bUseWaypoint, u64 iCurAr*`. Outside SquarePlay the handler
validates the layer like can-enter, stores it at player `+0xF0`, runs
`g_jAppStateMgr:ChangeState(eAS_SquarePlay)` when `JAppStateMgr+0x5C4 == -1`,
and reconnects the relay. Implemented as `BackToSquareAck`; `vecTargetState`
element layout is unknown and sent empty. The request body is not recovered.

Status: static reconstruction plus headless tests. A live run that confirms the
client enters SquarePlay after skip is still pending.

### Pet auto-feed and depot storage

The client restores a selected pet feed by finding its UID in the active bag
(2493 handler). The emulator pauses auto-feed when that stack
is moved to the depot. Returning the stack to an inventory bag makes it
available again. The headless energy test covers both transitions.

### Pet hatching

Hatching (2464) consumes one carried pet egg. If the egg was already used
or is unavailable, 2465 carries a missing-item result and leaves the pet
roster unchanged. The headless flow checks both hatching and retry.

### Player-stall equipment purchases

The purchased equipment inherits durability, upgrade step and quality
from the stall listing. The normal stack merge remains in place for
stackable goods. The headless stall test checks all three attributes.

### Monster Card deck release

The Monster Card deck release reply (`2614`) includes the stored card ID and
level with the equipped owner cleared. Releasing a card removes only that
card from its owner's character deck. The card stays in the account collection,
and the reply lists the requesting character's current deck.

### Marketplace equipment previews

Stall and broker replies include each advertised item's durability, upgrade
step and quality. The server uses the saved listing values so the buyer's
tooltip describes the actual equipment. Item bytes are checked headless.

### Broker price lookup

Opcode 2272 queries broker prices by item hash. Listing prices are indexed
by the same hash, allowing crafted and dropped equipment outside the NPC
store catalog to return populated price estimates (headless).

### Broker item placement

Broker purchases and cancellations require enough free bag cells for the
items being transferred. When there is insufficient space, the listing and
AR balances stay as they were.

## 6. Mailbox (Post) System Specification (Opcodes 2219 - 2237)

Binary layout reconstructed from client senders and dispatch handlers:
- A client routine: Opcode 2220 (`eEGS_POST_REQUEST_LIST_ACK`)
- A client routine: Opcode 2221 / 2222 (`eEGS_POST_SEND_REQ` / `ACK`)
- A client routine: Opcode 2223 / 2224 (`eEGS_POST_READ_REQ` / `ACK`)
- A client routine: Opcode 2225 / 2226 (`eEGS_POST_GET_APPEND_ITEM_REQ` / `ACK`)
- A client routine: Opcode 2227 (`eEGS_POST_NEW_ARRIVAL_NOT`)
- A client routine: Opcode 2234 / 2235 (`eEGS_POST_RETURN_REQ` / `ACK`)
- A client routine: Opcode 2236 / 2237 (`eEGS_POST_DELETE_REQ` / `ACK`)

System reward mail is nonreturnable. A legacy mail with a returnable flag
also stays in the inbox if its original sender has no character record.
The attachment remains claimable (headless).

### Mail Header & Payload Struct
Element tag `0x1E` preceding each mail record:
1. `i64 mail_uid` (+0)
2. `u8 post_type` (+8): `0` = normal player mail, `1` = system/admin notice, `2` = returned mail
3. `i64 sender_uid` (+9): character UID of sender
4. `bool is_read` (+0x11): read status flag
5. `bool has_item` (+0x12): attachment flag (items or gold present)
6. `bool can_return` (+0x13): return eligibility (returned mails set to false)
7. `i32 remain_days` (+0x14): remaining days until expiry (default 30)
8. `i64 gold` (+0x18): attached money / AR
9. `i64 send_time` (+0x20): unix timestamp of dispatch
10. `J-wstring sender_name` (+0x28): character name of sender
11. `J-wstring title` (+0x44): subject line
12. `J-wstring content` (+0x60): message body
13. `tag 0x10 vector<Item>` (+0x7C): attached items serialized via standard Item struct

### Post List Request & Ack (2219 → 2220)

The inbox preview and attachment claim reply include equipment durability,
upgrade level and quality.
- **Request 2219**: `i32 dummy` (observed `ffffff7f 00`).
- **Ack 2220**:
  - `u32 result` (0 = success)
  - `tag 0x17 map<i64, PostEntry>`: Inbox (received mails)
  - `tag 0x17 map<i64, PostEntry>`: Outbox (sent mails)
  - `u32 unread_count`: number of unread mails in inbox
  - `bool notify`: new mail indicator badge in UI

### Post Send Request & Ack (2221 → 2222)
- **Request 2221**:
  - `J-wstring recipient`: target character name
  - `J-wstring title`: subject line
  - `tag 0x10 vector<i64>`: UIDs of inventory items attached to the mail
  - `i64 gold`: attached AR
  - `i64 extra`: payment-on-delivery (COD) requested gold
  - `bool is_cod`: COD flag
- **Ack 2222**:
  - `i32 result` (0 = success, 0xCE = recipient not found / offline, 1 = insufficient funds)
  - `tag 0x10 vector<Item>`: updated inventory item states. Successful sends return an empty-cell record for each attached item so the sender's bag can clear both the icon and its slot.
  - `i64 remain_gold`: updated sender gold balance
  - `i16 daily_send_count`: sender's mails sent today
  - `i16 max_daily_send_count`: daily limit (default 30)

If an attachment is no longer present when mail is sent, 2222 reports
the missing item before committing any of the attachments or AR. This is
covered headless with a stale draft containing a second, valid attachment.

### Post Read Request & Ack (2223 → 2224)
- **Request 2223**: `i64 mail_uid`.
- **Ack 2224**: `i32 result, i64 mail_uid`. Marks mail as read in database.

### Post Claim Attachments (2225 → 2226)
- **Request 2225**: `i64 mail_uid`.
- **Ack 2226**:
  - `i32 result` (0 = success)
  - `i64 mail_uid`
  - `i64 gold`: claimed AR credited to player
  - `tag 0x10 vector<Item>`: claimed items added into player inventory bags. The item owner is set on the wire and omitted from the saved inventory record.
  Transfers attachments atomically, clears `gold = 0, items = [], has_item = 0` on the mail record.

For the AR-only claim (2248), SQLite commits the recipient's balance and
the inbox attachment in the same transaction. A failed balance write leaves
the attachment available for retry (headless).

### Post Return & Delete (2234 → 2235, 2236 → 2237)
- **Return 2234 / 2235**: `i64 mail_id` -> `i32 result, tag 0x10 vector<i64> returned_mail_uids`. Swaps recipient and sender, sets `post_type = 2`.
- **Delete 2236 / 2237**: `tag 0x10 vector<i64>` -> `i32 result, tag 0x10 vector<i64> deleted_mail_uids`. Marks mails as deleted.

---

## 7. Select Character Ack 2007 Full Field Layout

Decompiled directly (invoked by handler):
1. `u32 result`: peeked then reread at cursor 0.
2. `varuint (max 3)`: custom tag flags.
3. `varuint (max 10)`: custom tag flags.
4. `struct: Character World Details (stats, visuals, face, hair, body sliders, join layer netid).
5. `4 x i64 + 2 x u8`: scalar fields (experience counters, world flags).
6. `tag 0x17 map`: attribute modifiers map.
7. `tag 0x10 vector`: equipped and inventory bags (`0x2F` bytes each).
8. `tag 0x10 vector`: inventory items (Item struct).
9. `tag 0x10 vector`: quickslots (QuickSlot struct, 25 bytes).
10. `tag 0x10 vector`: secondary quickslots / keybind mappings.
11. `tag 0x17 map`: learned skills map (skill_id -> level, lock state, speech text).
12. `tag 0x17 map`: skill combos / chain triggers.
13. `tag 0x13 set`: skill category unlocks.
14. `tag 0x17 map`: passive abilities.
15. `i64 + 2 x i32`: current AP, total AP, combat rank.
16. `tag 0x17 map`: active quests map (ActiveQuest struct).
17. `tag 0x13 set`: completed quest tags.
18. `18 raw bytes`: untagged world navigation & coordinates block.
19. `tag 0x13 set`: secondary quest completion set.
20. `3 x i64 + 1 x i32 + 2 x i64`: PvP rating, duel statistics, win/loss counters.
21. `tag 0x10 vector`: achievements / title unlocks.
22. `i64 + 2 x bool + f32 + 2 x i64`: movement speeds, mount status, active buffs.
23. `2 x tag 0x17 maps`: social presence & friendship state.
24. `J-wstring`: guild title / player motto.
25. `struct: Mailbox state (tag 0x1E):
    - `tag 0x17 map #1`: inbox mail summaries (`map<i32, i64>`)
    - `tag 0x17 map #2`: outbox mail summaries (`map<i32, struct >`)
    - `bool notify`: new mail notification badge.
26. `tag 0x17 map`: temporary depot / warehouse slots.
27. `2 x i64 + 1 x i32`: extended character counters.
28. `2 x tag 0x10 vectors`: pet list & mount list.
29. `i16 + i64 + u64`: Broker extra listing count, remaining seconds, and a third field with unconfirmed login semantics.
30. `tag 0x17 map`: cash shop purchased perks map.
31. `tag 0x13 set`: unlocked emotes / gestures set.
32. `4 x tag 0x10 vectors`: taming monsters, arena presets, league records. A taming deletion (`2350`) removes the selected slot when its species matches the request.
33. `i16 + tag 0x10 vector + tag 0x17 map + i16 + tag 0x17 map`: mentorship links, guild permissions, second password status.
34. `tag 0x10 vector`: trailing item updates vector.

### Unmapped-field audit (2026-11-28)

The [generated schema inventory](UNMAPPED_FIELDS.md) lists 159 fields declared
as `_`. The largest groups are lobby (42, including 37 in `2007`), guild
(31), dungeon (25), arena (15), and stalls (11). Named placeholders such as
`2007.u32_vec_c` and bytes in hand-written entity serializers require a
separate pass.

| Field | Client evidence | Mapping |
| --- | --- | --- |
| `2007 +0x438` | Login. `2398` calls the same setter, and its assertion calls the first argument `sIncrBrokerCount`. The setter stores it at page `+0x120`. | Signed 16-bit extra Broker listing count. |
| `2007 +0x43A` | The same setter adds the second argument to `_time64(0)` and stores the deadline at page `+0x118`. A client routine subtracts the current time, and the page clears the count when it expires. The `2398` assertion calls it `nIncrBrokerRemainExpireTime`. | Signed 64-bit remaining seconds for the Broker listing bonus. |
| `2007 +0x442` | a client routine uses the same a client routine reader here as `2398` uses for `tIncrBrokerExpireTime`. The login setter receives the first two fields. | Possible absolute Broker expiration timestamp. Still anonymous pending evidence of its login use. |
| `5077` second `i64` | pass the result as the second argument. That helper checks each eligible bag for a free cell and returns the bag ID or `-1`. | Destination bag ID for returning the removed trade item. |
| `2256` second `i32` | The enchant row builder loads the first 32-bit value of each 8-byte option entry, uses it for dictionary lookup, and sets the row's `nEnchantID`. The removal dialog looks up its argument in the same dictionary and copies it to the dialog's `nEnchantID`. A client routine binds `SendRemovePacket`, which forwards its numeric Lua argument with the target item's UID. The sender writes that argument as a 4-byte scalar. | ID of the enchant option to remove. |

The emulator sends zero Broker bonuses. Trade and enchant removal record their
decoded fields and still send their existing stub acknowledgements. Evidence for
these mappings is static.

### Field audit continuation (2026-11-29)

| Area | Static evidence |
| --- | --- |
| Town | `5046` reads six-byte `TargetState` entries, shared with `5125`. `5027` reads 36-byte duel records, shared with `5098`. Relay JoinGroup ACK's RMI ID is the literal 3001. |
| Attendance | `2291` and `2300` use the same map. A client routine copies a 12-byte date key and a client routine copies a 28-byte record value. The schema uses fixed-width byte keys and values. |
| Guild | a client routine copies guild state, level, notice, notice time and leader UID to the manager. A client routine looks up the level, a client routine branches on state, and a client routine displays the notice and time. The member copy gives the source offsets for the `memberlist_*` labels. A client routine compares member UID to the local character UID and removes entries whose grade is `0xFFFF`. |
| Commerce | a client routine pairs store record `+0x08` with `parent_pvppoint` and `+0x0C` with `parent_leaguepoint`. The affordability check compares them to the corresponding player balances. `+0x1A` is the purchase count limit. |
| Party | a client routine writes true in the InviteREQ path for `5049`. A client routine writes false in AcceptJoinRoomREQ. The server logs the mode and still resolves invitations and pending join requests through its existing rules. |
| Arena and cards | Both league award maps (`2537`, `2538`) read two 32-bit scalars per pair. The `2643` win-count map reads a u32 key and vector of u32 values. The login's a client routine field is a monster-card inventory map, as in `2602`, and the card page gets it. |
| Login | `2007 +0x2DF` uses the dungeon-history reader shared with `5044`. `+0x255` goes to JGuildManager `+0xC4`, which a client routine compares to the notice timestamp. `+0x3BD/+0x3C1` use the same dungeon bonus EXP rate and duration destinations as `2301`. |
| Counters | a client routine reads 32-bit keys and signed 16-bit counts. `2007`, `2318` and `2443` now hash the stored map codes on encode. Login `+0x4C9` uses that layout for usage limits. `2703` writes `nGroupID → sUsageCount` to the same client global that `2704` clears. |

| Area | Further static evidence |
| --- | --- |
| Arena room list | `Lua_OnBtn_ShowWait` passes the waiting-only filter to the `2306` sender. |
| Arena leave and slots | `5149` skips its payload on failure. Success reads a 14-byte `jNot`, a combat result vector, and two UID-keyed maps. A client routine reads the 74-byte PvP rank record, and a client routine reads `LeagueArenaCharInfo`. PvP EXP, wins, losses, draws, streak and rank are logged and the adjacent call sites. `5266` and `5268` use signed 16-bit slot keys, an active flag and an occupant UID. A client routine gates the display on the active flag. |
| Login shop settings | `2007 +0x303` and its following vector are the bulk sell equipment options and custom item list. A client routine, which writes page `0x2A +0x10C` and `+0x118`, the same destinations as the `2587` and `2589` handlers. The emulator sends its saved options at login. `2007 +0x414` passes the personal store `nOpenItemID`, shared with `2377`. |
| Character details | The signed duration at world-details `+0x1A4` goes, the Cash Paint time setter also used by `2623`. The emulator sends zero when no duration is supplied. |
| Social and pets | `5118` names the presence fields in the assertion. `5040` carries the server key and sender's square UID, which `5041` already uses. `2473` and `2474` use `sSlotIndex` as named. Monster Card option elements are 64 bits. |

The Broker timestamp candidate at `2007 +0x442` still has reader and adjacency
evidence only. The Arena combat result vector is still sent empty. The client
checks for one record before rendering that result.


## Attendance and exploration

Headless tests cover stress thresholds, 10-day attendance, ticket payment, early claims, rejoining the reward list and duplicate claims. Cronos uses zero-based period and choice indices. The 28-byte status and stamp records remain opaque. Explore currently sends the selected character only, interprets durations as hours and uses six local date components, completion state 2 and a random positive key per box. Cancellation before expiry forfeits the cost. Base box counts apply without equipment bonuses. These interpretations still need client observation.

## Gameplay data and multiplayer checks

The monster dictionary has two ability loads. The 3,749 abilities include 3,370 AI references. All resolve against 923 targeting profiles. The previous monster table counted AI rows as zero-HP creatures. Missing threat caps stay absent. The three stat revision functions have no confirmed global application context. The room host remains responsible for simulating attacks.

Guild learning uses the skill name index and rank. Prerequisites come from the skill definitions. The tree describes presentation. The implementation charges guild AR and the master's contribution points together, retains the existing character skill storage and records the linked effect key. Verify currency ownership and effect semantics before applying stat modifiers. The decomposition table has 120 rules and 30 option-change rows. The six smelting sections contain no rows. Class smelting has its own dictionary.

Siege officer and team changes require guild membership and authorization. A negative team index clears assignment. The local GM bridge accepts `siege c1 start`, `siege c1 breach`, `siege c1 capture` and `siege c1 withdraw` for a guild master or delegated officer. The same flow applies to the sixteen castle codes. Each castle admits one challenger, and capture requires a breached gate. These are local test rules. Native room entry, gate damage, flag interaction and settlement packets remain unverified.

Town relay tests cover switching characters on one connection and isolation after a layer change. The decrypted payload dispatcher now handles both relay frame families. Map-click interpolation and latency require two desktop clients.
