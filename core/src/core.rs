use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::OpenOptions as FileOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use base64::Engine;
use serde_json::{json, Value};

use crate::error::{Error, Result};
use crate::hlc::{Clock, HlcClock, MAX_SKEW_MS};
use crate::index::Index;
use crate::logstore::{Event, LogStore};
use crate::maptiles::MapTiles;
use crate::photos::{self, marked_jpeg, PhotoStore};
use crate::place::parse_coordinates;
use crate::tilecache::{image_mime, TileBytes, TileCache, TileGap, TileLook};
use crate::webdav::WebDav;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct OpenOptions {
    pub dir: PathBuf,
    pub device_id: String,
    pub clock: Arc<dyn Clock>,
    pub map_path: Option<PathBuf>,
    pub max_skew_ms: u64,
}

#[derive(Debug)]
pub struct SyncReport {
    pub uploaded_events: usize,
    pub uploaded_photos: usize,
    pub downloaded_events: usize,
    pub downloaded_photos: usize,
}

pub struct Core {
    device_id: String,
    dir: PathBuf,
    log: LogStore,
    index: Index,
    photos: PhotoStore,
    hlc: HlcClock,
    clock: Arc<dyn Clock>,
    map: Option<MapTiles>,
    tiles: TileCache,
    cursor_path: PathBuf,
    published: HashSet<String>,
    seen_batches: HashSet<String>,
    last_rebuild_ms: u128,
    max_skew_ms: u64,
}

impl Core {
    pub fn open(dir: impl AsRef<Path>, device_id: &str, clock: Arc<dyn Clock>) -> Result<Self> {
        Self::open_with(OpenOptions {
            dir: dir.as_ref().to_path_buf(),
            device_id: device_id.to_string(),
            clock,
            map_path: None,
            max_skew_ms: MAX_SKEW_MS,
        })
    }

    pub fn open_with(opts: OpenOptions) -> Result<Self> {
        validate_device_id(&opts.device_id)?;
        std::fs::create_dir_all(&opts.dir)?;
        remember_device_id(&opts.dir, &opts.device_id)?;

        let log_path = opts.dir.join("changes.log");
        let log = LogStore::open(&log_path)?;
        let events = LogStore::read_all(&log_path)?;
        let db_path = opts.dir.join("index.sqlite");
        let started = Instant::now();
        let mut index = Index::create(&db_path)?;
        index.rebuild(&events)?;
        let last_rebuild_ms = started.elapsed().as_millis();

        let mut hlc = HlcClock::new(opts.device_id.clone(), opts.clock.clone(), opts.max_skew_ms);
        reseed_hlc(&mut hlc, &opts.device_id, &events);

        let photos = PhotoStore::open(&opts.dir.join("photos"))?;
        let map_path = opts.map_path.clone().or_else(|| {
            let candidate = opts.dir.join("map.mbtiles");
            candidate.is_file().then_some(candidate)
        });
        let map = match map_path {
            Some(path) => Some(MapTiles::open(&path)?),
            None => None,
        };
        let tiles = TileCache::open(opts.dir.join("map-tiles"))?;
        let cursor_path = opts.dir.join("sync-cursors.txt");
        let (published, seen_batches) = load_cursors(&cursor_path)?;

        Ok(Core {
            device_id: opts.device_id,
            dir: opts.dir,
            log,
            index,
            photos,
            hlc,
            clock: opts.clock,
            map,
            tiles,
            cursor_path,
            published,
            seen_batches,
            last_rebuild_ms,
            max_skew_ms: opts.max_skew_ms,
        })
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }

    pub fn photos_dir(&self) -> &Path {
        self.photos.dir()
    }

    pub fn data_dir(&self) -> &Path {
        &self.dir
    }

    pub fn last_rebuild_ms(&self) -> u128 {
        self.last_rebuild_ms
    }

    pub fn rebuild_index(&mut self) -> Result<u128> {
        let events = LogStore::read_all(self.log.path())?;
        let db_path = self.dir.join("index.sqlite");
        let closed = std::mem::replace(&mut self.index, Index::empty_memory()?);
        drop(closed);
        let _ = std::fs::remove_file(&db_path);
        self.index = Index::create(&db_path)?;
        let started = Instant::now();
        self.index.rebuild(&events)?;
        let ms = started.elapsed().as_millis();
        self.last_rebuild_ms = ms;
        reseed_hlc(&mut self.hlc, &self.device_id, &events);
        Ok(ms)
    }

    pub fn create(
        &mut self,
        entity: &str,
        eid: Option<String>,
        fields: serde_json::Map<String, Value>,
    ) -> Result<String> {
        let eid = match eid {
            Some(eid) => {
                validate_eid(&eid)?;
                eid
            }
            None => self.alloc_eid(),
        };
        for (field, value) in fields {
            self.set_field(entity, &eid, &field, value)?;
        }
        Ok(eid)
    }

    pub fn set_field(
        &mut self,
        entity: &str,
        eid: &str,
        field: &str,
        value: Value,
    ) -> Result<Event> {
        validate_entity(entity)?;
        validate_eid(eid)?;
        validate_field(entity, field, &value)?;
        let wall_ms = self.clock.now_ms();
        let stamp = self.hlc.tick();
        let event = Event {
            v: 1,
            id: stamp.to_key(),
            device: self.device_id.clone(),
            entity: entity.to_string(),
            eid: eid.to_string(),
            field: field.to_string(),
            value,
            hlc: stamp.to_key(),
            wall_ms,
        };
        self.log.append(&event)?;
        self.index.apply(&event)?;
        Ok(event)
    }

    pub fn save_photo(
        &mut self,
        project_eid: &str,
        jpeg: &[u8],
        caption: Option<String>,
        taken_ms: Option<u64>,
    ) -> Result<StoredPhotoRef> {
        self.save_photo_tz(project_eid, jpeg, caption, taken_ms, 0)
    }

    /// `tz_offset_min` is minutes east of UTC. The camera's clock is read in
    /// that zone so the date on screen matches the day the photo was taken.
    pub fn save_photo_tz(
        &mut self,
        project_eid: &str,
        jpeg: &[u8],
        caption: Option<String>,
        taken_ms: Option<u64>,
        tz_offset_min: i32,
    ) -> Result<StoredPhotoRef> {
        validate_eid(project_eid)?;
        let meta = photos::jpeg_meta(jpeg);
        let stored = self.photos.save_jpeg(jpeg)?;
        let eid = self.alloc_eid();
        let taken = taken_ms
            .or_else(|| {
                meta.taken.map(|(y, m, d, hh, mm, ss)| {
                    crate::view::civil_to_unix_ms(y, m, d, hh, mm, ss, tz_offset_min)
                })
            })
            .unwrap_or_else(|| self.clock.now_ms());
        self.set_field("photo", &eid, "project_id", json!(project_eid))?;
        self.set_field("photo", &eid, "sha256", json!(stored.sha256))?;
        self.set_field("photo", &eid, "caption", json!(caption.unwrap_or_default()))?;
        self.set_field("photo", &eid, "taken_ms", json!(taken))?;
        if let Some(phase) = self.field_str("project", project_eid, "phase") {
            if !phase.is_empty() {
                self.set_field("photo", &eid, "phase", json!(phase))?;
            }
        }
        if let (Some(lat), Some(lon)) = (meta.lat, meta.lon) {
            self.set_field("photo", &eid, "lat", json!(lat))?;
            self.set_field("photo", &eid, "lon", json!(lon))?;
            if self.field_str("project", project_eid, "lat").is_none() {
                self.set_field("project", project_eid, "lat", json!(lat))?;
                self.set_field("project", project_eid, "lon", json!(lon))?;
            }
        }
        if self
            .field_str("project", project_eid, "hero_sha256")
            .is_none()
        {
            self.set_field("project", project_eid, "hero_sha256", json!(stored.sha256))?;
        }
        Ok(StoredPhotoRef {
            eid,
            sha256: stored.sha256,
            bytes: stored.bytes,
        })
    }

    fn field_str(&self, entity: &str, eid: &str, field: &str) -> Option<String> {
        let rows = self.index.current_fields().ok()?;
        for row in rows {
            if row.entity == entity && row.eid == eid && row.field == field {
                return match row.value {
                    Value::String(text) if !text.is_empty() => Some(text),
                    Value::Number(n) => Some(n.to_string()),
                    _ => None,
                };
            }
        }
        None
    }

    pub fn screen(&self, now_ms: u64, tz_offset_min: i32) -> Result<Value> {
        let fields = self.index.current_fields()?;
        let bytes = self.photos.stored_bytes()?;
        let mut screen =
            crate::view::build_screen(&fields, &self.index, now_ms, tz_offset_min, VERSION, bytes)?;
        crate::schedule::merge_into(&mut screen, &fields, now_ms, tz_offset_min);
        Ok(screen)
    }

    /// Timeline fixture. Log lines are flushed once so five hundred photos do
    /// not mean two thousand disk syncs. This is spike scaffolding.
    fn seed_timeline(&mut self, params: &Value) -> Result<Value> {
        let count = req_u32(params, "count")?;
        if count > 2000 {
            return Err(Error::new("seed_timeline count is capped at 2000"));
        }
        let project = if let Some(eid) = params.get("project_eid").and_then(|v| v.as_str()) {
            validate_eid(eid)?;
            eid.to_string()
        } else {
            self.create(
                "project",
                None,
                serde_json::Map::from_iter([
                    ("name".to_string(), json!("Project name")),
                    ("phase".to_string(), json!("Getting approvals")),
                    ("site".to_string(), json!("Site 1")),
                ]),
            )?
        };
        let started = Instant::now();
        let mut staged = Vec::with_capacity(count as usize * 4);
        let mut shas = Vec::with_capacity(count as usize);
        for i in 0..count {
            let jpeg = marked_jpeg(48, 36, [(i * 17) as u8, (i * 31) as u8, (i * 53) as u8], i)?;
            let stored = self.photos.save_jpeg(&jpeg)?;
            let eid = self.alloc_eid();
            let taken = 1_700_000_000_000 + u64::from(i);
            self.stage(&mut staged, "photo", &eid, "project_id", json!(project))?;
            self.stage(
                &mut staged,
                "photo",
                &eid,
                "sha256",
                json!(stored.sha256.clone()),
            )?;
            self.stage(
                &mut staged,
                "photo",
                &eid,
                "caption",
                json!(format!("Frame {i}")),
            )?;
            self.stage(&mut staged, "photo", &eid, "taken_ms", json!(taken))?;
            shas.push(stored.sha256);
        }
        self.log.append_many(&staged)?;
        for event in &staged {
            self.index.apply(event)?;
        }
        Ok(json!({
            "project_eid": project,
            "count": shas.len(),
            "ms": started.elapsed().as_millis() as u64,
            "shas": shas,
        }))
    }

    fn stage(
        &mut self,
        out: &mut Vec<Event>,
        entity: &str,
        eid: &str,
        field: &str,
        value: Value,
    ) -> Result<()> {
        validate_entity(entity)?;
        validate_eid(eid)?;
        validate_field(entity, field, &value)?;
        let wall_ms = self.clock.now_ms();
        let stamp = self.hlc.tick();
        out.push(Event {
            v: 1,
            id: stamp.to_key(),
            device: self.device_id.clone(),
            entity: entity.to_string(),
            eid: eid.to_string(),
            field: field.to_string(),
            value,
            hlc: stamp.to_key(),
            wall_ms,
        });
        Ok(())
    }

    pub fn read_thumb(&self, sha256: &str) -> Result<Vec<u8>> {
        self.photos.read_thumb(sha256)
    }

    pub fn read_photo(&self, sha256: &str) -> Result<Vec<u8>> {
        self.photos.read(sha256)
    }

    pub fn tile_bytes(&self, z: u32, x: u32, y: u32) -> Result<Option<Vec<u8>>> {
        match self.lookup_tile(z, x, y)? {
            TileLook::Image(img) => Ok(Some(img.bytes)),
            TileLook::Gap(TileGap::Offline | TileGap::Unavailable) => Ok(None),
        }
    }

    /// Cache folder first, then a bundled MBTiles file, then USGS.
    /// A tile that was shown is written under `map-tiles/` so the next
    /// open works with no network.
    fn lookup_tile(&self, z: u32, x: u32, y: u32) -> Result<TileLook> {
        if let Some(hit) = self.tiles.read(z, x, y)? {
            return Ok(TileLook::Image(hit));
        }
        if let Some(map) = &self.map {
            if let Some(bytes) = map.get_xyz(z, x, y)? {
                if let Some(mime) = image_mime(&bytes) {
                    let _ = self.tiles.store(z, x, y, &bytes);
                    return Ok(TileLook::Image(TileBytes { bytes, mime }));
                }
            }
        }
        self.tiles.download(z, x, y)
    }

    pub fn export_events(&self) -> Result<Vec<Event>> {
        LogStore::read_all(self.log.path())
    }

    pub fn field_history(&self, entity: &str, eid: &str, field: &str) -> Result<Vec<Event>> {
        self.index.history(entity, eid, field)
    }

    pub fn event_ids(&self) -> Result<BTreeSet<String>> {
        Ok(self.export_events()?.into_iter().map(|e| e.id).collect())
    }

    pub fn current_map(&self) -> Result<BTreeMap<String, Value>> {
        let mut map = BTreeMap::new();
        for row in self.index.current_fields()? {
            map.insert(
                format!("{}|{}|{}", row.entity, row.eid, row.field),
                row.value,
            );
        }
        Ok(map)
    }

    pub fn merge_events(&mut self, events: &[Event]) -> Result<usize> {
        let mut added = 0;
        for event in events {
            let stamp = event.stamp()?;
            if self.index.has_event(&event.id)? {
                continue;
            }
            self.log.append(event)?;
            self.index.apply(event)?;
            if event.device == self.device_id {
                self.hlc.observe_own(&stamp);
            } else {
                self.hlc.observe_remote(&stamp);
            }
            added += 1;
        }
        Ok(added)
    }

    pub fn sync_with(&mut self, base_url: &str) -> Result<SyncReport> {
        let dav = WebDav::connect(base_url)?;
        let dev = self.device_id.clone();
        for path in [
            "devices".to_string(),
            format!("devices/{dev}"),
            format!("devices/{dev}/batches"),
            format!("devices/{dev}/photos"),
        ] {
            dav.mkcol(&path)?;
        }

        let pending: Vec<Event> = self
            .export_events()?
            .into_iter()
            .filter(|event| event.device == self.device_id && !self.published.contains(&event.id))
            .collect();
        let uploaded_events = pending.len();
        if !pending.is_empty() {
            let name = batch_name(&pending);
            let mut body = Vec::new();
            for event in &pending {
                serde_json::to_writer(&mut body, event)?;
                body.push(b'\n');
            }
            dav.put(
                &format!("devices/{dev}/batches/{name}"),
                &body,
                "text/plain",
            )?;
            for event in &pending {
                self.mark_published(&event.id)?;
            }
        }

        let mut uploaded_photos = 0;
        for sha in self.own_photo_shas()? {
            let path = format!("devices/{dev}/photos/{sha}.jpg");
            if dav.exists(&path)? {
                continue;
            }
            let bytes = self.photos.read(&sha)?;
            dav.put(&path, &bytes, "image/jpeg")?;
            uploaded_photos += 1;
        }

        let mut downloaded_events = 0;
        let mut downloaded_photos = 0;
        let device_dirs = dav.list("devices")?;
        for entry in device_dirs {
            if !entry.is_dir {
                continue;
            }
            let Some(other) = last_segment(&entry.path) else {
                continue;
            };
            if !is_device_id(&other) {
                continue;
            }
            let batches = match dav.list(&format!("devices/{other}/batches")) {
                Ok(list) => list,
                Err(_) => Vec::new(),
            };
            for batch in batches {
                if batch.is_dir || self.seen_batches.contains(&batch.path) {
                    continue;
                }
                let bytes = dav.get(&batch.path)?;
                let events = parse_batch(&bytes)?;
                downloaded_events += self.merge_events(&events)?;
                self.mark_seen(&batch.path)?;
            }
            let photos = match dav.list(&format!("devices/{other}/photos")) {
                Ok(list) => list,
                Err(_) => Vec::new(),
            };
            for photo in photos {
                if photo.is_dir {
                    continue;
                }
                let Some(sha) = sha_from_path(&photo.path) else {
                    continue;
                };
                if self.photos.has(&sha) {
                    continue;
                }
                let bytes = dav.get(&photo.path)?;
                let got = photos::sha256_hex(&bytes);
                if got != sha {
                    return Err(Error::new(format!(
                        "downloaded photo {sha} but bytes hash to {got}"
                    )));
                }
                self.photos.save_jpeg(&bytes)?;
                downloaded_photos += 1;
            }
        }

        Ok(SyncReport {
            uploaded_events,
            uploaded_photos,
            downloaded_events,
            downloaded_photos,
        })
    }

    pub fn handle_json(&mut self, raw: &str) -> String {
        let parsed = serde_json::from_str::<Value>(raw);
        let id = parsed
            .as_ref()
            .ok()
            .and_then(|v| v.get("id").cloned())
            .unwrap_or(Value::Null);
        let result = parsed.and_then(|req| {
            let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
            let params = req.get("params").cloned().unwrap_or(Value::Null);
            self.dispatch(method, &params)
                .map_err(|err| serde_json::Error::io(std::io::Error::other(err.to_string())))
        });
        match result {
            Ok(value) => json!({"id": id, "ok": true, "result": value}).to_string(),
            Err(err) => json!({"id": id, "ok": false, "error": err.to_string()}).to_string(),
        }
    }

    fn dispatch(&mut self, method: &str, params: &Value) -> Result<Value> {
        match method {
            "ping" => Ok(json!({
                "version": VERSION,
                "device_id": self.device_id,
                "events": self.index.event_count()?,
                "rebuild_ms": self.last_rebuild_ms as u64,
                "max_skew_ms": self.max_skew_ms,
            })),
            "parse_place" => {
                let text = req_str(params, "text")?;
                match parse_coordinates(text) {
                    Some((lat, lon)) => Ok(json!({"kind": "coordinates", "lat": lat, "lon": lon})),
                    None => Ok(json!({"kind": "address"})),
                }
            }
            "create" => {
                let entity = req_str(params, "entity")?;
                let eid = params
                    .get("eid")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let fields = params
                    .get("fields")
                    .and_then(|v| v.as_object())
                    .cloned()
                    .unwrap_or_default();
                let eid = self.create(entity, eid, fields)?;
                Ok(json!({"eid": eid}))
            }
            "set_field" => {
                let event = self.set_field(
                    req_str(params, "entity")?,
                    req_str(params, "eid")?,
                    req_str(params, "field")?,
                    params.get("value").cloned().unwrap_or(Value::Null),
                )?;
                Ok(json!({"id": event.id, "hlc": event.hlc}))
            }
            "snapshot" => self.snapshot(),
            "history" => {
                let events = self.index.history(
                    req_str(params, "entity")?,
                    req_str(params, "eid")?,
                    req_str(params, "field")?,
                )?;
                Ok(json!(events
                    .into_iter()
                    .map(|event| json!({
                        "id": event.id,
                        "device": event.device,
                        "value": event.value,
                        "hlc": event.hlc,
                        "wall_ms": event.wall_ms,
                    }))
                    .collect::<Vec<_>>()))
            }
            "save_photo" => {
                let b64 = req_str(params, "jpeg_b64")?;
                let jpeg = base64::engine::general_purpose::STANDARD
                    .decode(b64)
                    .map_err(|err| Error::new(format!("bad base64: {err}")))?;
                let caption = params
                    .get("caption")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let taken_ms = params.get("taken_ms").and_then(|v| v.as_u64());
                let tz = params
                    .get("tz_offset_min")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let saved = self.save_photo_tz(
                    req_str(params, "project_eid")?,
                    &jpeg,
                    caption,
                    taken_ms,
                    tz as i32,
                )?;
                Ok(json!({"eid": saved.eid, "sha256": saved.sha256, "bytes": saved.bytes}))
            }
            "screen" => {
                let now = params
                    .get("now_ms")
                    .and_then(|v| v.as_u64())
                    .unwrap_or_else(|| self.clock.now_ms());
                let tz = params
                    .get("tz_offset_min")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                self.screen(now, tz as i32)
            }
            "tile" => {
                let z = req_u32(params, "z")?;
                let x = req_u32(params, "x")?;
                let y = req_u32(params, "y")?;
                match self.lookup_tile(z, x, y)? {
                    TileLook::Image(img) => Ok(json!({
                        "b64": base64::engine::general_purpose::STANDARD.encode(img.bytes),
                        "mime": img.mime,
                    })),
                    TileLook::Gap(TileGap::Offline) => {
                        Ok(json!({"b64": Value::Null, "reason": "offline"}))
                    }
                    TileLook::Gap(TileGap::Unavailable) => {
                        Ok(json!({"b64": Value::Null, "reason": "missing"}))
                    }
                }
            }
            "sync" => {
                let report = self.sync_with(req_str(params, "base_url")?)?;
                Ok(json!({
                    "uploaded_events": report.uploaded_events,
                    "uploaded_photos": report.uploaded_photos,
                    "downloaded_events": report.downloaded_events,
                    "downloaded_photos": report.downloaded_photos,
                }))
            }
            "migrate_pairs" => {
                let migrated = self.migrate_photo_pairs()?;
                Ok(json!({"migrated": migrated}))
            }
            "seed_timeline" => self.seed_timeline(params),
            "add_person" => self.add_person(params),
            "edit_person" => self.edit_person(params),
            "archive_person" => self.archive_person(params),
            "list_people" => self.list_people(params),
            "add_equipment" => self.add_equipment(params),
            "edit_equipment" => self.edit_equipment(params),
            "archive_equipment" => self.archive_equipment(params),
            "list_equipment" => self.list_equipment(params),
            "add_booking" => self.add_booking(params),
            "edit_booking" => self.edit_booking(params),
            "remove_booking" => self.remove_booking(params),
            "list_bookings" => self.list_bookings(params),
            "check_overlap" => self.check_overlap(params),
            "seed_sample" => self.seed_sample(params),
            "ops_projection" => self.ops_projection(),
            "write_report" => {
                let path = self.dir.join("spike-report.json");
                std::fs::write(&path, serde_json::to_vec_pretty(params)?)?;
                Ok(json!({"path": path.display().to_string()}))
            }
            "list_thumbs" => {
                let project = req_str(params, "project_eid")?;
                Ok(json!(self.thumbs_for(project)?))
            }
            other => Err(Error::new(format!("unknown method '{other}'"))),
        }
    }

    fn snapshot(&self) -> Result<Value> {
        let mut grouped: BTreeMap<(String, String), BTreeMap<String, Value>> = BTreeMap::new();
        for row in self.index.current_fields()? {
            grouped
                .entry((row.entity, row.eid))
                .or_default()
                .insert(row.field, row.value);
        }
        let mut projects = Vec::new();
        let mut todos = Vec::new();
        let mut photos = Vec::new();
        let mut notes = Vec::new();
        let mut approvals = Vec::new();
        let mut people = Vec::new();
        let mut equipment = Vec::new();
        let mut bookings = Vec::new();
        let mut pairs = Vec::new();
        for ((entity, eid), fields) in grouped {
            if fields.get("_deleted").and_then(|v| v.as_bool()) == Some(true) {
                continue;
            }
            let mut obj = serde_json::Map::new();
            obj.insert("eid".into(), json!(eid));
            for (k, v) in fields {
                if k != "_deleted" {
                    obj.insert(k, v);
                }
            }
            match entity.as_str() {
                "project" => projects.push(Value::Object(obj)),
                "todo" => todos.push(Value::Object(obj)),
                "photo" => photos.push(Value::Object(obj)),
                "note" => notes.push(Value::Object(obj)),
                "approval" => approvals.push(Value::Object(obj)),
                "person" => people.push(Value::Object(obj)),
                "equipment" => equipment.push(Value::Object(obj)),
                "booking" => bookings.push(Value::Object(obj)),
                "pair" => pairs.push(Value::Object(obj)),
                _ => {}
            }
        }
        Ok(json!({
            "device_id": self.device_id,
            "projects": projects,
            "todos": todos,
            "photos": photos,
            "notes": notes,
            "approvals": approvals,
            "people": people,
            "equipment": equipment,
            "bookings": bookings,
            "pairs": pairs,
            "events": self.index.event_count()?,
        }))
    }

    /// Write the old single comparison (earliest and latest photo) as the
    /// first stored pair, once. Later photos do not move that pair. A removed
    /// pair is a deleted record, so this does not put it back.
    pub fn migrate_photo_pairs(&mut self) -> Result<usize> {
        let fields = self.index.current_fields()?;
        let mut grouped: BTreeMap<(String, String), BTreeMap<String, Value>> = BTreeMap::new();
        for row in fields {
            grouped
                .entry((row.entity, row.eid))
                .or_default()
                .insert(row.field, row.value);
        }
        let mut projects = Vec::new();
        let mut photos: BTreeMap<String, Vec<(String, u64)>> = BTreeMap::new();
        let mut already = BTreeSet::new();
        for ((entity, eid), fields) in grouped {
            let deleted = fields.get("_deleted").and_then(|v| v.as_bool()) == Some(true);
            match entity.as_str() {
                "project" if !deleted => projects.push(eid),
                "photo" if !deleted => {
                    let Some(project) = fields.get("project_id").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    if project.is_empty() {
                        continue;
                    }
                    let taken = fields.get("taken_ms").and_then(|v| v.as_u64()).unwrap_or(0);
                    photos
                        .entry(project.to_string())
                        .or_default()
                        .push((eid, taken));
                }
                "pair" => {
                    if let Some(project) = fields.get("project_id").and_then(|v| v.as_str()) {
                        if !project.is_empty() {
                            already.insert(project.to_string());
                        }
                    }
                }
                _ => {}
            }
        }
        projects.sort();
        let mut made = 0;
        for project in projects {
            if already.contains(&project) {
                continue;
            }
            let Some(list) = photos.get_mut(&project) else {
                continue;
            };
            list.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
            if list.len() < 2 || list.first().map(|p| &p.0) == list.last().map(|p| &p.0) {
                continue;
            }
            let before_eid = list[0].0.clone();
            let after_eid = list.last().map(|p| p.0.clone()).unwrap_or_default();
            let created_ms = list[0].1;
            self.create(
                "pair",
                None,
                serde_json::Map::from_iter([
                    ("project_id".into(), json!(project)),
                    ("label".into(), json!("")),
                    ("before_eid".into(), json!(before_eid)),
                    ("after_eid".into(), json!(after_eid)),
                    ("created_ms".into(), json!(created_ms)),
                ]),
            )?;
            made += 1;
        }
        Ok(made)
    }

    fn thumbs_for(&self, project_eid: &str) -> Result<Vec<Value>> {
        let mut grouped: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
        for row in self.index.current_fields()? {
            if row.entity == "photo" {
                grouped
                    .entry(row.eid)
                    .or_default()
                    .insert(row.field, row.value);
            }
        }
        let mut out = Vec::new();
        for (eid, fields) in grouped {
            if fields.get("project_id").and_then(|v| v.as_str()) != Some(project_eid) {
                continue;
            }
            if fields.get("_deleted").and_then(|v| v.as_bool()) == Some(true) {
                continue;
            }
            out.push(json!({
                "eid": eid,
                "sha256": fields.get("sha256").cloned().unwrap_or(Value::Null),
                "caption": fields.get("caption").cloned().unwrap_or(Value::Null),
                "taken_ms": fields.get("taken_ms").cloned().unwrap_or(Value::Null),
            }));
        }
        out.sort_by(|a, b| {
            let ta = a.get("taken_ms").and_then(|v| v.as_u64()).unwrap_or(0);
            let tb = b.get("taken_ms").and_then(|v| v.as_u64()).unwrap_or(0);
            let ea = a.get("eid").and_then(|v| v.as_str()).unwrap_or("");
            let eb = b.get("eid").and_then(|v| v.as_str()).unwrap_or("");
            ta.cmp(&tb).then(ea.cmp(eb))
        });
        Ok(out)
    }

    fn own_photo_shas(&self) -> Result<Vec<String>> {
        let mut shas = Vec::new();
        for event in self.export_events()? {
            if event.device == self.device_id && event.entity == "photo" && event.field == "sha256"
            {
                if let Some(sha) = event.value.as_str() {
                    if self.photos.has(sha) {
                        shas.push(sha.to_string());
                    }
                }
            }
        }
        shas.sort();
        shas.dedup();
        Ok(shas)
    }

    pub fn ops_projection(&self) -> Result<Value> {
        self.index.ops_projection()
    }

    pub fn list_people(&self, params: &Value) -> Result<Value> {
        Ok(self
            .ops_bundle(params)?
            .get("people")
            .cloned()
            .unwrap_or(json!([])))
    }

    pub fn list_equipment(&self, params: &Value) -> Result<Value> {
        Ok(self
            .ops_bundle(params)?
            .get("equipment")
            .cloned()
            .unwrap_or(json!([])))
    }

    pub fn list_bookings(&self, params: &Value) -> Result<Value> {
        Ok(self
            .ops_bundle(params)?
            .get("bookings")
            .cloned()
            .unwrap_or(json!([])))
    }

    pub fn check_overlap(&self, params: &Value) -> Result<Value> {
        let start = text_param(params, "start_date", 10)?;
        let end = text_param(params, "end_date", 10)?;
        if crate::schedule::parse_iso_date(&start).is_none() {
            return Err(Error::new("Choose a start date."));
        }
        if crate::schedule::parse_iso_date(&end).is_none() {
            return Err(Error::new("Choose an end date."));
        }
        if start > end {
            return Err(Error::new("The end date is before the start date."));
        }
        let ignore = params
            .get("ignore_id")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let conflicts = crate::schedule::preview_conflicts(
            &self.index.current_fields()?,
            ignore,
            &text_param(params, "person_id", 120)?,
            &text_param(params, "equipment_id", 120)?,
            &start,
            &end,
        );
        Ok(json!({"overlap": !conflicts.is_empty(), "conflicts": conflicts}))
    }

    pub fn add_person(&mut self, params: &Value) -> Result<Value> {
        let name = required_label(params, "name", "Type a name.")?;
        let id = self.create(
            "person",
            None,
            serde_json::Map::from_iter([
                ("name".into(), json!(name)),
                ("role".into(), json!(text_param(params, "role", 200)?)),
                ("phone".into(), json!(text_param(params, "phone", 200)?)),
                (
                    "home_base".into(),
                    json!(text_param(params, "home_base", 200)?),
                ),
                ("notes".into(), json!(text_param(params, "notes", 4000)?)),
                ("archived".into(), json!(false)),
            ]),
        )?;
        Ok(json!({"id": id}))
    }

    pub fn edit_person(&mut self, params: &Value) -> Result<Value> {
        let id = req_str(params, "id")?.to_string();
        self.record_fields("person", &id)?;
        if params.get("name").is_some() {
            let name = required_label(params, "name", "Type a name.")?;
            self.set_field("person", &id, "name", json!(name))?;
        }
        for key in ["role", "phone", "home_base", "notes"] {
            if params.get(key).is_some() {
                let max = if key == "notes" { 4000 } else { 200 };
                self.set_field("person", &id, key, json!(text_param(params, key, max)?))?;
            }
        }
        Ok(json!({"id": id}))
    }

    pub fn archive_person(&mut self, params: &Value) -> Result<Value> {
        let id = req_str(params, "id")?.to_string();
        self.record_fields("person", &id)?;
        let archived = params
            .get("archived")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        self.set_field("person", &id, "archived", json!(archived))?;
        Ok(json!({"id": id, "archived": archived}))
    }

    pub fn add_equipment(&mut self, params: &Value) -> Result<Value> {
        let name = required_label(params, "name", "Type a name.")?;
        let in_shop = bool_param(params, "in_shop")?.unwrap_or(false);
        let id = self.create(
            "equipment",
            None,
            serde_json::Map::from_iter([
                ("name".into(), json!(name)),
                ("unit_id".into(), json!(text_param(params, "unit_id", 200)?)),
                (
                    "equipment_type".into(),
                    json!(text_param(params, "equipment_type", 200)?),
                ),
                (
                    "home_base".into(),
                    json!(text_param(params, "home_base", 200)?),
                ),
                ("notes".into(), json!(text_param(params, "notes", 4000)?)),
                ("in_shop".into(), json!(in_shop)),
                ("archived".into(), json!(false)),
            ]),
        )?;
        Ok(json!({"id": id}))
    }

    pub fn edit_equipment(&mut self, params: &Value) -> Result<Value> {
        let id = req_str(params, "id")?.to_string();
        self.record_fields("equipment", &id)?;
        if params.get("name").is_some() {
            let name = required_label(params, "name", "Type a name.")?;
            self.set_field("equipment", &id, "name", json!(name))?;
        }
        for key in ["unit_id", "equipment_type", "home_base", "notes"] {
            if params.get(key).is_some() {
                let max = if key == "notes" { 4000 } else { 200 };
                self.set_field("equipment", &id, key, json!(text_param(params, key, max)?))?;
            }
        }
        if let Some(in_shop) = bool_param(params, "in_shop")? {
            self.set_field("equipment", &id, "in_shop", json!(in_shop))?;
        }
        Ok(json!({"id": id}))
    }

    pub fn archive_equipment(&mut self, params: &Value) -> Result<Value> {
        let id = req_str(params, "id")?.to_string();
        self.record_fields("equipment", &id)?;
        let archived = params
            .get("archived")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        self.set_field("equipment", &id, "archived", json!(archived))?;
        Ok(json!({"id": id, "archived": archived}))
    }

    pub fn add_booking(&mut self, params: &Value) -> Result<Value> {
        let values = self.booking_values(params, None)?;
        let id = self.create("booking", None, values)?;
        self.record_schedule(&id, "Booked")?;
        Ok(json!({"id": id}))
    }

    pub fn edit_booking(&mut self, params: &Value) -> Result<Value> {
        let id = req_str(params, "id")?.to_string();
        let existing = self.record_fields("booking", &id)?;
        if existing.get("removed").and_then(|v| v.as_bool()) == Some(true) {
            return Err(Error::new("That booking was removed."));
        }
        let merged = self.booking_values(params, Some(&existing))?;
        for (key, value) in &merged {
            if key == "removed" {
                continue;
            }
            if existing.get(key) != Some(value) {
                self.set_field("booking", &id, key, value.clone())?;
            }
        }
        self.record_schedule(&id, "Updated booking for")?;
        Ok(json!({"id": id}))
    }

    pub fn remove_booking(&mut self, params: &Value) -> Result<Value> {
        let id = req_str(params, "id")?.to_string();
        let existing = self.record_fields("booking", &id)?;
        if existing.get("removed").and_then(|v| v.as_bool()) != Some(true) {
            self.set_field("booking", &id, "removed", json!(true))?;
            self.record_schedule(&id, "Removed booking for")?;
        }
        Ok(json!({"id": id}))
    }

    /// Sample Wyoming crew, machines, and bookings. Skips the write when any
    /// person, machine, or active booking is already stored. Existing projects
    /// keep their names and phases.
    pub fn seed_sample(&mut self, params: &Value) -> Result<Value> {
        let (now, tz) = self.ops_now(params);
        let fields = self.index.current_fields()?;
        if live_entity_exists(&fields, "person")
            || live_entity_exists(&fields, "equipment")
            || active_booking_exists(&fields)
        {
            return Ok(json!({"seeded": false}));
        }
        let mut projects = live_projects(&fields);
        if projects.is_empty() {
            let south = self.create(
                "project",
                None,
                serde_json::Map::from_iter([
                    ("name".into(), json!("Sample · South ridge pad")),
                    ("site".into(), json!("Carbon County, Wyoming")),
                    ("phase".into(), json!("Running")),
                    ("created_ms".into(), json!(now)),
                ]),
            )?;
            let wind = self.create(
                "project",
                None,
                serde_json::Map::from_iter([
                    ("name".into(), json!("Sample · Wind River borrow")),
                    ("site".into(), json!("Fremont County, Wyoming")),
                    ("phase".into(), json!("Early cleanup")),
                    ("created_ms".into(), json!(now)),
                ]),
            )?;
            projects.push(SampleProject {
                id: south,
                name: "Sample · South ridge pad".into(),
                site: "Carbon County, Wyoming".into(),
            });
            projects.push(SampleProject {
                id: wind,
                name: "Sample · Wind River borrow".into(),
                site: "Fremont County, Wyoming".into(),
            });
        }
        let first = projects[0].clone();
        let second = projects.get(1).cloned().unwrap_or_else(|| first.clone());
        let mara = id_of(self.add_person(&json!({
            "name": "Sample · Mara Ellis",
            "role": "Operator",
            "phone": "307-555-0142",
            "home_base": "Rawlins yard",
            "notes": "Sample crew. Runs the dozer on the Carbon County pad.",
        }))?)?;
        let ben = id_of(self.add_person(&json!({
            "name": "Sample · Ben Holt",
            "role": "Operator",
            "phone": "307-555-0188",
            "home_base": "Rawlins yard",
            "notes": "Sample crew. Excavator.",
        }))?)?;
        let _june = id_of(self.add_person(&json!({
            "name": "Sample · June Park",
            "role": "Foreman",
            "phone": "307-555-0160",
            "home_base": "Casper yard",
            "notes": "Sample crew. Not booked this week.",
        }))?)?;
        let dozer = id_of(self.add_equipment(&json!({
            "name": "Sample · Dozer 6",
            "unit_id": "04",
            "equipment_type": "Dozer",
            "home_base": "Rawlins yard",
            "in_shop": false,
            "notes": "Sample machine.",
        }))?)?;
        let excavator = id_of(self.add_equipment(&json!({
            "name": "Sample · Excavator 2",
            "unit_id": "11",
            "equipment_type": "Excavator",
            "home_base": "Rawlins yard",
            "in_shop": false,
            "notes": "Sample machine.",
        }))?)?;
        let _truck = id_of(self.add_equipment(&json!({
            "name": "Sample · Haul truck 7",
            "unit_id": "07",
            "equipment_type": "Truck",
            "home_base": "Casper yard",
            "in_shop": true,
            "notes": "Sample machine. In the shop.",
        }))?)?;
        let today = crate::schedule::iso_from_unix(now, tz);
        let day =
            |offset: i64| crate::schedule::add_iso_days(&today, offset).unwrap_or(today.clone());
        self.add_booking(&json!({
            "project_id": first.id,
            "site_location": first.site,
            "person_id": mara,
            "equipment_id": excavator,
            "start_date": day(-10),
            "end_date": day(-7),
            "notes": "Sample booking. Already finished.",
        }))?;
        self.add_booking(&json!({
            "project_id": first.id,
            "site_location": first.site,
            "person_id": mara,
            "equipment_id": dozer,
            "start_date": day(0),
            "end_date": day(3),
            "notes": "Sample booking. Overlaps the next one.",
        }))?;
        self.add_booking(&json!({
            "project_id": second.id,
            "site_location": second.site,
            "person_id": mara,
            "equipment_id": dozer,
            "start_date": day(2),
            "end_date": day(5),
            "notes": "Sample booking. Overlaps the dozer and Mara Ellis.",
        }))?;
        self.add_booking(&json!({
            "project_id": first.id,
            "site_location": first.site,
            "person_id": ben,
            "equipment_id": excavator,
            "start_date": day(8),
            "end_date": day(10),
            "notes": "Sample booking. Later this month.",
        }))?;
        Ok(json!({"seeded": true}))
    }

    fn ops_bundle(&self, params: &Value) -> Result<Value> {
        let (now, tz) = self.ops_now(params);
        Ok(crate::schedule::build_ops(
            &self.index.current_fields()?,
            now,
            tz,
        ))
    }

    fn ops_now(&self, params: &Value) -> (u64, i32) {
        let now = params
            .get("now_ms")
            .and_then(|v| v.as_u64())
            .unwrap_or_else(|| self.clock.now_ms());
        let tz = params
            .get("tz_offset_min")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        (now, tz as i32)
    }

    fn record_fields(&self, entity: &str, eid: &str) -> Result<BTreeMap<String, Value>> {
        let mut bag = BTreeMap::new();
        let mut seen = false;
        for row in self.index.current_fields()? {
            if row.entity == entity && row.eid == eid {
                seen = true;
                bag.insert(row.field, row.value);
            }
        }
        if !seen || bag.get("_deleted").and_then(|v| v.as_bool()) == Some(true) {
            return Err(Error::new("That record is not on the list."));
        }
        Ok(bag)
    }

    fn booking_values(
        &self,
        params: &Value,
        existing: Option<&BTreeMap<String, Value>>,
    ) -> Result<serde_json::Map<String, Value>> {
        let project_id = merged_text(params, existing, "project_id", 120)?;
        if project_id.is_empty() {
            return Err(Error::new("Choose a project."));
        }
        let start = merged_text(params, existing, "start_date", 10)?;
        let end = merged_text(params, existing, "end_date", 10)?;
        if crate::schedule::parse_iso_date(&start).is_none() {
            return Err(Error::new("Choose a start date."));
        }
        if crate::schedule::parse_iso_date(&end).is_none() {
            return Err(Error::new("Choose an end date."));
        }
        if start > end {
            return Err(Error::new("The end date is before the start date."));
        }
        let mut map = serde_json::Map::new();
        map.insert("project_id".into(), json!(project_id));
        map.insert(
            "site_location".into(),
            json!(merged_text(params, existing, "site_location", 4000)?),
        );
        map.insert(
            "person_id".into(),
            json!(merged_text(params, existing, "person_id", 120)?),
        );
        map.insert(
            "equipment_id".into(),
            json!(merged_text(params, existing, "equipment_id", 120)?),
        );
        map.insert("start_date".into(), json!(start));
        map.insert("end_date".into(), json!(end));
        map.insert(
            "notes".into(),
            json!(merged_text(params, existing, "notes", 4000)?),
        );
        map.insert("removed".into(), json!(false));
        Ok(map)
    }

    fn record_schedule(&mut self, booking_id: &str, verb: &str) -> Result<()> {
        let fields = self.index.current_fields()?;
        let Some((project_id, body)) = crate::schedule::describe_booking(&fields, booking_id, verb)
        else {
            return Ok(());
        };
        if project_id.is_empty() {
            return Ok(());
        }
        self.create(
            "note",
            None,
            serde_json::Map::from_iter([
                ("project_id".into(), json!(project_id)),
                ("title".into(), json!("Schedule")),
                ("body".into(), json!(body)),
                ("kind".into(), json!("schedule")),
                ("booking_id".into(), json!(booking_id)),
                ("created_ms".into(), json!(self.clock.now_ms())),
            ]),
        )?;
        Ok(())
    }

    fn alloc_eid(&mut self) -> String {
        format!("e-{}", self.hlc.tick().to_key())
    }

    fn mark_published(&mut self, id: &str) -> Result<()> {
        append_cursor(&self.cursor_path, &format!("p {id}"))?;
        self.published.insert(id.to_string());
        Ok(())
    }

    fn mark_seen(&mut self, path: &str) -> Result<()> {
        append_cursor(&self.cursor_path, &format!("s {path}"))?;
        self.seen_batches.insert(path.to_string());
        Ok(())
    }
}

pub struct StoredPhotoRef {
    pub eid: String,
    pub sha256: String,
    pub bytes: usize,
}

#[derive(Clone)]
struct SampleProject {
    id: String,
    name: String,
    site: String,
}

fn id_of(value: Value) -> Result<String> {
    value
        .get("id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| Error::new("missing id"))
}

fn text_param(params: &Value, key: &str, max: usize) -> Result<String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(text)) => {
            let text = text.trim();
            if text.len() > max {
                return Err(Error::new(format!("Use a shorter {key}.")));
            }
            Ok(text.to_string())
        }
        Some(_) => Err(Error::new(format!("{key} must be text"))),
    }
}

fn required_label(params: &Value, key: &str, message: &str) -> Result<String> {
    let text = text_param(params, key, 200)?;
    if text.is_empty() {
        return Err(Error::new(message));
    }
    Ok(text)
}

fn bool_param(params: &Value, key: &str) -> Result<Option<bool>> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(value)) => Ok(Some(*value)),
        Some(_) => Err(Error::new(format!("{key} must be true or false"))),
    }
}

fn bag_text(bag: &BTreeMap<String, Value>, key: &str) -> String {
    bag.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn merged_text(
    params: &Value,
    existing: Option<&BTreeMap<String, Value>>,
    key: &str,
    max: usize,
) -> Result<String> {
    if params.get(key).is_some() {
        return text_param(params, key, max);
    }
    Ok(existing.map(|bag| bag_text(bag, key)).unwrap_or_default())
}

fn live_entity_exists(fields: &[crate::index::FieldRow], entity: &str) -> bool {
    let mut ids = BTreeSet::new();
    let mut deleted = BTreeSet::new();
    for row in fields {
        if row.entity != entity {
            continue;
        }
        ids.insert(row.eid.clone());
        if row.field == "_deleted" && row.value.as_bool() == Some(true) {
            deleted.insert(row.eid.clone());
        }
    }
    ids.into_iter().any(|id| !deleted.contains(&id))
}

fn active_booking_exists(fields: &[crate::index::FieldRow]) -> bool {
    let mut removed = BTreeSet::new();
    let mut deleted = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for row in fields {
        if row.entity != "booking" {
            continue;
        }
        ids.insert(row.eid.clone());
        if row.field == "_deleted" && row.value.as_bool() == Some(true) {
            deleted.insert(row.eid.clone());
        }
        if row.field == "removed" && row.value.as_bool() == Some(true) {
            removed.insert(row.eid.clone());
        }
    }
    ids.into_iter()
        .any(|id| !deleted.contains(&id) && !removed.contains(&id))
}

fn live_projects(fields: &[crate::index::FieldRow]) -> Vec<SampleProject> {
    let mut grouped: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
    for row in fields {
        if row.entity == "project" {
            grouped
                .entry(row.eid.clone())
                .or_default()
                .insert(row.field.clone(), row.value.clone());
        }
    }
    let mut projects: Vec<SampleProject> = grouped
        .into_iter()
        .filter(|(_, bag)| bag.get("_deleted").and_then(|v| v.as_bool()) != Some(true))
        .map(|(id, bag)| SampleProject {
            id,
            name: bag_text(&bag, "name"),
            site: bag_text(&bag, "site"),
        })
        .collect();
    projects.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
    projects
}

fn reseed_hlc(hlc: &mut HlcClock, device_id: &str, events: &[Event]) {
    for event in events {
        let Ok(stamp) = event.stamp() else {
            continue;
        };
        if event.device == device_id {
            hlc.observe_own(&stamp);
        } else {
            hlc.observe_remote(&stamp);
        }
    }
}

fn remember_device_id(dir: &Path, device_id: &str) -> Result<()> {
    let path = dir.join("device-id.txt");
    if path.exists() {
        let existing = std::fs::read_to_string(&path)?;
        let existing = existing.trim();
        if existing != device_id {
            return Err(Error::new(format!(
                "data dir belongs to '{existing}', not '{device_id}'"
            )));
        }
    } else {
        std::fs::write(&path, format!("{device_id}\n"))?;
    }
    Ok(())
}

fn load_cursors(path: &Path) -> Result<(HashSet<String>, HashSet<String>)> {
    let mut published = HashSet::new();
    let mut seen = HashSet::new();
    if !path.exists() {
        return Ok((published, seen));
    }
    let text = std::fs::read_to_string(path)?;
    for line in text.lines() {
        if let Some(id) = line.strip_prefix("p ") {
            published.insert(id.to_string());
        } else if let Some(batch) = line.strip_prefix("s ") {
            seen.insert(batch.to_string());
        }
    }
    Ok((published, seen))
}

fn append_cursor(path: &Path, line: &str) -> Result<()> {
    let mut file = FileOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{line}")?;
    file.sync_all()?;
    Ok(())
}

fn batch_name(events: &[Event]) -> String {
    let first = events.first().map(|e| e.id.as_str()).unwrap_or("empty");
    let last = events.last().map(|e| e.id.as_str()).unwrap_or("empty");
    format!(
        "{}-{}-{}.log",
        sanitize_token(first),
        sanitize_token(last),
        events.len()
    )
}

fn sanitize_token(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

fn parse_batch(bytes: &[u8]) -> Result<Vec<Event>> {
    let text = std::str::from_utf8(bytes).map_err(|_| Error::new("batch is not utf-8"))?;
    let mut events = Vec::new();
    for (idx, line) in text.split('\n').enumerate() {
        if line.is_empty() {
            continue;
        }
        let event: Event = serde_json::from_str(line)
            .map_err(|err| Error::new(format!("batch line {}: {err}", idx + 1)))?;
        event.stamp()?;
        events.push(event);
    }
    Ok(events)
}

fn last_segment(path: &str) -> Option<String> {
    path.trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn sha_from_path(path: &str) -> Option<String> {
    let name = last_segment(path)?;
    let sha = name.strip_suffix(".jpg")?;
    if sha.ends_with(".thumb") {
        return None;
    }
    if sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(sha.to_ascii_lowercase())
    } else {
        None
    }
}

fn req_str<'a>(params: &'a Value, key: &str) -> Result<&'a str> {
    params
        .get(key)
        .and_then(|v| v.as_str())
        .ok_or_else(|| Error::new(format!("missing string param '{key}'")))
}

fn req_u32(params: &Value, key: &str) -> Result<u32> {
    params
        .get(key)
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| Error::new(format!("missing integer param '{key}'")))
}

fn validate_device_id(id: &str) -> Result<()> {
    if is_device_id(id) {
        Ok(())
    } else {
        Err(Error::new(
            "device id must be 1-64 chars of letters, digits, '_' or '-'",
        ))
    }
}

fn is_device_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn validate_eid(eid: &str) -> Result<()> {
    if !eid.is_empty()
        && eid.len() <= 120
        && eid
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
    {
        Ok(())
    } else {
        Err(Error::new("bad entity id"))
    }
}

fn validate_entity(entity: &str) -> Result<()> {
    if matches!(
        entity,
        "project"
            | "todo"
            | "photo"
            | "note"
            | "approval"
            | "person"
            | "pair"
            | "equipment"
            | "booking"
    ) {
        Ok(())
    } else {
        Err(Error::new(format!("unknown entity '{entity}'")))
    }
}

fn validate_field(entity: &str, field: &str, value: &Value) -> Result<()> {
    let kind = field_kind(entity, field)
        .ok_or_else(|| Error::new(format!("unknown field '{entity}.{field}'")))?;
    if value.is_null() {
        return Ok(());
    }
    match kind {
        FieldKind::Short => {
            require_str(value, 200)?;
        }
        FieldKind::Phase => {
            require_str(value, 80)?;
        }
        FieldKind::Long => {
            require_str(value, 4000)?;
        }
        FieldKind::Id => {
            require_str(value, 120)?;
        }
        FieldKind::Sha => {
            let text = require_str(value, 64)?;
            if text.len() != 64 || !text.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(Error::new("sha256 must be 64 hex characters"));
            }
        }
        FieldKind::Lat => {
            let n = require_f64(value)?;
            if !(-90.0..=90.0).contains(&n) {
                return Err(Error::new("lat out of range"));
            }
        }
        FieldKind::Lon => {
            let n = require_f64(value)?;
            if !(-180.0..=180.0).contains(&n) {
                return Err(Error::new("lon out of range"));
            }
        }
        FieldKind::Millis => {
            require_u64(value)?;
        }
        FieldKind::Flag => {
            if !value.is_boolean() {
                return Err(Error::new(format!("{field} must be true or false")));
            }
        }
        FieldKind::Date => {
            let text = require_str(value, 10)?;
            if crate::schedule::parse_iso_date(text).is_none() {
                return Err(Error::new("use a date like 2026-11-26"));
            }
        }
    }
    Ok(())
}

enum FieldKind {
    Short,
    Phase,
    Long,
    Id,
    Sha,
    Lat,
    Lon,
    Millis,
    Flag,
    Date,
}

fn field_kind(entity: &str, field: &str) -> Option<FieldKind> {
    let kind = match (entity, field) {
        (
            "project",
            "name" | "site" | "land_manager" | "bond_holder" | "bond_type" | "bond_amount"
            | "bond_posted" | "studies_done" | "acres_disturbed" | "acres_planned"
            | "topsoil_saved" | "acres_in_use" | "acres_reseeded" | "regrading_done"
            | "seed_applied" | "seasons_done" | "release_requested" | "bond_still_held",
        ) => FieldKind::Short,
        ("project", "phase") => FieldKind::Phase,
        ("project", "note" | "key_dates" | "location_text") => FieldKind::Long,
        ("project", "hero_sha256") => FieldKind::Sha,
        ("project", "lat") | ("photo", "lat") => FieldKind::Lat,
        ("project", "lon") | ("photo", "lon") => FieldKind::Lon,
        ("project", "created_ms" | "updated_ms") => FieldKind::Millis,
        ("project", "_deleted")
        | ("todo", "_deleted")
        | ("photo", "_deleted")
        | ("note", "_deleted")
        | ("approval", "_deleted")
        | ("person", "_deleted" | "archived")
        | ("equipment", "_deleted" | "archived" | "in_shop")
        | ("booking", "_deleted" | "removed")
        | ("pair", "_deleted") => FieldKind::Flag,
        ("todo", "project_id")
        | ("photo", "project_id")
        | ("note", "project_id")
        | ("approval", "project_id")
        | ("person", "project_id")
        | ("pair", "project_id")
        | ("pair", "before_eid" | "after_eid")
        | ("booking", "project_id" | "person_id" | "equipment_id")
        | ("note", "booking_id") => FieldKind::Id,
        ("todo", "title")
        | ("note", "title")
        | ("approval", "title" | "issuer" | "needed_by")
        | ("person", "role" | "name" | "phone" | "home_base")
        | ("equipment", "name" | "unit_id" | "equipment_type" | "home_base")
        | ("note", "kind")
        | ("pair", "label") => FieldKind::Short,
        ("todo", "done") => FieldKind::Flag,
        ("todo", "due_ms" | "done_ms")
        | ("photo", "taken_ms")
        | ("note", "created_ms")
        | ("pair", "created_ms") => FieldKind::Millis,
        ("photo", "sha256") => FieldKind::Sha,
        ("photo", "caption")
        | ("note", "body")
        | ("person", "notes")
        | ("equipment", "notes")
        | ("booking", "site_location" | "notes") => FieldKind::Long,
        ("booking", "start_date" | "end_date") => FieldKind::Date,
        ("photo", "phase") | ("approval", "status") => FieldKind::Phase,
        _ => return None,
    };
    Some(kind)
}

fn require_str(value: &Value, max: usize) -> Result<&str> {
    let text = value.as_str().ok_or_else(|| Error::new("expected text"))?;
    if text.len() > max {
        return Err(Error::new(format!("text longer than {max}")));
    }
    Ok(text)
}

fn require_f64(value: &Value) -> Result<f64> {
    let n = value
        .as_f64()
        .ok_or_else(|| Error::new("expected a number"))?;
    if !n.is_finite() {
        return Err(Error::new("expected a finite number"));
    }
    Ok(n)
}

fn require_u64(value: &Value) -> Result<u64> {
    value
        .as_u64()
        .ok_or_else(|| Error::new("expected a positive integer"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hlc::ManualClock;
    use crate::photos::solid_jpeg;

    fn clock(ms: u64) -> Arc<ManualClock> {
        Arc::new(ManualClock::new(ms))
    }

    #[test]
    fn restart_keeps_log_sqlite_and_photo() {
        let dir = tempfile::tempdir().unwrap();
        let shared = clock(1_700_000_000_000);
        let jpeg = solid_jpeg(12, 10, [30, 90, 50]).unwrap();
        let sha;
        let eid;
        {
            let mut core = Core::open(dir.path(), "laptop", shared.clone()).unwrap();
            eid = core
                .create(
                    "project",
                    None,
                    serde_json::Map::from_iter([
                        ("name".into(), json!("North wash")),
                        ("phase".into(), json!("Planning")),
                        ("site".into(), json!("Site 1")),
                    ]),
                )
                .unwrap();
            core.set_field("project", &eid, "note", json!("Check the wash after rain"))
                .unwrap();
            let saved = core
                .save_photo(&eid, &jpeg, Some("Before".into()), Some(1_700_000_000_123))
                .unwrap();
            sha = saved.sha256;
            assert!(core.photos_dir().join(format!("{sha}.jpg")).is_file());
        }
        let db = dir.path().join("index.sqlite");
        assert!(db.exists());
        std::fs::remove_file(&db).unwrap();
        let core = Core::open(dir.path(), "laptop", shared).unwrap();
        let snap = core.snapshot().unwrap();
        let projects = snap["projects"].as_array().unwrap();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0]["name"], json!("North wash"));
        assert_eq!(projects[0]["phase"], json!("Planning"));
        assert_eq!(projects[0]["note"], json!("Check the wash after rain"));
        let photos = snap["photos"].as_array().unwrap();
        assert_eq!(photos.len(), 1);
        assert_eq!(photos[0]["sha256"], json!(sha));
        assert_eq!(core.read_photo(&sha).unwrap(), jpeg);
        // A new edit after restart must sort after the stored ones.
        let mut core = core;
        let event = core
            .set_field("project", &eid, "phase", json!("Getting approvals"))
            .unwrap();
        let prior = core.index.history("project", &eid, "phase").unwrap();
        assert!(prior.len() >= 2);
        assert!(event.hlc > prior[prior.len() - 2].hlc);
    }

    #[test]
    fn conflict_winner_is_later_stamp_and_loser_stays() {
        let dir_a = tempfile::tempdir().unwrap();
        let dir_b = tempfile::tempdir().unwrap();
        let time = clock(5_000_000);
        let mut a = Core::open(dir_a.path(), "device-a", time.clone()).unwrap();
        let mut b = Core::open(dir_b.path(), "device-b", time.clone()).unwrap();
        let eid = "project-1";
        a.set_field("project", eid, "name", json!("From A"))
            .unwrap();
        time.set(5_000_500);
        b.set_field("project", eid, "name", json!("From B"))
            .unwrap();
        let a_events = a.export_events().unwrap();
        let b_events = b.export_events().unwrap();
        a.merge_events(&b_events).unwrap();
        b.merge_events(&a_events).unwrap();
        assert_eq!(a.current_map().unwrap(), b.current_map().unwrap());
        assert_eq!(
            a.current_map()
                .unwrap()
                .get("project|project-1|name")
                .cloned(),
            Some(json!("From B"))
        );
        let history = a.index.history("project", eid, "name").unwrap();
        assert_eq!(history.len(), 2);
        let values: Vec<_> = history.iter().map(|e| e.value.as_str().unwrap()).collect();
        assert!(values.contains(&"From A") && values.contains(&"From B"));
    }

    #[test]
    fn rebuild_of_one_thousand_events_is_quick() {
        let dir = tempfile::tempdir().unwrap();
        let mut core = Core::open(dir.path(), "laptop", clock(9_000_000)).unwrap();
        let eid = core
            .create(
                "project",
                None,
                serde_json::Map::from_iter([("name".into(), json!("Project name"))]),
            )
            .unwrap();
        for i in 0..1000 {
            core.set_field("project", &eid, "note", json!(format!("note {i}")))
                .unwrap();
        }
        let ms = core.rebuild_index().unwrap();
        eprintln!("REBUILD_1000_MS {ms}");
        assert!(ms < 2_000, "rebuild took {ms} ms");
        assert_eq!(
            core.current_map()
                .unwrap()
                .get(&format!("project|{eid}|note")),
            Some(&json!("note 999"))
        );
    }

    #[test]
    fn message_ping_and_rejected_field() {
        let dir = tempfile::tempdir().unwrap();
        let mut core = Core::open(dir.path(), "laptop", Arc::new(crate::hlc::SystemClock)).unwrap();
        let pong: Value =
            serde_json::from_str(&core.handle_json(r#"{"id":1,"method":"ping"}"#)).unwrap();
        assert_eq!(pong["ok"], json!(true));
        assert_eq!(pong["result"]["version"], json!(VERSION));
        let bad = core.set_field("project", "p1", "permit_number", json!("nope"));
        assert!(bad.is_err());
    }

    struct OfflineFetch;

    impl crate::tilecache::TileFetch for OfflineFetch {
        fn fetch(
            &self,
            _z: u32,
            _x: u32,
            _y: u32,
        ) -> std::result::Result<Vec<u8>, crate::tilecache::TileGap> {
            Err(crate::tilecache::TileGap::Offline)
        }
    }

    fn tile_message(z: u32, x: u32, y: u32) -> String {
        json!({"id": 7, "method": "tile", "params": {"z": z, "x": x, "y": y}}).to_string()
    }

    #[test]
    fn tile_message_reads_the_cache_folder_and_skips_the_network() {
        let dir = tempfile::tempdir().unwrap();
        let mut core = Core::open(dir.path(), "laptop", clock(1_700_000_000_000)).unwrap();
        let jpeg = solid_jpeg(8, 8, [40, 90, 140]).unwrap();
        core.tiles.store(13, 1592, 3121, &jpeg).unwrap();
        core.tiles.set_fetch(Box::new(OfflineFetch));
        let reply: Value =
            serde_json::from_str(&core.handle_json(&tile_message(13, 1592, 3121))).unwrap();
        assert_eq!(reply["ok"], json!(true));
        assert_eq!(reply["result"]["mime"], json!("image/jpeg"));
        let encoded = base64::engine::general_purpose::STANDARD.encode(&jpeg);
        assert_eq!(reply["result"]["b64"], json!(encoded));
    }

    #[test]
    fn tile_message_says_offline_when_the_square_is_not_saved() {
        let dir = tempfile::tempdir().unwrap();
        let mut core = Core::open(dir.path(), "laptop", clock(1_700_000_000_000)).unwrap();
        core.tiles.set_fetch(Box::new(OfflineFetch));
        let reply: Value =
            serde_json::from_str(&core.handle_json(&tile_message(13, 4, 5))).unwrap();
        assert_eq!(reply["ok"], json!(true));
        assert_eq!(reply["result"]["b64"], Value::Null);
        assert_eq!(reply["result"]["reason"], json!("offline"));
        assert!(!dir.path().join("map-tiles/13/4/5.jpg").exists());
    }

    #[test]
    fn bundled_mbtiles_is_copied_into_the_cache_folder() {
        let dir = tempfile::tempdir().unwrap();
        let sample =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fixtures/usgs-topo-sample.mbtiles");
        std::fs::copy(&sample, dir.path().join("map.mbtiles")).unwrap();
        let mut core = Core::open(dir.path(), "laptop", clock(1_700_000_000_000)).unwrap();
        core.tiles.set_fetch(Box::new(OfflineFetch));
        let reply: Value =
            serde_json::from_str(&core.handle_json(&tile_message(12, 796, 1560))).unwrap();
        assert_eq!(reply["ok"], json!(true));
        assert_eq!(reply["result"]["mime"], json!("image/jpeg"));
        assert!(reply["result"]["b64"].as_str().unwrap().len() > 1000);
        let saved = dir.path().join("map-tiles/12/796/1560.jpg");
        assert!(saved.is_file(), "missing {}", saved.display());
        let again: Value =
            serde_json::from_str(&core.handle_json(&tile_message(12, 796, 1560))).unwrap();
        assert_eq!(again["result"]["b64"], reply["result"]["b64"]);
    }
}
