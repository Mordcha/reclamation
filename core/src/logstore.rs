use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};
use crate::hlc::HlcStamp;

/// One field edit. The change log is the record of truth: a line is never
/// rewritten or removed. Last-writer-wins reads the lines; it does not delete
/// the losers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub v: u32,
    pub id: String,
    pub device: String,
    pub entity: String,
    pub eid: String,
    pub field: String,
    pub value: Value,
    pub hlc: String,
    pub wall_ms: u64,
}

impl Event {
    pub fn stamp(&self) -> Result<HlcStamp> {
        let stamp = HlcStamp::parse(&self.hlc)?;
        if stamp.to_key() != self.id {
            return Err(Error::new(format!(
                "event {} id does not match its hlc",
                self.id
            )));
        }
        Ok(stamp)
    }
}

pub struct LogStore {
    path: PathBuf,
    file: File,
}

impl LogStore {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        repair_trailing_partial(path)?;
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(path)?;
        Ok(LogStore {
            path: path.to_path_buf(),
            file,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append one edit as a single line and flush it to disk.
    pub fn append(&mut self, event: &Event) -> Result<()> {
        self.append_many(std::slice::from_ref(event))
    }

    /// Append many edits, then flush once. A crash can drop the batch; it
    /// cannot tear a finished line into the next one because each line is
    /// complete before the flush.
    pub fn append_many(&mut self, events: &[Event]) -> Result<()> {
        let mut buf = Vec::new();
        for event in events {
            let mut line = serde_json::to_vec(event)?;
            if line.iter().any(|b| *b == b'\n') {
                return Err(Error::new("event encoded with a newline"));
            }
            line.push(b'\n');
            buf.extend_from_slice(&line);
        }
        self.file.write_all(&buf)?;
        self.file.sync_all()?;
        Ok(())
    }

    pub fn read_all(path: &Path) -> Result<Vec<Event>> {
        if !path.exists() {
            return Ok(Vec::new());
        }
        let mut raw = std::fs::read(path)?;
        if raw.is_empty() {
            return Ok(Vec::new());
        }
        // A crash can leave a half-written last line. Drop that incomplete
        // tail here; `open` truncates it on disk before the next append so it
        // cannot stick to the following line. Complete lines are kept.
        if !raw.ends_with(&[b'\n']) {
            match raw.iter().rposition(|b| *b == b'\n') {
                Some(pos) => raw.truncate(pos + 1),
                None => return Ok(Vec::new()),
            }
        }
        let text = std::str::from_utf8(&raw).map_err(|_| Error::new("change log is not utf-8"))?;
        let mut events = Vec::new();
        for (idx, line) in text.split('\n').enumerate() {
            if line.is_empty() {
                continue;
            }
            let event: Event = serde_json::from_str(line)
                .map_err(|err| Error::new(format!("change log line {}: {err}", idx + 1)))?;
            event.stamp()?;
            events.push(event);
        }
        Ok(events)
    }
}

/// Truncate a trailing partial line so the next append starts on a fresh line.
/// Only bytes after the last newline are removed.
fn repair_trailing_partial(path: &Path) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let len = file.metadata()?.len();
    if len == 0 {
        return Ok(());
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0u8; 1];
    file.read_exact(&mut last)?;
    if last[0] == b'\n' {
        return Ok(());
    }
    let data = std::fs::read(path)?;
    let new_len = match data.iter().rposition(|b| *b == b'\n') {
        Some(pos) => (pos + 1) as u64,
        None => 0,
    };
    file.set_len(new_len)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample(id: &str) -> Event {
        Event {
            v: 1,
            id: id.into(),
            device: "dev".into(),
            entity: "project".into(),
            eid: "e1".into(),
            field: "name".into(),
            value: json!("North wash"),
            hlc: id.into(),
            wall_ms: 10,
        }
    }

    #[test]
    fn roundtrip_and_partial_tail_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("changes.log");
        let mut log = LogStore::open(&path).unwrap();
        let event = sample("000000000000000a.00000000.dev");
        log.append(&event).unwrap();
        drop(log);

        // Simulate a crash mid-append.
        use std::fs::OpenOptions;
        let mut file = OpenOptions::new().append(true).open(&path).unwrap();
        file.write_all(br#"{"v":1,"id":"partial"#).unwrap();
        drop(file);

        let read = LogStore::read_all(&path).unwrap();
        assert_eq!(read.len(), 1);
        assert_eq!(read[0], event);

        let mut log = LogStore::open(&path).unwrap();
        let second = sample("000000000000000a.00000001.dev");
        log.append(&second).unwrap();
        drop(log);
        let read = LogStore::read_all(&path).unwrap();
        assert_eq!(read.len(), 2);
        assert_eq!(read[1].field, "name");
    }
}
