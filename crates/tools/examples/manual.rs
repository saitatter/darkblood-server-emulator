// SPDX-License-Identifier: AGPL-3.0-only
//! Build the manual playtest register. Only a human can record a pass.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Cases = BTreeMap<String, BTreeSet<String>>;

fn add(c: &mut Cases, group: &str, key: impl ToString, actions: &[&str]) {
    let key = key.to_string();
    assert!(!key.trim().is_empty() && !key.contains(['\n', '`', '\r']));
    for action in actions {
        c.entry(group.into())
            .or_default()
            .insert(format!("`{key}` {action}"));
    }
}
fn tsv(path: &str, mut load: impl FnMut(&[&str])) -> Result<()> {
    for line in fs::read_to_string(path)?
        .lines()
        .skip(1)
        .filter(|l| !l.is_empty())
    {
        load(&line.split('\t').collect::<Vec<_>>());
    }
    Ok(())
}
fn previous(dir: &Path) -> Result<BTreeMap<String, bool>> {
    let mut old = BTreeMap::new();
    if dir.exists() {
        for file in fs::read_dir(dir)? {
            let path = file?.path();
            if path.extension().is_none_or(|s| s != "md") || path.ends_with("README.md") {
                continue;
            }
            for line in fs::read_to_string(&path)?
                .lines()
                .filter(|s| s.starts_with("- ["))
            {
                let (mark, id) = line.split_once("] ").ok_or("Malformed checklist")?;
                let passed = match mark {
                    "- [x" | "- [X" => true,
                    "- [ " => false,
                    _ => return Err("Unknown checkbox state".into()),
                };
                if old.insert(id.to_string(), passed).is_some() {
                    return Err(format!("Duplicate case in {path:?}: {id}").into());
                }
            }
        }
    }
    Ok(old)
}
fn render(dir: &Path, mut cases: Cases, command: &str) -> Result<()> {
    let mut index = format!(
        "# Manual playtests\n\nOnly mark a box after observing that exact result in the desktop client. Edit the relevant page on GitHub and change `[ ]` to `[x]`. Include the build, class, server revision and evidence in the commit or linked issue. Leave untested, blocked and failing checks open. Clear a pass on regression.\n\nIDs refer to the game tables. Some entries are candidates pending implementation. Use the first and last IDs below to find a page. Refresh counts from the workspace root with `{command} -- --summary`. Omit `-- --summary` to include new cases. Regeneration keeps previous cases and their marks. Change only the boxes on generated pages.\n\n| Area | Passed | Total |\n|---|---:|---:|\n"
    );
    if dir.exists() {
        for entry in fs::read_dir(dir)? {
            let e = entry?;
            if e.file_type()?.is_dir() {
                cases
                    .entry(e.file_name().into_string().map_err(|_| "Invalid folder")?)
                    .or_default();
            }
        }
    }
    let mut total = 0;
    let mut passed = 0;
    let mut files = Vec::new();
    for (group, ids) in cases {
        let folder = dir.join(&group);
        let mut rows = previous(&folder)?;
        for id in ids {
            rows.entry(id).or_default();
        }
        if rows.is_empty() {
            continue;
        }
        let n = rows.values().filter(|&&v| v).count();
        passed += n;
        total += rows.len();
        index += &format!("| [{group}]({group}/README.md) | {n} | {} |\n", rows.len());
        let mut list = format!(
            "# {group}\n\n[All checks](../README.md)\n\n| Page | First | Last | Passed | Total |\n|---|---|---|---:|---:|\n"
        );
        for (i, page) in rows.into_iter().collect::<Vec<_>>().chunks(175).enumerate() {
            let name = format!("{:04}.md", i + 1);
            let mut body = format!(
                "# {group} / {}\n\n[Pages](README.md) · [Instructions](../README.md)\n\n",
                i + 1
            );
            for (id, done) in page {
                body += &format!("- [{}] {id}\n", if *done { 'x' } else { ' ' });
            }
            let key = |i: usize| page[i].0.split_whitespace().next().unwrap();
            list += &format!(
                "| [{}]({name}) | {} | {} | {} | {} |\n",
                i + 1,
                key(0),
                key(page.len() - 1),
                page.iter().filter(|p| p.1).count(),
                page.len()
            );
            files.push((folder.join(name), body));
        }
        files.push((folder.join("README.md"), list));
    }
    index += &format!("| **Total** | **{passed}** | **{total}** |\n");
    files.push((dir.join("README.md"), index));
    for (path, text) in files {
        if fs::read_to_string(&path).is_ok_and(|s| s.replace("\r\n", "\n") == text) {
            continue;
        }
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, text)?;
    }
    Ok(())
}
fn main() -> Result<()> {
    std::env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let mut c = Cases::new();
    for (group, checks) in [
        (
            "Session",
            "Create a character|Reject duplicate name|Delete a character|Return to character select|Reconnect after network loss|Restore position on login|Restart server and restore character|Switch channels|Log out during combat",
        ),
        (
            "Social",
            "Local chat|Whisper|Party chat|Guild chat|Invite a friend|Remove a friend|Block a player|Create guild|Invite guild member|Promote member|Leave guild|Disband guild|Send mail|Claim attachment once|Trade accept|Trade cancel|Reject trade with full bag",
        ),
        (
            "Party",
            "Invite|Reject invitation|Transfer leadership|Kick member|Leave group|Reconnect member|Share XP|Share quest credit|Distribute loot once|Observe movement on second client|Isolate simultaneous dungeon groups",
        ),
        (
            "Inventory",
            "Split stack|Merge stacks|Move slot|Equip|Unequip|Repair|Buy|Sell|Buy back|Reject purchase without funds|Deposit in storage|Withdraw from storage|Reject duplicate claim|Persist quick slots|Reject full bag overflow|Dismantle|Enchant|Bind item",
        ),
        (
            "Combat",
            "Miss|Critical hit|Block|Interrupt cast|Stun|Knockdown|Recover|Die|Revive|Restore health|Restore mana|Apply buff|Expire buff|Cleanse debuff|Reset encounter on wipe|Observe peer attack animation|Duel start|Duel end",
        ),
        (
            "Launcher",
            "Save settings|Restore settings|Start local server|Stop local server|Join LAN host|Report unreachable host|Launch client|Reconnect after restart",
        ),
    ] {
        for check in checks.split('|') {
            add(
                &mut c,
                group,
                check,
                &["Verify expected client and server state"],
            );
        }
    }
    if std::env::args().nth(1).as_deref() == Some("--summary") {
        c.clear();
    } else {
        populate(&mut c)?;
    }
    render(
        Path::new("docs/manual"),
        c,
        "cargo run --locked -p darkblood-tools --example manual",
    )
}

#[test]
fn human_pass_survives_insertion_and_missing_source() -> Result<()> {
    let path = std::env::temp_dir().join(format!(
        "{}-manual-{}",
        env!("CARGO_PKG_NAME"),
        std::process::id()
    ));
    fs::create_dir(&path)?;
    let mut c = Cases::new();
    add(&mut c, "Quest", 2, &["Finish"]);
    render(&path, c, "test")?;
    let page = path.join("Quest/0001.md");
    fs::write(&page, fs::read_to_string(&page)?.replace("[ ]", "[X]"))?;
    let mut c = Cases::new();
    add(&mut c, "Quest", 1, &["Finish"]);
    render(&path, c, "test")?;
    let text = fs::read_to_string(page)?;
    assert!(text.contains("[x] `2` Finish") && text.contains("[ ] `1` Finish"));
    fs::remove_dir_all(path)?;
    Ok(())
}

fn populate(c: &mut Cases) -> Result<()> {
    for (file, group, fields, actions) in [
        (
            "quests/quests",
            "Quests",
            1,
            &[
                "Accept",
                "Turn in and verify rewards",
                "Restore progress after relog",
            ][..],
        ),
        (
            "quests/quest_chains",
            "Quest-steps",
            3,
            &["Complete objective and verify journal"],
        ),
        (
            "quests/quest_promotions",
            "Promotions",
            2,
            &["Verify class change and skill tree"],
        ),
        (
            "skills/skills",
            "Skills",
            2,
            &[
                "Learn rank",
                "Verify effect",
                "Check costs and cooldown where applicable",
            ],
        ),
        (
            "world/dungeon_maps",
            "Dungeon-maps",
            1,
            &[
                "Enter",
                "Verify gates",
                "Clear",
                "Verify rewards",
                "Party synchronization",
                "Reset",
            ],
        ),
        (
            "world/dungeon_entry_rules",
            "Entry-rules",
            2,
            &["Check permitted entry", "Reject unmet requirements"],
        ),
        (
            "world/monsters",
            "Monsters",
            1,
            &["Verify aggro and combat", "Verify kill credit and loot"],
        ),
        (
            "world/waypoints",
            "Waypoints",
            3,
            &["Travel and check destination"],
        ),
        (
            "character/achievements",
            "Achievements",
            1,
            &["Meet conditions and check credit"],
        ),
        (
            "character/char_stats",
            "Level-up",
            2,
            &["Verify HP and MP after level change"],
        ),
        (
            "items/item_fields",
            "Items",
            1,
            &["Check inventory and permitted operations"],
        ),
        (
            "items/equip_index",
            "Equipment",
            1,
            &["Equip", "Check stats", "Unequip"],
        ),
        (
            "items/mount_items",
            "Mounts",
            1,
            &["Summon", "Ride", "Dismiss"],
        ),
        (
            "items/dye_items",
            "Dyes",
            1,
            &["Apply and check after relog"],
        ),
        (
            "items/magic_stones",
            "Enchants",
            1,
            &["Apply and verify stats"],
        ),
        ("items/zam_gems", "Gems", 1, &["Socket and verify effect"]),
        (
            "pets/pet_forms",
            "Pets",
            1,
            &["Summon", "Feed", "Verify growth"],
        ),
        ("economy/npcs", "NPCs", 1, &["Verify interaction"]),
        (
            "economy/stores",
            "Stores",
            2,
            &["Purchase and verify balance"],
        ),
        (
            "economy/cash_shop",
            "Shop",
            1,
            &["Check product and local transaction"],
        ),
        (
            "life_skills/fishing",
            "Fishing",
            2,
            &["Catch and verify rewards"],
        ),
        (
            "life_skills/gathering",
            "Gathering",
            2,
            &["Gather and verify proficiency"],
        ),
        (
            "life_skills/making",
            "Crafting",
            2,
            &["Verify ingredients and output"],
        ),
        (
            "world/citadel_rank_rewards",
            "Citadel-ranks",
            1,
            &["Claim weekly reward once"],
        ),
    ] {
        tsv(&format!("assets/game/{file}.tsv"), |r| {
            add(c, group, r[..fields].join("/"), actions)
        })?;
    }
    tsv("assets/game/character/char_stats.tsv", |r| {
        add(
            c,
            "Classes",
            r[0],
            &[
                "Create",
                "Starting gear",
                "Basic attack",
                "Resource recovery",
                "Skill tree",
                "Subclass promotion",
                "Restore hotbar",
            ],
        )
    })?;
    for (name, actions) in [
        (
            "Citadel",
            "Round advance|Round reward|Final ranking|Weekly rollover|Duplicate claim refusal",
        ),
        (
            "Cronos",
            "Stamp|Check eligibility|Select reward|Reject repeated claim",
        ),
        ("Explore", "Join|Start|Cancel|Finish|Claim once"),
        (
            "Siege",
            "Declare war|Assign officers|Destroy gate|Capture flag|Resolve winner",
        ),
        (
            "Fishing",
            "Use permit|Extend permit|Expire permit|Apply boost",
        ),
        (
            "Arena",
            "Create room|Join listed room|Ready|Start|Complete|Leave",
        ),
        (
            "Town",
            "Walk with peers|Click to move|Switch layer|Observe equipment change|Reconnect peer",
        ),
    ] {
        for action in actions.split('|') {
            add(c, "Systems", name, &[action]);
        }
    }
    Ok(())
}
