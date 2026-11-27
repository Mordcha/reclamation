//! People, equipment, bookings: the log, the SQLite projection, and the screen.

use std::sync::Arc;

use reclamation_core::{civil_to_unix_ms, Core, ManualClock};
use serde_json::{json, Value};

fn clock(ms: u64) -> Arc<ManualClock> {
    Arc::new(ManualClock::new(ms))
}

fn at(y: i32, m: u32, d: u32) -> u64 {
    civil_to_unix_ms(y, m, d, 12, 0, 0, 0)
}

fn open(dir: &std::path::Path, now: u64) -> Core {
    Core::open(dir, "laptop", clock(now)).unwrap()
}

fn people(core: &Core, now: u64) -> Vec<Value> {
    core.list_people(&json!({"now_ms": now, "tz_offset_min": 0}))
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

fn equipment(core: &Core, now: u64) -> Vec<Value> {
    core.list_equipment(&json!({"now_ms": now, "tz_offset_min": 0}))
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

fn bookings(core: &Core, now: u64) -> Vec<Value> {
    core.list_bookings(&json!({"now_ms": now, "tz_offset_min": 0}))
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

fn by_name(rows: &[Value], name: &str) -> Value {
    rows.iter()
        .find(|row| row["name"] == json!(name))
        .unwrap()
        .clone()
}

#[test]
fn records_round_trip_through_the_log_and_sqlite() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 26);
    let project;
    let person;
    let machine;
    let booking;
    {
        let mut core = open(dir.path(), now);
        project = core
            .create(
                "project",
                None,
                serde_json::Map::from_iter([
                    ("name".into(), json!("North wash")),
                    ("site".into(), json!("Carbon County")),
                    ("phase".into(), json!("Running")),
                ]),
            )
            .unwrap();
        person = core
            .add_person(&json!({
                "name": "Mara Ellis",
                "role": "Operator",
                "phone": "307-555-0142",
                "home_base": "Rawlins yard",
                "notes": "Day shift",
            }))
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        machine = core
            .add_equipment(&json!({
                "name": "Dozer 6",
                "unit_id": "04",
                "equipment_type": "Dozer",
                "home_base": "Rawlins yard",
                "in_shop": false,
            }))
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        booking = core
            .add_booking(&json!({
                "project_id": project,
                "site_location": "Carbon County",
                "person_id": person,
                "equipment_id": machine,
                "start_date": "2026-11-26",
                "end_date": "2026-11-28",
                "notes": "Pad work",
            }))
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
    }
    std::fs::remove_file(dir.path().join("index.sqlite")).unwrap();
    let core = open(dir.path(), now);
    let crew = people(&core, now);
    assert_eq!(crew.len(), 1);
    assert_eq!(crew[0]["name"], json!("Mara Ellis"));
    assert_eq!(crew[0]["phone"], json!("307-555-0142"));
    assert_eq!(crew[0]["status"], json!("On site"));
    assert_eq!(crew[0]["next_open"], json!("11/29/2026"));
    assert_eq!(crew[0]["current_project"], json!("North wash"));
    let fleet = equipment(&core, now);
    assert_eq!(fleet[0]["unit_id"], json!("04"));
    assert_eq!(fleet[0]["status"], json!("On site"));
    assert_eq!(fleet[0]["current_operator"], json!("Mara Ellis"));
    assert_eq!(fleet[0]["free_next"], json!("11/29/2026"));
    let jobs = bookings(&core, now);
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0]["id"], json!(booking));
    assert_eq!(jobs[0]["overlap"], json!(false));

    let tables = core.ops_projection().unwrap();
    assert_eq!(tables["people"].as_array().unwrap().len(), 1);
    assert_eq!(tables["equipment"].as_array().unwrap().len(), 1);
    assert_eq!(tables["bookings"].as_array().unwrap().len(), 1);
    assert_eq!(tables["bookings"][0]["start_date"], json!("2026-11-26"));
    assert_eq!(tables["activity"].as_array().unwrap().len(), 1);
    let summary = tables["activity"][0]["summary"].as_str().unwrap();
    assert!(summary.contains("Booked"), "{summary}");
    assert!(summary.contains("Mara Ellis"), "{summary}");
    assert!(summary.contains("11/26/2026"), "{summary}");

    let screen = core.screen(now, 0).unwrap();
    let schedule = &screen["projects"][0]["schedule"];
    assert_eq!(schedule["current"].as_array().unwrap().len(), 1);
    assert_eq!(schedule["upcoming"].as_array().unwrap().len(), 0);
    let activity = screen["projects"][0]["activity"].as_array().unwrap();
    assert_eq!(activity.len(), 1);
    assert!(activity[0]["text"].as_str().unwrap().contains("North wash"));
    let notes = screen["projects"][0]["notes"].as_array().unwrap();
    assert!(notes.iter().all(|note| note["kind"] != json!("schedule")));
}

#[test]
fn edit_archive_remove_and_overlap_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 26);
    let mut core = open(dir.path(), now);
    let project = core
        .create(
            "project",
            None,
            serde_json::Map::from_iter([
                ("name".into(), json!("South ridge")),
                ("site".into(), json!("Pad")),
            ]),
        )
        .unwrap();
    let mara = core
        .add_person(&json!({"name": "Mara Ellis", "role": "Operator"}))
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let ben = core
        .add_person(&json!({"name": "Ben Holt", "role": "Operator"}))
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let dozer = core
        .add_equipment(&json!({"name": "Dozer 6", "unit_id": "04", "equipment_type": "Dozer"}))
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let truck = core
        .add_equipment(&json!({"name": "Haul truck", "unit_id": "07", "equipment_type": "Truck", "in_shop": true, "home_base": "Casper yard"}))
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let first = core
        .add_booking(&json!({
            "project_id": project,
            "person_id": mara,
            "equipment_id": dozer,
            "site_location": "Pad",
            "start_date": "2026-11-26",
            "end_date": "2026-11-28",
        }))
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let second = core
        .add_booking(&json!({
            "project_id": project,
            "person_id": mara,
            "equipment_id": dozer,
            "site_location": "Pad",
            "start_date": "2026-11-28",
            "end_date": "2026-11-30",
        }))
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let preview = core
        .check_overlap(&json!({
            "person_id": mara,
            "equipment_id": "",
            "start_date": "2026-11-28",
            "end_date": "2026-11-28",
            "ignore_id": second,
        }))
        .unwrap();
    assert_eq!(preview["overlap"], json!(true));
    assert_eq!(preview["conflicts"][0]["id"], json!(first));

    let jobs = bookings(&core, now);
    let flagged = jobs.iter().find(|row| row["id"] == json!(first)).unwrap();
    assert_eq!(flagged["overlap"], json!(true));
    assert_eq!(flagged["conflicts"][0]["share"], json!("both"));

    core.edit_person(&json!({"id": mara, "phone": "307-555-0199", "home_base": "Rawlins yard"}))
        .unwrap();
    core.edit_booking(&json!({
        "id": second,
        "end_date": "2026-12-02",
        "notes": "Extended",
    }))
    .unwrap();
    let mara_row = by_name(&people(&core, now), "Mara Ellis");
    assert_eq!(mara_row["phone"], json!("307-555-0199"));
    assert_eq!(mara_row["status"], json!("On site"));
    assert_eq!(mara_row["next_open"], json!("12/03/2026"));
    let edited = bookings(&core, now)
        .into_iter()
        .find(|row| row["id"] == json!(second))
        .unwrap();
    assert_eq!(edited["end_date"], json!("2026-12-02"));
    assert_eq!(edited["notes"], json!("Extended"));

    core.archive_person(&json!({"id": ben})).unwrap();
    assert!(people(&core, now)
        .iter()
        .all(|row| row["name"] != json!("Ben Holt") || row["archived"] == json!(true)));
    let shown: Vec<_> = people(&core, now)
        .into_iter()
        .filter(|row| row["archived"] != json!(true))
        .collect();
    assert!(shown.iter().all(|row| row["name"] != json!("Ben Holt")));

    core.edit_equipment(&json!({"id": truck, "in_shop": false}))
        .unwrap();
    let truck_row = by_name(&equipment(&core, now), "Haul truck");
    assert_eq!(truck_row["status"], json!("Available"));
    assert_eq!(truck_row["in_shop"], json!(false));
    core.edit_equipment(&json!({"id": truck, "in_shop": true}))
        .unwrap();
    assert_eq!(
        by_name(&equipment(&core, now), "Haul truck")["status"],
        json!("In shop")
    );
    assert_eq!(
        by_name(&equipment(&core, now), "Haul truck")["current_operator"],
        json!("Unassigned")
    );

    let before = core.ops_projection().unwrap()["activity"]
        .as_array()
        .unwrap()
        .len();
    core.remove_booking(&json!({"id": second})).unwrap();
    let left = bookings(&core, now);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["overlap"], json!(false));
    let after = core.ops_projection().unwrap();
    let activity = after["activity"].as_array().unwrap();
    assert!(activity.len() > before);
    assert!(activity.iter().any(|row| row["summary"]
        .as_str()
        .unwrap_or("")
        .starts_with("Removed booking for")));
    let stored = after["bookings"].as_array().unwrap();
    assert_eq!(stored.len(), 2);
    assert!(stored
        .iter()
        .any(|row| row["id"] == json!(second) && row["removed"] == json!(1)));

    let bad = core.add_booking(&json!({
        "project_id": project,
        "start_date": "2026-12-04",
        "end_date": "2026-12-01",
    }));
    assert!(bad.is_err());
}

#[test]
fn sample_seed_adds_one_overlap_and_does_not_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 26);
    let mut core = open(dir.path(), now);
    let existing = core
        .create(
            "project",
            None,
            serde_json::Map::from_iter([
                ("name".into(), json!("North wash")),
                ("site".into(), json!("Bench 2")),
                ("phase".into(), json!("Planning")),
            ]),
        )
        .unwrap();
    let seeded = core
        .seed_sample(&json!({"now_ms": now, "tz_offset_min": 0}))
        .unwrap();
    assert_eq!(seeded["seeded"], json!(true));
    let again = core.seed_sample(&json!({"now_ms": now})).unwrap();
    assert_eq!(again["seeded"], json!(false));

    let screen = core.screen(now, 0).unwrap();
    let projects = screen["projects"].as_array().unwrap();
    assert!(projects.iter().any(|p| p["eid"] == json!(existing)
        && p["name"] == json!("North wash")
        && p["phase_name"] == json!("Planning")));
    assert_eq!(people(&core, now).len(), 3);
    assert_eq!(equipment(&core, now).len(), 3);
    let mara = by_name(&people(&core, now), "Sample · Mara Ellis");
    assert_eq!(mara["status"], json!("On site"));
    let ben = by_name(&people(&core, now), "Sample · Ben Holt");
    assert_eq!(ben["status"], json!("Booked"));
    assert_ne!(ben["next_open"], json!("Available now"));
    let june = by_name(&people(&core, now), "Sample · June Park");
    assert_eq!(june["status"], json!("Available"));
    assert_eq!(june["next_open"], json!("Available now"));
    let truck = by_name(&equipment(&core, now), "Sample · Haul truck 7");
    assert_eq!(truck["status"], json!("In shop"));
    assert_eq!(truck["free_next"], json!("Available now"));
    let dozer = by_name(&equipment(&core, now), "Sample · Dozer 6");
    assert_eq!(dozer["status"], json!("On site"));
    assert_eq!(dozer["current_operator"], json!("Sample · Mara Ellis"));

    let jobs = bookings(&core, now);
    let overlaps: Vec<_> = jobs
        .iter()
        .filter(|row| row["overlap"] == json!(true))
        .collect();
    assert_eq!(overlaps.len(), 2, "the sample set has one overlapping pair");
    let screen_project = projects
        .iter()
        .find(|p| p["eid"] == json!(existing))
        .unwrap();
    assert!(
        !screen_project["schedule"]["current"]
            .as_array()
            .unwrap()
            .is_empty()
            || !screen_project["schedule"]["upcoming"]
                .as_array()
                .unwrap()
                .is_empty()
            || !screen_project["schedule"]["past"]
                .as_array()
                .unwrap()
                .is_empty()
    );
    assert!(!screen_project["activity"].as_array().unwrap().is_empty());
    assert!(screen["coming"]["overdue"]
        .as_array()
        .unwrap()
        .iter()
        .any(|row| row["what"]
            .as_str()
            .unwrap_or("")
            .starts_with("Double booked")));
}

#[test]
fn sample_seed_leaves_an_existing_person_alone() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 26);
    let mut core = open(dir.path(), now);
    core.add_person(&json!({"name": "Ada Quinn", "role": "Operator"}))
        .unwrap();
    let seeded = core.seed_sample(&json!({"now_ms": now})).unwrap();
    assert_eq!(seeded["seeded"], json!(false));
    assert_eq!(people(&core, now).len(), 1);
    assert!(equipment(&core, now).is_empty());
    assert!(bookings(&core, now).is_empty());
}

#[test]
fn ipc_lists_and_rejects_a_nameless_person() {
    let dir = tempfile::tempdir().unwrap();
    let now = at(2026, 11, 26);
    let mut core = open(dir.path(), now);
    let bad: Value = serde_json::from_str(
        &core.handle_json(r#"{"id":1,"method":"add_person","params":{"name":"  "}}"#),
    )
    .unwrap();
    assert_eq!(bad["ok"], json!(false));
    let project = core
        .create(
            "project",
            None,
            serde_json::Map::from_iter([("name".into(), json!("Cedar draw"))]),
        )
        .unwrap();
    let made: Value = serde_json::from_str(&core.handle_json(&json!({
        "id": 2,
        "method": "add_equipment",
        "params": {"name": "Excavator 2", "unit_id": "11", "equipment_type": "Excavator", "in_shop": false}
    }).to_string())).unwrap();
    assert_eq!(made["ok"], json!(true));
    let booked: Value = serde_json::from_str(
        &core.handle_json(
            &json!({
                "id": 3,
                "method": "add_booking",
                "params": {
                    "project_id": project,
                    "equipment_id": made["result"]["id"],
                    "start_date": "2026-12-01",
                    "end_date": "2026-12-03"
                }
            })
            .to_string(),
        ),
    )
    .unwrap();
    assert_eq!(booked["ok"], json!(true));
    let listed: Value = serde_json::from_str(
        &core.handle_json(
            &json!({
                "id": 4,
                "method": "list_bookings",
                "params": {"now_ms": now, "tz_offset_min": 0}
            })
            .to_string(),
        ),
    )
    .unwrap();
    assert_eq!(listed["ok"], json!(true));
    assert_eq!(listed["result"][0]["project_name"], json!("Cedar draw"));
    let fleet = equipment(&core, now);
    assert_eq!(fleet[0]["status"], json!("Available"));
    assert_eq!(fleet[0]["free_next"], json!("12/04/2026"));
    assert_eq!(fleet[0]["current_operator"], json!("Unassigned"));
}
