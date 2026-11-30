# Pending live checks

Single list of behaviour that is implemented and headless-tested but **not yet
confirmed in the real client**. Run the headless suite first
(`python -m unittest discover -s tests -v`); launch the client only for these
checks. Drive it with `tools/automation/gamectl.py` / `tools/automation/multibox.py`
(or the `darkblood` MCP server).

Before a multibox session: keep both game windows unobstructed. `gamectl` clicks
move the real cursor, so a window covered by another application receives clicks
meant for the game (a 2026-11-26 attempt was stopped for this reason).

When a check passes, move it to `docs/STATUS.md` with the date and remove it here.
When it fails, note what the client did and keep it here.

## Dungeon rooms and party runs (two clients)

| # | Check | Steps | Expected | Since |
|---|---|---|---|---|
| D1 | Manual host handover `5021 -> 5022` | Two clients in the same party room; the host uses the room's change-host action on the other member. | Both windows show the new host; the new host can change room settings and start; the old host cannot. No error popup. | 2026-11-26 |
| D2 | Automatic host promotion on leave (`5022`) | Host leaves the room (`5005`). | The remaining member becomes host without an error popup. | 2026-11-21 |
| D3 | Party `5014` loading screen | Host starts a run with two members. | Both clients play `Loading_Party.mp3` (solo runs keep `Loading_Single.mp3`). | 2026-11-26 |
| D4 | Party `5014` peer skills | During the party run, each player uses a skill. | The peer's skill animations/effects render (peer skill records applied by `0x0095A6A0`). No crash. | 2026-11-26 |
| D5 | Party `5014` shared seed | Party run with floor drops; both players pick items up. | No desync or error on pickup results (`5050`); seed is shared via `AppPage(9)+0xB8`. | 2026-11-26 |
| D6 | Party row stress gauge (`5061`/`5048`/`2025`) | Give one character stress (dungeon runs or GM `2130`); the other opens Find party → room row / join request / Find user. | The stress gauge shows `stress/max`; at max the row is grey with `UI_2356`. | 2026-11-26 |
| D7 | `5051` invitation dialog | Host invites a town player. | Invitation dialog shows inviter name, class, level and stress; Accept joins the room. | — |
| D8 | Shared dungeon run end to end | Two clients enter, kill, finish (`5017 -> 5018`). | Both see the result screen with an entry per member; card rewards claimable once per member. | 2026-11-21 |

If a guest returns to town independently (5045), the host's run stays active.
Only players still in the run receive shared loot and the finish result. The
guest can join the next run with the same party. Covered headless. Confirm in
the client if it sends 5045 for a guest outside the normal host-led return.

## Dungeon progress and rewards (one client)

| # | Check | Steps | Expected | Since |
|---|---|---|---|---|
| R1 | Daily clear count `2443` | Clear `Act4_G2_R13` (entry item `IticR5040` x2). | No error; the gate/dungeon UI shows the clear count if the client displays it. Count resets the next day. | 2026-11-26 |
| R2 | Full-inventory chest mail (`5091` result 294) | Fill the inventory, clear a dungeon and open a chest. Try claiming the attachment, then free a slot and retry. | The chest opens, `UI_3329` appears, and mail arrives (`2227`). The attachment stays in the inbox while the bag is full and moves into the freed slot on retry. | 2026-11-26 |
| R3 | Pet EXP on kills (`5324`/`5323`) | Summon a pet and kill monsters. | Pet EXP bar rises; pet level-up notice at the threshold. | 2026-11-26 |
| R4 | 11-20/21 work | Gate history and quest variants, EXP bar, town AR, chest names, counter achievements, revive layer, floor gold, stress, `6012` View Info, `2134` memo. | Each behaves as described in `docs/STATUS.md` (2026-11-20/21 sections). | 2026-11-21 |
| R5 | Explore join (`5359`) | Enter the Forest of Oblivion. | Page opens; check whether `total_max_stress = 0` is acceptable or the stress UI needs a value. | 2026-11-26 |

## Other domains

| # | Check | Expected | Since |
|---|---|---|---|
| O1 | Random-box success notice (`2196`) | Opening a random box shows the success notice. | — |
| O2 | Subclass promotion (`2283`) learned-skill map | Promotion keeps the learned life skills in the skill map and resets old combat skills on both Dual Skill pages. Verify the resulting skill lists in the client. | 2026-11-24 |
| O3 | Life Skills screen (issue #15 item 5) | Screen opens with the expected data. | 2026-11-24 |
| O4 | Dual Skill item (issue #15 item 6) | Using the item enables the dual skill. | 2026-11-24 |
| O5 | Mount summoning (`ridecall`) and pet items (`PetCall`) | Mount appears and the pet summons. After dismissing the active pet, feeding it updates that pet's satiety while the depot pet stays unchanged (W5). | — |
| O6 | Party retention across reconnect | Reconnecting keeps the party; the old connection's cleanup does not remove the new session. | 2026-11-18 |
| O7 | Town revive / layer / floor gold / relay leave notices | As listed in `docs/STATUS.md` (multiplayer section). | — |
| O8 | Commerce and post (P7) | Trade, mail, stalls, broker, depot flows work end to end. | — |

Expired broker listings disappear from the public results and cannot be
purchased. The seller's list still allows retrieving an expired item
(headless). Verify the game's retrieval controls in the client.

## Wire fixes and newly filled fields (2026-11-26)

| # | Check | Expected |
|---|---|---|
| W1 | Login (`2007`) with completed achievements | The achievement window shows them right after login, before any `2328` request. |
| W2 | Pet evolution (`2485`) | AR display shows the player's real AR afterwards (the field was sent as a pet UID before). |
| W3 | Tame monster insert/delete (`2349`/`2351`) | The tamed list window shows the stored list. The two-i32 entry split is a guess: check the monster names/slots. |
| W4 | Personal shop open/buy (`2341`/`5243`) | Shop title shows correctly and the shop lists items and expiry. When the buyer's bags are full, the purchase leaves AR and stall stock unchanged. |
| W5 | Pet feeding (`2481`) | Satiety and inventory update together. When only depot pets are present, feeding keeps the item until a pet is in the nurture slot (headless). |
| W29 | Party stress revenue line (`5004` / `5035`) | **Seen live 2026-11-29:** two unstressed native clients joined a party. The neutral multiplier removed the separate 0% Game Revenue chat line from both clients. |
| W6 | Item link / remote item info (`6028 -> 6029`) | Clicking another player's item shows its tooltip (full Item record); an unknown item shows `JERI_INVEN_01`. Confirms that `nItemInfoID` is the item UID's low 32 bits (assumption). **2026-11-27:** a chat item link click sent `6028` with zeros (user report): 5041 left CharUID `+0x82`/ItemInfoID `+0x92` at 0. The server now fills them from the linked item UID (`5040 +0x8A`); re-check that the click opens the tooltip. |
| W30 | Party loot mode (`5004` / `5088` / `5089`) | **Seen live 2026-11-29:** the host and guest both displayed Random looting after joining a fresh party. Both switched to Free for all when the host used the loot control. The headless test also covers a guest joining after the switch. |
| W7 | Gold goblin kill (`5366`) | Drop position uses the float `fX`/`fY` (earlier i16 layout was 4 bytes short). |
| W28 | Party join drop-rate warning (`5004` / `5035`) | **Seen live 2026-11-29:** two native clients on one server joined a town party. Sending `bIsAllCharSameRate=1` in both messages removed the mixed-server drop-rate dialog on both clients. The separate chat line reporting a 0% Game Revenue rate still appeared. |
| W8 | Player trade (`5069`–`5084`, `6010`) | The other player sees the requester in the invitation. Accept opens both trade windows. Offer a tradable item and a small amount of AR, cancel once, then repeat and confirm on both clients. Verify both inventories and balances after reconnecting. |
| W24 | Arena channel selection (`2304` → `2305`) | **Seen live 2026-11-29:** the Arena button sends an empty request. The decoder previously rejected it with a four-byte truncation. Both channels now appear. Confirming a selection sends `5137`; joining the channel still needs a handler. |
| W9 | Arena relay change (`5135`) | 6-byte address (was 24 bytes); no read error. |
| W25 | Town duel invitation and refusal (`5100`/ `5101`, `5112`/ `5113`) | Challenge a character on the same town layer. The recipient sees an invitation and can choose whether to accept. Decline once and verify that only the challenger sees the refusal with the other player's name. The previous native run showed an immediate `5112` with relay-keyed IDs. |
| W10 | Duel start (`5098`) | Duel begins without a read error; both players' skills/levels are applied (layout was missing seven fields). |
| W11 | Arena room join (`5146`) and invite list (`2309`) | Join succeeds (relay address now sent); the invite list shows candidates and the page number. After the host leaves, the room list shows the remaining member as host. |
| W26 | Arena member preview, guest join, and Ready | **Seen live 2026-11-30 during contributor QA:** the host reached Desert Duel Village and opened a room. The guest saw the room in the list and selecting it sent `5155`. Test #156–#160 together with two native clients and an isolated database. Verify the `5156` member preview, join the room, check both rosters, and confirm Ready appears on both clients. |
| W12 | League ranking (`2551`/`2472`) | Ranking pages and the season start date display. Character inspection shows the same rank as the ladder. |
| W13 | Paint message (`JAppPagePaint`, `5040 -> 5041`) | A drawing sent through chat reaches the other player (paint data is now echoed). |
| W14 | Shop repurchase tab (`2066` vecRePur) | Reopening the shop shows the selected character's sales in the Repurchase tab. Switching characters shows the new character's own history. |
| W27 | Guild founding (`5121` → `2151` / `5123` and `2157` / `2158`) | **Seen live 2026-11-29:** four level-25 native clients formed a party via Find user. The leader opened Alonzo's Create Guild dialog in Elwood Village and founded `elwoodqa`. The founder and a member displayed the guild name. The captured roster had all four characters and their grades on all four connections. SQLite recorded 500,000 AR remaining from the leader's initial 1,500,000. Party joins showed a separate drop-rate warning on the same local server. |
| W15 | Guild bank deposit/withdraw (`2179`–`2182`) | Open Guild Funds on two members. A deposit decreases personal AR and increases the shared balance by the same amount on both clients. A withdrawal reverses the change. Reopen the guild panel or reconnect and check the balance again. |
| W31 | Guild location, history and member grades (`2158`, `2159`, `2164`) | Online members show Channel 1. Log out and back in on one member and check the location from another. Use Change Level as master with an available rank. Both clients show the new rank. History shows founding and new fund or grade activity after reopening and reconnecting. |
| W16 | Failure messages | Refusals now show their real reason (item not found, not enough Ar, no bag slot, invalid name, "Can't perform in the current position") instead of "Unavailable character". |
| W17 | League ladder (`2551`/`2553`) | The ladder lists the stored characters past placement (10+ games) as "name (Offline)", with wins, rating and "N Consecutive Wins"; a character in placement shows "Not ranked" (`-1`). Set `league_arena` win/lose counts on a character to see a row. |
| W18 | Stall notices (`5254`/`5250`/`5255`) | A second player on the same town layer sees the stall open, change and close (notices now go to the seller's square and layer instead of square 1). |
| W19 | Gathering nodes (`5125`/`5126`, `2177`) | **Seen live 2026-11-27 (user run):** the mini game sends `2177 ge00001`/`ge00006`/`ge00016` with `param` = the node UID; `2178` returns the ore/plant and the new proficiency, and `5126` hides the node. Still to check: the drag-merge of two ore stacks (`2036`), the item stacking on a full bag, and a node returning after `RegenSecond`. |
| W20 | Fishing proficiency items (`2038` -> `2529`) | Using Red Shrimp (`ISfiS20`, +1) or Starfish (`ISfiS21`, +2) shows "Fishing Experience has increased (N)" with the new total; a catch alone does not raise it. |
| W21 | Crafting at a station (`2177` recipe id -> `2178`, NPC `2496` -> `2497`) | With the recipe skill learned, enough proficiency, AR and materials, crafting shows "Congrats! You've successfully crafted %s!" (GAME_299), the materials and BuyPrice disappear and the item arrives; a failed roll (SuccessRate 0.9 potions) shows "Failed to make item and acquired %s!" (GAME_300) and "<profession> Experience has increased" via `2529`. Statically derived from `0x00727140`, `0x0080BC30`, `0x005C60C0`; not yet seen in the client. |
| W22 | Premium inventory (`2714`, `2007` +0x428, `2394` -> `2395`) | A Cash Shop purchase no longer lands in a bag: the product appears in the inventory's Premium section (and again after relog, shared by the account's characters). Clicking it asks UI_2420 ("cannot be moved back"); confirming sends `2394` with the ProductID and `2395` moves the item(s) into the bag, removing the entry. Full bags show JERI_INVEN_05. Statically derived from `0x0054EA30`, `0x00559D80`, `0x00558450`, `0x007AA85D`; not yet seen in the client. |
| W23 | GM commands from the launcher (hook GM channel; `2093`/`2096`/`2099`, `2240`-`2670`) | Send to Game runs any console command in the selected client. **Seen live 2026-11-28** (scratch data): `%ar`, `itemcall IMnr20N,3`, `cash`, `skillinit` (2280), `arenapoint`/`arenagrade` (2317/2313), `hideme`/`showme` (2261), `queststart Q0001S01` ("Accepted [Main][1] Conversation with the Guards"), `questclear`/`questcancel` (2077/2097), `teachinfo novice,on`, `forceupgrade weapon,7` (2415), `sharedepot 3` (2400), `proficiencyinit 0` (2282), `moncard Card001 1` (2603/2619), `dungeonenterinit`, `pstoretime`, `statexp` all reached the server and were answered. Still to check: the visual result of arenagrade/arenapoint in the arena UI, `movetouser` with a second client, `kick`, `petlv` with a summoned pet, `alldrop` in a dungeon, the personal store timer after `pstoretime` and relog. |

After a team leader changes the arena team name and type (`5301`), joining that
team (`5271`) shows the updated values.

Fishing stops when changing or leaving a town layer. Moving while a cast is pending
leaves the bait in the bag without a catch notification from the old layer.

A stall purchase now rechecks the seller inventory before changing either
balance. The headless stall test covers a listed stack no longer on hand.

## Basic client checklist (from ROADMAP)

- [ ] Store: buying decrements gold and adds the bag icon; selling removes it.
- [ ] Equipment window shows worn gear; dragging a weapon to a slot updates the mesh.
- [ ] Skill window: spending SP raises the skill and enables it on the hotbar.
- [ ] Dungeon entry loads the map and spawns monsters with health bars.
- [ ] Combat: hit sound, floating damage numbers, death animation.
- [ ] Level-up fanfare when the EXP bar fills.
- [ ] Card reward UI after a clear; return to town by portal.
