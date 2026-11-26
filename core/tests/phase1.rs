//! Phase 1 screen model: real projects, friendly dates, no invented numbers.

use std::sync::Arc;

use reclamation_core::{civil_to_unix_ms, Core, ManualClock};
use serde_json::json;

fn clock(ms: u64) -> Arc<ManualClock> {
    Arc::new(ManualClock::new(ms))
}

fn at(y: i32, m: u32, d: u32) -> u64 {
    civil_to_unix_ms(y, m, d, 12, 0, 0, 0)
}

#[test]
fn needs_are_overdue_first_and_capped_at_five() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let mut core = Core::open(dir.path(), "laptop", clock(now)).unwrap();
    let project = core
        .create(
            "project",
            None,
            serde_json::Map::from_iter([
                ("name".into(), json!("North wash")),
                ("phase".into(), json!("Early cleanup")),
                ("site".into(), json!("Bench 2")),
            ]),
        )
        .unwrap();
    for days_ago in [1u64, 2, 3, 4, 9, 12] {
        let eid = core
            .create(
                "todo",
                None,
                serde_json::Map::from_iter([
                    ("project_id".into(), json!(project)),
                    ("title".into(), json!(format!("{days_ago} days late"))),
                    ("due_ms".into(), json!(now - days_ago * 86_400_000)),
                ]),
            )
            .unwrap();
        let _ = eid;
    }
    core.create(
        "todo",
        None,
        serde_json::Map::from_iter([
            ("project_id".into(), json!(project)),
            ("title".into(), json!("Weed and erosion check")),
            ("due_ms".into(), json!(at(2026, 11, 24))),
        ]),
    )
    .unwrap();
    let screen = core.screen(now, 0).unwrap();
    let needs = screen["needs"].as_array().unwrap();
    assert_eq!(needs.len(), 5);
    assert_eq!(needs[0]["what"], json!("12 days late"));
    assert_eq!(needs[0]["status"], json!("late"));
    assert!(needs[0]["when"].as_str().unwrap().contains("overdue"));
    assert!(needs.iter().all(|n| n["status"] == json!("late")));
    let week = screen["coming"]["week"].as_array().unwrap();
    assert_eq!(week.len(), 1);
    assert_eq!(week[0]["what"], json!("Weed and erosion check"));
    assert_eq!(week[0]["when"], json!("Due Nov 24, 2026"));
}

#[test]
fn new_project_stays_in_planning_and_bond_text_is_stored_as_typed() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let mut core = Core::open(dir.path(), "laptop", clock(now)).unwrap();
    let project = core
        .create(
            "project",
            None,
            serde_json::Map::from_iter([
                ("name".into(), json!("Cedar draw")),
                ("phase".into(), json!("Planning")),
            ]),
        )
        .unwrap();
    core.set_field(
        "project",
        &project,
        "bond_amount",
        json!("whatever is on the paper"),
    )
    .unwrap();
    core.set_field("project", &project, "bond_holder", json!("County clerk"))
        .unwrap();
    let screen = core.screen(now, 0).unwrap();
    let row = &screen["projects"][0];
    assert_eq!(row["phase_name"], json!("Planning"));
    assert_eq!(row["next"], json!("Next study due"));
    assert_eq!(row["status"], json!("ok"));
    assert_eq!(row["bond"]["amount"], json!("whatever is on the paper"));
    assert_eq!(row["bond"]["holder"], json!("County clerk"));
    assert!(row.get("bond_computed").is_none());
    let fill = row["fill"].as_array().unwrap();
    assert!(fill.iter().any(|v| v == "Add the location"));
    assert!(fill.iter().any(|v| v == "Add key dates"));
    assert!(!fill.iter().any(|v| v == "Add the bond details"));
}

#[test]
fn a_saved_address_or_pin_drops_add_the_location() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let mut core = Core::open(dir.path(), "laptop", clock(now)).unwrap();
    let project = core
        .create(
            "project",
            None,
            serde_json::Map::from_iter([
                ("name".into(), json!("Cedar draw")),
                ("phase".into(), json!("Planning")),
            ]),
        )
        .unwrap();
    core.set_field(
        "project",
        &project,
        "location_text",
        json!("4600 Silver Hill Rd, Washington, DC 20233"),
    )
    .unwrap();
    let screen = core.screen(now, 0).unwrap();
    let fill = screen["projects"][0]["fill"].as_array().unwrap();
    assert!(!fill.iter().any(|v| v == "Add the location"));
    core.set_field("project", &project, "location_text", json!(""))
        .unwrap();
    core.set_field("project", &project, "lat", json!(43.05))
        .unwrap();
    core.set_field("project", &project, "lon", json!(-106.59))
        .unwrap();
    let screen = core.screen(now, 0).unwrap();
    let fill = screen["projects"][0]["fill"].as_array().unwrap();
    assert!(!fill.iter().any(|v| v == "Add the location"));
}

#[test]
fn restart_keeps_a_note_and_a_marked_done_task() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let shared = clock(now);
    let project;
    let todo;
    {
        let mut core = Core::open(dir.path(), "laptop", shared.clone()).unwrap();
        project = core
            .create(
                "project",
                None,
                serde_json::Map::from_iter([("name".into(), json!("Cedar draw"))]),
            )
            .unwrap();
        todo = core
            .create(
                "todo",
                None,
                serde_json::Map::from_iter([
                    ("project_id".into(), json!(project)),
                    ("title".into(), json!("Next study due")),
                    ("due_ms".into(), json!(at(2026, 12, 14))),
                ]),
            )
            .unwrap();
        core.create(
            "note",
            None,
            serde_json::Map::from_iter([
                ("project_id".into(), json!(project)),
                ("title".into(), json!("Note")),
                ("body".into(), json!("Rain on the north slope")),
                ("created_ms".into(), json!(now)),
            ]),
        )
        .unwrap();
        core.set_field("todo", &todo, "done", json!(true)).unwrap();
    }
    std::fs::remove_file(dir.path().join("index.sqlite")).unwrap();
    let core = Core::open(dir.path(), "laptop", shared).unwrap();
    let screen = core.screen(now, 0).unwrap();
    assert_eq!(screen["needs"].as_array().unwrap().len(), 0);
    assert_eq!(
        screen["projects"][0]["notes"][0]["body"],
        json!("Rain on the north slope")
    );
    assert_eq!(screen["projects"][0]["next"], json!("Next study due"));
}

#[test]
fn photo_gps_sets_the_project_pin_without_replacing_a_hand_set_one() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let mut core = Core::open(dir.path(), "laptop", clock(now)).unwrap();
    let project = core
        .create(
            "project",
            None,
            serde_json::Map::from_iter([
                ("name".into(), json!("Cedar draw")),
                ("phase".into(), json!("Planning")),
                ("lat".into(), json!(40.0)),
                ("lon".into(), json!(-106.0)),
            ]),
        )
        .unwrap();
    let jpeg = exif_jpeg();
    core.save_photo_tz(&project, &jpeg, None, None, 0).unwrap();
    let screen = core.screen(now, 0).unwrap();
    assert_eq!(screen["projects"][0]["lat"], json!(40.0));
    assert_eq!(screen["projects"][0]["lon"], json!(-106.0));
    let photos = screen["projects"][0]["groups"][0]["photos"]
        .as_array()
        .unwrap();
    assert_eq!(photos.len(), 1);
    assert_eq!(photos[0]["when"], json!("Nov 21, 2026"));
    assert_eq!(photos[0]["uploaded"], json!("Nov 21, 2026"));
    assert_eq!(photos[0]["phase_name"], json!("Planning"));
    let gps = photos[0]["gps"].as_str().unwrap();
    assert!(gps.starts_with("39.5"), "{gps}");
    assert!(gps.contains("-105.25"), "{gps}");
    let lat = photos[0]["lat"].as_f64().unwrap();
    let lon = photos[0]["lon"].as_f64().unwrap();
    assert!((lat - 39.5).abs() < 0.0001, "{lat}");
    assert!((lon + 105.25).abs() < 0.0001, "{lon}");

    let other = core
        .create(
            "project",
            None,
            serde_json::Map::from_iter([("name".into(), json!("Open site"))]),
        )
        .unwrap();
    core.save_photo_tz(&other, &jpeg, Some("Before".into()), None, 0)
        .unwrap();
    let screen = core.screen(now, 0).unwrap();
    let open = screen["projects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == json!("Open site"))
        .unwrap();
    let lat = open["lat"].as_f64().unwrap();
    assert!((lat - 39.5).abs() < 0.001, "{lat}");
}

#[test]
fn editing_a_photo_phase_and_gps_shows_on_the_timeline() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let mut core = Core::open(dir.path(), "laptop", clock(now)).unwrap();
    let project = open_project(&mut core, "Cedar draw");
    let photo = save_color(&mut core, &project, [40, 80, 30], at(2024, 6, 1));
    core.set_field("photo", &photo.eid, "phase", json!("Building"))
        .unwrap();
    core.set_field("photo", &photo.eid, "lat", json!(43.0518))
        .unwrap();
    core.set_field("photo", &photo.eid, "lon", json!(-106.5924))
        .unwrap();
    let screen = core.screen(now, 0).unwrap();
    let groups = screen["projects"][0]["groups"].as_array().unwrap();
    let building = groups
        .iter()
        .find(|group| group["phase_name"] == json!("Building"))
        .unwrap();
    let shown = &building["photos"][0];
    assert_eq!(shown["eid"], json!(photo.eid));
    assert_eq!(shown["phase_name"], json!("Building"));
    let lat = shown["lat"].as_f64().unwrap();
    let lon = shown["lon"].as_f64().unwrap();
    assert!((lat - 43.0518).abs() < 0.0001, "{lat}");
    assert!((lon + 106.5924).abs() < 0.0001, "{lon}");
    let gps = shown["gps"].as_str().unwrap();
    assert!(gps.contains("43.0518"), "{gps}");
    assert!(gps.contains("-106.5924"), "{gps}");
}

#[test]
fn phase_change_and_undo_stay_in_the_log_after_rebuild() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let shared = clock(now);
    let mut core = Core::open(dir.path(), "laptop", shared.clone()).unwrap();
    let eid = core
        .create(
            "project",
            None,
            serde_json::Map::from_iter([
                ("name".into(), json!("Cedar draw")),
                ("phase".into(), json!("Planning")),
            ]),
        )
        .unwrap();
    core.set_field("project", &eid, "phase", json!("Building"))
        .unwrap();
    let moved = core.screen(now, 0).unwrap();
    assert_eq!(moved["projects"][0]["phase_name"], json!("Building"));
    assert_eq!(moved["projects"][0]["phase"], json!(2));
    assert_eq!(moved["projects"][0]["next"], json!("Last inspection"));
    // Undo is a new line. The earlier phase stays in the log.
    core.set_field("project", &eid, "phase", json!("Planning"))
        .unwrap();
    let phases: Vec<_> = core
        .export_events()
        .unwrap()
        .into_iter()
        .filter(|event| event.entity == "project" && event.eid == eid && event.field == "phase")
        .map(|event| event.value)
        .collect();
    assert_eq!(
        phases,
        vec![json!("Planning"), json!("Building"), json!("Planning")]
    );
    drop(core);
    std::fs::remove_file(dir.path().join("index.sqlite")).unwrap();
    let core = Core::open(dir.path(), "laptop", shared).unwrap();
    let screen = core.screen(now, 0).unwrap();
    assert_eq!(screen["projects"][0]["phase_name"], json!("Planning"));
    assert_eq!(screen["projects"][0]["next"], json!("Next study due"));
    let again: Vec<_> = core
        .export_events()
        .unwrap()
        .into_iter()
        .filter(|event| event.field == "phase")
        .map(|event| event.value)
        .collect();
    assert_eq!(again, phases);
}

fn exif_jpeg() -> Vec<u8> {
    let plain = reclamation_core::solid_jpeg(16, 12, [30, 80, 40]).unwrap();
    // Reuse the same layout the photo unit test writes. Inline a tiny copy
    // by parsing a JPEG we build here with the public reader after insert.
    insert_app1(&plain)
}

fn insert_app1(jpeg: &[u8]) -> Vec<u8> {
    fn push_u16(buf: &mut Vec<u8>, v: u16) {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    fn push_u32(buf: &mut Vec<u8>, v: u32) {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    fn entry(buf: &mut Vec<u8>, tag: u16, typ: u16, count: u32, value: u32) {
        push_u16(buf, tag);
        push_u16(buf, typ);
        push_u32(buf, count);
        push_u32(buf, value);
    }
    let mut tiff = Vec::new();
    tiff.extend_from_slice(b"II");
    push_u16(&mut tiff, 42);
    push_u32(&mut tiff, 8);
    push_u16(&mut tiff, 2);
    let exif_ifd = 8 + 2 + 2 * 12 + 4;
    let gps_ifd = exif_ifd + 2 + 12 + 4;
    entry(&mut tiff, 0x8769, 4, 1, exif_ifd as u32);
    entry(&mut tiff, 0x8825, 4, 1, gps_ifd as u32);
    push_u32(&mut tiff, 0);
    let dt_off = gps_ifd + 2 + 4 * 12 + 4;
    push_u16(&mut tiff, 1);
    entry(&mut tiff, 0x9003, 2, 20, dt_off as u32);
    push_u32(&mut tiff, 0);
    let lat_off = dt_off + 20;
    let lon_off = lat_off + 24;
    push_u16(&mut tiff, 4);
    entry(&mut tiff, 1, 2, 2, u32::from_le_bytes(*b"N\0\0\0"));
    entry(&mut tiff, 2, 5, 3, lat_off as u32);
    entry(&mut tiff, 3, 2, 2, u32::from_le_bytes(*b"W\0\0\0"));
    entry(&mut tiff, 4, 5, 3, lon_off as u32);
    push_u32(&mut tiff, 0);
    tiff.extend_from_slice(b"2026:11:21 15:04:00\0");
    for (n, d) in [(39u32, 1u32), (30, 1), (0, 1)] {
        push_u32(&mut tiff, n);
        push_u32(&mut tiff, d);
    }
    for (n, d) in [(105u32, 1u32), (15, 1), (0, 1)] {
        push_u32(&mut tiff, n);
        push_u32(&mut tiff, d);
    }
    let mut app = b"Exif\0\0".to_vec();
    app.extend_from_slice(&tiff);
    let len = (app.len() + 2) as u16;
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(&app);
    out.extend_from_slice(&jpeg[2..]);
    out
}

fn open_project(core: &mut Core, name: &str) -> String {
    core.create(
        "project",
        None,
        serde_json::Map::from_iter([
            ("name".into(), json!(name)),
            ("phase".into(), json!("Planning")),
        ]),
    )
    .unwrap()
}

fn save_color(
    core: &mut Core,
    project: &str,
    rgb: [u8; 3],
    taken: u64,
) -> reclamation_core::core::StoredPhotoRef {
    let jpeg = reclamation_core::solid_jpeg(12, 8, rgb).unwrap();
    core.save_photo(project, &jpeg, None, Some(taken)).unwrap()
}

#[test]
fn one_photo_does_not_invent_a_before_and_after_pair() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let mut core = Core::open(dir.path(), "laptop", clock(now)).unwrap();
    let project = open_project(&mut core, "Cedar draw");
    save_color(&mut core, &project, [40, 80, 30], at(2024, 6, 1));
    let screen = core.screen(now, 0).unwrap();
    assert_eq!(screen["projects"][0]["pairs"].as_array().unwrap().len(), 0);
    assert_eq!(core.migrate_photo_pairs().unwrap(), 0);
}

#[test]
fn timeline_photos_do_not_become_a_pair() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let shared = clock(now);
    let mut core = Core::open(dir.path(), "laptop", shared.clone()).unwrap();
    let project = open_project(&mut core, "Cedar draw");
    let before = save_color(&mut core, &project, [40, 80, 30], at(2024, 6, 1));
    let after = save_color(&mut core, &project, [90, 70, 40], at(2026, 11, 1));

    let screen = core.screen(now, 0).unwrap();
    assert!(screen["projects"][0]["pairs"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(screen["projects"][0]["before"].is_null());
    assert!(screen["projects"][0]["after"].is_null());
    assert_eq!(core.migrate_photo_pairs().unwrap(), 0);
    let screen = core.screen(now, 0).unwrap();
    assert!(screen["projects"][0]["pairs"]
        .as_array()
        .unwrap()
        .is_empty());

    let pair = core
        .create(
            "pair",
            None,
            serde_json::Map::from_iter([
                ("project_id".into(), json!(project)),
                ("label".into(), json!("North pad")),
                ("before_eid".into(), json!(before.eid)),
                ("after_eid".into(), json!(after.eid)),
                ("created_ms".into(), json!(now)),
            ]),
        )
        .unwrap();
    let later = save_color(&mut core, &project, [12, 40, 90], at(2026, 11, 20));
    assert_eq!(core.migrate_photo_pairs().unwrap(), 0);
    let screen = core.screen(now, 0).unwrap();
    let pairs = screen["projects"][0]["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0]["eid"], json!(pair));
    assert_eq!(pairs[0]["legacy"], json!(false));
    assert_eq!(pairs[0]["label"], json!("North pad"));
    assert_eq!(pairs[0]["before"]["sha"], json!(before.sha256));
    assert_eq!(pairs[0]["before"]["when"], json!("Jun 1, 2024"));
    assert_eq!(pairs[0]["after"]["sha"], json!(after.sha256));
    assert_ne!(later.sha256, after.sha256);

    drop(core);
    std::fs::remove_file(dir.path().join("index.sqlite")).unwrap();
    let core = Core::open(dir.path(), "laptop", shared).unwrap();
    let screen = core.screen(now, 0).unwrap();
    let pair = &screen["projects"][0]["pairs"][0];
    assert_eq!(pair["before"]["sha"], json!(before.sha256));
    assert_eq!(pair["after"]["sha"], json!(after.sha256));
    assert_eq!(pair["legacy"], json!(false));
}

#[test]
fn a_project_keeps_every_pair_and_a_removed_pair_stays_gone() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 21);
    let shared = clock(now);
    let mut core = Core::open(dir.path(), "laptop", shared.clone()).unwrap();
    let project = open_project(&mut core, "Cedar draw");
    let north_before = save_color(&mut core, &project, [20, 40, 20], at(2020, 5, 2));
    let north_after = save_color(&mut core, &project, [30, 90, 40], at(2021, 5, 2));
    let east_before = save_color(&mut core, &project, [80, 40, 20], at(2022, 5, 2));
    let gate_before = save_color(&mut core, &project, [20, 40, 80], at(2023, 5, 2));
    let gate_after = save_color(&mut core, &project, [80, 80, 40], at(2024, 5, 2));
    assert_eq!(core.migrate_photo_pairs().unwrap(), 0);

    let north = core
        .create(
            "pair",
            None,
            serde_json::Map::from_iter([
                ("project_id".into(), json!(project)),
                ("label".into(), json!("North pad slope")),
                ("before_eid".into(), json!(north_before.eid)),
                ("after_eid".into(), json!(north_after.eid)),
                ("created_ms".into(), json!(now)),
            ]),
        )
        .unwrap();
    let east = core
        .create(
            "pair",
            None,
            serde_json::Map::from_iter([
                ("project_id".into(), json!(project)),
                ("label".into(), json!("")),
                ("before_eid".into(), json!(east_before.eid)),
                ("created_ms".into(), json!(now + 1)),
            ]),
        )
        .unwrap();
    let gate = core
        .create(
            "pair",
            None,
            serde_json::Map::from_iter([
                ("project_id".into(), json!(project)),
                ("label".into(), json!("Gate approach")),
                ("before_eid".into(), json!(gate_before.eid)),
                ("after_eid".into(), json!(gate_after.eid)),
                ("created_ms".into(), json!(now + 2)),
            ]),
        )
        .unwrap();

    let screen = core.screen(now, 0).unwrap();
    let pairs = screen["projects"][0]["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 3);
    assert_eq!(pairs[0]["eid"], json!(north));
    assert_eq!(pairs[0]["label"], json!("North pad slope"));
    assert_eq!(pairs[0]["before"]["sha"], json!(north_before.sha256));
    assert_eq!(pairs[0]["after"]["sha"], json!(north_after.sha256));
    assert_eq!(pairs[1]["eid"], json!(east));
    assert_eq!(pairs[1]["label"], json!(""));
    assert_eq!(pairs[1]["before"]["eid"], json!(east_before.eid));
    assert!(pairs[1]["after"].is_null());
    assert_eq!(pairs[2]["eid"], json!(gate));
    assert_eq!(pairs[2]["label"], json!("Gate approach"));

    core.set_field("pair", &north, "label", json!("North slope"))
        .unwrap();
    let labels: Vec<_> = core
        .field_history("pair", &north, "label")
        .unwrap()
        .into_iter()
        .map(|event| event.value)
        .collect();
    assert_eq!(labels, vec![json!("North pad slope"), json!("North slope")]);
    let too_long = "n".repeat(201);
    let err = core
        .set_field("pair", &north, "label", json!(too_long))
        .unwrap_err();
    assert!(err.to_string().contains("200"), "{err}");

    core.set_field("pair", &east, "_deleted", json!(true))
        .unwrap();
    let screen = core.screen(now, 0).unwrap();
    let pairs = screen["projects"][0]["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 2);
    assert!(pairs.iter().all(|pair| pair["eid"] != json!(east)));

    core.set_field("pair", &north, "_deleted", json!(true))
        .unwrap();
    assert_eq!(core.migrate_photo_pairs().unwrap(), 0);
    let screen = core.screen(now, 0).unwrap();
    let pairs = screen["projects"][0]["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0]["eid"], json!(gate));

    drop(core);
    std::fs::remove_file(dir.path().join("index.sqlite")).unwrap();
    let core = Core::open(dir.path(), "laptop", shared).unwrap();
    let screen = core.screen(now, 0).unwrap();
    let pairs = screen["projects"][0]["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0]["label"], json!("Gate approach"));
    let history = core.field_history("pair", &north, "label").unwrap();
    assert_eq!(history.len(), 2);
}
