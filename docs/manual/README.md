# Manual playtests

Only mark a box after observing that exact result in the desktop client. Edit the relevant page on GitHub and change `[ ]` to `[x]`. Include the build, class, server revision and evidence in the commit or linked issue. Leave untested, blocked and failing checks open. Clear a pass on regression.

Search by the English name displayed in the game. The [coverage report](coverage.md) shows how many source checks have names. Technical keys are hidden in Markdown comments. Entries without an identified label are excluded from the named totals. Some entries are candidates pending implementation. Use the first and last names below to find a page. Refresh counts from the workspace root with `cargo run --locked -p darkblood-tools --example manual -- --summary`. Omit `-- --summary` to include new cases with DARKBLOOD_STRINGS pointing to the extracted localization_st directory. Regeneration keeps previous cases and their marks. Change only the boxes on generated pages.

| Area | Passed | Total |
|---|---:|---:|
| [Achievements](Achievements/README.md) | 0 | 402 |
| [Citadel-ranks](Citadel-ranks/README.md) | 0 | 32 |
| [Classes](Classes/README.md) | 0 | 49 |
| [Combat](Combat/README.md) | 0 | 18 |
| [Crafting](Crafting/README.md) | 0 | 1626 |
| [Cronos](Cronos/README.md) | 0 | 8 |
| [Dungeon-maps](Dungeon-maps/README.md) | 0 | 1470 |
| [Dyes](Dyes/README.md) | 0 | 71 |
| [Enchants](Enchants/README.md) | 0 | 75 |
| [Entry-rules](Entry-rules/README.md) | 0 | 32 |
| [Equipment](Equipment/README.md) | 0 | 11979 |
| [Explore](Explore/README.md) | 0 | 7 |
| [Fishing](Fishing/README.md) | 0 | 6 |
| [Gathering](Gathering/README.md) | 0 | 12 |
| [Inventory](Inventory/README.md) | 0 | 18 |
| [Items](Items/README.md) | 0 | 6002 |
| [Launcher](Launcher/README.md) | 0 | 8 |
| [Level-up](Level-up/README.md) | 0 | 343 |
| [Monsters](Monsters/README.md) | 0 | 3412 |
| [Mounts](Mounts/README.md) | 0 | 261 |
| [NPCs](NPCs/README.md) | 0 | 264 |
| [Party](Party/README.md) | 0 | 16 |
| [Pets](Pets/README.md) | 0 | 75 |
| [Promotions](Promotions/README.md) | 0 | 22 |
| [Quest-steps](Quest-steps/README.md) | 0 | 948 |
| [Quests](Quests/README.md) | 0 | 3531 |
| [Session](Session/README.md) | 0 | 9 |
| [Shop](Shop/README.md) | 0 | 725 |
| [Siege](Siege/README.md) | 0 | 7 |
| [Skills](Skills/README.md) | 0 | 10758 |
| [Social](Social/README.md) | 0 | 17 |
| [Stores](Stores/README.md) | 0 | 1760 |
| [Systems](Systems/README.md) | 0 | 52 |
| [Waypoints](Waypoints/README.md) | 0 | 11 |
| **Total** | **0** | **44026** |
