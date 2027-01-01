//! Keeps the rows in one SQLite file on this device.
use money::saved::Row;
use rusqlite::{Connection, OptionalExtension, Result, params};
use std::{fmt::Display, path::Path, time::SystemTime};

const VERSION: i64 = 1;

const TABLES: &str = "
CREATE TABLE item (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    data TEXT NOT NULL,
    created INTEGER NOT NULL,
    changed INTEGER NOT NULL,
    device TEXT NOT NULL,
    deleted INTEGER NOT NULL DEFAULT 0,
    UNIQUE (kind, id)
);
-- Every add, edit and delete, for the sync.
CREATE TABLE change (
    n INTEGER PRIMARY KEY AUTOINCREMENT,
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    data TEXT,
    at INTEGER NOT NULL,
    device TEXT NOT NULL
);
CREATE TABLE this_device (id TEXT NOT NULL);
INSERT INTO this_device VALUES (lower(hex(randomblob(16))));
";

pub struct Store {
    db: Connection,
    device: String,
}

fn text(e: impl Display) -> String {
    e.to_string()
}

impl Store {
    pub fn open(file: &Path) -> std::result::Result<Store, String> {
        let mut db = Connection::open(file).map_err(text)?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(text)?;
        match version {
            0 => {
                let t = db.transaction().map_err(text)?;
                t.execute_batch(TABLES).map_err(text)?;
                t.pragma_update(None, "user_version", VERSION).map_err(text)?;
                t.commit().map_err(text)?;
            }
            VERSION => {}
            _ => return Err("This data was made by a newer version of T tracker.".into()),
        }
        let device = db.query_row("SELECT id FROM this_device", [], |r| r.get(0)).map_err(text)?;
        Ok(Store { db, device })
    }

    /// The rows that are not deleted, in the order they were made.
    pub fn load(&self) -> std::result::Result<Vec<Row>, String> {
        let mut q = self.db.prepare("SELECT kind, id, data FROM item WHERE deleted = 0 ORDER BY rowid").map_err(text)?;
        let rows = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?))).map_err(text)?;
        rows.map(|r| {
            let (kind, id, data) = r.map_err(text)?;
            Ok(Row { kind, id, data: Some(serde_json::from_str(&data).map_err(text)?) })
        }).collect()
    }

    /// Writes all the rows, or none of them.
    pub fn save(&mut self, rows: &[Row]) -> std::result::Result<(), String> {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        let device = &self.device;
        let write = |t: &rusqlite::Transaction| -> Result<()> {
            for r in rows {
                let data = r.data.as_ref().map(|d| d.to_string());
                match &data {
                    Some(data) => t.prepare_cached(
                        "INSERT INTO item (kind, id, data, created, changed, device) VALUES (?1, ?2, ?3, ?4, ?4, ?5)
                         ON CONFLICT (kind, id) DO UPDATE SET data = ?3, changed = ?4, device = ?5, deleted = 0",
                    )?.execute(params![r.kind, r.id, data, now, device])?,
                    None => t.prepare_cached("UPDATE item SET deleted = 1, changed = ?3, device = ?4 WHERE kind = ?1 AND id = ?2")?
                        .execute(params![r.kind, r.id, now, device])?,
                };
                t.prepare_cached("INSERT INTO change (kind, id, data, at, device) VALUES (?1, ?2, ?3, ?4, ?5)")?
                    .execute(params![r.kind, r.id, data, now, device])?;
            }
            Ok(())
        };
        let t = self.db.transaction().map_err(text)?;
        write(&t).map_err(text)?;
        t.commit().map_err(text)
    }

    /// How many changes were ever written here.
    pub fn changes(&self) -> std::result::Result<i64, String> {
        self.db.query_row("SELECT max(n) FROM change", [], |r| r.get::<_, Option<i64>>(0)).optional().map_err(text).map(|n| n.flatten().unwrap_or(0))
    }
}
