// SPDX-License-Identifier: AGPL-3.0-only
//! A v0.7.0-alpha (Python server) database imported with `import_python_store` loads and plays:
//! the character is selected and reaches town, and friends, guild and mail keep their ids.

mod common;

use std::path::{Path, PathBuf};

use darkblood_database::Database;
use darkblood_protocol::messages::{lobby, quests};
use darkblood_server::{ServerConfig, spawn_server};
use rusqlite::{Connection, params};
use serde_json::json;

/// The Python store layout of v0.7.0-alpha (`player_management/store.py`).
const PYTHON_SCHEMA: &str = "
    CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE characters (id INTEGER PRIMARY KEY, account TEXT NOT NULL,
        name TEXT NOT NULL COLLATE NOCASE, char_class INTEGER NOT NULL,
        level INTEGER NOT NULL DEFAULT 1, data_json TEXT NOT NULL);
    CREATE TABLE accounts (uid INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL UNIQUE COLLATE NOCASE, created REAL NOT NULL);
    CREATE TABLE account_data (account TEXT PRIMARY KEY COLLATE NOCASE, data_json TEXT NOT NULL);
    CREATE TABLE mailbox (uid INTEGER PRIMARY KEY AUTOINCREMENT, recipient_char_id INTEGER NOT NULL,
        sender_char_id INTEGER NOT NULL, sender_name TEXT NOT NULL, post_type INTEGER NOT NULL DEFAULT 0,
        title TEXT NOT NULL, content TEXT NOT NULL, gold INTEGER NOT NULL DEFAULT 0,
        extra INTEGER NOT NULL DEFAULT 0, is_read INTEGER NOT NULL DEFAULT 0,
        has_item INTEGER NOT NULL DEFAULT 0, can_return INTEGER NOT NULL DEFAULT 1,
        remain_days INTEGER NOT NULL DEFAULT 30, send_time INTEGER NOT NULL,
        items_json TEXT NOT NULL DEFAULT '[]', is_deleted INTEGER NOT NULL DEFAULT 0);
    CREATE TABLE guilds (uid INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL UNIQUE COLLATE NOCASE, data_json TEXT NOT NULL);
";

fn scratch_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("darkblood-pymig-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_python_store(path: &Path) {
    let knight = json!({
        "id": 7, "name": "OldKnight", "char_class": 1, "level": 20, "exp": 500, "gold": 9451,
        "sp": 15, "total_ap": 59, "tutorial_cleared": true, "face": 2109379163u32, "hair": 885251764,
        "body": [100, 90, 100, 110, 100], "extra": null, "arena_exp": null, "u66": 9451,
        "bags": [
            {"bag_id": 1, "b28": 255, "w2a": 65535},
            {"bag_id": 3, "code": "Ibaga0003", "b28": 0, "b29": 20, "w2a": 0}
        ],
        "bag_sell_enabled": {"3": true},
        "items": [
            {"code": "Abodk0002", "uid": 2, "container": 1, "slot": 2, "durability": 14.8},
            {"code": "Abelk0000", "uid": 1, "container": 3, "slot": 5, "upgrade": null,
             "dyes": {"0": [1, 4278190335u32, 4294967295u32]}},
            {"code": "Ibaga0003", "uid": 40, "container": 2, "slot": 0, "count": 3}
        ],
        "skills": {"12": 3, "65": 2},
        "quickslots": {"1:0": {"type": 1, "slot": 0, "ref_id": 12, "ref_uid": -1}},
        "quests_active": {"2040350011": {"uid": 1, "tracked": true, "counters": [0]}},
        "quests_done": [2694071691u32, -2065440662],
        "guide_donelist": [1070859194, -2065440662],
        "guild_uid": 1, "guild_grade": 4, "guild_name": "OldGuild",
        "friends": [8], "friend_memos": {"8": "healer"}, "blocked_friends": {},
        "pets": [{"uid": 65, "code": "PetCall001", "name": "Pet", "level": 1, "satiety": 100, "slot": 0}],
        "summoned_pet": 65,
        "monster_cards": [{"uid": 1, "code": "Card101", "level": 1}],
        "monster_card_max_slots": 80,
        "mark_base_cnt": 2,
        "leave_penalty_count": 1, "leave_penalty_started_at": 1795787510.5, "leave_penalty_step": -1,
        "play_option": "010101010100010100000101010101b6f3fd3eb6f3fd3e01",
        "roulette_points": 69.5, "stress_updated_at": 1795787510.7275543,
        "delete_time": null
    });
    let healer = json!({"id": 8, "name": "OldHealer", "char_class": 4, "level": 3, "friends": [7]});
    let conn = Connection::open(path).unwrap();
    conn.execute_batch(PYTHON_SCHEMA).unwrap();
    conn.execute_batch(
        "INSERT INTO accounts VALUES (1, 'OfflinePlayer', 0); INSERT INTO accounts VALUES (2, 'Friend', 0);",
    )
    .unwrap();
    for (account, ch) in [("OfflinePlayer", &knight), ("Friend", &healer)] {
        conn.execute(
            "INSERT INTO characters VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                ch["id"].as_i64(),
                account,
                ch["name"].as_str(),
                ch["char_class"].as_i64(),
                ch["level"].as_i64(),
                ch.to_string()
            ],
        )
        .unwrap();
    }
    conn.execute(
        "INSERT INTO account_data VALUES ('OfflinePlayer', ?1)",
        params![json!({"cash_items": [123], "cash": 50}).to_string()],
    )
    .unwrap();
    let guild = json!({"uid": 1, "name": "OldGuild", "master_id": 7, "level": 2, "money": 10,
        "members": {"7": {"grade": 4, "join_time": 1}, "8": {"grade": 1, "join_time": 2}},
        "history": [{"history_uid": 1, "guild_uid": 1, "history_type": 9, "actor_uid": 7,
                     "target_uid": 0, "actor_name": "OldKnight", "target_name": "", "timestamp": 3}]});
    conn.execute(
        "INSERT INTO guilds VALUES (1, 'OldGuild', ?1)",
        params![guild.to_string()],
    )
    .unwrap();
    let mail_items =
        json!([{"code": "Abelk0000", "uid": 90, "container": -1, "slot": 0, "upgrade": null}]);
    conn.execute(
        "INSERT INTO mailbox (uid, recipient_char_id, sender_char_id, sender_name, title, content, \
         gold, has_item, send_time, items_json) VALUES (5, 7, 8, 'OldHealer', 'Hi', '', 100, 1, 1, ?1)",
        params![mail_items.to_string()],
    )
    .unwrap();
}

#[tokio::test]
async fn imported_python_character_reaches_town() {
    let dir = scratch_dir("town");
    let target = dir.join("darkblood.db");
    // The old store sits where the server expects its database: opening sets it aside.
    write_python_store(&target);
    let db = Database::open(&target).unwrap();
    let backup = dir.join("darkblood.db.python-legacy.bak");
    assert!(backup.is_file());
    let report = db.import_python_store(&backup).unwrap();
    assert_eq!((report.characters, report.guilds, report.mails), (2, 1, 1));
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert!(report.unmapped_fields.contains("u66"));
    // A second import into a populated database is refused.
    assert!(db.import_python_store(&backup).is_err());

    let ch = db.get_character(7).unwrap().unwrap();
    assert_eq!((ch.level, ch.exp, ch.gold, ch.sp), (20, 500, 9451, 15));
    assert_eq!(ch.appearance.body_sliders, [100, 90, 100, 110, 100]);
    assert_eq!(ch.items.len(), 3);
    let belt = ch.items.iter().find(|i| i.uid == 1).unwrap();
    assert_eq!(belt.upgrade, 0xffff);
    assert_eq!(belt.dyes.as_ref().unwrap()[&0], (1, 4278190335, 4294967295));
    assert_eq!(ch.items.iter().find(|i| i.uid == 40).unwrap().count, 3);
    assert!(ch.next_item_uid > 40);
    assert_eq!(ch.bags.len(), 2);
    assert!(ch.bags[1].sell_enabled && ch.bags[1].capacity == 20);
    assert_eq!(ch.quickslots.len(), 1);
    assert!(ch.active_quests.contains_key(&2040350011));
    assert!(ch.completed_quests.contains(&(-2065440662i32 as u32)));
    assert_eq!(ch.guild_id, Some(1));
    assert_eq!(ch.friends[0].name, "OldHealer");
    assert_eq!(ch.friends[0].memo, "healer");
    assert!(ch.pets[0].active);
    assert_eq!(ch.mark_base_count, 2);
    assert_eq!(ch.penalties[0].count, 1);
    assert_eq!(ch.play_options.len(), 24);
    let acc = db.ensure_account("OfflinePlayer").unwrap();
    assert_eq!((acc.cash, acc.cash_items.clone()), (50, vec![123]));
    assert_eq!(acc.monster_cards.len(), 1);
    assert_eq!(acc.monster_card_max_slots, 80);
    assert_eq!(db.get_guild(1).unwrap().unwrap().members.len(), 2);
    let inbox = db.mail_inbox(7).unwrap();
    assert_eq!(inbox[0].items[0].code, "Abelk0000");
    drop(db);

    let srv = spawn_server(ServerConfig {
        host: "127.0.0.1".to_owned(),
        game_port: 0,
        relay_port: 0,
        gm_port: None,
        assets_dir: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets"),
        db_path: Some(target),
        rsa_key_path: None,
        options_path: None,
    })
    .await
    .unwrap();
    let mut c = common::connect_and_auth(&srv, "OfflinePlayer").await;
    let sel = lobby::SelectCharacterReq {
        char_id: 7,
        ..Default::default()
    };
    c.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 3)
        .await
        .unwrap();
    let ack = lobby::SelectCharacterAck::from_bytes(
        &c.recv_opcode(lobby::SelectCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    c.recv_opcode(quests::QuestHistoryNot::OPCODE)
        .await
        .unwrap();
    common::town_ready(&mut c).await;
    let _ = std::fs::remove_dir_all(&dir);
}
