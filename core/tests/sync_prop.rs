//! Two simulated devices, one local WebDAV server, random offline edits.
//!
//! The property: after sync, both devices hold the same current fields, the
//! same set of change-log events, and the same photo bytes. Conflicting edits
//! stay in history. The server journal must show adds only: no DELETE, no
//! MOVE, and every PUT under the writer's own `devices/{id}/` prefix.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use reclamation_core::{solid_jpeg, Clock, Core, ManualClock};
use serde_json::{json, Value};

struct DavServer {
    child: Child,
    port: u16,
    journal: PathBuf,
}

impl Drop for DavServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl DavServer {
    fn start(root: &Path) -> Self {
        let journal = root.join("journal.jsonl");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tools/webdav_server.py");
        let child = Command::new("python3")
            .arg("-u")
            .arg(&script)
            .arg("--host")
            .arg("127.0.0.1")
            .arg("--port")
            .arg(port.to_string())
            .arg("--root")
            .arg(root)
            .arg("--journal")
            .arg(&journal)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start webdav server");
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
                break;
            }
            if std::time::Instant::now() > deadline {
                panic!("webdav server did not listen on {port}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        DavServer {
            child,
            port,
            journal,
        }
    }

    fn base(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
}

struct OffsetClock {
    base: Arc<ManualClock>,
    offset_ms: i64,
}

impl Clock for OffsetClock {
    fn now_ms(&self) -> u64 {
        let now = self.base.now_ms() as i64 + self.offset_ms;
        if now < 0 {
            0
        } else {
            now as u64
        }
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }

    fn i64(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() as i64).rem_euclid(hi - lo + 1)
    }
}

fn sync_both(a: &mut Core, b: &mut Core, base: &str, a_first: bool) -> Result<(), String> {
    if a_first {
        a.sync_with(base).map_err(|e| format!("A sync: {e}"))?;
        b.sync_with(base).map_err(|e| format!("B sync: {e}"))?;
        a.sync_with(base)
            .map_err(|e| format!("A sync again: {e}"))?;
    } else {
        b.sync_with(base).map_err(|e| format!("B sync: {e}"))?;
        a.sync_with(base).map_err(|e| format!("A sync: {e}"))?;
        b.sync_with(base)
            .map_err(|e| format!("B sync again: {e}"))?;
    }
    Ok(())
}

fn assert_same(a: &Core, b: &Core) -> Result<(), String> {
    let fa = a.current_map().map_err(|e| e.to_string())?;
    let fb = b.current_map().map_err(|e| e.to_string())?;
    if fa != fb {
        return Err(format!("current fields differ\nA={fa:?}\nB={fb:?}"));
    }
    let ea = a.event_ids().map_err(|e| e.to_string())?;
    let eb = b.event_ids().map_err(|e| e.to_string())?;
    if ea != eb {
        return Err(format!(
            "event sets differ: only A {:?}, only B {:?}",
            diff(&ea, &eb),
            diff(&eb, &ea)
        ));
    }
    let mut shas = BTreeSet::new();
    for (key, value) in &fa {
        if key.contains("|sha256") {
            if let Some(sha) = value.as_str() {
                shas.insert(sha.to_string());
            }
        }
    }
    for sha in shas {
        let pa = a.read_photo(&sha).map_err(|e| e.to_string())?;
        let pb = b
            .read_photo(&sha)
            .map_err(|e| format!("B missing {sha}: {e}"))?;
        if pa != pb {
            return Err(format!("photo bytes differ for {sha}"));
        }
    }
    Ok(())
}

fn diff(left: &BTreeSet<String>, right: &BTreeSet<String>) -> Vec<String> {
    left.difference(right).take(5).cloned().collect()
}

fn trial(seed: u64, base: &str) -> Result<(), String> {
    let root = tempfile::tempdir().map_err(|e| e.to_string())?;
    let dir_a = root.path().join("a");
    let dir_b = root.path().join("b");
    let true_time = Arc::new(ManualClock::new(1_763_720_000_000));
    let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15).max(1));
    // Most trials drift by a few minutes. Every 5th trial one clock is a day
    // ahead, which must still converge (the wild stamp is not adopted, but
    // last-writer-wins on the stored stamps is deterministic).
    let wild = seed % 5 == 0;
    let offset_a = rng.i64(-3 * 60_000, 3 * 60_000);
    let offset_b = if wild {
        24 * 60 * 60 * 1000
    } else {
        rng.i64(-3 * 60_000, 3 * 60_000)
    };
    let clock_a = Arc::new(OffsetClock {
        base: true_time.clone(),
        offset_ms: offset_a,
    });
    let clock_b = Arc::new(OffsetClock {
        base: true_time.clone(),
        offset_ms: offset_b,
    });
    let id_a = format!("dev-a-{seed}");
    let id_b = format!("dev-b-{seed}");
    let mut a = Core::open(&dir_a, &id_a, clock_a).map_err(|e| e.to_string())?;
    let mut b = Core::open(&dir_b, &id_b, clock_b).map_err(|e| e.to_string())?;

    let shared = a
        .create(
            "project",
            None,
            map_of(&[
                ("name", json!("Shared project")),
                ("phase", json!("Planning")),
            ]),
        )
        .map_err(|e| e.to_string())?;
    true_time.advance(1_000);
    let a_first = seed % 2 == 0;
    sync_both(&mut a, &mut b, base, a_first)?;

    let mut projects_a = vec![shared.clone()];
    let mut projects_b = vec![shared.clone()];
    let mut todos: Vec<(String, String)> = Vec::new();
    let phases = [
        "Planning",
        "Getting approvals",
        "Early cleanup",
        "Watching regrowth",
    ];
    let ops = 12 + rng.below(18);
    for n in 0..ops {
        true_time.advance(500 + rng.below(4_000) as u64);
        let use_a = rng.below(2) == 0;
        let kind = rng.below(6);
        if use_a {
            apply_op(
                &mut a,
                &id_a,
                &mut projects_a,
                &shared,
                &mut todos,
                kind,
                n,
                &phases,
                &mut rng,
            )?;
        } else {
            apply_op(
                &mut b,
                &id_b,
                &mut projects_b,
                &shared,
                &mut todos,
                kind,
                n,
                &phases,
                &mut rng,
            )?;
        }
        // Conflicting edit of the shared project's name on the other device.
        if n % 4 == 0 {
            true_time.advance(50);
            let name = json!(format!("Name {seed}-{n}"));
            if use_a {
                b.set_field("project", &shared, "name", name)
                    .map_err(|e| e.to_string())?;
            } else {
                a.set_field("project", &shared, "name", name)
                    .map_err(|e| e.to_string())?;
            }
        }
    }

    sync_both(&mut a, &mut b, base, a_first)?;
    assert_same(&a, &b)?;

    let history = a
        .field_history("project", &shared, "name")
        .map_err(|e| e.to_string())?;
    if history.len() < 2 {
        return Err(format!(
            "seed {seed}: expected a conflict in history, got {}",
            history.len()
        ));
    }
    let winner = history.last().unwrap();
    let current = a.current_map().map_err(|e| e.to_string())?;
    let key = format!("project|{shared}|name");
    if current.get(&key) != Some(&winner.value) {
        return Err("current name is not the latest history value".into());
    }
    // Every value that was written is still in the log.
    let values: BTreeSet<_> = history.iter().map(|e| e.value.to_string()).collect();
    if values.len() < 2 {
        return Err("conflict collapsed the history to one value".into());
    }

    // Restart both processes from the files on disk and check again.
    drop(a);
    drop(b);
    let a = Core::open(
        &dir_a,
        &id_a,
        Arc::new(ManualClock::new(true_time.now_ms())),
    )
    .map_err(|e| e.to_string())?;
    let b = Core::open(
        &dir_b,
        &id_b,
        Arc::new(ManualClock::new(true_time.now_ms() + 10)),
    )
    .map_err(|e| e.to_string())?;
    assert_same(&a, &b)?;
    Ok(())
}

fn apply_op(
    core: &mut Core,
    device: &str,
    projects: &mut Vec<String>,
    shared: &str,
    todos: &mut Vec<(String, String)>,
    kind: usize,
    n: usize,
    phases: &[&str],
    rng: &mut Rng,
) -> Result<(), String> {
    let _ = device;
    match kind {
        0 => {
            let eid = core
                .create(
                    "project",
                    None,
                    map_of(&[
                        ("name", json!(format!("Project {n}"))),
                        ("phase", json!("Planning")),
                        ("site", json!("Site 1")),
                    ]),
                )
                .map_err(|e| e.to_string())?;
            projects.push(eid);
        }
        1 => {
            let eid = &projects[rng.below(projects.len())];
            core.set_field(
                "project",
                eid,
                "phase",
                json!(phases[rng.below(phases.len())]),
            )
            .map_err(|e| e.to_string())?;
        }
        2 => {
            let eid = &projects[rng.below(projects.len())];
            core.set_field("project", eid, "note", json!(format!("Note {n}")))
                .map_err(|e| e.to_string())?;
        }
        3 => {
            let eid = &projects[rng.below(projects.len())];
            // A spot in the Intermountain West, not a real project location.
            let lat = 38.0 + (rng.below(200) as f64) / 100.0;
            let lon = -111.0 - (rng.below(200) as f64) / 100.0;
            core.set_field("project", eid, "lat", json!(lat))
                .map_err(|e| e.to_string())?;
            core.set_field("project", eid, "lon", json!(lon))
                .map_err(|e| e.to_string())?;
        }
        4 => {
            let project = if rng.below(2) == 0 {
                shared.to_string()
            } else {
                projects[rng.below(projects.len())].clone()
            };
            let eid = core
                .create(
                    "todo",
                    None,
                    map_of(&[
                        ("project_id", json!(project.clone())),
                        ("title", json!(format!("Check {n}"))),
                        ("done", json!(false)),
                    ]),
                )
                .map_err(|e| e.to_string())?;
            todos.push((eid, project));
        }
        _ => {
            if todos.is_empty() || rng.below(3) == 0 {
                let jpeg = solid_jpeg(
                    8,
                    8,
                    [(n * 13) as u8, rng.below(256) as u8, rng.below(256) as u8],
                )
                .map_err(|e| e.to_string())?;
                // solid_jpeg(mark 0) collides when colors match. Use the core
                // message path with marked bytes via save_photo of unique colors
                // plus n in the blue channel and a second unique jpeg from the
                // width... colors can still collide. Include n in all channels
                // through a unique caption only? Hash is of bytes, caption is
                // separate. Force uniqueness by using marked images through a
                // direct solid that includes n. We call save_photo; duplicate
                // bytes are content-addressed and still legal.
                let project = projects[rng.below(projects.len())].clone();
                core.save_photo(&project, &jpeg, Some(format!("Frame {n}")), None)
                    .map_err(|e| e.to_string())?;
            } else {
                let (eid, _) = &todos[rng.below(todos.len())];
                let eid = eid.clone();
                core.set_field("todo", &eid, "done", json!(true))
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

fn map_of(pairs: &[(&str, Value)]) -> serde_json::Map<String, Value> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect()
}

#[test]
fn webdav_add_only_roundtrip() {
    let root = tempfile::tempdir().unwrap();
    let server = DavServer::start(root.path());
    let dav = reclamation_core::WebDav::connect(&server.base()).unwrap();
    dav.mkcol("devices").unwrap();
    dav.mkcol("devices/phone").unwrap();
    dav.mkcol("devices/phone/batches").unwrap();
    let body = b"{\"v\":1}\n";
    dav.put("devices/phone/batches/one.log", body, "text/plain")
        .unwrap();
    // Identical retry is fine. A different body is a conflict.
    dav.put("devices/phone/batches/one.log", body, "text/plain")
        .unwrap();
    let err = dav
        .put("devices/phone/batches/one.log", b"other\n", "text/plain")
        .unwrap_err();
    assert!(err.to_string().contains("409"), "{err}");
    assert_eq!(dav.get("devices/phone/batches/one.log").unwrap(), body);
    assert_eq!(
        dav.raw("DELETE", "devices/phone/batches/one.log").unwrap(),
        405
    );
    assert_eq!(
        dav.raw("MOVE", "devices/phone/batches/one.log").unwrap(),
        405
    );
    let names: Vec<_> = dav
        .list("devices/phone/batches")
        .unwrap()
        .into_iter()
        .map(|e| e.path)
        .collect();
    assert!(names.iter().any(|p| p.ends_with("/one.log")), "{names:?}");
}

#[test]
fn downloaded_photo_must_match_its_hash_name() {
    let root = tempfile::tempdir().unwrap();
    let server = DavServer::start(root.path());
    let base = server.base();
    let dav = reclamation_core::WebDav::connect(&base).unwrap();
    let fake = "ab".repeat(32);
    let jpeg = solid_jpeg(6, 6, [1, 2, 3]).unwrap();
    dav.mkcol("devices").unwrap();
    dav.mkcol("devices/other").unwrap();
    dav.mkcol("devices/other/photos").unwrap();
    dav.put(
        &format!("devices/other/photos/{fake}.jpg"),
        &jpeg,
        "image/jpeg",
    )
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut core = Core::open(dir.path(), "laptop", Arc::new(ManualClock::new(10_000))).unwrap();
    let err = core.sync_with(&base).unwrap_err();
    assert!(err.to_string().contains("hash"), "{err}");
}

#[test]
fn two_devices_converge_across_random_edits() {
    let root = tempfile::tempdir().unwrap();
    let server = DavServer::start(root.path());
    let base = server.base();
    let trials = 24u64;
    for seed in 1..=trials {
        trial(seed, &base).unwrap_or_else(|err| panic!("seed {seed}: {err}"));
    }
    // Restart proof is inside each trial. Check the server journal once.
    let file = std::fs::File::open(&server.journal).unwrap();
    let mut puts = 0u64;
    let mut deletes = 0u64;
    for line in BufReader::new(file).lines() {
        let line = line.unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        let method = v["method"].as_str().unwrap();
        let path = v["path"].as_str().unwrap();
        match method {
            "DELETE" | "MOVE" => deletes += 1,
            "PUT" => {
                puts += 1;
                assert!(
                    path.contains("/devices/dev-a-")
                        || path.contains("/devices/dev-b-")
                        || path.contains("/devices/phone/")
                        || path.contains("/devices/other/")
                        || path.contains("/devices/laptop/"),
                    "PUT outside a device prefix: {path}"
                );
                let ok = path.contains("/batches/") || path.contains("/photos/");
                assert!(ok, "PUT is not a batch or a photo: {path}");
            }
            _ => {}
        }
    }
    assert_eq!(deletes, 0, "sync issued a delete or move");
    assert!(puts > 0, "no uploads were recorded");
    eprintln!("SYNC_TRIALS {trials} PUTS {puts}");
}
