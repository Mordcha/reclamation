use std::path::Path;

use rusqlite::{params, Connection};
use serde_json::Value;

use crate::error::{Error, Result};
use crate::logstore::Event;

/// Disposable SQLite projection of the change log.
///
/// The file is deleted and rebuilt from the log every time the core opens.
/// It exists so screens can query current fields quickly. It is not synced.
pub struct Index {
    conn: Connection,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldRow {
    pub entity: String,
    pub eid: String,
    pub field: String,
    pub value: Value,
    pub hlc: String,
    pub event_id: String,
}

impl Index {
    /// Stand-in connection so a caller can drop the real file handle before
    /// deleting `index.sqlite` (Windows rejects deleting an open file).
    pub(crate) fn empty_memory() -> Result<Self> {
        Ok(Index {
            conn: Connection::open_in_memory()?,
        })
    }

    pub fn create(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        for suffix in ["", "-wal", "-shm"] {
            let p = if suffix.is_empty() {
                path.to_path_buf()
            } else {
                Path::new(&format!("{}{suffix}", path.display())).to_path_buf()
            };
            if p.exists() {
                std::fs::remove_file(&p)?;
            }
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = DELETE;
            PRAGMA synchronous = FULL;
            CREATE TABLE events (
                id TEXT PRIMARY KEY,
                device TEXT NOT NULL,
                entity TEXT NOT NULL,
                eid TEXT NOT NULL,
                field TEXT NOT NULL,
                value_json TEXT NOT NULL,
                hlc TEXT NOT NULL,
                wall_ms INTEGER NOT NULL
            );
            CREATE INDEX events_field ON events(entity, eid, field, hlc);
            CREATE TABLE current_fields (
                entity TEXT NOT NULL,
                eid TEXT NOT NULL,
                field TEXT NOT NULL,
                value_json TEXT NOT NULL,
                hlc TEXT NOT NULL,
                event_id TEXT NOT NULL,
                PRIMARY KEY (entity, eid, field)
            );
            ",
        )?;
        Ok(Index { conn })
    }

    pub fn rebuild(&mut self, events: &[Event]) -> Result<usize> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM events", [])?;
        tx.execute("DELETE FROM current_fields", [])?;
        let mut applied = 0;
        for event in events {
            if apply_one(&tx, event)? {
                applied += 1;
            }
        }
        tx.commit()?;
        Ok(applied)
    }

    pub fn apply(&mut self, event: &Event) -> Result<bool> {
        apply_one(&self.conn, event)
    }

    pub fn has_event(&self, id: &str) -> Result<bool> {
        let mut stmt = self
            .conn
            .prepare("SELECT 1 FROM events WHERE id = ?1 LIMIT 1")?;
        let mut rows = stmt.query(params![id])?;
        Ok(rows.next()?.is_some())
    }

    pub fn event_count(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))?)
    }

    pub fn current_fields(&self) -> Result<Vec<FieldRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT entity, eid, field, value_json, hlc, event_id
             FROM current_fields ORDER BY entity, eid, field",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (entity, eid, field, value_json, hlc, event_id) = row?;
            let value = serde_json::from_str(&value_json)
                .map_err(|err| Error::new(format!("bad json in index: {err}")))?;
            out.push(FieldRow {
                entity,
                eid,
                field,
                value,
                hlc,
                event_id,
            });
        }
        Ok(out)
    }

    pub fn history(&self, entity: &str, eid: &str, field: &str) -> Result<Vec<Event>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, device, entity, eid, field, value_json, hlc, wall_ms
             FROM events
             WHERE entity = ?1 AND eid = ?2 AND field = ?3
             ORDER BY hlc ASC",
        )?;
        let rows = stmt.query_map(params![entity, eid, field], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, i64>(7)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, device, entity, eid, field, value_json, hlc, wall_ms) = row?;
            out.push(Event {
                v: 1,
                id,
                device,
                entity,
                eid,
                field,
                value: serde_json::from_str(&value_json)?,
                hlc,
                wall_ms: wall_ms as u64,
            });
        }
        Ok(out)
    }

    /// Latest wall-clock time among events for these records. Used for "Updated".
    pub fn max_wall_ms(&self, eids: &[String]) -> Result<u64> {
        if eids.is_empty() {
            return Ok(0);
        }
        let mut max_ms = 0i64;
        for chunk in eids.chunks(100) {
            let marks = std::iter::repeat("?")
                .take(chunk.len())
                .collect::<Vec<_>>()
                .join(",");
            let sql = format!("SELECT MAX(wall_ms) FROM events WHERE eid IN ({marks})");
            let mut stmt = self.conn.prepare(&sql)?;
            let values: Vec<&dyn rusqlite::ToSql> =
                chunk.iter().map(|s| s as &dyn rusqlite::ToSql).collect();
            let value: Option<i64> = stmt.query_row(values.as_slice(), |row| row.get(0))?;
            if let Some(v) = value {
                max_ms = max_ms.max(v);
            }
        }
        Ok(max_ms.max(0) as u64)
    }

    /// Earliest wall-clock time for each record. That is the day a photo was added.
    pub fn min_wall_by_eid(
        &self,
        eids: &[String],
    ) -> Result<std::collections::BTreeMap<String, u64>> {
        let mut out = std::collections::BTreeMap::new();
        if eids.is_empty() {
            return Ok(out);
        }
        for chunk in eids.chunks(100) {
            let marks = std::iter::repeat("?")
                .take(chunk.len())
                .collect::<Vec<_>>()
                .join(",");
            let sql =
                format!("SELECT eid, MIN(wall_ms) FROM events WHERE eid IN ({marks}) GROUP BY eid");
            let mut stmt = self.conn.prepare(&sql)?;
            let values: Vec<&dyn rusqlite::ToSql> =
                chunk.iter().map(|s| s as &dyn rusqlite::ToSql).collect();
            let rows = stmt.query_map(values.as_slice(), |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?;
            for row in rows {
                let (eid, ms) = row?;
                out.insert(eid, ms.max(0) as u64);
            }
        }
        Ok(out)
    }

    /// HLC text order in SQLite must match the Rust order. Used by tests.
    #[cfg(test)]
    pub fn hlc_sort_matches(&self, keys: &[String]) -> Result<bool> {
        self.conn
            .execute("CREATE TEMP TABLE IF NOT EXISTS hlc_keys (k TEXT)", [])?;
        self.conn.execute("DELETE FROM hlc_keys", [])?;
        for key in keys {
            self.conn
                .execute("INSERT INTO hlc_keys (k) VALUES (?1)", params![key])?;
        }
        let mut stmt = self.conn.prepare("SELECT k FROM hlc_keys ORDER BY k ASC")?;
        let sql_order: Vec<String> = stmt
            .query_map([], |row| row.get(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut rust_order = keys.to_vec();
        rust_order.sort();
        Ok(sql_order == rust_order)
    }
}

fn apply_one(conn: &Connection, event: &Event) -> Result<bool> {
    let value_json = serde_json::to_string(&event.value)?;
    let inserted = conn.execute(
        "INSERT OR IGNORE INTO events
            (id, device, entity, eid, field, value_json, hlc, wall_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            event.id,
            event.device,
            event.entity,
            event.eid,
            event.field,
            value_json,
            event.hlc,
            event.wall_ms as i64,
        ],
    )?;
    // Duplicate id: the line was already applied. Do not touch current state.
    if inserted == 0 {
        return Ok(false);
    }
    conn.execute(
        "INSERT INTO current_fields (entity, eid, field, value_json, hlc, event_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(entity, eid, field) DO UPDATE SET
            value_json = excluded.value_json,
            hlc = excluded.hlc,
            event_id = excluded.event_id
         WHERE excluded.hlc > current_fields.hlc",
        params![
            event.entity,
            event.eid,
            event.field,
            value_json,
            event.hlc,
            event.id,
        ],
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ev(id: &str, value: &str) -> Event {
        Event {
            v: 1,
            id: id.into(),
            device: "dev".into(),
            entity: "project".into(),
            eid: "p1".into(),
            field: "name".into(),
            value: json!(value),
            hlc: id.into(),
            wall_ms: 1,
        }
    }

    #[test]
    fn later_hlc_wins_and_order_does_not_matter() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("index.sqlite");
        let low = "0000000000000001.00000000.aaa";
        let high = "0000000000000002.00000000.zzz";
        let mut a = Index::create(&path).unwrap();
        a.rebuild(&[ev(low, "first"), ev(high, "second")]).unwrap();
        let forward = a.current_fields().unwrap();

        let mut b = Index::create(&path).unwrap();
        b.rebuild(&[ev(high, "second"), ev(low, "first")]).unwrap();
        let backward = b.current_fields().unwrap();
        assert_eq!(forward, backward);
        assert_eq!(forward[0].value, json!("second"));
        let history = b.history("project", "p1", "name").unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].value, json!("first"));
        assert_eq!(history[1].value, json!("second"));
    }

    #[test]
    fn sqlite_text_order_matches_rust_for_hlc_keys() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("index.sqlite");
        let index = Index::create(&path).unwrap();
        let keys = vec![
            "000000000000000a.00000000.m-phone".to_string(),
            "000000000000000a.00000000.m-phone-2".to_string(),
            "000000000000000a.00000001.a".to_string(),
            "000000000000000b.00000000.b".to_string(),
            "00000000000000ff.00000000.laptop".to_string(),
        ];
        assert!(index.hlc_sort_matches(&keys).unwrap());
    }
}
