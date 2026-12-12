// SPDX-License-Identifier: AGPL-3.0-only
//! Dark Blood Online SQLite persistence layer (`rusqlite` bundled).

pub mod legacy;
pub mod mail;
pub mod models;

use std::fmt;
use std::fs;
use std::path::Path;

use parking_lot::Mutex;
use rusqlite::{Connection, OptionalExtension, params};

pub use legacy::ImportReport;
pub use mail::{Mail, NewMail};
pub use models::*;

#[derive(Debug)]
pub enum DbError {
    Sql(rusqlite::Error),
    Json(serde_json::Error),
    Io(std::io::Error),
    DuplicateName(String),
    NotFound(String),
    Import(String),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "SQLite error: {e}"),
            Self::Json(e) => write!(f, "JSON serialization error: {e}"),
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::DuplicateName(name) => write!(f, "duplicate name: {name}"),
            Self::NotFound(what) => write!(f, "not found: {what}"),
            Self::Import(why) => write!(f, "import failed: {why}"),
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

/// Renames a Python store (and its WAL side files) out of the way, keeping it as a backup.
fn set_aside_python_store(path: &Path) -> Result<(), DbError> {
    for suffix in ["", "-wal", "-shm"] {
        let mut from = path.as_os_str().to_owned();
        from.push(suffix);
        let from = std::path::PathBuf::from(from);
        if !from.is_file() {
            continue;
        }
        let mut to = path.as_os_str().to_owned();
        to.push(format!(".python-legacy.bak{suffix}"));
        let to = std::path::PathBuf::from(to);
        let _ = fs::remove_file(&to);
        fs::rename(&from, &to)?;
    }
    Ok(())
}

/// Thread-safe SQLite database handle.
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Open or create a SQLite database at `path` (enables WAL mode).
    ///
    /// A store written by the retired Python server (v0.7.0-alpha and earlier) has an
    /// incompatible layout: it is renamed to `<name>.python-legacy.bak` and a fresh database
    /// is created in its place. [`Database::import_python_store`] imports the backup.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        if path.is_file() && legacy::is_python_store(path)? {
            set_aside_python_store(path)?;
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "foreign_keys", true)?;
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
            CREATE TABLE IF NOT EXISTS castles (
                code TEXT PRIMARY KEY,
                owner INTEGER REFERENCES guilds(id) ON DELETE SET NULL,
                challenger INTEGER REFERENCES guilds(id) ON DELETE SET NULL,
                breached INTEGER NOT NULL DEFAULT 0,
                captures INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS broker_listings (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                seller_id INTEGER NOT NULL,
                price INTEGER NOT NULL,
                data TEXT NOT NULL
            );
            ",
        )?;
        conn.execute_batch(mail::SCHEMA)?;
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

    /// Insert a prepared character under a unique (case-insensitive) name; assigns its id.
    pub fn create_character(&self, mut ch: CharacterRecord) -> Result<CharacterRecord, DbError> {
        self.ensure_account(&ch.account)?;
        let conn = self.conn.lock();
        let exists: Option<i64> = conn
            .query_row(
                "SELECT id FROM characters WHERE LOWER(name) = LOWER(?1)",
                params![ch.name],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_some() {
            return Err(DbError::DuplicateName(ch.name));
        }
        conn.execute(
            "INSERT INTO characters (account, name, char_class, level, data) VALUES (?1, ?2, ?3, ?4, '{}')",
            params![ch.account, ch.name, i64::from(ch.char_class), i64::from(ch.level)],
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

    /// Save an account and one of its characters in one transaction (Premium inventory use).
    pub fn save_characters_with_account(
        &self,
        acc: &AccountRecord,
        ch: &CharacterRecord,
    ) -> Result<(), DbError> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;
        tx.execute(
            "UPDATE accounts SET data = ?1 WHERE uid = ?2",
            params![serde_json::to_string(acc)?, acc.uid],
        )?;
        tx.execute(
            "UPDATE characters SET name = ?1, char_class = ?2, level = ?3, data = ?4 WHERE id = ?5",
            params![
                ch.name,
                i64::from(ch.char_class),
                i64::from(ch.level),
                serde_json::to_string(ch)?,
                ch.id
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn delete_character(&self, id: i64) -> Result<bool, DbError> {
        let conn = self.conn.lock();
        let affected = conn.execute("DELETE FROM characters WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    // ------------------------------------------------------------------ Guilds

    /// Insert a guild under a unique name (assigns its id); `None` when the name is taken.
    pub fn create_guild(&self, mut g: GuildRecord) -> Result<Option<GuildRecord>, DbError> {
        let conn = self.conn.lock();
        let exists: Option<i64> = conn
            .query_row(
                "SELECT id FROM guilds WHERE LOWER(name) = LOWER(?1)",
                params![g.name],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_some() {
            return Ok(None);
        }
        conn.execute(
            "INSERT INTO guilds (name, leader_id, data) VALUES (?1, ?2, '{}')",
            params![g.name, g.master_id],
        )?;
        g.id = conn.last_insert_rowid();
        conn.execute(
            "UPDATE guilds SET data = ?1 WHERE id = ?2",
            params![serde_json::to_string(&g)?, g.id],
        )?;
        Ok(Some(g))
    }

    pub fn guild_name_taken(&self, name: &str) -> Result<bool, DbError> {
        let conn = self.conn.lock();
        Ok(conn
            .query_row(
                "SELECT 1 FROM guilds WHERE LOWER(name) = LOWER(?1)",
                params![name],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// Save characters and a guild in one transaction.
    pub fn save_characters_with_guild(
        &self,
        chars: &[&CharacterRecord],
        g: &GuildRecord,
    ) -> Result<(), DbError> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;
        for ch in chars {
            tx.execute(
                "UPDATE characters SET name = ?1, char_class = ?2, level = ?3, data = ?4 WHERE id = ?5",
                params![ch.name, i64::from(ch.char_class), i64::from(ch.level), serde_json::to_string(ch)?, ch.id],
            )?;
        }
        tx.execute(
            "UPDATE guilds SET name = ?1, leader_id = ?2, data = ?3 WHERE id = ?4",
            params![g.name, g.master_id, serde_json::to_string(g)?, g.id],
        )?;
        tx.commit()?;
        Ok(())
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
            params![g.name, g.master_id, json, g.id],
        )?;
        Ok(())
    }

    /// One guarded update per objective. A second capture cannot increment the counter.
    pub fn siege_objective(&self, castle: &str, guild: i64, action: &str) -> Result<bool, DbError> {
        let sql = match action {
            "start" => {
                "INSERT INTO castles(code,challenger) VALUES (?1,?2)
            ON CONFLICT(code) DO UPDATE SET challenger=?2, breached=0
            WHERE challenger IS NULL AND owner IS NOT ?2"
            }
            "breach" => {
                "UPDATE castles SET breached=1 WHERE code=?1 AND challenger=?2 AND breached=0"
            }
            "capture" => {
                "UPDATE castles SET owner=?2, challenger=NULL, breached=0,captures=captures+1
            WHERE code=?1 AND challenger=?2 AND breached=1"
            }
            "withdraw" => {
                "UPDATE castles SET challenger=NULL,breached=0 WHERE code=?1 AND challenger=?2"
            }
            _ => return Ok(false),
        };
        Ok(self.conn.lock().execute(sql, params![castle, guild])? == 1)
    }

    pub fn castle_owner(&self, castle: &str) -> Result<Option<(i64, i64)>, DbError> {
        Ok(self
            .conn
            .lock()
            .query_row(
                "SELECT owner,captures FROM castles WHERE code=?1 AND owner IS NOT NULL",
                params![castle],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?)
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

    pub fn update_broker_listing(&self, listing: &BrokerListingRecord) -> Result<(), DbError> {
        self.conn.lock().execute(
            "UPDATE broker_listings SET price = ?1, data = ?2 WHERE id = ?3",
            params![listing.price, serde_json::to_string(listing)?, listing.id],
        )?;
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_character_guild_and_atomic_save_roundtrip() {
        let db = Database::open_in_memory().unwrap();
        let acc = db.ensure_account("OfflinePlayer").unwrap();
        assert_eq!(acc.uid, 1);

        let new = |name: &str, class: u8| {
            CharacterRecord::new(0, "OfflinePlayer".into(), name.into(), class)
        };
        let mut c1 = db.create_character(new("WarriorOne", 0)).unwrap();
        assert!(c1.id > 0);
        assert!(matches!(
            db.create_character(new("warriorone", 0)),
            Err(DbError::DuplicateName(_))
        ));
        let mut c2 = db.create_character(new("MageTwo", 3)).unwrap();

        c1.gold = 500;
        c2.gold = 1500;
        db.save_characters_atomic(&[&c1, &c2]).unwrap();
        assert_eq!(db.get_character(c1.id).unwrap().unwrap().gold, 500);
        assert_eq!(db.get_character(c2.id).unwrap().unwrap().gold, 1500);

        let g = GuildRecord {
            name: "IronClad".into(),
            master_id: c1.id,
            ..Default::default()
        };
        let g = db.create_guild(g.clone()).unwrap().unwrap();
        assert_eq!(db.get_guild(g.id).unwrap().unwrap().name, "IronClad");
        assert!(db.create_guild(g).unwrap().is_none(), "unique name");
        assert!(db.delete_character(c2.id).unwrap());
        assert_eq!(db.list_characters("OfflinePlayer").unwrap().len(), 1);
    }

    #[test]
    fn python_store_is_set_aside_and_replaced() {
        let dir = std::env::temp_dir().join(format!("darkblood-db-legacy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("darkblood.db");
        {
            // The v0.7.0-alpha Python layout.
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE characters (id INTEGER PRIMARY KEY, account TEXT NOT NULL,
                     name TEXT NOT NULL, char_class INTEGER NOT NULL,
                     level INTEGER NOT NULL DEFAULT 1, data_json TEXT NOT NULL);
                 CREATE TABLE accounts (uid INTEGER PRIMARY KEY AUTOINCREMENT,
                     name TEXT NOT NULL UNIQUE, created REAL NOT NULL);
                 INSERT INTO characters VALUES (1, 'OfflinePlayer', 'Old', 0, 5, '{}');",
            )
            .unwrap();
        }
        let db = Database::open(&path).unwrap();
        db.ensure_account("OfflinePlayer").unwrap();
        assert!(db.list_characters("OfflinePlayer").unwrap().is_empty());
        assert!(dir.join("darkblood.db.python-legacy.bak").is_file());
        drop(db);
        // A Rust store is opened as is.
        let db = Database::open(&path).unwrap();
        db.ensure_account("OfflinePlayer").unwrap();
        drop(db);
        let _ = fs::remove_dir_all(&dir);
    }
}
