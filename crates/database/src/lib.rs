// SPDX-License-Identifier: AGPL-3.0-only
//! Dark Blood Online SQLite persistence layer (`rusqlite` bundled).

pub mod models;

use std::fmt;
use std::fs;
use std::path::Path;

use darkblood_assets::GameData;
use darkblood_protocol::types::EQUIPPED_CONTAINER;
use parking_lot::Mutex;
use rusqlite::{Connection, OptionalExtension, params};

pub use models::{
    AccountRecord, ActiveQuestRecord, BagRecord, BrokerListingRecord, CharacterAppearance,
    CharacterRecord, FriendRecord, GuildMemberRecord, GuildRecord, ItemRecord, LeagueArenaRecord,
    MailRecord, PetRecord, QuickSlotRecord, TempSkillsRecord,
};

#[derive(Debug)]
pub enum DbError {
    Sql(rusqlite::Error),
    Json(serde_json::Error),
    Io(std::io::Error),
    DuplicateName(String),
    NotFound(String),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "SQLite error: {e}"),
            Self::Json(e) => write!(f, "JSON serialization error: {e}"),
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::DuplicateName(name) => write!(f, "duplicate name: {name}"),
            Self::NotFound(what) => write!(f, "not found: {what}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

impl From<serde_json::Error> for DbError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

impl From<std::io::Error> for DbError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Thread-safe SQLite database handle.
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Open or create a SQLite database at `path` (enables WAL mode).
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "busy_timeout", 5000)?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    /// Open an isolated in-memory SQLite database (for headless tests).
    pub fn open_in_memory() -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), DbError> {
        let conn = self.conn.lock();
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS accounts (
                uid INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT UNIQUE NOT NULL,
                data TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS characters (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                account TEXT NOT NULL,
                name TEXT UNIQUE NOT NULL,
                char_class INTEGER NOT NULL,
                level INTEGER NOT NULL,
                data TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_characters_account ON characters(account);
            CREATE TABLE IF NOT EXISTS guilds (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT UNIQUE NOT NULL,
                leader_id INTEGER NOT NULL,
                data TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS broker_listings (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                seller_id INTEGER NOT NULL,
                price INTEGER NOT NULL,
                data TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    // ---------------------------------------------------------------- Accounts

    pub fn ensure_account(&self, name: &str) -> Result<AccountRecord, DbError> {
        let conn = self.conn.lock();
        if let Some(json) = conn
            .query_row(
                "SELECT data FROM accounts WHERE name = ?1",
                params![name],
                |row| row.get::<_, String>(0),
            )
            .optional()?
        {
            return Ok(serde_json::from_str(&json)?);
        }

        let placeholder = AccountRecord::new(0, name.to_owned());
        let json = serde_json::to_string(&placeholder)?;
        conn.execute(
            "INSERT INTO accounts (name, data) VALUES (?1, ?2)",
            params![name, json],
        )?;
        let uid = conn.last_insert_rowid();
        let mut acc = AccountRecord::new(uid, name.to_owned());
        acc.uid = uid;
        let updated = serde_json::to_string(&acc)?;
        conn.execute(
            "UPDATE accounts SET data = ?1 WHERE uid = ?2",
            params![updated, uid],
        )?;
        Ok(acc)
    }

    pub fn save_account(&self, acc: &AccountRecord) -> Result<(), DbError> {
        let conn = self.conn.lock();
        let json = serde_json::to_string(acc)?;
        conn.execute(
            "UPDATE accounts SET data = ?1 WHERE uid = ?2",
            params![json, acc.uid],
        )?;
        Ok(())
    }

    pub fn list_accounts(&self) -> Result<Vec<AccountRecord>, DbError> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare("SELECT data FROM accounts ORDER BY uid")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    // -------------------------------------------------------------- Characters

    pub fn create_character(
        &self,
        account: &str,
        name: &str,
        char_class: u8,
        mut appearance: CharacterAppearance,
        game_data: Option<&GameData>,
    ) -> Result<CharacterRecord, DbError> {
        self.ensure_account(account)?;
        let conn = self.conn.lock();
        let exists: Option<i64> = conn
            .query_row(
                "SELECT id FROM characters WHERE LOWER(name) = LOWER(?1)",
                params![name],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_some() {
            return Err(DbError::DuplicateName(name.to_owned()));
        }

        // Stock Knight face and hair fallback when missing (matches Python KNIGHT_APPEARANCE).
        if (char_class & 0x0f) == 1 {
            if appearance.face == 0 {
                appearance.face = 0x7e01_bf4a;
            }
            if appearance.hair == 0 {
                appearance.hair = 0xbc20_c6cc;
            }
        }

        let mut ch = CharacterRecord::new(0, account.to_owned(), name.to_owned(), char_class);
        ch.appearance = appearance;

        // Populate starter equipment in canonical equipment slots (matching Python ensure_inventory).
        if let Some(gd) = game_data
            && let Some(starter) = gd.character.starter_equipment.get(&(char_class & 0x0f))
        {
            let mut equipped_slots = std::collections::HashSet::new();
            let mut bag_slot = 0u8;
            for code in starter {
                // Skip costume package entries (C* prefix), matching Python's ensure_inventory.
                if code.starts_with('C') {
                    continue;
                }
                let uid = ch.alloc_item_uid();
                let dur = gd.items.max_durability(code);
                let (container, slot) = match equip_slot_for_code(code, &equipped_slots) {
                    Some(s) => {
                        equipped_slots.insert(s);
                        (EQUIPPED_CONTAINER, s)
                    }
                    None => {
                        let s = bag_slot;
                        bag_slot = bag_slot.saturating_add(1);
                        (3, s)
                    }
                };
                ch.items.push(ItemRecord {
                    uid,
                    code: code.clone(),
                    container,
                    slot,
                    count: 1,
                    durability: dur,
                    upgrade: 0xffff,
                    quality: 0,
                    rand_attrs: Vec::new(),
                    dyes: Vec::new(),
                });
            }
        }

        let json = serde_json::to_string(&ch)?;
        conn.execute(
            "INSERT INTO characters (account, name, char_class, level, data) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![account, name, i64::from(char_class), i64::from(ch.level), json],
        )?;
        ch.id = conn.last_insert_rowid();
        let json = serde_json::to_string(&ch)?;
        conn.execute(
            "UPDATE characters SET data = ?1 WHERE id = ?2",
            params![json, ch.id],
        )?;
        Ok(ch)
    }

    pub fn list_characters(&self, account: &str) -> Result<Vec<CharacterRecord>, DbError> {
        let conn = self.conn.lock();
        let mut stmt =
            conn.prepare("SELECT data FROM characters WHERE account = ?1 ORDER BY id")?;
        let rows = stmt.query_map(params![account], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    pub fn all_characters(&self) -> Result<Vec<CharacterRecord>, DbError> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare("SELECT data FROM characters ORDER BY id")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    pub fn get_character(&self, id: i64) -> Result<Option<CharacterRecord>, DbError> {
        let conn = self.conn.lock();
        let json: Option<String> = conn
            .query_row(
                "SELECT data FROM characters WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?;
        match json {
            Some(j) => Ok(Some(serde_json::from_str(&j)?)),
            None => Ok(None),
        }
    }

    pub fn find_character_by_name(&self, name: &str) -> Result<Option<CharacterRecord>, DbError> {
        let conn = self.conn.lock();
        let json: Option<String> = conn
            .query_row(
                "SELECT data FROM characters WHERE LOWER(name) = LOWER(?1)",
                params![name],
                |r| r.get(0),
            )
            .optional()?;
        match json {
            Some(j) => Ok(Some(serde_json::from_str(&j)?)),
            None => Ok(None),
        }
    }

    pub fn save_character(&self, ch: &CharacterRecord) -> Result<(), DbError> {
        let conn = self.conn.lock();
        let json = serde_json::to_string(ch)?;
        conn.execute(
            "UPDATE characters SET name = ?1, char_class = ?2, level = ?3, data = ?4 WHERE id = ?5",
            params![
                ch.name,
                i64::from(ch.char_class),
                i64::from(ch.level),
                json,
                ch.id
            ],
        )?;
        Ok(())
    }

    /// Persist multiple characters in one atomic SQLite transaction (e.g. player trade or mail).
    pub fn save_characters_atomic(&self, chars: &[&CharacterRecord]) -> Result<(), DbError> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;
        for ch in chars {
            let json = serde_json::to_string(ch)?;
            tx.execute(
                "UPDATE characters SET name = ?1, char_class = ?2, level = ?3, data = ?4 WHERE id = ?5",
                params![ch.name, i64::from(ch.char_class), i64::from(ch.level), json, ch.id],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn delete_character(&self, id: i64) -> Result<bool, DbError> {
        let conn = self.conn.lock();
        let affected = conn.execute("DELETE FROM characters WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    // ------------------------------------------------------------------ Guilds

    pub fn create_guild(
        &self,
        name: &str,
        leader: &CharacterRecord,
    ) -> Result<GuildRecord, DbError> {
        let conn = self.conn.lock();
        let exists: Option<i64> = conn
            .query_row(
                "SELECT id FROM guilds WHERE LOWER(name) = LOWER(?1)",
                params![name],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_some() {
            return Err(DbError::DuplicateName(name.to_owned()));
        }

        let mut g = GuildRecord {
            id: 0,
            name: name.to_owned(),
            leader_id: leader.id,
            level: 1,
            exp: 0,
            funds: 0,
            notice: String::new(),
            members: vec![GuildMemberRecord {
                char_id: leader.id,
                name: leader.name.clone(),
                grade: 0,
                char_class: leader.char_class,
                level: leader.level,
            }],
            skills: Default::default(),
            active_skills: Vec::new(),
            history: Vec::new(),
        };
        let json = serde_json::to_string(&g)?;
        conn.execute(
            "INSERT INTO guilds (name, leader_id, data) VALUES (?1, ?2, ?3)",
            params![name, leader.id, json],
        )?;
        g.id = conn.last_insert_rowid();
        let json = serde_json::to_string(&g)?;
        conn.execute(
            "UPDATE guilds SET data = ?1 WHERE id = ?2",
            params![json, g.id],
        )?;
        Ok(g)
    }

    pub fn get_guild(&self, id: i64) -> Result<Option<GuildRecord>, DbError> {
        let conn = self.conn.lock();
        let json: Option<String> = conn
            .query_row("SELECT data FROM guilds WHERE id = ?1", params![id], |r| {
                r.get(0)
            })
            .optional()?;
        match json {
            Some(j) => Ok(Some(serde_json::from_str(&j)?)),
            None => Ok(None),
        }
    }

    pub fn save_guild(&self, g: &GuildRecord) -> Result<(), DbError> {
        let conn = self.conn.lock();
        let json = serde_json::to_string(g)?;
        conn.execute(
            "UPDATE guilds SET name = ?1, leader_id = ?2, data = ?3 WHERE id = ?4",
            params![g.name, g.leader_id, json, g.id],
        )?;
        Ok(())
    }

    pub fn delete_guild(&self, id: i64) -> Result<bool, DbError> {
        let conn = self.conn.lock();
        let affected = conn.execute("DELETE FROM guilds WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    // ------------------------------------------------------------------ Broker

    pub fn add_broker_listing(
        &self,
        mut listing: BrokerListingRecord,
    ) -> Result<BrokerListingRecord, DbError> {
        let conn = self.conn.lock();
        let json = serde_json::to_string(&listing)?;
        conn.execute(
            "INSERT INTO broker_listings (seller_id, price, data) VALUES (?1, ?2, ?3)",
            params![listing.seller_id, listing.price, json],
        )?;
        listing.id = conn.last_insert_rowid();
        let json = serde_json::to_string(&listing)?;
        conn.execute(
            "UPDATE broker_listings SET data = ?1 WHERE id = ?2",
            params![json, listing.id],
        )?;
        Ok(listing)
    }

    pub fn list_broker(&self) -> Result<Vec<BrokerListingRecord>, DbError> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare("SELECT data FROM broker_listings ORDER BY id")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    pub fn remove_broker_listing(&self, id: i64) -> Result<bool, DbError> {
        let conn = self.conn.lock();
        let affected = conn.execute("DELETE FROM broker_listings WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }
}

/// Map a Dark Blood starter item code prefix to its canonical equipment slot.
///
/// Main weapons take the right hand (slot 0). Shields (`Ashi`), books (`Abok`),
/// and dual-wield offhands (`Wshu`, `WTof`) take the left hand (slot 1).
/// Single-weapon classes never occupy slot 1; alternate weapons (e.g. Warrior
/// `Waxew0000`) return `None` so they go to the starter bag.
fn equip_slot_for_code(code: &str, taken: &std::collections::HashSet<u8>) -> Option<u8> {
    let slot = if code.starts_with("Abod") {
        Some(2)
    } else if code.starts_with("Aglo") {
        Some(3)
    } else if code.starts_with("Asho") {
        Some(4)
    } else if code.starts_with("Abel") {
        Some(5)
    } else if code.starts_with("Ader") {
        Some(6)
    } else if code.starts_with("Aclo") {
        Some(7)
    } else if code.starts_with("Anec") {
        Some(8)
    } else if code.starts_with("Aear") {
        Some(9)
    } else if code.starts_with("Arin") {
        Some(11)
    } else if code.starts_with("Ahel") {
        Some(13)
    } else if code.starts_with("Ashi")
        || code.starts_with("Abok")
        || code.starts_with("Wshu")
        || code.starts_with("WTof")
    {
        Some(1)
    } else if code.starts_with('W') {
        Some(0)
    } else {
        None
    };
    slot.filter(|s| !taken.contains(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_character_guild_and_atomic_save_roundtrip() {
        let db = Database::open_in_memory().unwrap();
        let acc = db.ensure_account("OfflinePlayer").unwrap();
        assert_eq!(acc.uid, 1);

        let gd_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let gd = GameData::load(&gd_dir).unwrap();

        let mut c1 = db
            .create_character(
                "OfflinePlayer",
                "WarriorOne",
                0,
                CharacterAppearance {
                    body_sliders: [100, 100, 100, 100, 100],
                    face: 0x7e01_bf4a,
                    hair: 0xbc20_c6cc,
                    extra: 0,
                },
                Some(&gd),
            )
            .unwrap();
        assert!(!c1.items.is_empty(), "starter gear populated");
        assert_eq!(c1.appearance.face, 0x7e01_bf4a);
        assert_eq!(c1.appearance.hair, 0xbc20_c6cc);
        // Warrior's alternate weapon Waxew0000 goes to bag container 3, not offhand slot 1.
        assert!(
            c1.items
                .iter()
                .any(|i| i.code == "Waxew0000" && i.container == 3)
        );
        assert!(!c1.items.iter().any(|i| i.code.starts_with('C')));
        assert!(
            db.create_character(
                "OfflinePlayer",
                "warriorone",
                0,
                CharacterAppearance::default(),
                None
            )
            .is_err()
        );

        let mut c2 = db
            .create_character(
                "OfflinePlayer",
                "MageTwo",
                3,
                CharacterAppearance::default(),
                Some(&gd),
            )
            .unwrap();

        c1.gold = 500;
        c2.gold = 1500;
        db.save_characters_atomic(&[&c1, &c2]).unwrap();
        assert_eq!(db.get_character(c1.id).unwrap().unwrap().gold, 500);
        assert_eq!(db.get_character(c2.id).unwrap().unwrap().gold, 1500);

        let g = db.create_guild("IronClad", &c1).unwrap();
        assert_eq!(db.get_guild(g.id).unwrap().unwrap().name, "IronClad");
        assert!(db.delete_character(c2.id).unwrap());
        assert_eq!(db.list_characters("OfflinePlayer").unwrap().len(), 1);
    }
}
