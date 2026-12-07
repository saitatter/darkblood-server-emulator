# Session handoff — 2026-12-07

## Rust Arena channel selection

- The headless suite joins both listed channels after an empty `2304` request and verifies that a stale selection gets `5138` result 12 without a relay notice.

## Live client wire fixes, 227 stateful handlers & launcher v0.4.2 (2026-12-06)

- **Live ProudNet / lobby fixes**:
  - Fixed `0x26` AES packet decoding in `crates/server/src/transport.rs` and `headless.rs` (skip `mode: u8` at offset 1 and `u16` reliable encryption counter prefix before inner message).
  - Routed `2402 DbListReq` to `lobby::handle_db_list` (was returning empty default in `fallbacks.rs`), fixed `GameServer` flags (`flag_a=false, flag_c=true` to avoid Capture Character Name event popup), restored single `Channel 1` (`a=0, load=100`), added `RelayAddressNot` on `5028 JoinSquareReq`, and resent full inventory on `2082 ClearTutorialReq`.
- **100 additional stateful handlers ported from Python (227 real routes in `dispatch.rs`)**:
  - Dungeon combat (`5063 MonsterDeadReq` EXP/level-up/quest kills/floor loot, `5065 PickUpItemReq` AR & items, `5017 FinishGameReq` ranks/rewards/clear history, room management, `2353 TutorialMonsterDeadNot`).
  - Complete `2007 SelectCharacterAck` (`depots`, achievements), offline Steam Cash Shop (`2712`/`2713`), skills (`ModifySkillSpeech`, `UpdateSkillLocked`, `UseLearnSkillItem`, `DualSkillChangeIndex`), `inventory_ext.rs` (25 crafting/Avatar Zam/consumable handlers), `pets_life.rs` (25 pet/mount/card handlers), native GM opcodes (11 handlers) + expanded GM bridge, party/friends/guild admin/roulette/personal shop buy.
- **Launcher (`emu-launcher` `v0.4.5`)**:
  - Fixed GM dropdown overlay z-order (`deferred` + `.occlude()`), white command names, inline `Params:` bar above command input, top `PINNED` bar, searchable two-column `ID — Name (Extra)` dropdown pickers loaded from `docs/gm_ids/*.md` (items, equipment, monsters, skills, quests, buffs, NPCs, mounts) with auto-open on typing and resolved name display, transparent emblem, automatic child-process shutdown on close, GitHub Releases self-updater (`Check Updates` / `Install`), and `.zip` diagnostics export.
- **Complete 387/387 Python handler & test parity (`python_parity_suite.rs`) and domain subfolder reorganization**:
  - All 387 former Python `@packet_handler` routes are explicitly routed in `dispatch.rs`; removed dead 1,754-line `fallbacks.rs` and reorganized `crates/server` (`frontend/`, `state/{rooms,economy}`, `handlers/{lobby,dungeon,inventory,commerce,social,guild,arena,pets,quests,gm,parity}`), `crates/launcher` (`client/`, `config/`, `ui/`), and `crates/database` (`models/social.rs`).
- **Character creation, lobby preview, AP, Cash Shop Premium & QuestHistory parity fixes**:
  - Replaced `CharacterRecord.appearance: [u8; 8]` (which truncated 32-bit `face`/`hair` hashes to `u8`, rendering characters headless) with `CharacterAppearance { body_sliders, face: u32, hair: u32, extra }`, fixed `2012 -> 2013 + 2009` correlation, `LobbyCharacterEntry`/`CharacterWorldDetails` defaults (`guild_uid = -1`, `u2e = 7`, `bonus_rate = 1.0`, `DEFAULT_PLAY_OPTION`, `sp_values` pair), equipment bag `bag_id = 1` + 5-slot `Ibaga0004`, and starter weapon slot assignment.
  - Fixed `total_ap(level)` to sum `2..=level` (Lv 1 starts at 0 AP, matching Python) and `2050`/`2697` skill learning to charge exact multi-step `skill_learn_cost(idx, cur, target)`.
  - Fixed Cash Shop (`2712`/`2713`/`2392`/`2394`) to store purchased `ProductID`s in `AccountRecord.cash_items` (Premium inventory, also synced in `2007 SelectCharacterAck`) and claim them into bags via `2394 BillingUseItemReq` -> `2395 BillingUseItemAck`.
  - Added `2410 QuestHistoryNot` emission after `2007 SelectCharacterAck` so the client's quest manager initializes town questlines and NPC `!` markers.

## Full Rust workspace port on `main` (2026-12-06)

- **Workspace layout (`tera-server-emulator` model, all `.rs` files carry `SPDX-License-Identifier: AGPL-3.0-only`)**:
  - `crates/crypto` (`darkblood-crypto`): FIPS-197 AES-128/192/256 ECB + CRC-32 ProudNet envelope, RSA-OAEP-SHA1 (`PKCS#1` DER), JPK 73-byte cipher.
  - `crates/codegen` (`darkblood-codegen`): parses all 18 `schemas/*.jsch` + `assets/protocol/opcodes.tsv` and emits `crates/protocol/src/messages/*.rs` (906 structs / 835 messages) with `--check` drift verification.
  - `crates/protocol` (`darkblood-protocol`): `jhash`, ProudNet framing/scalars, `JSerReader`/`JSerWriter`/`JEvent` (with zlib), `OpcodeTable`, `ResultCodeTable`, `types::{Item, Bag, ActiveQuest}`, and all 18 generated message domains.
  - `crates/assets` (`darkblood-assets`): loads all 61 `assets/game/**/*.tsv` tables, protocol TSVs, and `darkblood_options.ini`.
  - `crates/database` (`darkblood-database`): `rusqlite` (`bundled`) SQLite persistence with WAL mode and atomic multi-character saves.
  - `crates/server` (`darkblood-server`): Tokio async game server (`:9400`), ProudNet P2P relay (`:9401`), GM TCP bridge (`:9402`), typed opcode dispatcher, domain handlers (lobby, square/town presence, inventory, skills, quests, dungeon rooms/rewards/revive, social/mail/party/chat, arena/duels/league Elo, commerce/fishing, GM), plus Rust `HeadlessClient` integration test suite.
  - `crates/tools` (`darkblood-tools`): CLI for `jhash`, `verify-assets`, `jpk-decrypt`/`jpk-encrypt`, and live `probe`.
  - `crates/launcher`: now prefers `darkblood-server.exe` when built and falls back to `run_server.py`.
- **Full Rust port & Python retirement (2026-12-06)**:
  - All 388 former Python server opcodes are now owned in `crates/server` (stateful handlers in `handlers/{lobby,square,inventory,skills,quests,dungeon,social,guild,arena,commerce,pets_life,gm,extended}.rs` + 261 typed schema ACK routes in `handlers/fallbacks.rs`).
  - Added full JPK archive reader/extractor (`jpk-list`, `jpk-extract`) to `crates/tools`.
  - Retired and removed `src/darkblood/`, `run_server.py`, `tests/`, `tools/launcher/`, `tools/codegen/gen_messages.py`, `pyproject.toml`, and `requirements-dev.txt`.
  - `.github/workflows/ci.yml` is now 100% Rust (`codegen --check`, `cargo fmt`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `darkblood-tools verify-assets`).
- **Next**: live client (`DarkBlood.exe`) check against `darkblood-server.exe`, then merge `feat/rust-port` into `main`.

## Rust launcher, shared emu-launcher kit and local-only addresses (2026-12-04)

- **Direction:** the project moves from Python to Rust, like `tera-server-emulator`; the C#/.NET plan is retired (ROADMAP P10, AGENTS.md).
- **Rust launcher:** `crates/launcher` (`cargo run --release -p darkblood-launcher`) is built on the shared [`emu-launcher`](https://github.com/saitatter/emu-launcher) kit, now taken from crates.io (`emu-launcher-core`/`emu-launcher-ui` `0.3`, which adds self-update from GitHub Releases; the launcher does not use it yet). It has News & Server (Git changelog with commit badges and pager, editable host/game/relay ports, account, 1-4 clients, game and relay latency, start/stop `run_server.py` with output in `logs/launcher_server.log`), Patches & Hacks (all toggles and multipliers) and GM Commands (shown when `gm_mode` is on; catalog parsed from `docs/GM_COMMANDS.md`, examples, `;` macros, pins in `data/gm_pins.json`, target character from the GM bridge, delivery through the hook's GM channel with the bridge as fallback). Play deploys the hook, releases the single-instance mutexes and tiles 2-4 clients. The header badge stages a client folder after the SHA-256 check; Build & Deploy Hook runs `client_hook/build.bat`. Five Rust tests pass; the desktop run is pending.
- **Shared option schema:** `assets/launcher/options.json` is the single source for toggles, multipliers and categories; `darkblood.core.options` builds `OPTIONS`, `NUMERIC_OPTIONS`, `PATCH_META` and `CATEGORIES` from it.
- **Addresses removed from tracked files:** the hook uses names from `client_hook/addresses.h`, with values in the gitignored `client_hook/addresses.local.h`; the extraction tools read `research/client_addresses.local.json` through `tools/client_addresses.py`. Comments, docstrings, schemas and docs no longer carry VAs, Ghidra labels or decompiled code; generated messages and progress were regenerated. The rebuilt hook matched the previous build instruction for instruction except for one log call. The annotated originals are in the local `research/address_archive/`, and machine paths moved to `docs/LOCAL_NOTES.md`. Earlier commits still contain the addresses; rewriting history would need a force push, which AGENTS.md forbids.
- **Release:** the release workflow writes the address header from the `DARKBLOOD_HOOK_ADDRESSES` secret, which still has to be set (`docs/CLIENT_HOOK.md`). CI gained a Rust launcher job.
- Python: 371 tests, generated messages and progress checks pass.
- **Next:** desktop check of the Rust launcher (inputs, Patches save, GM send through the channel, multibox launch), then the self-updater and release packaging in Rust before retiring `tools/launcher`.

## Assets reorganization: domain subfolders + 100% TSV format (2026-11-30)

- **Reorganized `assets/` from 48 flat mixed TSV/JSON files (4.42 MB) into 65 domain-grouped files in 100% TSV format (3.17 MB)**:
  - `assets/ui/darkblood.ico` (launcher icon).
  - `assets/protocol/` (`opcodes.tsv`, `opcode_pairs.tsv`, `opcode_flags.tsv`, `result_codes.tsv`).
  - `assets/game/{character,economy,items,life_skills,pets,quests,skills,world}/*.tsv` — converted all 14 legacy JSON assets (`untradeable_items`, `dye_items`, `mount_items`, `random_attributes`, `random_boxes`, `dungeon_entry_rules`, `dungeon_rewards`, `looting`, `waypoints`, `pet_energy`/`pet_forms`/`pet_level_exp`, `life_targets`) to normalized relational TSV tables.
- Updated all loaders in `src/darkblood/games/game_data/` (`items.py`, `cash_items.py`, `cash_shop.py`, `pets.py`, `world.py`, `life_skills.py`, `progression.py`, `quests.py`, `stores.py`), `handlers/pets/{mounts,cards}.py`, `tools/client_data/{export_assets,extract_gtargets}.py`, `tools/codegen/*`, `tools/automation/*`, `tools/launcher/*`, `tools/reverse/*`, and `docs/OPCODE_REGISTRY.md`.
- Verified 371/371 headless tests, `ruff`, `mypy`, `extract_gtargets.py --check`, and all three codegen checks.

## Client hook isolation, Steam vtables, typed handlers, store & launcher splits (2026-11-30)

- **Complete offline network isolation (`client_hook/patches/network_redirect.c`)**:
  - Added `AF_INET6` blocking in `connect`/`WSAConnect`, `WSAIoctl` interception
    for `WSAID_CONNECTEX` (`Hook_ConnectEx`), outbound UDP filtering in
    `sendto`/`WSASendTo` (allows only loopback or configured target host), and
    DNS sinkholing (`gethostbyname`/`getaddrinfo`) for `changyou.com`
    (`mon.changyou.com`) and `jcrsoft.co.kr`.
- **Safe Steam interface vtables (`client_hook/steam_api_hook.c`)**:
  - Replaced `(void*)1` placeholders on `SteamApps`, `SteamUtils`,
    `SteamNetworking`, and `SteamClient` with static 48-slot stub vtables
    (`SafeSteamStub`) so accidental calls never crash on address `0x1`.
  - Rebuilt `client_hook/steam_api.dll` cleanly with MSVC x86.
- **Typed packet handlers (`src/darkblood/games/handlers/`)**:
  - Converted 27 hardcoded `@packet_handler(<int>)` decorators across 13 handler
    files to reference `proto.XReq` schemas (reducing int-decorated handlers
    from 54 to 27).
- **Storage interface split (`src/darkblood/player_management/`)**:
  - Extracted `ICharacterStore` and `TimerRefresher` into `interfaces.py`
    (re-exported in `store.py`) and added `SqliteCharacterStore.list_accounts()`.
- **Launcher modular split & web dashboard removal (`tools/launcher/`)**:
  - Removed standalone web dashboard (`dashboard.py` / `dashboard_ui.py`),
    superseded by the launcher's built-in GM tab.
  - Extracted `PagesTabMixin` (News & Patches tabs) from `launcher.py` into
    `launcher_app/pages_tab.py` (`launcher.py`: 1,028 → 813 lines) and narrowed
    `except Exception` blocks.

## Gameplay & Multiplayer milestone: Party co-op sync, Arena 5138/league results, Fishing permits & boosts, Skill formulas (2026-11-30)

- **Shared party dungeon sync**:
  - `5091 ChoiceRewardPartyRankAck` (`dungeon/rewards.py`): now broadcasts a peer
    notice (`result=0`, picker `char_uid`, `item_id`, `count`, `box_type`, empty
    `items`/`gold`) to all other run members so a client routine
    reveals every teammate's chest pick on the result screen.
  - `5094 GameplayDieCharAck` (`dungeon/combat.py`): now broadcasts death/revive
    to all other run members and supports reviving a fallen teammate
    (`nFromCharUID` = coin spender, `nToCharUID` = revived target).
  - `5053 AgainSelectDungeonAck` (`dungeon/gate.py`): host returning to the
    dungeon gate now broadcasts `5053` to all party members.
- **Arena lobby transition (`5138`) & League results (`5180` -> `5179`)**:
  - Decompiled a client routine (`5138`), a client routine (`5143`), and a client routine
    (`5135`): `5138` switches to `eAS_ArenaLobby`, whose `5143` handler requires
    Relay Client #1 to be connected via `5135
    ArenaSquareChangeRelayAddressNot`. `5137` now sends `5135` with
    `relay_address()` before `5138`, `5142` echoes the selected Arena square UID
    and sends `5144`, and `5139` -> `5140` handles leaving the Arena square.
  - Added `5180 ArenaFinishGameReq` and `5179 ArenaFinishGameNot`
, plus `record_league_match_result` in `arena/league.py`
    (Elo `K=32`, win/lose/draw, win streak, league points) so completed Arena
    matches persist into `char['league_arena']` and populate the `2550`/`2552`
    ladder.
- **Fishing permits (Type 47, `2541`/`2542`) & boost items (`AddGroup`)**:
  - Exported Type 47 permits (`ILicR5`..`7` -> `Fish_ACT1_S1`/`S3`/`S5`),
    `DictKairo:LoadBoostItemGroup`, and `AddGroup` into `assets/life_targets.json`.
  - Using a Type 47 permit (`2038`) accumulates 30 min per permit on
    `char['fishing_licenses']` and sends `2541 FishingLicenseChangeNot` (ms
    remaining, verified); town entry (`5124`) syncs active
    permits, `2523` enforces permits on special holes, and expiration emits
    `2542 FishingLicenseExpireNot`.
  - Optional `boost_item_id` in `2523` consumes one matching `Boost_Group` item
    per cast and rolls bonus catches from the hole's `AddGroup` table.
- **Skill formulas & cooldowns (`Data/Dict/skill.lua`)**:
  - Exported all 3,586 `DictSkill:LoadSkill` rows (`ReuseDelay`, `WasteMP`,
    `WasteMPRate`, `WasteHP`, `AtkValue`, `AtkAddValue`, `AtkRatePerHit`) to
    `assets/skill_formulas.tsv` with `progression.skill_formulas()`,
    `skill_formula()`, and `estimate_skill_damage()`. (Note: real-time dungeon
    monster AI, hitboxes, and per-hit damage run client-side / P2P-host-side.)

## Refactoring pass: typed handlers, GuildRecord, wire_log toggle, social/launcher splits (2026-11-29)

- **Typed empty-body handlers**: Converted 53 empty-body `@packet_handler`
  methods (26 `raw=True` and 27 raw `int` opcodes) across 22 handler modules to
  typed `@packet_handler(proto.XReq)` signatures.
- **Guild typing**: Added `GuildRecord` and `GuildMemberRecord` `TypedDict`s in
  `src/darkblood/player_management/character_record.py` and applied them across
  `store.py`, `guilds.py`, `social/service_base.py`, and `social/guild.py`.
- **Wire capture toggle**: Added `wire_log` (`[server]`, default `True`) in
  `src/darkblood/core/options.py` and wired `BootstrapServer` / `Session.record`
  to skip encoding, hex formatting, and starting the background log thread when
  disabled.
- **Module splits**: Extracted `ProfileHandlers` (character/item inspect,
  achievements, second password, profile settings, banish, telemetry) from
  `social/friends.py` into `social/profile.py`; extracted the 845-line GM
  Commands tab and pinned macro editor from `tools/launcher/launcher.py` into
  `tools/launcher/launcher_app/gm_tab.py` (`GmTabMixin`).
- **Character slots 14 → 18, `main_spirit_stone_item_id`, and `rune_slot_swap` fix**:
  - Raised `CHAR_SLOTS` in `src/darkblood/games/config.py` and
    `client_hook/patches/char_slots.c` (`6A 06` → `6A 12`) to 18
    (3 full pages × 6 models).
  - Named `CharacterWorldDetails +0x1AC` as `main_spirit_stone_item_id`
    (`player +0x134`, `nMainSpiritStoneItemID` as in `2582`), bringing
    `character` to **88/109 (81%)**.
  - Fixed `client_hook/patches/rune_slot_swap.c`: `Lua_OnBtnDrop_EquipFrame`
    checks `cmp dword ptr [a client routine], 0` (0 = dragged from
    EquipFrame, 1 = dragged from bag) and exited before reaching a client routine.
    Moved the detour so dragging an equipped rune onto another
    Rune Slate slot (`23..30`) now calls `DragItemREQ` (`2036`).
    Rebuilt `client_hook/steam_api.dll`.
- **CharacterWorldDetails field recovery (`character`: 58% → 80%)**:
  Decompiled a client routine, and a client routine (`2007` consumer) and
  named 21 previously anonymous fields in `schemas/character.jsch`:
  `daily_post_send_count` (`+0x82`), `dun_leave_penalty_count` /
  `dun_wipeout_penalty_count` / `dun_leave_penalty_remain_sec` /
  `dun_wipeout_penalty_remain_sec` (`+0xA2..+0xAA`, `JDictDunPenalty`
  a client routine), `dun_bonus_exp_rate` /
  `dun_bonus_exp_remain_sec` (`+0xAE..+0xB2`, same consumer as `2301`
  a client routine), `bonus_stat_0..7` (`+0xBA..+0xC8`, same 8 stats as `2110`
  a client routine), `arena_grade: ArenaGradeInfo` (`+0xCB`, moved `ArenaGradeInfo`
  from `gm.jsch` to `character.jsch` to avoid circular imports),
  `guide_donelist` / `guide_waitlist` (`+0x139`/`+0x149`, `JGuideManager`
  a client routine), `roulette_points` (`+0x169`),
  `monster_card_deck` (`+0x1B0`, Page `0x93`), and `greeting`
  (`+0x1CF`, `"인사말: "`).
- **Duel end (`5105` → `5106`)**: Live wire capture showed `5105` sends the full
  21-byte `DuelResultInfo` with `loser_uid=-1` and `duel_uid=-1`. Because the
  handler matched active duels by `{winner_id, loser_id}`, it returned
  `duel_uid=-1` only to the reporter and both clients stayed stuck. Updated
  `5105` in `schemas/arena.jsch` to `DuelResultInfo`, matched active duels by
  caller/winner, filled `loser_uid` and `duel_uid`, broadcast `5106` to both
  participants and spectators, and added a no-op handler for `5102`.
- Restarted the live server (`run_server.py`) on `127.0.0.1:9400`/`9401` for
  owner testing. Verified 367/367 tests, `ruff`, `mypy`, and all three codegen
  checks.

## Older sessions

Sessions from 2026-11-30 and earlier are in the gitignored `docs/SESSION_HISTORY.local.md` on the owner's machine; git history keeps them as well.

## Verification status

- **Rust workspace**: `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --all -- --check`, and release build pass (32/32 tests).

## Open targets / next investigations

- **Remaining secondary fallback stubs** in `crates/server/src/handlers/fallbacks.rs` (see `docs/OPCODE_REGISTRY.md`): remaining native GM opcodes, dungeon events (`Cronos`, `Explore`, `ClearRank`), arena extended/teams, guild siege, and party teaching/summon.
- **Launcher**: searchable ID pickers for GM item/skill/monster parameters in `emu-launcher-ui`.
- **Roadmap priorities (`ROADMAP.md`)**: Shared co-op dungeon instances, town movement desync, remaining unmapped fields (`docs/UNMAPPED_FIELDS.md`).
