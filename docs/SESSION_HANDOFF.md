# Session handoff — 2026-12-01

## Recurring gameplay defects (2026-12-01)

- The audit of `61476456` identified 20 distinct defects. Eighteen were
  reproduced with isolated headless or SQLite checks, and two were confirmed
  by following the source paths. The local harness is
  `research/recurrence_audit_20261201.py`.
- Start with Broker inventory persistence and listing identity, interrupted
  box opening, and stall sale rollback. The evidence and comparison with
  existing PRs are in [STATUS.md](STATUS.md#recurring-gameplay-defects--2026-12-01).
  The fixes remain open work.

## Fishing and Arena regression fixes (2026-11-30)

- A fishing cast stops when its permit expires mid-cast. The server sends
  `2542` before rolling a catch or consuming bait or boost items.
  [PR #189](https://github.com/saitatter/darkblood-server-emulator/pull/189)
- Arena applies one league result per accepted match start. A repeat finish
  report replays the cached result to its sender. A failed database write
  restores the prior standings so the report can be retried.
  [PR #190](https://github.com/saitatter/darkblood-server-emulator/pull/190)
- Each branch passed 370 tests with one skipped. Both fixes combined with
  #156–#160 passed 372 tests with one skipped. The combined test kept both
  the occupancy update and match cleanup in `leave_room` where #160 and #190
  overlap. A server-only `gamectl` run on #190 verified local login and lobby.
- The next Arena client check is still the in-room roster. Once it works,
  verify two successive native matches and the league counters. The finish
  request carries no match ID or winner and the emulator's winner rule is
  provisional.

## Assets reorganization: domain subfolders + 100% TSV format (2026-11-30)

- **Reorganized `assets/` from 48 flat mixed TSV/JSON files (4.42 MB) into 65 domain-grouped files in 100% TSV format (3.17 MB)**:
  - `assets/ui/darkblood.ico` (launcher icon).
  - `assets/protocol/` (`opcodes.tsv`, `opcode_pairs.tsv`, `opcode_flags.tsv`, `result_codes.tsv`).
  - `assets/game/{character,economy,items,life_skills,pets,quests,skills,world}/*.tsv` — converted all 14 legacy JSON assets (`untradeable_items`, `dye_items`, `mount_items`, `random_attributes`, `random_boxes`, `dungeon_entry_rules`, `dungeon_rewards`, `looting`, `waypoints`, `pet_energy`/`pet_forms`/`pet_level_exp`, `life_targets`) to normalized relational TSV tables.
- Updated all loaders in `src/darkblood/games/game_data/` (`items.py`, `cash_items.py`, `cash_shop.py`, `pets.py`, `world.py`, `life_skills.py`, `progression.py`, `quests.py`, `stores.py`), `handlers/pets/{mounts,cards}.py`, `tools/client_data/{export_assets,extract_gtargets}.py`, `tools/codegen/*`, `tools/automation/*`, `tools/launcher/*`, `tools/reverse/*`, and `docs/OPCODE_REGISTRY.md`.
- Verified 371/371 headless tests, `ruff`, `mypy`, `extract_gtargets.py --check`, and all three codegen checks.

## Resume from the contributor QA session (2026-11-30)

- Remote `main` was verified at `61476456` (`v0.7.0-alpha`). PRs #153 through
  #187 were still open at the resume check. PR #188 contains this handoff.
  Fetch and check their current state before starting implementation. Submit
  each fix in its own PR to `main`.
  Keep captures, user saves and the short QA TODO outside tracked files.
- **Arena and character checks (#153-#160):** the native client created and
  displayed a Mage, recovered face and hair for all seven base classes,
  reached Desert Duel Village, opened a room, and listed the host's room in
  a second client. Headerless creation, duel settlement, room member preview
  and room occupancy have headless coverage. The native follow-up below
  records the room preview, guest entry, and remaining roster issue.
- **Small fixes and follow-ups (#161-#187):** the first 20 PRs cover Arena,
  inventory, pets, friends, mail and crafting. #181-#184 cover stale hotbar
  drags, exclusive monster card ownership and AR balance limits. #185 and
  #186 make attachment claim and send atomic. #187 preserves item attributes
  in mail preview and claim replies. The local combined branch
  `codex/local-qa-mail-attachments` includes #161-#187 and ran 374 headless
  tests with one skipped. mypy passed. This is a local integration result.
- **Main baseline on the contributor checkout:** the local client matched the
  SHA-256 in [STATUS.md](STATUS.md). The Python 3.10 headless run reported 371
  tests, with 368 passing and three skipped. All three codegen checks passed.
- **Two-client Arena QA:** #156–#160 ran together on `61476456` with an
  isolated database. The full suite passed 372 of 373 tests with one skipped.
  Both native clients reached Desert Duel Village. The room list showed `1 / 2`,
  `5156` showed the level-30 host in the preview, and `5146` opened the room
  for the guest. Both room rosters stayed empty. The guest's Ready button
  changed to Wait and the server sent `5183` to both connections.
- **Next Arena investigation:** recover and populate `5146`'s `vecJoinChar`
  so the guest receives the roster. Trace the existing-member update path
  for the host. The host sent headerless `5170` after creation, which was
  unhandled. Earlier static work traced the `5146` member reader to
  `0x00A53FF0`, which reads the Arena character block before `RoomMemberInfo`.
  The UI reads capacity at `+0x2C`, while the server uses the field at `+0x30`
  for the join limit. Confirm the role of both before changing it. Regenerate
  progress docs when combining overlapping schema PRs.
  Local wire and screenshots are under
  `research/live-qa-20261128/arena-resume-fe0010pf/`. The QA processes stopped.
- **Local QA:** the short checklist is `research/live-qa-20261128/TODO.md`
  where the local QA setup exists. Use the isolated database and stop only
  processes owned by the test. A Windows taskbar pin to `DarkBlood.exe`
  launches the client; the server must already be running. The launcher
  controls servers it starts. The native tutorial confirms **X** for
  picking up items and **A S D F G H** for skills.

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
    `items`/`gold`) to all other run members so `0x0078D660 -> 0x00560A20`
    reveals every teammate's chest pick on the result screen.
  - `5094 GameplayDieCharAck` (`dungeon/combat.py`): now broadcasts death/revive
    to all other run members and supports reviving a fallen teammate
    (`nFromCharUID` = coin spender, `nToCharUID` = revived target).
  - `5053 AgainSelectDungeonAck` (`dungeon/gate.py`): host returning to the
    dungeon gate now broadcasts `5053` to all party members.
- **Arena lobby transition (`5138`) & League results (`5180` -> `5179`)**:
  - Decompiled `0x004A3C80` (`5138`), `0x006A3E50` (`5143`), and `0x0075AC00`
    (`5135`): `5138` switches to `eAS_ArenaLobby`, whose `5143` handler requires
    Relay Client #1 (`FUN_00944b60(1)`) to be connected via `5135
    ArenaSquareChangeRelayAddressNot`. `5137` now sends `5135` with
    `relay_address()` before `5138`, `5142` echoes the selected Arena square UID
    and sends `5144`, and `5139` -> `5140` handles leaving the Arena square.
  - Added `5180 ArenaFinishGameReq` (`0x0049A341`) and `5179 ArenaFinishGameNot`
    (`0x00494D10`), plus `record_league_match_result()` in `arena/league.py`
    (Elo `K=32`, win/lose/draw, win streak, league points) so completed Arena
    matches persist into `char['league_arena']` and populate the `2550`/`2552`
    ladder.
- **Fishing permits (Type 47, `2541`/`2542`) & boost items (`AddGroup`)**:
  - Exported Type 47 permits (`ILicR5`..`7` -> `Fish_ACT1_S1`/`S3`/`S5`),
    `DictKairo:LoadBoostItemGroup`, and `AddGroup` into `assets/life_targets.json`.
  - Using a Type 47 permit (`2038`) accumulates 30 min per permit on
    `char['fishing_licenses']` and sends `2541 FishingLicenseChangeNot` (ms
    remaining, verified in `0x0052cf70`); town entry (`5124`) syncs active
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
    `client_hook/patches/char_slots.c` (`0x006DD64A`: `6A 06` → `6A 12`) to 18
    (3 full pages × 6 models in `0x006DC220`).
  - Named `CharacterWorldDetails +0x1AC` as `main_spirit_stone_item_id`
    (`player +0x134`, `nMainSpiritStoneItemID` as in `2582`), bringing
    `character` to **88/109 (81%)**.
  - Fixed `client_hook/patches/rune_slot_swap.c`: `Lua_OnBtnDrop_EquipFrame`
    checks `cmp dword ptr [0x00F4C064], 0` at `0x0055C5F6` (0 = dragged from
    EquipFrame, 1 = dragged from bag) and exited before reaching `0x0055C642`.
    Moved the detour to `0x0055C5F6` so dragging an equipped rune onto another
    Rune Slate slot (`23..30`) now calls `DragItemREQ` (`2036`, `0x00795700`).
    Rebuilt `client_hook/steam_api.dll`.
- **CharacterWorldDetails field recovery (`character`: 58% → 80%)**:
  Decompiled `0x00A52630`, `0x0095A150`, and `0x007AA4B0` (`2007` consumer) and
  named 21 previously anonymous fields in `schemas/character.jsch`:
  `daily_post_send_count` (`+0x82`), `dun_leave_penalty_count` /
  `dun_wipeout_penalty_count` / `dun_leave_penalty_remain_sec` /
  `dun_wipeout_penalty_remain_sec` (`+0xA2..+0xAA`, `JDictDunPenalty`
  `0x00A8EC50`/`0x00A90540`), `dun_bonus_exp_rate` /
  `dun_bonus_exp_remain_sec` (`+0xAE..+0xB2`, same consumer as `2301`
  `0x007987D0`), `bonus_stat_0..7` (`+0xBA..+0xC8`, same 8 stats as `2110`
  `0x007743A0`), `arena_grade: ArenaGradeInfo` (`+0xCB`, moved `ArenaGradeInfo`
  from `gm.jsch` to `character.jsch` to avoid circular imports),
  `guide_donelist` / `guide_waitlist` (`+0x139`/`+0x149`, `JGuideManager`
  `0x00476460`), `roulette_points` (`+0x169`, `0x00A48B60`),
  `monster_card_deck` (`+0x1B0`, Page `0x93` `0x005FD220`), and `greeting`
  (`+0x1CF`, `"인사말 : "` at `0x007AAB5E`).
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

## Guild invites, notice, master delegation, duel accept, View Info and runes (2026-11-29)

- **Guild invite (`2160 GuildInviteReq`)**: Live wire capture showed `0x7FFFFFFF`
  followed by a J-wstring (`wstr`), not raw UTF-16 (`wrest`), so the target name
  decoded as garbage and failed with `NO_EXIST_CHAR` ("Unavailable character").
  Updated `schemas/guild.jsch` to `wstr char_name` and regenerated messages.
- **Guild notice (`2185`/`2188`)**: `On_eEGS_GUILD_NOTICE_MODIFY_ACK` (`0x0075A120`)
  only displays nonzero errors; `2157 GuildInfoNot` (`0x0092A2A0`) updates
  `JGuildManager` notice/timestamp and refreshes the guild UI. Both modify and
  delete handlers now broadcast `2157` to all guild members.
- **Guild master delegation (`2173 GuildGradeDelegationReq`)**: Replaced the
  no-op stub in `guild_admin.py`. Now validates the current master and target
  member, transfers `master_id`, swaps grades (`GRADE_MEMBER` / `GRADE_MASTER`),
  persists both characters and the guild record, and broadcasts `2157`, `2158`
  and `2159` history entries to all members.
- **Duel accept and result (`5097`–`5099`, `5105`–`5106`)**: Recovered the
  36-byte `DuelInfo` (`0x00A489F0`) and 21-byte `DuelResultInfo` (`0x00A48B80`)
  structs from `0x006CBE60`, `0x006CCDF0`, and `0x006CC6B0`, plus `5097`
  `center_x`/`center_y` floats (`0x006B74C0`). `5098 DuelStartAck` previously
  sent an all-zero 36-byte blob (causing `0x006CBE60` to abort because local
  UID matched neither participant) and was only sent to the accepter. The server
  now allocates a `duel_uid`, sends `5098` with populated `DuelInfo` to both
  participants, sends `5099` only to spectators in the same square/layer, and
  broadcasts `5106` with `DuelResultInfo` on `5105`.
- **View Info button on Request Duel / Request Trade (client patch `request_list_view_info`, on by default)**:
  Disassembly of `JAppPageRequestList::OnBtn_OtherInfo` (`0x0062C1D0`) shows it
  passes `list_type` (`0` party, `1` duel, `2` trade) directly to `0x00AD7C90`
  without the `+ 1` offset used by `0x0062BDA0` and `0x0063A440`, so it looks up
  the wrong widget (`_root_party` for duel, `_root_duel` for trade), fails with
  `pjElt != 0`, and never sends `6011`. Added
  `client_hook/patches/request_list_view_info.c` detouring `0x0062C1F5` to add
  `inc edx` before the widget lookup.
- **Runes slot-to-slot drag (client patch `rune_slot_swap`, on by default)**:
  Confirmed in `Lua_OnBtnDrop_EquipFrame` (`0x0055C5D0`) that the client looks
  up the dragged item via `0x00828BB0` (inventory bags only) and sends no packet
  when dragging an already-equipped rune directly to another rune slot. Added
  `client_hook/patches/rune_slot_swap.c` hooking the `0x00828BB0` call at
  `0x0055C642`: when an item is not in a bag and the drop target resolves via
  `0x0070A840` to a Rune Slate slot (`23..30`), it sends `DragItemREQ` (`2036`,
  `0x00795700`) with `container=-1` (`EQUIPPED`) and `target_slot`, which the
  server's `handle_drag_item` already moves/swaps in place. Both patches are
  enabled by default under **Fixes & Improvements (Client)** in
  `src/darkblood/core/options.py`; rebuilt and deployed `steam_api.dll` to
  `research/client/steam_api.dll`.

## Guild roster, bank, history, grades, duel invitations and player trade (2026-11-29)

- The reported 54,976 AR deposit is present in the existing guild record.
  Guild info now sends the balance and refreshes both clients after a transfer.
  Roster locations use the channel-list key, and departure updates mark a
  member offline. The master's grade changes persist on each character and
  reach other members. Guild history stores new membership, rank and bank
  events, and uses the founding date and founder from existing guild records.
- The native duel alarm immediately discarded invitations whose IDs included
  the relay key bits. The server now sends raw character IDs and uses the
  client's level/job order. Duel acceptance and combat remain open.
- Player trade now routes the invitation to the recipient, opens the exchange
  for both players, and stages items and AR until both players confirm. The
  SQLite transaction commits both inventories and balances together.
- The 367-test suite, Ruff, mypy and generator checks passed. A scratch
  client reached authentication on alternate loopback ports. Town UI
  validation is delegated to the owner for manual testing. The server was
  restarted on the default character database. All four existing play
  windows reauthenticated against the new process. See [LIVE_CHECKS.md](LIVE_CHECKS.md).

## Server-wide signature annotations and four-client launch (2026-11-29)

- Mypy now enforces annotated function signatures throughout `src/darkblood`
  with `disallow_untyped_defs = true`. The final pass covers game data
  loaders, character and inventory helpers, progression, world and dungeon
  state, and the domain handlers. Decoded Lua and JSON values still use
  dynamic types where their shape varies by asset.
- Typing exposed a crash in the `6012` character inspection reply for a
  character with learned guild skills. The reply now reads the skill ID from
  the stored dictionary key. The `2007` builder also handles its
  `Character`-only input with empty collections. Both have headless coverage.
- All 366 tests passed on Python 3.8.10, including Ruff and mypy. All three
  generators were current. The server and four multibox windows were opened
  for play on `OfflinePlayer`, `Player2`, `Player3` and `Player4`. The live
  session was started before the annotation changes. Tests used independent
  server instances.

## Schema and type safety continuation (2026-11-29)

- Claude's schema conversion, centralized character defaults, handler splits
  and standalone test fixes are included. The follow-up resolves the interrupted
  annotation pass. Mypy checks function bodies across the server and requires
  fully annotated signatures in core, frontend, the SQLite store, the session
  and delivery interfaces, inventory movement, life target state and Arena.
  Extend the requirement as the remaining game helpers and data loaders gain
  concrete types.
- The `2012` creation request also uses a schema. The headless lobby test
  checks that five distinct slider bytes and a nonzero trailing byte reach
  storage. `2007` still includes encode-only external fields.
- Integrated PRs #143 through #152. Party joins send the same-rate flag and
  start with Random looting. `CharacterWorldDetails` sends the recovered
  neutral stress revenue factor through its schema. Arena lists and confirms
  channels and forwards room readiness. Town duel invitations and refusals
  reach the other participant. CristianVita recorded the four-client native
  guild founding check in [LIVE_CHECKS.md](LIVE_CHECKS.md).
- Verification included 365 passing tests under Python 3.8.10, Ruff, mypy and
  all three code generator checks. `gamectl` accepted the working client's
  SHA-256 and started the server on a temporary SQLite directory. An independent
  headless client authenticated, created and selected a Knight, requested Arena
  channels and confirmed channel 102. The test server stopped after the check.
  Native client verification of this integrated build is open.
- Next protocol target is the Arena transition after `5138`. The native
  client reached the loading screen at 0% in PR #147. Duel acceptance and
  combat, Arena match flow and shared dungeon instances remain open.

## Type safety and tooling (2026-11-29)

- Dev tools: `pip install -r requirements-dev.txt` (mypy 1.14.1, last for
  Python 3.8; ruff 0.8.6), configured in `pyproject.toml`. `tests/test_static_checks.py`
  runs `ruff check src tests tools` and `mypy src/darkblood` when installed; both are clean.
- Types: handler signatures come from their registration (architecture test);
  `gen_messages.py` also writes `messages/*.pyi` stubs; `wire.py` exposes the codecs
  as Python types under TYPE_CHECKING; each multi-mixin domain has a
  `service_base.py` declaring shared state and cross-mixin helpers; stored
  characters are `StoredCharacter` (TypedDict).
- State: `games/services.py` — each game server installs its own world, parties,
  shops and broker; the character store is process-wide. Unit tests without a
  server use `tests.common.fresh_services`.
- Bugs found by the tools: GM movetouser passed `char_id` (TypeError), instant
  delete of the selected character set a read-only property (connection drop) and
  left it in the world, launcher error callbacks used a deleted `except` variable,
  `__main__` imported RELAY_PORT through a module ruff cleaned. Broad excepts that
  hid errors were narrowed.

## Launcher GM target and Rune Slate (2026-11-29)

- A stale explicit GM target could run a command in the only open client.
  Reproduced on isolated saves: a command for offline KnightQA raised active
  LiveQA to level 31. The launcher now requires a matching hook or sends a
  supported server command to the bridge with the original character ID.
- LiveQA reached level 30 from the launcher command path. The same path granted
  `MMrk103` and `IAMk1R190`. The latter is also a Rune quest reward.

## Live fixes and guild founding (2026-11-29)

- Party invite refusals use client JERI codes (49 already in a party, 3 full,
  12 not leader); code 1 had shown "Unavailable character.".
- Spirit stones (Type 55) now send 2582 `eEGS_CHANGE_MAINSPIRIT_NOT` after the
  2039 ACK; the main attribute is stored as `main_spirit_item`. Where the login
  data carries it is not recovered.
- Character details `+0x24` is the guild UID and is now -1 for guildless
  characters; 0 had set requirement bit `0x10` in the founding check
  `0x00929C50`, so no party could found a guild.
- Guilds are shared records in the new `guilds` table (`darkblood.games.guilds`).
  Founding follows the client: 5121 -> 2151 (founder) / 5123 (others) + 2157 +
  2158; refusals go through 5122. The server pays 1,000,000 AR, gives grades
  (master 4, member 1), resends 2157/2158 after each town load and keeps bank,
  level, notice, join, leave and expulsion on the guild record. Headless:
  `tests/test_guild_flow.py`. Founding was verified live on 2026-11-29 with
  four native clients and Alonzo in Elwood Village. See the guild founding
  entry in [LIVE_CHECKS.md](LIVE_CHECKS.md).

## Missing Knight face and hair (2026-11-29)

- The isolated LiveQA save had neither appearance ID and showed no head in
  character select and town. KnightQA, created in the native client, had face
  `0x7E01BF4A` and hair `0xBC20C6CC` in its 2012 request and rendered a head.
- Stored Knights and their promotions now fill absent or zero appearance IDs
  independently. Stored custom values remain in use. A headless regression
  checks both the lobby (2009) and town details (2007). In the native client,
  the same level-30 LiveQA save rendered its head after reconnecting, both in
  character select and in Elwood Village. Other classes need their own IDs.

## Cleanup pass (2026-11-29)

- Party: `town_party(session)` (`games/party.py`) is the one answer to "who is in
  the client's party": the town party room (5003 and the 5054 accept path join
  it) merged with legacy 2100/2102 PartyManager members. Guild founding uses it.
- Unimplemented state-changing requests (27: crafting, trade steps, Steam package,
  storage share, megaphone, Monster Card/Cronos/Explore/Teaching/Citadel rewards,
  Arena SP item) answer JERI_INVALID_STATE instead of a success that changes
  nothing. Which client text each ACK shows for code 12 is not verified per handler.
- Shared helpers: `find_by_uid`, `take_from_stack`, `vacated_slot`,
  `rune_slate_notices`, `GameWorldManager.find_player_by_name`, named result codes
  in `results.py`; tests use `create_and_select` from `tests/common.py`.
- Split modules: `handlers/gm/` (character, items, quests, world), guild handlers
  (`guild.py`, `guild_admin.py`, `guild_siege.py`), pets (`pets.py`, `feeding.py`,
  `storage.py`), game data (`items.py`, `cash_items.py`, `pets.py`).
- Fixed a NameError in the 2448 daily rebirth coin refusal (missing import).
- Second pass: the dispatcher decodes typed requests (`@packet_handler(proto.XReq)`
  -> `handle_x(self, correlation, req)`; int opcodes or `raw=True` keep raw bytes);
  handlers import messages as `from darkblood.games.network import messages as proto`;
  `require_char(correlation, AckType)` sends the no-character refusal;
  `games/delivery.send_to` is the one path to other sessions (`WorldPlayer.online`);
  `reply(..., opcode=)` covers 5031 reusing the 5046 layout. The invented
  2100-2107 party handlers (client cheat opcodes) were removed. A test now fails
  on undefined names (it found the rebirth-coin import and a NAME_RE import in
  `game_data/items.py`).
- Stored characters: `CHARACTER_DEFAULTS` / `normalize_character` (player_management
  /characters.py) fill canonical fields on store load and create; 172 reads use
  `char['key']` (the `char_class` default had drifted between 0 and 1; WARRIOR is 0).
  `.get` stays for optional fields, partial records (`Character.from_dict`) and
  `{}` no-character fallbacks.
- Lobby frames are schema messages now: 5020 AuthenticateGameUserAck, 2403
  DbListAck, 2022 SquareListAck, 2009 CharListAck, 2013 CreateCharacterAck
  (byte-identical to the old builders). Still byte-built: the 5018 repeat and the
  5091 mail-result rewrite in dungeon rewards.

## Party drop-rate dialog (2026-11-29)

The room join reply and member-joined notice now set `bIsAllCharSameRate`
for rooms hosted by one server. Verified on two native clients that the
mixed-server warning no longer appears. The separate 0% Game Revenue
chat line still needs investigation.

## Full field audit (2026-11-29)

- First pass reduced previously anonymous schema fields from 159 to 126. Confirmed
  town target and duel vectors, CRONOS day maps, roster and notice fields, store
  currencies, party invite mode, award maps, and several `2007` fields. See
  [protocol evidence](PROTOCOL.md#field-audit-continuation-2026-11-29).
- Corrected the already-named daily dungeon count maps in `2007`, `2318`, and
  `2443` from strings to 32-bit map hashes. Stored character data uses map
  codes as before. The login's two generically named buff maps are the server
  buffs and the Monster Card inventory.
- `2007 +0x442` remains a candidate Broker expiration timestamp. No consumer
  was found in the login handler.
- The Arena leave reply, slot maps, wait filter, PvP rank columns, Monster Card
  options, pet slot and friend presence fields were recovered. Login now
  restores persisted bulk sale preferences and identifies the personal store
  opening item and Cash Paint duration.
- Next, trace the remaining lobby quest sets and card-page vector, the Arena
  combat and join records, and the dungeon and guild entries in the inventory.

## Unmapped-field audit (2026-11-28)

- Started from 162 anonymous schema fields. Mapped the Broker bonus listing count in
  `2007`, the return bag ID in `5077`, and the enchant option ID in `2256`, leaving
  159. Corrected the Broker duration
  field previously labeled as a life-skill reset timer. See the field audit in
  [PROTOCOL.md](PROTOCOL.md#unmapped-field-audit-2026-11-28) for the client call sites.
- The login field at `+0x442` has the same reader and position relative to the Broker
  fields as the expiration timestamp in `2398`. Its login consumer remains unconfirmed.
- `2256`: the enchant row and the confirmation dialog carry `nEnchantID`.
  The Lua binding `SendRemovePacket` forwards the ID through `0x005B7190`
  to `0x00797060`. The server decodes and logs it. Implementing enchant
  mutation requires recovering the item option storage and removal cost.
- Next field: look for a consumer or capture of `2007 +0x442` with a Broker
  bonus. The login setter reads the adjacent count and duration.

> Older per-session logs (2026-11-16 through 2026-11-21) were pruned to keep this handoff concise; they remain in Git history and their results are reflected in `README.md`, `docs/STATUS.md`, `docs/OPCODE_REGISTRY.md`, and `ROADMAP.md`.

## Recent verified changes (2026-11-22 – 2026-11-28)

- **Weapon dye removal cleared both parts (2026-11-28 night, user report)**: the coloring page sends its selected part index (page +0x22C) in the 2210 DyeInfo part, the same index `Lua_OnBtn_StartDyeing` (0x0051B830) reads the item +0x0C block by; Dye Removal now pops only that block. User report "the second part got the first part's colour": the stored dye block is {u16 part, ARGB colour at +2, effect at +6}. AdjustDyeingToMesh (0x00828CF0) colours hair (+0x4C), skin (+0x56) and item parts from +2 through 0x00825CD0 (alpha 0 = undyed), and the coloring page reads +6 of a dyed part; the 2210 request is {part, effect, colour} (live: part 1 effect 0x1ADCF3FC colour FF73C597 Premium; part 0 effect -1 colour FFC04E25). The server stored the request order, so the mesh got 0xFFFFFFFF and 0x1ADCF3FC (both near white). New `DyeBlock` (schemas/inventory.jsch) for 2211, items, hair and skin in 2007; the request keeps `DyeInfo` (part, effect, color). No stored dyes existed, so no data reset was needed. Live check pending: two colours on two weapon parts, skin/hair dye colour, relog.
- **Runes could not be equipped (2026-11-28 night, user report "nu pot echipa runes"; headless 337 tests, live check pending)**: the server log showed `equip item fail (MMrk000 does not fit slot None)`: `fits_equip_slot` knew no `MMrk` prefix. `DictMark:LoadSlot` (mark.lua) defines the Rune Slate: EquipIdx 23-27 Type 1 (SlotCnt 1-5, Lv 30/30/30/40/50, base count) and 28-30 Type 0 (SlotCnt 1-3, Agreement of Rune bonus count); the client's slate view (`0x00723DC0` loop, slot type 0x15 via `0x009E39F0`, sub-type `0x009C03B0`) draws the same base/bonus split. A rune fits slots whose Type equals its own mark.lua item Type (151 Type 1, 30 Type 0, new `assets/mark_items.tsv`); equip and drag refuse locked slots (`mark_slot_unlocked`). Live follow-up: the rune equipped (2043 slot 23) but the slate slot stayed empty. The item struct carries the rune options (Lua builder `0x006741F0`): +0x7F MarkAdvanID, +0x83 MarkAdvanRate, +0x87 MarkPenalID, +0x8B MarkPenalRate; ids are jhash of DictMark AdvantageID/PenaltyID, and the slate draws each slot from both records. `rune_options` now sends AdjValue as the advantage and a penalty (HYPOTHESIS: per-item roll, picked by uid when no `mark` is stored; rate meaning unrecovered, 1.0 sent). Live 2026-11-29: the rune shows in the slate and equips into a chosen slot when dropped from the bag; dragging it straight from one rune slot to another sends nothing (client-side, `Lua_OnBtnDrop_EquipFrame` 0x0055C5D0 path; no server request to answer). The slate opens sBaseCnt + 2 Type 1 slots (0x00723E20 `add cx, 2` on player+0x384), so sending the Lv 30 count 3 showed 5 open slots and the server refused slot 27; `mark_base_wire` now sends open slots - 2 (Lv 30/40/50 -> 1/2/3) in 2007 and 2620. Bonus slots (widgets >= 0x4B) need both that base counter and sBonusCnt to be non-zero in the same loop; verify the Agreement of Rune slots live. Open: the rate semantics, whether the client also checks `Demand1Class`/`DemandLv`, and whether the rune effect needs a server notice.
- **Late 2026-11-28 (headless 336 tests; live checks pending)**:
  - Merged PRs #110-#142 (CristianVita) after review; #118 needed `from __future__ import annotations` for Python 3.8. Deleted 122 merged remote branches and stale `origin/pr/*` refs. Kept unmerged: `codex/acknowledge-bag-sale-toggle` (one test commit after #117), `docs/cristian-handoff-2026-11-17` (PR #3 closed), `feat/shared-dungeon-room` (PR #12 merged by squash), `fix/hotbar-dungeon-results` (no PR).
  - Mail: the 2220 trailing bool is the request's open-window flag (login request 0 from `0x007AAC52`); setting it for unread mail opened page 0x44 mid-load and crashed at `0x006241E6`.
  - Pets: login sends the nurture pet (2007 pet block +0x0C) even when unsummoned (2471 only clears player +0x31C); duplicate/extra slot -1 pets are normalized into storage. Evolution follows `DictPet:LoadPet` (DemandPet/DemandLv/DemandAr, random branch, SkillID). Pet level cap 80 with the pet's own UPExp curve; `%petlv` clamped.
  - Items: item dyes return the dyed item in 2211 (Dyeing_out/in blocks at +0x0C, `0x00515B40` applies only hair/skin itself); ColorPattern 4 = Dye Removal (`assets/dye_items.json`). Equipment rolls `RandomAttribute` effects into +0x32 (`assets/random_attributes.json`), replacing UI_1355 "Effect when worn: Undecided".
  - Promotion clears quickslots of reset skills. GM channel accepts WM_COPYDATA from a non-elevated launcher (needs the rebuilt hook DLL).
  - Open: pet damage always 1 in live play. Pet attack comes client-side from `LoadPetStat` by pet level (rows read by `0x00A81060`); level 232 had no row. Needs a runtime trace if it persists at level <= 80.

- **Pets, random boxes and GM launcher params (2026-11-28 evening, user reports; headless 321 tests, live checks pending)**:
  - Pet energy follows `DictPet:LoadPetSatiety` (`assets/pet_energy.json`): Max 150, Burst 140, BurstCash 110. The pet gauge's orange segment is the Burst zone; the client picks the threshold by `bCashFood` (`0x00A773B0`, tooltip `0x0069B3B0`). Feeding adds the feed's `AdjValue` (`Ptfn1N1` +20 normal, `Ptfc1S65`/`Ptfc1Cash94` +40 special), consumes it, refuses a full pet; normal feed clears and special feed sets `bCashFood` (inferred from the tooltips). Pet EXP doubles only in Premium Burst (special feed and energy >= 110).
  - The `UI_QA_178` pet-vs-character level-difference rule is no longer applied (owner decision): every kill grants pet EXP.
  - `2492` selects a special feed stack for auto-feeding; the client keeps only its uid (`player+0x31D`, `0x007A0A20`) and no login packet carries it, so the server re-sends `2493` after each town load (`5124`) and eats one selected feed (unsolicited `2483`, handler `0x007815F0`) when a drain leaves the pet below 110.
  - `%petsatiety` persists satiety (0..150) and the flag on the active pet; 0 unsummons the summoned pet via `2479`.
  - 351 weapon/armour/accessory random boxes (`LoadRandomBoxState` with BaseClass/ItemType/ItemLv and N..M weights, no item groups) were consumed for nothing; they now roll an `item_equip*.lua` item (`loot.roll_random_box_equipment`; upgrade rolls not applied) or are refused and kept. Usability uses `DemandBClass` (`equip_index.tsv` column 5): `Demand1Class` has two chars per base class, so monster loot had picked items for the wrong class for every class but 0.
  - Launcher GM channel: an elevated client rejected `WM_COPYDATA` from the non-elevated launcher (UIPI, `ERROR_ACCESS_DENIED`, shown as a timeout); the hook now allows it with `ChangeWindowMessageFilterEx` (needs a client restart with the new DLL). The Params bar bounds known ranges (`gm_catalogs.PARAM_HINTS`), shows flags as 0/1 checkboxes and explains each argument on hover.
  - Live checks to do: pet gauge/Burst buff appearance, feeding messages, auto-feed in a dungeon, the 2493 restore after relog, equipment boxes, launcher GM commands against an elevated client.
- **0.5 -> 0.6 self-update fails with "name 'time' is not defined" (2026-11-28, user report)**: v0.5's `tools/launcher.py` download progress callback calls `time.monotonic()` without `import time` (the import arrived later, in `6851e68`), so the NameError aborts every update started from a 0.5 launcher. The installed 0.5 code cannot be fixed remotely: 0.5 users update once by hand (extract the 0.6 release zip over the install folder; data/ and darkblood_options.ini are kept) or with `python tools\updater.py --apply` (that path passes no callback). 0.6+ have the import. `updater._download_to_file` now drops a failing progress callback instead of aborting (`544167e`), and `tests/test_launcher_imports.py` flags stdlib modules used without an import in `tools/launcher/`; it found `shutil` missing in `launcher.py` `_build_hook` (portable installs deploying the prebuilt hook DLL would raise NameError), now imported. 317 tests.
- **GM commands: one launcher path through the client, client table recovered, missing cheats implemented (2026-11-28, user request "move them all to LIVE, remove the distinction, find wrong/missing ones")**:
  - Hook `client_hook/patches/gm_channel.c`: a message-only window "DarkBloodGmChannel" / "DarkBloodGm:<pid>" created in SteamAPI_Init; WM_COPYDATA (dwData 0x444247) runs the text on the game thread like the chat path 0x00547B38: GM auth 0x00450A90, Page_Cheat = 0x006DBFD0(0x37), executor 0x004F2D90 takes a `std::wstringstream` of the whole "%cmd args" line (first attempt passed a wstring and crashed in MSVCP80; stripping the % made lookups fail silently). MSVCP80 functions are read from live call sites (packer-rewritten `nop; call rel32`): wstring ctor 0x004DF2F7, dtor 0x00547B29, wstringstream ctor 0x00547B60 (str, 3, 1), ??_D 0x00547B95. Verified live.
  - Launcher: `launcher_app/gm_channel.py` finds the client by the TCP port the GM bridge now reports (`client_port`), `client_ops.run_gm_command` is the single path (bridge only for launcher-only `dualskill` and as fallback without the channel); LIVE/CHAT tags, the "Live Executable" filter and the clipboard path are gone. The param bar joins comma arguments (`ParamSpec.sep`).
  - Client command table: registration 0x004DDB00 (150 commands, texts CHEATDESC_* in cheat_st.dat), handler switch 0x004EF790 (jump table 0x004F2A64/0x004F2B5C). Argument readers: 0x004C7230 `>> int`, 0x004C7260 `>> i64`, 0x004C7290 `>> word`, 0x004C72C0 `getline(delim)` with `,` for itemcall, itemdrop, quest commands, missionclear, forceupgrade, proficiency, createguild, teachinfo. `%itemcall IbagU160 1` creates nothing; `IbagU160,1[,minutes]` works (live: `,2,5` sent period 5). GM_COMMANDS.md lists all 150 with the real syntax (27 were missing; quest commands, cash, pstoretime, pcroomui had wrong parameters; itemdrop is "Create item").
  - Server: 2093/2096 carry the quest code (wstr via 0x004C7950, the 0x1E struct tag has no byte); 2099 is wstr (dict +0x94, live "2015-02-23 15:42:11, ") + h32 quest id; the old handlers decoded u32 ids from those bytes and wrote `char["quests"]`. 2660 has a trailing i32, 5252 is empty, 2612 is h32 card id + i16 grade (card code resolved from the MCard items in looting/random boxes). New handlers: 2240 sharedepot (-> 2400, inferred fields), 2260 -> 2261, 2274 -> 2275, 2277 kick, 2279 -> 2280, 2281 -> 2282 (`reset_proficiency` shared with 2384), 2312 -> 2313 (ArenaGradeInfo 74 bytes: +0x04 EXP, +0x10 level, +0x12/+0x1A PvP points, from 0x009447C0), 2316 -> 2317, 2375, 2378/2379 (stored, sent by 2007 +0x40C), 2396 -> 2397 account cash, 2412 (mission code like 2113), 2414 -> 2415, 2430 dungeonmaster (best difficulty per dungeon in history), 2486 -> 2487, 2560, 2612, 2670 -> 2671, 5115 alldrop (`loot.roll_drops(all_drop=)`), 5116. ACK readers from the handler asserts (0x004CA9A0, 0x004DAB80, 0x004EDC60, 0x004EDF00, 0x004EE320, 0x004CD250, 0x00775AA0, 0x004EE570, 0x00780DD0, 0x0061A8E0 2097 = iQuestID); 2241/2376/2413/2431 have no client handler and are not sent.
  - item_fields.tsv and the Lua fallback now include the LoadItem tables of making/fishing/arena/mark/monstercard.lua (+283 rows), so itemcall resolves ores and fish (live: `IMnr20N` was "Can't perform" before). 315 tests; live check W23.
- **Release v0.6.0-alpha (2026-11-28)**: tagged at `bf116c2`. The first tag run failed on Windows only: `test_manifest_write_failure_leaves_previous_release_intact` compared `path == root / marker`, but the runner's temp dir is an 8.3 short path (`RUNNER~1`) that `apply_zip_archive` resolves, so the patch never matched (CI runs on Ubuntu and missed it). The test now compares resolved paths; the tag was re-pointed and the release built. Kept as alpha, not beta: shared dungeon instances, monster AI/damage and 22 live checks (incl. this release's crafting, Premium inventory and item divide) are still open. Proposed beta bar: party members share a dungeon instance, and the pending live checks pass.

- **Launcher item picker: materials and category menu (2026-11-27, user report "itemdrop dropdown does not show materials")**: `gen_gm_reference.py` never read `making.lua` (53 crafting materials: ores `IMnr`, wood `IMai`, gems `IGem`, plants `IPnt`, liquids `ILqd`...), `fishing.lua` (49 fish/bait/permits), `arena.lua` (13) or `mark.lua` (181 skill runes `MMrk`), which also hold `DictItem:LoadItem` tables; they are now sections of `docs/gm_ids/items.md` (4534 items). The parser also entered one-line empty tables (`LoadItem({})`) and kept reading the next section. The `SearchableIdPicker` popup has a **Category** menu built from the catalog's `##` sections (`gm_catalogs.catalog_categories`): Equipment is a cascade (all, each level range, then Weapons/Armor/Shields/Accessories from the ID prefix), and the choice is kept between openings; `search_catalog(..., category=)` filters. Catalogs without sections (monsters, skills, ...) show no menu. Tk smoke run (menu invoke, filter, pick, reopen) and 314/314 tests.
- **Premium inventory (`2392`-`2395`, `2714`, `2007`; 2026-11-27, user question "what is the Premium section of the inventory for?")**: UI_2419 "Premium inventory" / UI_2420 ("Once items are moved from your premium inventory to your character inventory they cannot be moved back") is the Cash Shop delivery storage. Asserts: `2714` = `vecCashItemOut >> bFailExist >> bAuthorized` (0xC9F858; the old `values`/`flag`/`applied`), `2393` = `vecCashItemOut` (handler 0x00557AE0), `2395` = `vecCashItemOut >> vecItemOut` (0x00558450, Items 0xE4 bytes, inserted by 0x00835990 like 2037), `2394` = `<< m_nUnlockCashID` (sender 0x0054EA30, u32). `UnlockCashItem` 0x00559D80 sets m_nUnlockCashID from the clicked cell's `ProductID` attribute, so `vecCashItemOut` is a `vector<u32>` of DictCash ProductIDs (reader 0x004D6E60), stored at inventory +0x38 by 0x00830300 (whole-list replace). `2007` passes its +0x428 vector (old `u32_vec_b`, reader 0x004DA660 -> 0x004D9610 -> 0x004D6E60) to 0x00830300 at 0x007AA85D, so login restores the list. No sender of `2392` was found; `2699`/`2700` have no handler in this build. Server: purchases (`2712`) append to `account_data['cash_items']` (per account: inferred from UI_2420's wording) and `2714` carries the list (the bag delivery via `2037` is gone); `2394` checks the list, catalog and bag room (63/442/67), moves the product's item(s) with `add_reward_items` and answers `2395`; `2007` fills `cash_items`; `2392` answers the list. 312/312 tests; live check W22 pending (user testing by hand).
- **Item divide `2250` (2026-11-27, user report "divide item does not work")**: the handler was a stub answering success without splitting. Sender `0x007959F0` writes its arguments in order (`i64`, `i64`, `i32`, `i16`); the inventory caller `0x0055D5B3` passes source UID, destination bag id, the free cell found by `0x005509F0` (-1 when none) and the 16-bit amount. Live: `9, 3, 3, 1` (split 1 of `Hunter2`/`NewElf`'s `Ihppa0000` x2 into bag 3 cell 3); the schema had `count`/`slot` swapped and named the bag `dest_item_uid`. The server now moves the amount into a new stack in that cell (bags; depot via the drag destination rules) and sends both records in `2251` (handler `0x0077F570`, same as `2037`). Refuses the whole stack, occupied/out-of-range cells and equipment. Headless; re-check live.
- **Chat item links, CI progress check, card book data (2026-11-27)**: user report: clicking an item link in chat did nothing. `5040` carries the linked item's UID at jChatInfo `+0x8A` (live: 9 = `Hunter2`'s `Ihppa0000`, "[HP Potion for training]") and -1 at `+0x82`/`+0x92`; the chat display `0x005402D0` gives the line the attributes `CharUID` = `+0x82` and `ItemInfoID` = `+0x92` (only when `+0x92 != -1`), and the click handler `0x0053D790` sends them as `6028`. `5041` sent zeros there, so clicks asked `6028 (0, 0)` -> 63. `5041` now carries the sender's char id and the item UID; `6028` already looks the item up by UID. Re-check live (W6). CI failed on `gen_progress.py --check` after the `life_skills.py` docstring change (README module tree); regenerated. The user's new character did not see `Warr`'s two cards: they were stored on the character in the format before `8aea2b3` (per-account book). No migration code: the local `data/darkblood.db` was edited once (server stopped, backup `data/darkblood.db.bak-before-cardbook-20261127222432`) to move them to the `OfflinePlayer` account book. New characters having Avatar Making (9005), Quality Stone Making (9006) and Fishing (9009) is expected: they are the `BaseSupply=1` professions (`DemandLv 1`).
- **PRs #90-#109 integrated (CristianVita, 2026-11-27)**: all 20 reviewed and merged with `--no-ff` merge commits ("Merge PR #N: title"; their own commits are conventional `fix(...)`). Conflicts: `docs/SESSION_HANDOFF.md` (#90, kept both edits), the fishing bag check (#91, its last-bait freed cell combined with `slots_needed(..., inventory)` stacking), `tests/test_options.py` (#108, both tests kept). Follow-up `44ba316`: the #95 booster test used `char['monster_cards']` and the shared `OfflinePlayer` card book (the book is per account since `8aea2b3`), #101 quest offer items count room in existing stacks, and a #109 drag-merge across the depot refreshes quest counters. Launcher changelog (`06f9b14`): the GitHub API feed now skips merge commits like the local `git log --no-merges` feed, and `vitacristian24@gmail.com` maps to `CristianVita`. 310/310 tests.
- **Life skills / professions audit: crafting, learning requirements, fishing hole checks (2026-11-27)**:
  - Client crafting flow (static, hash-verified analysis fixture): `JAppPageMakingKairo` update `0x00727140` sends `2177` (`0x00727551`: recipe Kairo id + `-1`) or, in mode 2, `2496` (`0x00727510`: Kairo id). It refuses first when AR is below the Kairo's `+0xAC` (BuyPrice) and repeats N crafts 1 s apart. The only other `push 0x881` sites (`0x60425E`, `0x6CFEBF`) are assert line numbers, not senders. `2178` handler `0x0080BC30` / `2497` handler `0x005C60C0` branch on the Kairo kind (0 gathering, 1 making). For making, `KairoResult +0x1C` (confirmed in assembly: struct at `esp+0x120`, test `[esp+0x13C]`) is **success**: set = apply proficiency `+0x1E` and show `GAME_299` "Congrats! You've successfully crafted %s!" per notice; clear = `GAME_300` "Failed to make item and acquired %s!" or, without notices, `GAME_365` "...all materials have disappeared". `2529` handler `0x00776400` calls the same `JProficiencyMgr` setter `0x0073A730` for any proficiency type (message "<profession> Experience has increased (N)").
  - `loader.lua_tables` reads every `assert(<loader>(...))` section: `making.lua` splits `DictKairo:LoadMaking` over 9 sections and `DictSkill:LoadSkill` over 10 (`lua_table` read only the first, 236 of 1947 recipes). `assets/life_targets.json` now has `making` (1947 recipes: Armor 854, Magic Stone 360, Avatar 277, Weapon 250, Potion 112, Accessory 89, Quality Stone 5), `recipes` (Type "m" recipe skills: DemandLv, DemandSkill) and all profession levels (Type "p", incl. 9000-9006 MaxProficiency, previously missing, so crafting proficiency would have been capped at 0).
  - `LifeSkillHandlers.handle_making` (`2177` and `2496`): requires the recipe skill (`ReqSkillNameIdx`/`ReqSkillLv`), `ReqProficiency`, BuyPrice AR (`NOT_ENOUGH_AR` 168), all `ReqItem` in the bags and room for the product; rolls `SuccessRate`, then one `ItemIN`/`FailIN` entry by weight (each list sums to 1); consumes materials (`take_bag_items`, used-up stacks sent with count 0) and AR; adds Success/FailProficiencyUp (x `life_proficiency_rate`, capped). Failure proficiency goes out as `2529`.
  - `2050`/`2697` learning now enforces the dict requirements for profession levels (`DemandLv`, `DemandProficiency`; e.g. Mining lv1 needs character level 20, Weapon Making lv2 needs 30 + 200) and recipes (`DemandLv`, `DemandSkill` profession level). `2384` reset also drops recipes learned through the reset profession (inferred).
  - Fishing start now also checks the hole's `ReqSkillIdx`/`ReqSkillLv`/`ReqProficiency`. Special holes need Type 47 permits (`ILicR5`-`7`, "Fishing permit", AdjValue = hole id, time accumulates); the client page refuses without one (`UI_2952`) and the server has no license state yet (`2541`/`2542`).
  - Gaps: fishing permits and boost items (`AddGroup`), `DictKairo:LoadRegenrevision` (`Gathering`/`Normal` RegenValue 0.7/0.9 per proficiency type, meaning unknown), `2281` cheat init proficiency. Gathering `ReqItem` lists and node `ReqItemID` are empty in the data. 298/298 tests pass; crafting is headless-only (W21).
- **Gathering bag-full fix (item stacking), live game multipliers, and client/server cheat categories (2026-11-27)**:
  - User report: mining/gathering "succeeded" in the mini game but failed. `logs/wire.jsonl` showed `gathering refused (ge00001: bags full)`. The character had one 5-cell bag, and every gather took a new cell because `add_reward_items` never topped up stacks. Recovered `DictItem:LoadOverlap` (`item_overlap.lua`: stack size `Count` keyed by ItemID prefix `CodeID + SubID`, e.g. `I`+`Mnr` = 1000, `I`+`Rid` = 10, bags 1) into `assets/item_overlap.tsv` (`export_assets.export_item_overlap`, `item_stack_limit`). `add_reward_items` now tops up same-code stacks in the inventory bags before using new cells and returns those records with their new count (sent as uid-keyed item updates, the path already verified live by fishing bait decrements). `slots_needed(items, char)` counts only new cells; gathering, fishing, stores, cash shop, dungeon card rewards, random boxes and stalls pass the character. Items with no overlap rule keep the old behaviour. `2036 DragItem` onto an item with the same stackable code now merges (fills the target up to the overlap Count, leaves any remainder in the source cell, clears the source cell with an empty record when fully merged); a full stack, different code or equipment slot still swaps. Live 2036 before the fix: `uid=31 -> c=3 s=1` (both `IMnr20N`) swapped. Not yet re-verified in the client.
  - Proficiency is granted and persisted (DB: `Warr` Mining 0.53, Gathering 0.80); it looked missing because `SuccessProficiencyUp` is 0.267 / 0.133 / 0.067 per gather (n0 / n1 / n2–n3), while the UI shows whole numbers and level 1 caps at 200.
  - New `options.NUMERIC_OPTIONS` (`[server]` in `darkblood_options.ini`, clamped, re-read when the file changes via `options.number`): `life_proficiency_rate` (x gather and fishing-item proficiency, still capped by `MaxProficiency`) and `gather_respawn_time` (x `RegenSecond`; regeneration checks now measure from the last check, so a change applies at once). Both default to 1 and apply live after **Save Config** (no server restart).
  - Launcher Patches tab: categories split into **Client-side Cheats & Hacks (Client hooks)**, **Server-side Cheats (Server)** (`gm_mode`), **Game Multipliers (Server, applied live)** (numeric rows with an entry and x0.5–x10 presets), and **Server Behaviour**.
  - `tests/common.py` points `DARKBLOOD_OPTIONS` at the temporary dir so the developer's ini never changes test results. 295/295 tests pass.
- **Launcher GM Commands searchable ID parameter pickers & command pinning (2026-11-27)**:
  - Added `tools/launcher/launcher_app/gm_catalogs.py` (lazy-loaded parsers for all 7 `docs/gm_ids/*.md` catalogs: items + equipment, monsters, skills, quests, buffs, NPCs, mounts, plus `parse_command_params`, multi-token ID/name search, and `data/gm_pins.json` persistence with auto-suggested labels) and `SearchableIdPicker` in `tools/launcher/launcher_app/widgets.py`.
  - Wired a dynamic **Params** bar above the `%command` input in `tools/launcher/launcher.py` (`_build_gm_param_bar`): ID parameters render as searchable dropdowns showing `ID — Name`, enum parameters (`weapon | cloth`, `on | off`, etc.) as dark option menus, and scalar arguments as compact inline inputs that keep `%cmd` synced in real time. Added **★ Pin** (dark modal: new pin with a custom label, or **Add to: <existing pin>** to append a step) and a **★ PINNED** bar. Pins are macros: `data/gm_pins.json` stores `{label, commands[]}` and the pill shows `·N` for multi-step pins. Left-click runs the steps in order on a worker thread with a 0.3 s gap, stops at the first bridge error, and copies client-only steps to the clipboard. Right-click opens the macro editor (rename, add/update/remove steps, ▲/▼ reorder, `+ Current %cmd`, ◀/▶ move the pin, Save & Run). `✕` unpins. The old single-`command` pin format is no longer read (re-pin or reset `data/gm_pins.json`). Included `docs/gm_ids/*.md` in `tools/launcher/build_release.py`. Verified with `tests/test_gm_catalogs.py` (290/290 tests) and a Tk smoke run with a fake bridge (sequential run, stop-on-error, client-only clipboard, both dialogs rendered).
- **Pet dungeon Energy drain (`2479 PetConsumeSatietyNot`) & EXP level-diff rule (2026-11-27)**:
  - Verified `2479 eEGS_PET_CONSUME_SATIETY_NOT` (`0x0079F980`: `nPetUID >> sConsumeSatiety`, stores remaining satiety via `0x009524F0` and auto-unsummons when `<= 0`).
  - Summoning a pet inside a dungeon (`2468 -> 2469`) or entering a dungeon with a summoned pet (`5013`) now consumes 1 Energy immediately, and `GameSession.tick_timers` drains 1 additional Energy every 30 seconds via `2479`, auto-unsummoning at 0 (refusing summons at 0 Energy).
  - `grant_pet_exp` (`src/darkblood/games/handlers/pets/pets.py`) grants pet EXP on every kill; Premium Burst doubles it (superseded 2026-11-28: the level-difference rule was dropped and the bonus needs energy >= 110).
- **Fix Card Booster Pack (`Type=58`) client crash, Card Collection (`2601`/`2608`/`2617`/`2619`) & Expand Card Inventory (`2615/2616`, 2026-11-27)**:
  - Live crash (`hook_log.OfflinePlayer.txt` + `logs/wire.jsonl`): using `IRanCashEtc260` (Card Booster Pack, `Type=58`) crashed at `0x00B06784` (`ecx=0x35C`, caller `0x0061414B` inside `JAppPageRandomBox::ShowResult` `0x00614030`) when the server replied with `2196 RandomboxResultItemNot(..., is_jackpot=True)`.
  - Disassembly of the client `UseItem` switch (`0x00839EF4`, jump table `0x0083E600`) confirmed `Type=6` random boxes (`0x00839F68 -> 0x0083A020`) open `Page_RandomBox (0x41)` before sending `2038`, whereas `Type=58` Monster Card Booster Packs (`0x0083A0F8`, 13 items, all dropping `MCard*`) check Monster Card bag space on `Page 0x93` (`JAppPageMonsterCard`) and send `2038` directly without opening `Page_RandomBox`, so `0x00AD7C90(4)` returned `NULL` in `2196`.
  - Updated `ConsumableHandlersMixin` (`src/darkblood/games/handlers/inventory/consumables.py`) to detect `Type == 58` boxes, store the rolled `Card*` in `char['monster_cards']` and `char['monster_card_album']`, and send `2603 MonsterCardChangeListNot(from_random_card=True)` (`0x00607BB0 -> 0x005E2F20`) + `2619 MonsterCardInsertAlbumNot` (`0x00604850`), while keeping `2037 + 2196` for `Type=6` random boxes.
  - Moved `2602 MonsterCardListAck` (`0x00603C40`, `vecDeck >> map<i64,MonsterCardInfo>`), `2609 MonsterCardDeckAck`, and `2618 MonsterCardAlbumAck` (`0x006046A0`, `vector<h32>`) from `commerce.jsch`/`stores.py` into `pets.jsch`/`cards.py` and backed the Card Book (`monster_cards`, `monster_card_album`, `monster_card_max_slots`) with a new per-account `account_data` SQLite table (`SqliteCharacterStore.account_data`/`save_account_data`) so cards, collection album, and expanded slots are shared across all characters on the account while `monster_card_deck` stays per character (tracking equipped `owner_uid` across `2610`/`2613`). Mapped `+0x4AB` (`monster_card_add_slots`, `0x005DE1B0: BaseSlotCount(60) + this`) in `2007 SelectCharacterAck` (`schemas/lobby.jsch`). Also wired `2604 MonsterCardInsertReq` to consume `MCard*` items and send `2603` + `2619`.
  - Fixed `2615 MonsterCardExtendSlotReq` (`0x005FDD6B` sends an empty `bare` body; previously declared `i16 count`, causing `bad-request` on Expand Card Inventory) and applied `DictMonsterCard:LoadSettings` (`BaseSlotCount=60`, `+10`, `SlotLimit=200`, `SlotExtendPrice=500000` AR). Card insertions and booster rewards both check the shared account limit before consuming the source item. Simultaneous openings from the same account compete for the same free slots. Verified headless (284/284 tests); pending live re-check.
- **Fishing proficiency items and MCP tools (2026-11-27)**: a catch adds no proficiency (DictKairo:LoadFishing has no gain field; the earlier +1 was an assumption). fishing.lua Type 46 items (Red Shrimp `ISfiS20`, Starfish, ... "Increases the proficiency of the fisher by N when used", N = AdjValue 1/2/4/8/16) now raise proficiency 9 on use (2038) and send 2529; 2529 carries the total (0x00776400 -> JProficiencyMgr 0x0073A730 stores it and shows "Fishing Experience has increased (N)"), capped by the Fishing skill's MaxProficiency. Reported live: using a shrimp left the fishing experience at 1 (fixed headless, re-check live). MCP server 0.3.0: `game_start` data_dir/client_only, `game_stop` client/server only, `test_character_create` (`tools/automation/test_data.py`, refuses data/), `client_breakpoints`, `client_strings`/`client_text`/`client_callers`/`client_decompile` (`tools/reverse/client_inspect.py`), `codegen_check`. The bp tracer armed breakpoints but logged no hits in this session's town load (even in the generic dispatcher 0x00787310); investigate before relying on it.
- **Fishing and gathering (2026-11-27)**: town GTargets now come from the maps (`tools/client_data/extract_gtargets.py` → `assets/gtargets.tsv`: `.map` = 32-byte header + zlib; object record `03 80 80 | uid | ResourceNum | ResourceIdx | layer | ... | x | y`; (ResourceNum, ResourceIdx) selects the DictTarget entry). The hand-written `gtargets.json` sent 6/0/55 targets for Act1/Act2/Act4 out of 162/303/364. `LifeTargetState` (`server.life_targets`) keeps fishing holes and crafting stations active and ~EnableRate of each gathering kind, regenerating via the session tick and `5126` (same reader as 5125). Client logic (static): `0x007F83D0` hides an inactive AlwaysShow=0 target; gathering (type 0) needs state 0 (`0x007F7700`: skill, level, proficiency, Kairo list); fishing interaction is geometric + DemandLv (`0x007EEF70`). **Fishing verified live** with a temporary data dir (`DARKBLOOD_DATA`, level-15 test character): Space at "Elwood Fishing Ground" opens the Fishing page (Bait slot + optional Boost), `2523` = hole id, jhash(hole id), bait ItemID (`ILurN1`), -1; the server answered 2524 and later 2527 ("You've acquired Mica Fool Fish. Fishing Experience has increased (1)"). The client sends 2523 once, so the server runs the cast loop (cast = MaxTime − bait AdjValue, one carried bait per cast, 2528 JERI_FISHING_04 when carried bait runs out, 2525 stops. Depot bait stays in storage). `KairoResult` +0x1C/+0x1D/+0x1E renamed proficiency_changed/jackpot/proficiency (2178 handler `0x0080BC30`); 2527 is not ok_only. **Gathering is headless-only**: W19 in LIVE_CHECKS. Assumptions in code: EnableRate/RegenSecond/RegenProb semantics, 2177 `param` = node UID, boost item ignored. A catch adds no proficiency (`DictKairo:LoadFishing` has no gain field); fishing proficiency comes from using the caught Type 46 items.
- **PRs #40-#89 integrated (CristianVita, 2026-11-27)**: all 50 reviewed and merged with merge commits (GitHub closed them as merged). #72/#73/#83/#88 were ported into the `handlers/quests/` package; the load-time migrations in #40 (item `owner`) and #65 (`in_stall`) were dropped (no migration before the first release). Two test patches targeted `client_dict` although the handlers import the functions at module level; they now patch the using module (the #72 test had passed without exercising its fix). 274/274 tests.
- **Launcher restart after a self-update (2026-11-27, reproduced)**: the one-file launcher restarted itself with the inherited PyInstaller environment, so the new process reused the parent's `_MEI` directory, which was deleted when the parent closed (`DLL load failed while importing _sqlite3`; a manual restart worked). `updater.relaunch_env()` sets `PYINSTALLER_RESET_ENVIRONMENT=1` and drops `_MEIPASS2`. A minimal PyInstaller 6.21 one-file repro failed without it (`No module named '_sqlite3'`) and passed with it. Takes effect from the release that contains it (the restart into that release still runs the old code).
- **Second refactor pass (2026-11-27, headless)**: `handlers/quests.py` split into a `quests/` package (`start`, `objectives`, `complete`, `promotion`, `journal`, `wire`, `npc` = former `quest_npc.py`; the dispatcher maps the same 365 opcodes to the same methods). `stores.py` loaders use `bundled_asset` (outputs identical on both paths; the 4 stores absent from `stores.tsv` are empty in `storelist.lua`). Removed `except Exception: pass` around the stall broadcast, the 2006 town spawn and the 2227 mail notice; per-peer guards catch only connection errors. Stall notices went to square 1 everywhere, now the seller's square and layer. Remaining literal `result=1` named (delete/undelete keep NO_EXIST_CHAR, stall/broker/GM item call use INVALID_STATE). League ladder (`2551`/`2553`) built from stored characters past placement (10+ games) instead of ten invented players; `LeagueRankEntry` +0x28 is the server id (`0x00627DE0`, fallback GAME_434 "Other server"), +0x3E the win streak (UI_ARN_030), from the row renderer `0x00492EF0`; 2553 sends -1 ("Not ranked") in placement. Nothing records league results yet (ROADMAP P9). Live checks W17-W18. `../darkblood-client-data/lua_src/data/dict/quest_act1.lua` was found deleted (left over from the old test bug; tests now use temp dirs) and was restored the same day.
- **Function-local imports hoisted (2026-11-27)**: 105 of 108 imports inside functions moved to module level, each checked by importing every module from several entry points; duplicates merged. The 3 that remain break real cycles and carry a comment naming the cycle. pyflakes shows no new warnings; 259/259 tests pass and `run_server.py` starts. Remaining candidates in `ROADMAP.md` P9.
- **Refactor backlog completed (2026-11-27)**: gold helpers (`gold_of`/`add_gold`/`spend_gold`; missing gold is 0 everywhere, the shop and guild assumed 100000); guild bank fixes (deposits without AR credited the bank, an empty bank paid out the requested amount, and `2180`/`2182` sent the bank total where `0x00794250`/`0x00794470` write the player's AR); named result codes replace the 42 literal `result=1` (1 shows "Unavailable character"); `ArenaState` on the server instead of class attributes; `arena/` package and feature modules (`dungeon/gate.py`, `inventory/consumables.py`, `character_select.py`, `quest_npc.py`); the three longest handlers split into steps; `bundled_asset` flattens 19 loaders (all 36 loaders verified identical on both data paths); typed messages for every former `struct.pack` reply (`2002`, `2017`, `2102`/`2104`/`2106`, `2119`, ok_only `2007`/`2449`). Live checks W15-W16.
- **Refactor pass (2026-11-27)**: one cached quest mission table replaces five duplicated parsers (outputs verified identical on the TSV and Lua paths); `Character.gold` reads `char['gold']` and the stale `u66` mirror is gone (quest completion and login used it, so unmirrored gold changes were lost; new characters start at 0 AR); 166 function-local message imports hoisted; dungeon/arena/shop session state declared in constructors; `5052` now reopens the last gate and reads the real `dungeon_history` (both were broken). Party members also remember the gate they entered with the leader. `5053` active quests are `set<h32>`; `loader.tsv_rows`, `loot._equip_pool`, `arena._team_ack`. **Tests now always use temporary `DARKBLOOD_CLIENT_DATA`/`DARKBLOOD_DATA`**: with the old `setdefault`, running the quest tests with `DARKBLOOD_CLIENT_DATA` set overwrote and deleted `../darkblood-client-data/lua_src/data/dict/quest_act1.lua` (restore it with `git -C ../darkblood-client-data checkout -- lua_src/data/dict/quest_act1.lua`). Remaining refactor backlog in `ROADMAP.md` P9.
- **Integrated PRs #27-#39 (CristianVita, 2026-11-27)**: mail attachments stay in the inbox when the bags are full (#29); buyback keeps durability/upgrade/quality (#30); Fortress challenges refill per elapsed day (#31); max-level pets get no EXP notices (#32); malformed saved play options fall back to defaults (#33); bag UI order persists (#35); an empty bag stays equipped without a free cell elsewhere (#36); clears after midnight count on the new day (#37); pet depot swaps persist (#38); launcher release notes and changelog fixes (#27, #28, #34, #39). Merged on top of the field-recovery batches without conflicts; the full suite passes.

- **Release notes (2026-11-27)**. Rebuilding an older release uses the closest version tag reachable from the build commit and excludes the version being built. A test with three tags verifies that the middle release includes its own change even with the newer tag present.

- **Field recovery, batch 6 (2026-11-27)**: `jGuild +0x29` is the member's guild grade (`player +0x234`, `JGuildManager +0x10`, read by `Lua_TryChangeGrade`); `0x0091A150` maps the other `jGuild` fields onto `JGuildManager` offsets (noted for later UI tracing). GM `2060 vecDropItem` is `vector<ItemDropEntry>` (same reader `0x00A509E0` as `5064`).
- **NPC shop buyback capacity (headless)**: A full bag accepts buyback (2071) when the purchase fits in compatible stacks. The inventory regression verifies the quantity and AR charge. Live confirmation remains open.
- **Field recovery, batch 5 (2026-11-27)**: `5040`/`5041` jChatInfo typed end to end; the `+0x55` sub-struct is paint data from `JAppPagePaint::SendMsg` (`0x005FF4B0`: flag, `vector<u32>`, `vector<u8>`) and is now echoed to recipients; the old wire test fixture was one byte short. `jGuild` (`0x00A49A10`, consumed by `JGuildManager::OnGuildInfoNot` `0x0092A2A0`) and the `2158` member record (`0x00A49950`) are typed (the `raw[64]` could not match a struct with two strings); `0x0049F7F0` is the `JGuildManager` singleton. `RepurchaseItem` (`0x00A1ECA0`) types `2066 vecRePur` and `2591 vecReItem`; reopening a shop now lists this session's sales. Live checks W13-W14.
- **Duel opponent replies (headless)**. Challenge (`5101`) and refusal (`5113`) replies use the referenced character's stored name, class, and level.
- **Field recovery, batch 4 (2026-11-26)**: `2570` is `eEGS_FRIEND_BLOCK_LIST_REQUEST_ACK` (`mapFriendBlockList`, `map<i64,FriendEntry>`), moved from the guild schema (was "GuildOrAttendanceAck") and filled from `blocked_friends`. GM `2062`/`2064` `vecCheatSkill` are `vector<LearnedSkill>` (2064 now returns the learned skill), `2491` skills `vector<u16>`. Refactor helpers added this session: `BaseDomainService.send_to`/`find_char`, rooms `_reply_and_sync`; backlog in ROADMAP P9. Next: remaining lobby `2007` fields, `5041` jChatInfo (reader 0x00A53490), `2157`/`2158` guild records (0x00A49950), commerce `StoreRecord`.
- **Field recovery, batch 3: arena (2026-11-26, asserts + reader walks)**: `5098` now follows its assert (jDuel, both skill maps, both proficiency vectors, both levels, relay address; the earlier layout stopped after one map) and is filled from both characters. `5146` gained the missing `jRelayAddr`; `2309` is `vector<RoomMemberInfo>` plus the missing `m_iCurPage`; `2551`/`2472` season time is `DateTime6`; `5173` maps typed (`learn_skills`, `quick_slots`, `league_infos`; `mapSubCharInfo` documented). Joining a room that has already closed returns `ROOM_NOT_EXISTS`. Live checks W10-W12.
- **Field recovery, batch 2 (2026-11-26, client assert strings)**: a scan of every handler with unmapped fields for `Invalidation in jEvt.Read() >> ...` strings named `5070`/`5352` (level, job, novice), `5362` (slot, `vector<u32>` monster ids), `5366` (layer id and float `fX`/`fY`; the i16 layout was 4 bytes short), `2129` (`vector<Item>`), `2007` `vecInsertItem`, `5135` (6-byte address, was `raw[24]`). `6028` is `nItemInfoID << nTargetCharUID << own UID` and `6029` returns a full `Item` (was 16 zero bytes); the server now looks the item up on the target. Trade/teaching requests send the real target name/level/class. Refactor: `char_id_from_uid`/`find_char` moved to `BaseDomainService` (was `PartyHandlers._char_id`, used from other mixins).
- **Field recovery across domains, batch 1 (2026-11-26, static + headless)**:
  - `2007`: consumers traced in the handler assembly (esp tracking corrected against known anchors). Named `pcbang_coin_remain` (+0x217, same setter as `2449`), `personal_store_expire_sec` (+0x40C, `JAppPagePersonalStore::SetExpire` `0x00603130`), `broker_extra_listing_remain_sec` (+0x43A, `0x005A3FE0`, corrected in the field audit above), and the `jAchieveTotalInfo` block (+0x3EB, same reader as `2328`), which login now fills via `achievements.total_info`. Other consumers are noted per field. `build_select_char_ack` was refactored to normalise the character once.
  - Pets (asserts): `2481` is `vecItem >> satiety >> bCashFood`; `2485` ends with `nCurAr` (the server sent a pet UID there; now the player's AR); `2511` starts with `vecItemOut`; `2351` ends with `nMonsterID`; tame lists are 8-byte entries and are now sent. Taming inserts honor the requested slot, including slot zero. Pet skills are `vector<u16>`. Kills grant EXP notifications only below the pet level cap.
  - Stalls: `jPersonalShop` (`0x00A55D70`) had a date where the client reads a 6-byte address and a bool where it reads 4 bytes, so the `2341` title was misread; fixed. `5051` names the inviter flags and stress bonus (RoomMemberInfo layout).
  - Personal shop listings stay in the active stall roster. Partial sales leave a normal inventory stack for character selection (stores saved by older builds are reset, not migrated).
  - New live checks W1-W5 in `docs/LIVE_CHECKS.md`.
- **Remaining dungeon fields and live-check list (2026-11-26, static + headless)**:
  - New [`docs/LIVE_CHECKS.md`](LIVE_CHECKS.md): the single list of headless-verified behaviour still to confirm in the client (dungeon rooms/party runs, rewards, other domains, basic checklist). Update it after each live session.
  - `5018`: `mapGuildPersonCnt` is `map<u32,i64>` (`0x005EAAC0` chain, as `2329`), `vecBonusMonster` is `vector<u32>` (`0x004D6E60`). `5091` block is the `AddedItemNotice` struct (`+4` quality). `5004`/`5035` `bIsAllCharSameRate` and `5036` result named. `5359` named from assert `0x00CD9BB8`: `explore_points` `map<i64,u32>`, `explore_rewards` `map<i64,map<i64,AddedItemNotice>>`, `send_stress` `map<i64,u16>`, `total_max_stress`. Explore `mapReward` (2654/2655/2663) is `map<i64,AddedItemNotice>`.
  - `2517`: `KeepBuffChange` (32 bytes: uid, remain_ms, client-computed end, u64) and `KeepCooltimeInfo` (u32 id, narrow string, i64, f32, f32, u64). The old `raw[24]` was too short. Added the `astr` wire type (narrow `std::string`, reader `0x00B359B0`). `2641` element: u32 + 4 bytes.
  - Layouts documented but left as `map<?>`/`vector<?>`: Cronos date-keyed info maps (struct keys unsupported by the generator), clear-rank member map and `vector<wstr>`, `5061` second `vector<i64>`. Fields shown to be unread by the known consumers are annotated (`SingleReward +0x00/+0x1C`, `RoomInfo +0x34`, `RoomMemberInfo +0x34/+0x3C/+0x44`). Dungeon unmapped: 32 -> 25.
- **`tools/` reorganized into folders (2026-11-26)**: `automation/` (gamectl, multibox, mcp_server, headless_client), `launcher/` (launcher + launcher_app, updater, build_release, dashboard), `codegen/` (gen_*, extract_*), `client_data/` (jpk_*, build_client_data, export_assets, dbmesh), `reverse/` (Ghidra scripts under `ghidra/`, decomp.ps1, stubs, symbols), `model_viewer/` (split into app/window/panels/viewport/renderer/shaders/camera/scene/textures). Index in `tools/README.md`; all docs, CI, `.mcp.json`, release packaging (`build_release.py` file list and PyInstaller paths) and the updater's launcher-restart paths were updated. Installed source releases drop the old paths through the updater's orphan cleanup; a source-mode launcher updating across this change cannot restart itself from the old path once (re-run `python tools/launcher/launcher.py`). Verified: 254/254 tests, generator `--check`s, every moved script's `--help`, MCP `tools/list`, launcher and viewer start.
  - Model viewer textures: `tools/model_viewer/textures.py` decodes the 4,906 colour-mapped TGAs with 32-bit palettes and the 7 DDS files with `dwSize = 24` that Pillow rejects; all 15,417 client textures now load (the texture preview crashed before).

- **Daily clear counts (`2443`) and unsent dungeon notices (2026-11-26, static + headless)**:
  - Clearing a dungeon whose entry rule has `clear_limit > 0` (`Act2/3/4_G2_R13`, `_R23`) now increments `daily_dun_clear_counts[map]` and sends `2443 DailyDunClearCountUpdateNot` (handler `0x0079D0A0`), mirroring `2318` for enter counts. The first clear after midnight starts a fresh daily count, including a run that began the previous day. Limits are not enforced on clears.
  - `2421 MonsterDeadNot` (`0x0076A000`) discards its fields and only sets byte `+0x44` of the `0x00466100` singleton; no reader was found, so it stays unsent. `2288`/`2301` need a dungeon bonus-EXP buff feature first.
- **3D model format, extractor and viewer (`tools/client_data/dbmesh.py`, `tools/model_viewer/`, `docs/MODEL_FORMAT.md`, 2026-11-26)**:
  - Recovered the `.x`/`.prt`/`.ani` layout from the client loader (`0x00B1DDB0` top level, `0x00B1D6E0` frame/mesh container, `0x00B1D530` vertex/index/attribute buffers, `0x00B1D2E0` skin info, `0x00B1CD60` keyframed animation sets): a JSerBuffer serialization of D3DX skinned meshes (FVF `0x112`, `D3DXCreateMeshFVF` options `0x220`), not DirectX X. `dbmesh.py` consumes every byte of all 6,575 extracted entries; only 15 `xof 0303bzip0032` effect files are unsupported.
  - Verified on data: stored quaternions are conjugated (match `.ani` frame matrices to 1e-7), ticks 4800/s at 30 fps, characters = class skeleton `unit/character/<class>/<class>.x` + `part/*/*.prt` equipment binding bones by name.
  - `py -3.13 tools/model_viewer`: PySide6 + moderngl Blender-like viewer (asset browser, outliner, material/solid/wire/weight-paint shading, armature, CPU skinning, animation timeline, part attachment, OBJ export, screenshots). Checked by off-screen renders and window captures (goblin archer attack, assembled fighter applauding, wyvern wire/solid). Dependencies installed for Python 3.13 only (`tools/model_viewer/requirements.txt`); Python 3.8 lacks numpy/PySide6.

- **Party `5014` fields and `RoomMemberInfo` stress (2026-11-26, static + headless)**:
  - `5014 StartGameAck` (`0x007880A0`): the u16 is `player_count` (`cmp word [esp+0x54], 1` at `0x00788588` picks `Loading_Single.mp3` / `Loading_Party.mp3`), the u32 is `rand_seed` (stored at `AppPage(9)+0xB8`, copied to `JAppStateGamePlay +0x174`, added before `srand`/`rand` in the 5050 pickup handler `0x0078B794`), the first map is `peer_skills` (char UID -> learned-skill map `0x004B1240`; state 8 applies each peer's records through `0x0095A6A0`, skipping the own UID), and the second map's value is `PetInfo` (`0x00A52CF0`; key meaning and consumer not recovered, sent empty). Party runs now send the member count, one shared random seed and every member's skills; solo runs keep the live-verified zero reply. Not yet live-checked.
  - `RoomMemberInfo` (`0x00A49600`, 5061/5048/2025 rows): `+0x31` is the member's current stress drawn by the party row gauge `0x00756F40` (stress >= max greys the row and shows `UI_2356`); `+0x10` is a flags word whose bit `0x2` adds property `0x69` to the max stress; `+0x8E` adds a further max-stress bonus. The server now sends the stored stress. Dungeon unmapped fields: 39 -> 32.
  - Live 5021 check was attempted with two multibox clients but stopped: other desktop windows covered the game windows and gamectl clicks move the real cursor. Run it with the game windows unobstructed.
- **Dungeon room host handover (`5021`/`5022`) and `RoomMember` tail (2026-11-26, static + headless)**:
  - `5021 eERC_CHANGE_ROOMHOST_REQ` (sender `0x0058D4C0`, one i64) is handled in `dungeon/rooms.py`: only the host of a room that has not started may hand over; the server answers every member with `5022 eERC_CHANGE_ROOMHOST_ACK` (`u32 result + i64 nChangeNewHostUID`, handler `0x00599630`). Refusals: `12` (not host / started), `1` (target not in room), `7` (no room). Automatic promotion in `leave_room` now uses the same message.
  - Removed the invented, never-called `UserJoinSquareNot`/`UserLeaveSquareNot` (sent as 5021/5022): a client in the room page would have read that 5022 as a host-change error.
  - `RoomMember` (jNetChar `0x00A533A0`) tail `+0x217` is `VipServiceInfo` (reader `0x00A4AC80`, the same struct as `2711`): two `DateTime6` (2010-01-01 defaults) + `vip_grade`. `+0x207` is copied to `JNetUser +0x100` and `+0x233` to the protected value at `JNetUser +0x90` by `SetUser_In{Party,Arena,Siege}` (`0x009666A5`); no other reader of `+0x1EB`, `+0x1F3` or `+0x20F` was found by a displacement scan. Dungeon unmapped fields: 52 -> 39. The 5021 flow is not yet live-checked in the client.
- **Fix Launcher GM tab Refresh Players & cascading per-client Target menu (`gm_bridge.py`, `tools/launcher/launcher.py`, 2026-11-26)**:
  - Fixed action mismatch (`launcher.py` sent `action='list_players'` while `gm_bridge.py` only handled `action='status'`); `gm_bridge.py` now accepts both and returns `clients` grouped by account with each client's full character roster and `active` flag.
  - Replaced the flat `OptionMenu` in `tools/launcher/launcher.py` with a `Menubutton` + cascading per-client submenus listing all characters on each connected client with the current active character marked (`● ... [Current]`) and selectable.
- **Pet EXP/level-up on kills (`5324`/`5323`) & full-inventory dungeon chest mail delivery (`5091` result `294`, 2026-11-26)**:
  - Added `grant_pet_exp()` (`src/darkblood/games/handlers/pets/pets.py`) called from `handle_monster_dead` (`dungeon/combat.py`), sending `5324 PetChangeExpNot` (`gain_2 > 0`, verified in `0x0079EFA0 -> 0x009522A0`) and `5323 PetLevelUpNot` (`<qqBi`, verified in `0x007754E0 -> 0x00952300`) against the `UPExp` curve.
  - Updated `handle_choice_reward_party_rank` (`5090 -> 5091`, `dungeon/rewards.py`): when inventory is full, delivers the rolled reward to the character's mailbox (`send_mail` + `2227 PostNewArrivalNot`) and replies with `result=294` (`0x126` `JERI_DUN_REWARD_00`) + full chest payload so `0x0078D660` opens the chest and shows `UI_3329` ("Send via mail as there is not enough space in the inventory."); insufficient AR for extra chests returns `168` (`0xA8` `JERI_NOT_ENOUGH_AR` -> `UI_750`).
  - On 2026-11-27, the headless dungeon test verified that claiming the mailed reward returns `INVEN_FULL` while all bag slots are occupied. The attachment stays in the inbox and moves into the freed slot on retry.
- **Enable end-of-dungeon extra reward chests (`5018 FinishGameAck`, `5090/5091 ChoiceRewardPartyRank`, 2026-11-26)**:
  - Disassembly of `0x0071FB90` (`extra_box` builder), `0x00721C99` (`5090` sender passing `index + 2`), and `0x007208D0` (`5091` UI apply switching on `box_type`: `0/1` basic, `2+` extra chest `box_type - 2`) showed `5018` was sending `SingleReward.extra_box_count = 0` and `extra_box_cost = 0`, and `5090` blocked all claims after the first card and hardcoded `box_type = 0`.
  - Populated `SingleReward.extra_box_count` from `DictDungeonReward:LoadDungeonReward` (`ItemBoxNum`: D=0, C/B/A=1, S/SS=2, SSS=3) and `extra_box_cost` in `5018`, tracked claimed card indices per run (`reward_cards_claimed`), deducted `extra_box_cost` AR on extra chest claims (`card_index >= 2`), and echoed `box_type` and `box_cost` in `5091`.
- **Fix missing dungeon loot drops in `_B`/`_R` and higher `_A` maps (`src/darkblood/games/loot.py`, 2026-11-26)**:
  - `loot.dungeon_tables(map_code)` previously only checked exact `map_code` and `re.sub(r'_A\d+$', '_A1', map_code)`, while `5013 StartGameReq` sends `MapID` (`Act1_G2_B10`, `Act2_G2_R10`, `Act1_G1_A20`, ...) and `assets/looting.json` is keyed by `DungeonID` (`Act1_G2_B1`, `Act2_G2_R1`, `Act1_G1_A2`, ...). This left all 124 `_B`/`_R` dungeon maps with zero drops and sent `_A20.._A50` maps to `_A1`.
  - Updated `dungeon_tables` to resolve `map_code -> DungeonID` via `client_dict.dungeon_maps()` first (matching 237/245 maps, all non-tutorial/event dungeons).
- **Fix Life Skills / Proficiencies visibility & relog persistence (`2007`, `2050/2051`, `2384/2385`, Issue #15 item 5, 2026-11-26)**:
  - Disassembly of `0x00572BA0` (`LifeSkillPage` side-tab builder), `0x00A5F610` (`BaseSupply` proficiencies `7, 8, 9`), `0x00AC9CE0` (`JProficiencyMgr` max-2 chosen proficiencies), and `0x007AA92E -> 0x00AC9BD0` (`JProficiencyMgr::Init` in `2007 SelectCharacterAck`) revealed two root causes:
    1. `0x00572BA0` builds the 5 side tabs as `[7, 8, 9]` (`BaseSupply=1`: `9005` Avatar Making, `9006` Quality Stone Making, `9009` Fishing) followed by `JProficiencyMgr::vecLearned` (up to 2 chosen proficiencies from `0..6`: Mining `9007`, Gathering `9008`, Weapon/Armor/Accessory/Potion/MagicStone Making `9000..9004`) and **`break`s on the first unlearned skill**. Missing `9005` or `9006` caused Fishing and all learned gathering/crafting skills to disappear from the Life Skills UI.
    2. `2007 SelectCharacterAck` sent empty `proficiencies` (`0x00A1E840`, `+0x395`, 10 floats) and empty `learned_proficiencies` (`0x004DA660`, `+0x418`, `u32_vec_a`, max 2), so `JProficiencyMgr` lost all chosen life skills on relog.
  - Mapped `array<f32> proficiencies` and `vector<u32> learned_proficiencies` in `schemas/lobby.jsch`, granted `BaseSupply=1` life skills (`9005`, `9006`, `9009`) on character creation and `2007` login (`ensure_base_life_skills`), enforced the client's max-2 chosen proficiency cap in `handle_learn_skill` (`2050`) and record a chosen proficiency after its cost is paid, wired `handle_init_proficiency` (`2384`) to clear the reset proficiency/skill, and preserved life skills across Dual Skill page switches (`2579`).
  - Extended `skill_costs()` (`src/darkblood/games/game_data/progression.py`) to scan `making.lua`, `gathering.lua`, and `fishing.lua` alongside `skill.lua` (fixing first-line `DemandAr` matching) and re-exported `assets/skills.tsv` (5,567 rows, including 1,947 crafting recipes with `DemandAr`) so recipe learning (`2050 -> 2051`) enforces and deducts AR costs.
- **Promotion trial retries (headless)**. Repeating quest acceptance preserves the temporary grants so abandoning the trial still removes them.
- **Dual Skill pages (headless)**. Life skills are shared across both pages. Switching pages after resetting a profession leaves the forgotten skill removed, including when an older page snapshot contains it.
- **Persist pets across relog (`2007 SelectCharacterAck`) & fix `5053 AgainSelectDungeonAck` active quests (2026-11-26)**:
  - Disassembly of `0x00A1E8C0 -> 0x00A54E70 -> 0x0064EA00 -> 0x00643940 -> 0x00A52CF0` mapped `map<i64, PetInfo> pets`, `i64 summoned_pet_uid`, and `bool pet_summoned` in `schemas/lobby.jsch` and populated them from `char['pets']` / `char['summoned_pet']` in `src/darkblood/games/handlers/frontend.py`. Depot-to-depot swaps (`2500 -> 2501`) now save the updated pet slots for the next login. A pet granted by a PetCall item receives an unused UID and the first available depot slot.
  - Fixed `handle_again_select_dungeon` (`5053` in `src/darkblood/games/handlers/dungeon/rooms.py`) to read `char.get('quests_active', {})` instead of the nonexistent `char.get('quests', [])`.
- **Goblin Trade Broker (`2266..2271`) & Citadel death hang (`5018 FinishGameAck`) (2026-11-26)**:
  - Fixed `2266 BrokerRegistItemReq` (live capture: 16 bytes `i64 item_uid + i64 price`, no count/period), `2267 BrokerRegistItemAck` (`0x005B06A0 -> 0x00A40460`: `cur_ar`, `vector<Item>`, `vector<BrokerProduct>`), `2268 BrokerBuyItemReq` (`0x005A8656`: single `i64 item_uid`), `2269 BrokerBuyItemAck` (`0x005B0980 -> 0x00A1E7A0`: 40-byte struct with `gold` + `item_uid`), and `2271 BrokerCancelAck` (`0x005AC9D0`: `result + item_uid`), plus lookup by `item_uid` in `BrokerManager` and unsolicited `2037 DragItemAck` inventory updates. Broker purchases and cancellations preserve the listed equipment's durability, upgrade step and quality.
  - Disassembly of `5018 FinishGameAck` (`0x007ADDE0..0x007ADE10`) showed Citadel maps (`MapType == 2`) always read the rewards/rank tail even when `is_clear == False`. Removed `if is_clear` gating in `schemas/dungeon.jsch` so dying in Citadel (`Citadel_A13`) cleanly finishes instead of hanging.
- **Stacked bags (headless)**. Opening a bag keeps its request UID as the equipped bag ID. The remaining stack stays in its original inventory cell and is refreshed with `2037`.
- **Persist `2216 PlayOptionUpdateReq` (Game tab settings / Hide Helmet) across relog (2026-11-26)**:
  - `handle_play_option_update` (`src/darkblood/games/handlers/commerce/cash_shop.py`) now saves the 24-byte `PlayOption` block (`req.raw`) into `char['play_option']` and `Character.encode_world_details` (`src/darkblood/games/entities/character.py`) serializes it at `+0x84` (`0x00A488F0`) in `2007 SelectCharacterAck`. Malformed saved values fall back to the default options and leave the character selectable.
- **Fix server crash on `2008 CharListReq` after GM item upgrade/quality (2026-11-26)**:
  - `gm.py` (`forceupgrade`, `quality`) and `gm_commands.py` (`apply_equip_upgrade`) persisted `'upgrade'` and `'quality'` keys onto character item dicts, causing `Item(owner=..., **item)` to raise `TypeError: __init__() got an unexpected keyword argument 'upgrade'` on reconnect (`2008 -> 2009`).
  - Added `upgrade: int = None` (`+2 UpgStep`, default `0xFFFF`) and `quality: u16 = 0` (`+4 Quality`) to `Item` in `src/darkblood/games/entities/items.py` and wired both into `Item._WIRE_LAYOUT`, with a regression test in `tests/test_gm_flow.py`.

- **Goblin Roulette (`2390/2391`, `2386/2387`, `2388/2389`) & Ascension temp-skills relog persistence (`2007`) (2026-11-26)**:
  - Disassembly of `JAppPageRoulette::OneEGS_ROULETTE_MANAGER_INFO_ACK` (`0x0062CBC0` -> `0x00A1E7E0`), `OneEGS_ROULETTE_ROLL_DICE_ACK` (`0x0062C850` -> `0x00A3EC60`), and `OneEGS_ROULETTE_POINT_INSERT_NOT` (`0x0063C390` -> `0x00A48B60`) revealed all three schemas had broken wire layouts: `2391` has no `result` u32 and reads `0x1E` + `0x0D` bytes (`i32 manager_id, bool active, i64 jackpot_ar`); `2389` reads `0x1E` + `f32 roulette_points` (`player+0x328`); `2387` reads `u32 result` + `0x1E` + `h32 reward_id` (`jhash` of `roulette.lua` ID) + `reward_type/rate/jackpot_ar/count/reward_ar/vector<wstr> reward_items/notify/cur_ar`.
  - Wired all 12 `roulette.lua` rewards (`moneyreward1..6` AR jackpot shares and `itemreward7..12` item grants with `2037 DragItemAck` + `2389` float gauge sync) and connected `DictRoulette:LoadRoulettePoint` (`+0.7` kill, `+10.0` dungeon clear, `+6.0` quest completion, capped at `100.0`) + `LoadSavingAr` (`20%` AR jackpot contribution on NPC purchases & quest gold) across `stores.py`, `dungeon/combat.py`, `dungeon/rewards.py`, and `quests.py`.
  - Fixed Training Zone Leave Room (`5238 -> 5239`): `0x0074B830` only reads `result` and returns `1`, so `handle_training_leave_room` (`src/darkblood/games/handlers/dungeon/rooms.py`) now follows `5239` with `5046 BackToSquareAck` to transition back to town.
  - Disassembly of `0x00641E00` and `0x007AA8E3` confirmed the 18-byte field after `u32_set_a` in `2007 SelectCharacterAck` is `QuestSpecialInfo` (`0x1E` + 18 bytes), passed into `JQuestMgr::Init`. Mapped `quest_special_info` in `schemas/lobby.jsch` and populated it from active `char['temp_skills']` in `src/darkblood/games/handlers/frontend.py` so promotion-trial temporary skills persist across relogs.
- **Fix `2007 SelectCharacterAck` deserialization failure on `pet_depot_slots` (2026-11-26)**:
  - Disassembly of `0x00A3EDD0 -> 0x00A3E920 -> 0x00A1E820 -> 0x00B35760` showed `pet_depot_slots` reads `0x1B` (27) raw bytes per element after the `0x1E` struct tag, whereas `DepotSlotInfo` (`0x00A1EBF0`) serializes 4 fields totaling `0x13` (19) bytes. Sending 4×19-byte entries desynced the rest of `2007` by 32 bytes and prevented entering the loading screen on character select.
  - Added `PetDepotSlotInfo` (`0x1B` bytes) in `schemas/lobby.jsch` / `src/darkblood/games/network/messages/lobby.py`, switched `_build_pet_depot_slots` in `src/darkblood/games/handlers/frontend.py` to use it, and added a wire-size regression test in `tests/test_pets_flow.py`. Pet depot extensions store an absolute deadline so the remaining time in `2007` counts down across logins.

- **Codebase refactoring & modularization (2026-11-24)**:
  - Removed duplicate handler definitions (`DungeonRoom` across `dungeon/*`, `store_record` / `MONSTER_CARD_ACKS` across `commerce/*`) and cleaned up 300+ unused top-level imports across `src/darkblood/`.
  - Unified shared GM mutations in `src/darkblood/games/gm_commands.py` (used by both `handlers/gm.py` and `gm_bridge.py`, decomposing `execute_gm_command` into a dispatch table and fixing Rune Slate unlock drift on `lv 30+` via the launcher GM bridge).
  - Replaced all remaining whole-store `store.save()` calls in `dungeon/combat.py` and `games/stalls.py` with targeted `save_char()` / atomic `save_chars()` and indexed `get_by_id()` lookups; added regression guardrails in `tests/test_architecture.py`.
  - Modularized `dungeon/combat.py` into `dungeon/{entry,combat,rewards}.py`, split `handlers/pets.py` into `handlers/pets/{pets,mounts,cards}.py`, extracted `PartyManager` into `src/darkblood/games/party.py` (re-exported from `world.py`), decomposed `handle_drag_item` / `handle_use_item` in `handlers/inventory/items.py`, and extracted non-UI launcher logic into `tools/launcher/launcher_app/{theme,changelog,client_ops,widgets}.py`.
  - Uniformized 141 typed `self.transport.send_event(event(...))` calls across 15 handler modules onto `BaseDomainService.reply()` / `self.send_msg()`.
- **Fortress/Special dungeon entry limits & required entry items (Issue #22 — live-verified)**:
  - Extracted all 16 special/Citadel map entry rules (`EnterItemID`, `EnterItemAmount`, `EnterLimit`, `ClearLimit`, `is_citadel`) from `maplist.lua` into `assets/dungeon_entry_rules.json` (`dungeon_entry_rule()` in `src/darkblood/games/game_data/world.py`).
  - Mapped `daily_dun_enter_counts` (`+0x3D1` -> `0x009646F0`), `daily_dun_clear_counts` (`+0x3DD` -> `0x00964A00`), and `citadel_play_count` (`+0x3E9` -> `player +0x304`, `UI_3408`) in `2007 SelectCharacterAck` (`schemas/lobby.jsch`, `src/darkblood/games/handlers/frontend.py`).
  - Added `refresh_dungeon_entry_limits()` in `src/darkblood/games/progression.py` (Monday weekly reset to 3 Citadel challenges, +1 per elapsed day up to 7, and daily resets for dungeon counts). Existing characters accrue the current week's charges even if they first log in after Monday.
  - Enforced & consumed Citadel play count (`2631 CitadelPlayCountUpdateNot`), daily enter limits (`2318 DailyDunEnterCountUpdateNot`), and required entry items (`2037 DragItemAck`) in `handle_start_game` (`5013 -> 5014`), rejecting missing items with `5136 FailDungeonEnterItemNot` + `5014(result=138)` and limit exhaustion with `5222 FailDungeonEnterLimitNot` + `5014(result=139)` (matching `0x007880A0` silent range `0x8A..0x8B`).
- **Dual Skill Activation Order (`2038 -> 2039 + 2578 DualSkillActiveNot`, `2007`, PR #24 / Issue #15 item 6)**:
  - Mapped all 3 `Type = 54` Dual Skill items (`IDSk1Cash269` 30d, `IDSk20S159` 10d, `IDSk20R434` 30d) in `src/darkblood/games/handlers/inventory/items.py`: using an item persists `dual_skill_expire` and sends `2578 DualSkillActiveNot` (`extend_time` in remaining seconds, multiplied by 1000 in `0x00945C60`).
  - Mapped `+0x18A` (`dual_skill_index`) and `+0x194` (`dual_skill_remain_sec`) in `Character.encode_world_details` (`0x00A52630`, `2007 SelectCharacterAck`) so active Dual Skill persists across relogging.
- **Launcher & GM Bridge (`tools/launcher/launcher.py`, `tools/launcher/launcher_app/changelog.py`, `tools/launcher/updater.py`, `tools/launcher/build_release.py`, `src/darkblood/games/gm_bridge.py`)**:
  - Restricted launcher updates strictly to published GitHub Releases (`releases_only=True`, no fallback to unreleased `main` commits) and fixed release changelog scoping via GitHub `/compare/{prev_tag}...{cur_tag}`.
  - Updated the launcher release changelog (`tools/launcher/launcher_app/changelog.py`) to display all commits in the release (not only `feat`/`fix`) across local git log, GitHub API, and offline `RELEASE_NOTES.md` fallback.
  - Portable installations use their installed version to query GitHub and read bundled release notes when offline. The launcher uses local Git history only when its own folder is a checkout.
  - Eliminated Windows light-theme flash on tab/page switches via `tkraise()` and off-screen atomic `ScrollFrame.swap_inner()`.
  - Hid `Build & Deploy Hook` in frozen release builds, added `--icon assets/darkblood.ico` to `DarkBloodLauncher.exe`, defaulted `skip_logos` and `skip_tutorial_always` to `True`, and added `ensure_hook_deployed()` on Play.
  - Added searchable `GM COMMANDS` tab (shown only when `gm_mode` is enabled) backed by localhost-only GM bridge (`127.0.0.1:9402`) for live execution of server-backed GM commands.
- **Waypoints (`2344 -> 2345`, `5030 -> 5031`, `2007`, PR #24 — live-verified)**:
  - Recovered `WaypointData` (`0x00A49700`: `u64 layer_net_id`, `wstr name`, `h32 waypoint_id`, `i32 x`, `i32 y`) from `0x0064AE00`, `0x0064FC60` (`UpdateList`), and `0x00654D80` (`OnTeleportOK`), and `DictSquarePortal::GetCost` (`0x00A688E0`: `int(int(base_cost) * level_ratio + 0.5)`).
  - Extracted all 11 town waypoints (layer IDs, `@LayerName_*` localization keys, `act*_0*` IDs, and `(x, y)` coordinates) from `act1.map`, `act2.map`, `act4.map` and portal cost/level-ratio tables from `waypoint.lua` into `assets/waypoints.json`, loaded via `waypoint_info()` / `portal_cost()` in `src/darkblood/games/game_data/world.py`.
  - `handle_waypoint_insert` (`2344 -> 2345`) now sends real `@LayerName_*` names, `jhash(waypoint_id)`, and destination `(x, y)`; `handle_join_layer` (`5030 -> 5031`) deducts `portal_cost` from `char['gold']` when `use_waypoint=True` and returns the updated `cur_ar`.
  - Mapped `map<u64, WaypointData> waypoints` (`0x00A3EA00 -> 0x00A3E490 -> 0x00A1F4E0`) in `2007 SelectCharacterAck` (`schemas/lobby.jsch`, `src/darkblood/games/handlers/frontend.py`) so unlocked waypoints persist across relogging.
- **Batch skill learning freeze/crash (`2697 -> 2698`, PR #24 / Issue #15 item 1 — live-verified)**:
  - Live wire capture showed that large `2697 LearnSkillListReq` batches (zlib-compressed by the client) decode **without** the `0x7FFFFFFF` 4-byte prefix (`10 8a 0f ff 00 04 ...`), while `schemas/skills.jsch` declared `header` (unconditional 4-byte strip), causing `bad-request 2697` and leaving the client frozen waiting for `2698`.
  - Changed `2697` to `header?` and fixed `_charge_skills` (`src/darkblood/games/handlers/skills.py`) to advance a running per-skill level map instead of double/triple-charging SP/AR when `2697` includes multiple sequential level steps for the same skill.
- **Pet Egg hatching (`2464 -> 2465 PetCreateAck`, PR #24 / Issue #15 item 4 — live-verified)**:
  - Recovered `PetInfo` (`0x00A52CF0`, ctor `0x005014D0`) and `2465 PetCreateAck` (`0x0079E620`, assert `0x00CFD628`: `vecItem >> nItemID >> jNewPetInfo`).
  - Previously `PetCreateAck` sent 52 zero bytes (`raw[52]`), causing `0x00A52CF0` to fail deserialization and abort without consuming the egg or creating the pet.
  - `handle_pet_create` now consumes 1 Pet Egg item (emitting a zero-count tombstone in `vecItem` and `jhash(egg_code)` as `item_id`) and sends a valid `PetInfo` (`PetCall001`), triggering inventory/quickslot/pet UI refresh and opening page `0x7C`. Hatching multiple eggs from one stack assigns distinct pet UIDs and slots.
- **Quickslot refresh on item deletion (`2040 -> 2041`, PR #24 — live-verified)**:
  - Client `0x00557420` (`2041 DeleteItemAck`) only refreshes UI `0` (Inventory) and omits UI `7` (Quickslot).
  - `handle_delete_item` (`src/darkblood/games/handlers/inventory/items.py`) now follows successful `2041` replies with an unsolicited empty `2037 DragItemAck(result=0, items=[])` (`0x0077F570` refreshes `[0, 7, 2, 0xc, 0xe]`) and clears UID-bound quickslots (`type == 0, ref_uid == req.item_uid`) on full deletion via `2045 AssignQuickslotAck(ref_id=-1, ref_uid=-1)`.
- **Random box popup & Card Booster Pack (`2196`, `item_randombox.lua`, PR #24 / Issue #15 items 2, 3, 7 — live-verified)**:
  - Static analysis of `0x0075A2E0` (assert `0x00CF0A30`: `nItemID >> sAmount >> bSelect`) and `0x00614030` (`JAppPageRandomBox::ShowResult`) showed `bSelect == False` skips updating `Page_RandomBox`, leaving `GAME_432` (`"Please try again."`). `handle_use_item` now sends `RandomboxResultItemNot(..., is_jackpot=True)` (`bSelect=True`).
  - Updated `cash_items()`, `cash_packages()`, and `random_boxes()` (`src/darkblood/games/game_data/items.py`) to scan `item_randombox.lua` and `item_disposable.lua` (all sections) and re-exported `assets/cash_items.tsv` (1,026 items), `assets/cash_packages.tsv` (2,216 rows), and `assets/random_boxes.json` (440 states, 319 groups — fixing Card Booster Pack `IRanCashEtc260` -> `RboxEEtc150R628`).
- **GM command documentation & ID catalogs (PR #24)**:
  - Reorganized `docs/GM_COMMANDS.md` with parameters, examples, GM shortcuts, and generated ID catalogs under `docs/gm_ids/` (`tools/codegen/gen_gm_reference.py`).
- **Standalone PyInstaller launcher release (`DarkBloodLauncher.exe`)**:
  - Removed legacy `.bat` wrappers; `tools/launcher/launcher.py` supports `--server`, `--check`, and `DARKBLOOD_WINDOW_RECT` 2×2 tiling for 1–4 clients; `tools/launcher/updater.py` supports Windows locked-exe self-update; `tools/launcher/build_release.py` and `.github/workflows/release.yml` build the standalone ZIP.
- **Party dungeon starts (headless)**: The 5013 handler rejects starts from party guests and repeats from the host while the run is unfinished. Repeats preserve the current run's combat state and entry costs. The two-client test also covers starting the next run after a result. The live party checks remain in `docs/LIVE_CHECKS.md`.
- **Starter armor preview after creation (`2013 -> 2009`, live-verified)**:
  - Sending `2009` roster after successful `2013` displays starter armor immediately in the lobby.
- **Dungeon rank calculation (`5017/5018`), card rewards (`5090/5091`), & class promotion (`2283`)**:
  - `5017` computes rank from `mapPartyScoreList / nTotalMosterHP` via `dungeonrank.lua` thresholds; `5091` rolls from `assets/dungeon_rewards.json` (limited to one claim per clear; full bag leaves claim available); repeat `5017` returns saved `5018`.
  - Class promotion quests (`assets/quest_promotions.tsv`) promote `char_class`, refund AP, and send `2283 PromotionNot`.
- **4-client multibox (`tools/automation/multibox.py`, `tools/automation/mcp_server.py`)**:
  - Generalized to 1–4 clients with `auto`/`grid`/`row` tiling and `--with-server`.

### Active dungeon map (2026-11-28, headless)

Gate map previews (5009/5010) cannot change the active map used by kill, loot,
and finish handling. The next 5013 selects the next run's map. The two-client
test checks that previews from both players leave the original 5018 map and
both party rewards intact. Live party checks remain open.

## Verification status

- **Headless suite:** run `python -m unittest discover -s tests -v`, then `gen_messages.py --check`, `gen_progress.py --check`, and `gen_opcode_registry.py --check`. See the dated resume summary for the results of the current contributor branches.

## Open targets / next investigations

- **Party guest return (headless)**: A guest's 5045 leaves the host's run active
  and removes that guest from shared loot and finish recipients. See the
  two-client room regression and the dungeon section of LIVE_CHECKS.md.

- **Issue #15 remaining items**:
  5. Life Skills screen fix (code & headless test complete; verify in-game).
  6. Dual Skill item live verification (code & headless test complete; verify in-game).
- **Subclass promotion skills**: Confirm exact subclass and expected auto-learned skills before changing `2283 PromotionNot`'s empty learned-skill map.
- **Roadmap priorities (`ROADMAP.md`)**: Shared co-op dungeon instances, town movement desync, remaining unmapped fields (`docs/UNMAPPED_FIELDS.md`).
