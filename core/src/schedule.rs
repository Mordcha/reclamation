//! People, equipment, and bookings.
//!
//! Status is computed from bookings and today's date. Nothing here is stored
//! as a status field. The change log keeps the records; this module only reads
//! them. A booking range includes both the start date and the end date.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::index::FieldRow;
use crate::view::{civil_from_days, day_words, days_from_civil};

#[derive(Clone, Debug, PartialEq, Eq)]
struct PersonRow {
    id: String,
    name: String,
    role: String,
    phone: String,
    home_base: String,
    notes: String,
    archived: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EquipmentRow {
    id: String,
    name: String,
    unit_id: String,
    equipment_type: String,
    home_base: String,
    in_shop: bool,
    notes: String,
    archived: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BookingRow {
    id: String,
    project_id: String,
    site_location: String,
    person_id: String,
    equipment_id: String,
    start_date: String,
    end_date: String,
    notes: String,
    removed: bool,
}

#[derive(Clone, Debug)]
struct ProjectRow {
    id: String,
    name: String,
    site: String,
}

#[derive(Clone, Debug)]
struct NoteRow {
    id: String,
    project_id: String,
    body: String,
    kind: String,
    created_ms: u64,
}

/// A real `YYYY-MM-DD` date. Invalid days such as February 31 are rejected.
pub fn parse_iso_date(text: &str) -> Option<(i32, u32, u32)> {
    if text.len() != 10 || &text[4..5] != "-" || &text[7..8] != "-" {
        return None;
    }
    if !text.bytes().enumerate().all(|(i, b)| {
        if i == 4 || i == 7 {
            b == b'-'
        } else {
            b.is_ascii_digit()
        }
    }) {
        return None;
    }
    let year: i32 = text[0..4].parse().ok()?;
    let month: u32 = text[5..7].parse().ok()?;
    let day: u32 = text[8..10].parse().ok()?;
    if !(1..=12).contains(&month) || day == 0 {
        return None;
    }
    let (y, m, d) = civil_from_days(days_from_civil(year, month, day));
    if (y, m, d) != (year, month, day) {
        return None;
    }
    Some((year, month, day))
}

pub fn iso_from_unix(ms: u64, tz_offset_min: i32) -> String {
    let days = (ms as i64 + i64::from(tz_offset_min) * 60_000).div_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn add_iso_days(iso: &str, delta: i64) -> Option<String> {
    let (y, m, d) = parse_iso_date(iso)?;
    let (yy, mm, dd) = civil_from_days(days_from_civil(y, m, d) + delta);
    Some(format!("{yy:04}-{mm:02}-{dd:02}"))
}

pub fn format_us(iso: &str) -> String {
    match parse_iso_date(iso) {
        Some((y, m, d)) => format!("{m:02}/{d:02}/{y:04}"),
        None => iso.to_string(),
    }
}

/// Inclusive ranges. `a.start <= b.end && b.start <= a.end`.
pub fn ranges_overlap(a_start: &str, a_end: &str, b_start: &str, b_end: &str) -> bool {
    a_start <= b_end && b_start <= a_end
}

fn active(booking: &BookingRow) -> bool {
    !booking.removed
        && parse_iso_date(&booking.start_date).is_some()
        && parse_iso_date(&booking.end_date).is_some()
        && booking.start_date <= booking.end_date
}

fn covers(booking: &BookingRow, today: &str) -> bool {
    active(booking) && booking.start_date.as_str() <= today && today <= booking.end_date.as_str()
}

fn share_kind(a: &BookingRow, b: &BookingRow) -> Option<&'static str> {
    if a.id == b.id || !active(a) || !active(b) {
        return None;
    }
    if !ranges_overlap(&a.start_date, &a.end_date, &b.start_date, &b.end_date) {
        return None;
    }
    let person = !a.person_id.is_empty() && a.person_id == b.person_id;
    let equipment = !a.equipment_id.is_empty() && a.equipment_id == b.equipment_id;
    match (person, equipment) {
        (true, true) => Some("both"),
        (true, false) => Some("person"),
        (false, true) => Some("equipment"),
        (false, false) => None,
    }
}

/// First free day after the contiguous block of current and upcoming bookings.
/// `None` means nothing is booked from today forward ("Available now").
fn next_free(spans: &[(String, String)], today: &str) -> Option<String> {
    let mut spans: Vec<(String, String)> = spans
        .iter()
        .filter(|(_, end)| end.as_str() >= today)
        .cloned()
        .collect();
    if spans.is_empty() {
        return None;
    }
    spans.sort();
    let mut end = spans[0].1.clone();
    for (start, stop) in spans.iter().skip(1) {
        let adjacent = add_iso_days(&end, 1)?;
        if start.as_str() <= adjacent.as_str() {
            if stop.as_str() > end.as_str() {
                end = stop.clone();
            }
        } else {
            break;
        }
    }
    add_iso_days(&end, 1)
}

fn open_label(iso: Option<String>) -> String {
    match iso {
        Some(day) => format_us(&day),
        None => "Available now".to_string(),
    }
}

fn person_status(on_site: bool, upcoming: bool) -> &'static str {
    if on_site {
        "On site"
    } else if upcoming {
        "Booked"
    } else {
        "Available"
    }
}

fn equipment_status(in_shop: bool, on_site: bool) -> &'static str {
    if in_shop {
        "In shop"
    } else if on_site {
        "On site"
    } else {
        "Available"
    }
}

fn status_kind(status: &str) -> &'static str {
    match status {
        "On site" => "info",
        "Booked" => "soon",
        "Available" => "ok",
        "In shop" => "warn",
        _ => "info",
    }
}

fn text_of(fields: &BTreeMap<String, Value>, key: &str) -> String {
    fields
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn flag_of(fields: &BTreeMap<String, Value>, key: &str) -> bool {
    fields.get(key).and_then(|v| v.as_bool()) == Some(true)
}

fn num_of(fields: &BTreeMap<String, Value>, key: &str) -> u64 {
    fields.get(key).and_then(|v| v.as_u64()).unwrap_or(0)
}

struct Loaded {
    people: Vec<PersonRow>,
    equipment: Vec<EquipmentRow>,
    bookings: Vec<BookingRow>,
    projects: Vec<ProjectRow>,
    notes: Vec<NoteRow>,
}

fn load(fields: &[FieldRow]) -> Loaded {
    let mut grouped: BTreeMap<(String, String), BTreeMap<String, Value>> = BTreeMap::new();
    for row in fields {
        grouped
            .entry((row.entity.clone(), row.eid.clone()))
            .or_default()
            .insert(row.field.clone(), row.value.clone());
    }
    let mut people = Vec::new();
    let mut equipment = Vec::new();
    let mut bookings = Vec::new();
    let mut projects = Vec::new();
    let mut notes = Vec::new();
    for ((entity, eid), bag) in grouped {
        if flag_of(&bag, "_deleted") {
            continue;
        }
        match entity.as_str() {
            "person" => people.push(PersonRow {
                id: eid,
                name: text_of(&bag, "name"),
                role: text_of(&bag, "role"),
                phone: text_of(&bag, "phone"),
                home_base: text_of(&bag, "home_base"),
                notes: text_of(&bag, "notes"),
                archived: flag_of(&bag, "archived"),
            }),
            "equipment" => equipment.push(EquipmentRow {
                id: eid,
                name: text_of(&bag, "name"),
                unit_id: text_of(&bag, "unit_id"),
                equipment_type: text_of(&bag, "equipment_type"),
                home_base: text_of(&bag, "home_base"),
                in_shop: flag_of(&bag, "in_shop"),
                notes: text_of(&bag, "notes"),
                archived: flag_of(&bag, "archived"),
            }),
            "booking" => bookings.push(BookingRow {
                id: eid,
                project_id: text_of(&bag, "project_id"),
                site_location: text_of(&bag, "site_location"),
                person_id: text_of(&bag, "person_id"),
                equipment_id: text_of(&bag, "equipment_id"),
                start_date: text_of(&bag, "start_date"),
                end_date: text_of(&bag, "end_date"),
                notes: text_of(&bag, "notes"),
                removed: flag_of(&bag, "removed"),
            }),
            "project" => projects.push(ProjectRow {
                id: eid,
                name: text_of(&bag, "name"),
                site: text_of(&bag, "site"),
            }),
            "note" => notes.push(NoteRow {
                id: eid,
                project_id: text_of(&bag, "project_id"),
                body: text_of(&bag, "body"),
                kind: text_of(&bag, "kind"),
                created_ms: num_of(&bag, "created_ms"),
            }),
            _ => {}
        }
    }
    people.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
    equipment.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
    bookings.sort_by(|a, b| a.start_date.cmp(&b.start_date).then(a.id.cmp(&b.id)));
    Loaded {
        people,
        equipment,
        bookings,
        projects,
        notes,
    }
}

fn project_of<'a>(projects: &'a [ProjectRow], id: &str) -> Option<&'a ProjectRow> {
    projects.iter().find(|p| p.id == id)
}

fn person_of<'a>(people: &'a [PersonRow], id: &str) -> Option<&'a PersonRow> {
    people.iter().find(|p| p.id == id)
}

fn equipment_of<'a>(equipment: &'a [EquipmentRow], id: &str) -> Option<&'a EquipmentRow> {
    equipment.iter().find(|e| e.id == id)
}

fn booking_json(
    booking: &BookingRow,
    people: &[PersonRow],
    equipment: &[EquipmentRow],
    projects: &[ProjectRow],
    bookings: &[BookingRow],
) -> Value {
    let person = person_of(people, &booking.person_id);
    let machine = equipment_of(equipment, &booking.equipment_id);
    let project = project_of(projects, &booking.project_id);
    let mut conflicts = Vec::new();
    for other in bookings {
        let Some(share) = share_kind(booking, other) else {
            continue;
        };
        let other_person = person_of(people, &other.person_id);
        let other_machine = equipment_of(equipment, &other.equipment_id);
        let other_project = project_of(projects, &other.project_id);
        conflicts.push(json!({
            "id": other.id,
            "share": share,
            "person_name": other_person.map(|p| p.name.as_str()).unwrap_or(""),
            "equipment_name": other_machine.map(|e| e.name.as_str()).unwrap_or(""),
            "project_name": other_project.map(|p| p.name.as_str()).unwrap_or(""),
            "start_date": other.start_date,
            "end_date": other.end_date,
            "start_us": format_us(&other.start_date),
            "end_us": format_us(&other.end_date),
        }));
    }
    json!({
        "id": booking.id,
        "project_id": booking.project_id,
        "project_name": project.map(|p| p.name.as_str()).unwrap_or(""),
        "site_location": booking.site_location,
        "person_id": booking.person_id,
        "person_name": person.map(|p| p.name.as_str()).unwrap_or(""),
        "equipment_id": booking.equipment_id,
        "equipment_name": machine.map(|e| e.name.as_str()).unwrap_or(""),
        "unit_id": machine.map(|e| e.unit_id.as_str()).unwrap_or(""),
        "start_date": booking.start_date,
        "end_date": booking.end_date,
        "start_us": format_us(&booking.start_date),
        "end_us": format_us(&booking.end_date),
        "notes": booking.notes,
        "removed": booking.removed,
        "overlap": !conflicts.is_empty(),
        "conflicts": conflicts,
    })
}

fn spans_for(bookings: &[BookingRow], pred: impl Fn(&BookingRow) -> bool) -> Vec<(String, String)> {
    bookings
        .iter()
        .filter(|b| active(b) && pred(b))
        .map(|b| (b.start_date.clone(), b.end_date.clone()))
        .collect()
}

fn pick_current<'a>(bookings: &'a [&'a BookingRow]) -> Option<&'a BookingRow> {
    bookings
        .iter()
        .copied()
        .min_by(|a, b| a.start_date.cmp(&b.start_date).then(a.id.cmp(&b.id)))
}

fn place_line(project: &str, location: &str) -> String {
    match (project.is_empty(), location.is_empty()) {
        (true, true) => String::new(),
        (false, true) => project.to_string(),
        (true, false) => location.to_string(),
        (false, false) => format!("{project} · {location}"),
    }
}

fn bucket<'a>(bookings: &[&'a BookingRow], today: &str, which: &str) -> Vec<&'a BookingRow> {
    let mut rows: Vec<&BookingRow> = bookings
        .iter()
        .copied()
        .filter(|b| match which {
            "current" => covers(b, today),
            "upcoming" => active(b) && b.start_date.as_str() > today,
            _ => active(b) && b.end_date.as_str() < today,
        })
        .collect();
    if which == "past" {
        rows.sort_by(|a, b| b.end_date.cmp(&a.end_date).then(a.id.cmp(&b.id)));
    } else {
        rows.sort_by(|a, b| a.start_date.cmp(&b.start_date).then(a.id.cmp(&b.id)));
    }
    rows
}

fn schedule_value(
    rows: &[&BookingRow],
    today: &str,
    people: &[PersonRow],
    equipment: &[EquipmentRow],
    projects: &[ProjectRow],
    all: &[BookingRow],
) -> Value {
    let to_json = |list: Vec<&BookingRow>| {
        list.into_iter()
            .map(|b| booking_json(b, people, equipment, projects, all))
            .collect::<Vec<_>>()
    };
    json!({
        "current": to_json(bucket(rows, today, "current")),
        "upcoming": to_json(bucket(rows, today, "upcoming")),
        "past": to_json(bucket(rows, today, "past")),
    })
}

/// Screen payload for people, equipment, bookings, and each project's schedule.
pub fn build_ops(fields: &[FieldRow], now_ms: u64, tz_offset_min: i32) -> Value {
    let today = iso_from_unix(now_ms, tz_offset_min);
    let loaded = load(fields);
    let active_refs: Vec<&BookingRow> = loaded.bookings.iter().filter(|b| active(b)).collect();
    let booking_views: Vec<Value> = active_refs
        .iter()
        .copied()
        .map(|b| {
            booking_json(
                b,
                &loaded.people,
                &loaded.equipment,
                &loaded.projects,
                &loaded.bookings,
            )
        })
        .collect();

    let mut people_out = Vec::new();
    for person in &loaded.people {
        let mine: Vec<&BookingRow> = active_refs
            .iter()
            .copied()
            .filter(|b| b.person_id == person.id)
            .collect();
        let on_site: Vec<&BookingRow> =
            mine.iter().copied().filter(|b| covers(b, &today)).collect();
        let upcoming = mine.iter().any(|b| b.start_date.as_str() > today.as_str());
        let status = person_status(!on_site.is_empty(), upcoming);
        let current = pick_current(&on_site);
        let project_name = current
            .and_then(|b| project_of(&loaded.projects, &b.project_id))
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let location = if let Some(booking) = current {
            if booking.site_location.is_empty() {
                project_of(&loaded.projects, &booking.project_id)
                    .map(|p| p.site.clone())
                    .unwrap_or_default()
            } else {
                booking.site_location.clone()
            }
        } else {
            person.home_base.clone()
        };
        let open = next_free(
            &spans_for(&loaded.bookings, |b| b.person_id == person.id),
            &today,
        );
        people_out.push(json!({
            "id": person.id,
            "name": person.name,
            "role": person.role,
            "phone": person.phone,
            "home_base": person.home_base,
            "notes": person.notes,
            "archived": person.archived,
            "status": status,
            "status_kind": status_kind(status),
            "current_project": if current.is_some() { project_name.clone() } else { String::new() },
            "current_project_id": current.map(|b| b.project_id.clone()).unwrap_or_default(),
            "location": location,
            "where": if current.is_some() { place_line(&project_name, &location) } else { person.home_base.clone() },
            "next_open": open_label(open),
            "bookings": schedule_value(&mine, &today, &loaded.people, &loaded.equipment, &loaded.projects, &loaded.bookings),
        }));
    }

    let mut equipment_out = Vec::new();
    for machine in &loaded.equipment {
        let mine: Vec<&BookingRow> = active_refs
            .iter()
            .copied()
            .filter(|b| b.equipment_id == machine.id)
            .collect();
        let on_site: Vec<&BookingRow> =
            mine.iter().copied().filter(|b| covers(b, &today)).collect();
        let status = equipment_status(machine.in_shop, !on_site.is_empty());
        let current = pick_current(&on_site);
        let operator = current
            .and_then(|b| person_of(&loaded.people, &b.person_id))
            .map(|p| p.name.clone())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "Unassigned".to_string());
        let project_name = current
            .and_then(|b| project_of(&loaded.projects, &b.project_id))
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let site = current
            .map(|b| {
                if b.site_location.is_empty() {
                    project_of(&loaded.projects, &b.project_id)
                        .map(|p| p.site.clone())
                        .unwrap_or_default()
                } else {
                    b.site_location.clone()
                }
            })
            .unwrap_or_default();
        let where_now = if machine.in_shop {
            if machine.home_base.is_empty() {
                "In shop".to_string()
            } else {
                format!("{} · In shop", machine.home_base)
            }
        } else if current.is_some() {
            place_line(&project_name, &site)
        } else if machine.home_base.is_empty() {
            "Yard".to_string()
        } else {
            machine.home_base.clone()
        };
        let free = next_free(
            &spans_for(&loaded.bookings, |b| b.equipment_id == machine.id),
            &today,
        );
        equipment_out.push(json!({
            "id": machine.id,
            "name": machine.name,
            "unit_id": machine.unit_id,
            "equipment_type": machine.equipment_type,
            "home_base": machine.home_base,
            "in_shop": machine.in_shop,
            "notes": machine.notes,
            "archived": machine.archived,
            "status": status,
            "status_kind": status_kind(status),
            "current_operator": operator,
            "current_project": if current.is_some() && !machine.in_shop { project_name } else { String::new() },
            "current_project_id": current.map(|b| b.project_id.clone()).unwrap_or_default(),
            "location": if current.is_some() && !machine.in_shop { site } else { machine.home_base.clone() },
            "where_now": where_now,
            "free_next": open_label(free),
            "bookings": schedule_value(&mine, &today, &loaded.people, &loaded.equipment, &loaded.projects, &loaded.bookings),
        }));
    }

    let mut by_project: BTreeMap<String, Vec<&BookingRow>> = BTreeMap::new();
    for booking in &active_refs {
        if booking.project_id.is_empty() {
            continue;
        }
        by_project
            .entry(booking.project_id.clone())
            .or_default()
            .push(*booking);
    }
    let mut project_schedule = serde_json::Map::new();
    for project in &loaded.projects {
        let rows = by_project.get(&project.id).cloned().unwrap_or_default();
        project_schedule.insert(
            project.id.clone(),
            schedule_value(
                &rows,
                &today,
                &loaded.people,
                &loaded.equipment,
                &loaded.projects,
                &loaded.bookings,
            ),
        );
    }

    let mut activity = Vec::new();
    let mut notes = loaded.notes.clone();
    notes.sort_by(|a, b| b.created_ms.cmp(&a.created_ms).then(a.id.cmp(&b.id)));
    for note in &notes {
        if note.kind != "schedule" || note.project_id.is_empty() {
            continue;
        }
        let when = if note.created_ms == 0 {
            String::new()
        } else {
            day_words(note.created_ms, tz_offset_min)
        };
        activity.push(json!({
            "id": note.id,
            "project_id": note.project_id,
            "text": note.body,
            "when": when,
        }));
    }

    let mut coming = Vec::new();
    let mut seen_pairs = Vec::new();
    for booking in &active_refs {
        for other in &active_refs {
            if booking.id >= other.id {
                continue;
            }
            if share_kind(booking, other).is_none() {
                continue;
            }
            let key = format!("{}|{}", booking.id, other.id);
            if seen_pairs.contains(&key) {
                continue;
            }
            seen_pairs.push(key);
            let who = person_of(&loaded.people, &booking.person_id)
                .map(|p| p.name.clone())
                .filter(|n| !n.is_empty())
                .or_else(|| {
                    equipment_of(&loaded.equipment, &booking.equipment_id).map(|e| e.name.clone())
                })
                .unwrap_or_else(|| "Crew".to_string());
            let project = project_of(&loaded.projects, &booking.project_id);
            coming.push(json!({
                "bucket": "overdue",
                "project_eid": booking.project_id,
                "project_name": project.map(|p| p.name.as_str()).unwrap_or(""),
                "todo_eid": "",
                "status": "late",
                "what": format!("Double booked: {who}"),
                "when": format!("{} – {}", format_us(&booking.start_date), format_us(&booking.end_date)),
            }));
        }
        if booking.start_date.as_str() <= today.as_str() {
            continue;
        }
        let Some((y, m, d)) = parse_iso_date(&today) else {
            continue;
        };
        let Some((sy, sm, sd)) = parse_iso_date(&booking.start_date) else {
            continue;
        };
        let delta = days_from_civil(sy, sm, sd) - days_from_civil(y, m, d);
        if delta <= 0 {
            continue;
        }
        let bucket = if delta <= 7 { "week" } else { "later" };
        let who = person_of(&loaded.people, &booking.person_id)
            .map(|p| p.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| {
                equipment_of(&loaded.equipment, &booking.equipment_id)
                    .map(|e| e.name.clone())
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| "Crew".to_string())
            });
        let project = project_of(&loaded.projects, &booking.project_id);
        coming.push(json!({
            "bucket": bucket,
            "project_eid": booking.project_id,
            "project_name": project.map(|p| p.name.as_str()).unwrap_or(""),
            "todo_eid": "",
            "status": if delta <= 7 { "soon" } else { "info" },
            "what": format!("Crew booked: {who}"),
            "when": format_us(&booking.start_date),
        }));
    }

    json!({
        "today": today,
        "people": people_out,
        "equipment": equipment_out,
        "bookings": booking_views,
        "project_schedule": project_schedule,
        "activity": activity,
        "coming": coming,
    })
}

pub fn merge_into(screen: &mut Value, fields: &[FieldRow], now_ms: u64, tz_offset_min: i32) {
    let ops = build_ops(fields, now_ms, tz_offset_min);
    let today = ops.get("today").cloned().unwrap_or(Value::Null);
    let people = ops.get("people").cloned().unwrap_or_else(|| json!([]));
    let equipment = ops.get("equipment").cloned().unwrap_or_else(|| json!([]));
    let bookings = ops.get("bookings").cloned().unwrap_or_else(|| json!([]));
    let activity = ops.get("activity").cloned().unwrap_or_else(|| json!([]));
    let schedule = ops
        .get("project_schedule")
        .cloned()
        .unwrap_or_else(|| json!({}));
    if let Some(obj) = screen.as_object_mut() {
        obj.insert("today".into(), today);
        obj.insert("people".into(), people);
        obj.insert("equipment".into(), equipment);
        obj.insert("bookings".into(), bookings);
    }
    if let Some(projects) = screen.get_mut("projects").and_then(|v| v.as_array_mut()) {
        for project in projects.iter_mut() {
            let eid = project
                .get("eid")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let own_schedule = schedule
                .get(&eid)
                .cloned()
                .unwrap_or_else(|| json!({"current": [], "upcoming": [], "past": []}));
            let own_activity: Vec<Value> = activity
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|row| row.get("project_id").and_then(|v| v.as_str()) == Some(eid.as_str()))
                .collect();
            if let Some(notes) = project.get_mut("notes").and_then(|v| v.as_array_mut()) {
                notes.retain(|note| note.get("kind").and_then(|v| v.as_str()) != Some("schedule"));
            }
            if let Some(obj) = project.as_object_mut() {
                obj.insert("schedule".into(), own_schedule);
                obj.insert("activity".into(), json!(own_activity));
            }
        }
    }
    if let Some(extra) = ops.get("coming").and_then(|v| v.as_array()) {
        for item in extra {
            let bucket = item
                .get("bucket")
                .and_then(|v| v.as_str())
                .unwrap_or("later");
            let mut card = item.clone();
            if let Some(obj) = card.as_object_mut() {
                obj.remove("bucket");
            }
            if let Some(list) = screen
                .pointer_mut(&format!("/coming/{bucket}"))
                .and_then(|v| v.as_array_mut())
            {
                list.push(card);
            }
        }
    }
}

pub fn schedule_sentence(
    verb: &str,
    person: &str,
    equipment: &str,
    project: &str,
    location: &str,
    start: &str,
    end: &str,
) -> String {
    let who = match (person.is_empty(), equipment.is_empty()) {
        (false, false) => format!("{person} and {equipment}"),
        (false, true) => person.to_string(),
        (true, false) => equipment.to_string(),
        (true, true) => "Crew".to_string(),
    };
    let place = match (project.is_empty(), location.is_empty()) {
        (true, true) => "the project".to_string(),
        (false, true) => project.to_string(),
        (true, false) => location.to_string(),
        (false, false) => format!("{project}, {location}"),
    };
    format!(
        "{verb} {who} on {place}, {} – {}.",
        format_us(start),
        format_us(end)
    )
}

pub fn describe_booking(
    fields: &[FieldRow],
    booking_id: &str,
    verb: &str,
) -> Option<(String, String)> {
    let loaded = load(fields);
    let booking = loaded.bookings.iter().find(|b| b.id == booking_id)?;
    let person = person_of(&loaded.people, &booking.person_id)
        .map(|p| p.name.as_str())
        .unwrap_or("");
    let equipment = equipment_of(&loaded.equipment, &booking.equipment_id)
        .map(|e| e.name.as_str())
        .unwrap_or("");
    let project = project_of(&loaded.projects, &booking.project_id);
    let project_name = project.map(|p| p.name.as_str()).unwrap_or("");
    let body = schedule_sentence(
        verb,
        person,
        equipment,
        project_name,
        &booking.site_location,
        &booking.start_date,
        &booking.end_date,
    );
    Some((booking.project_id.clone(), body))
}

/// Conflicts for a booking that is not saved yet, or for an edit (`ignore_id`).
pub fn preview_conflicts(
    fields: &[FieldRow],
    ignore_id: &str,
    person_id: &str,
    equipment_id: &str,
    start_date: &str,
    end_date: &str,
) -> Vec<Value> {
    let loaded = load(fields);
    let candidate = BookingRow {
        id: if ignore_id.is_empty() {
            "preview".to_string()
        } else {
            ignore_id.to_string()
        },
        project_id: String::new(),
        site_location: String::new(),
        person_id: person_id.to_string(),
        equipment_id: equipment_id.to_string(),
        start_date: start_date.to_string(),
        end_date: end_date.to_string(),
        notes: String::new(),
        removed: false,
    };
    let mut out = Vec::new();
    for other in &loaded.bookings {
        if other.id == ignore_id {
            continue;
        }
        let Some(share) = share_kind(&candidate, other) else {
            continue;
        };
        let person = person_of(&loaded.people, &other.person_id);
        let machine = equipment_of(&loaded.equipment, &other.equipment_id);
        let project = project_of(&loaded.projects, &other.project_id);
        out.push(json!({
            "id": other.id,
            "share": share,
            "person_name": person.map(|p| p.name.as_str()).unwrap_or(""),
            "equipment_name": machine.map(|e| e.name.as_str()).unwrap_or(""),
            "project_name": project.map(|p| p.name.as_str()).unwrap_or(""),
            "start_date": other.start_date,
            "end_date": other.end_date,
            "start_us": format_us(&other.start_date),
            "end_us": format_us(&other.end_date),
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(id: &str, name: &str) -> PersonRow {
        PersonRow {
            id: id.into(),
            name: name.into(),
            role: "Operator".into(),
            phone: "307-555-0100".into(),
            home_base: "Rawlins yard".into(),
            notes: String::new(),
            archived: false,
        }
    }

    fn machine(id: &str, name: &str, in_shop: bool) -> EquipmentRow {
        EquipmentRow {
            id: id.into(),
            name: name.into(),
            unit_id: "04".into(),
            equipment_type: "Dozer".into(),
            home_base: "Rawlins yard".into(),
            in_shop,
            notes: String::new(),
            archived: false,
        }
    }

    fn booking(
        id: &str,
        person_id: &str,
        equipment_id: &str,
        start: &str,
        end: &str,
    ) -> BookingRow {
        BookingRow {
            id: id.into(),
            project_id: "p1".into(),
            site_location: "Carbon County".into(),
            person_id: person_id.into(),
            equipment_id: equipment_id.into(),
            start_date: start.into(),
            end_date: end.into(),
            notes: String::new(),
            removed: false,
        }
    }

    #[test]
    fn dates_roll_the_month_and_reject_impossible_days() {
        assert!(parse_iso_date("2026-11-26").is_some());
        assert!(parse_iso_date("2026-02-31").is_none());
        assert!(parse_iso_date("2026-11-26T00:00:00").is_none());
        assert_eq!(add_iso_days("2026-11-30", 1).as_deref(), Some("2026-12-01"));
        assert_eq!(add_iso_days("2024-02-28", 1).as_deref(), Some("2024-02-29"));
        assert_eq!(add_iso_days("2024-02-29", 1).as_deref(), Some("2024-03-01"));
        assert_eq!(format_us("2026-11-26"), "11/26/2026");
    }

    #[test]
    fn overlap_is_inclusive_and_needs_a_shared_person_or_machine() {
        let a = booking("a", "mara", "dozer", "2026-11-26", "2026-11-28");
        let touch = booking("b", "mara", "", "2026-11-28", "2026-11-30");
        let gap = booking("c", "mara", "", "2026-11-29", "2026-11-30");
        let other = booking("d", "ben", "excavator", "2026-11-26", "2026-11-28");
        let same_machine = booking("e", "", "dozer", "2026-11-27", "2026-11-27");
        let blank = booking("f", "", "", "2026-11-26", "2026-11-28");
        let blank_too = booking("g", "", "", "2026-11-26", "2026-11-28");
        assert_eq!(share_kind(&a, &touch), Some("person"));
        assert_eq!(share_kind(&a, &gap), None);
        assert_eq!(share_kind(&a, &other), None);
        assert_eq!(share_kind(&a, &same_machine), Some("equipment"));
        assert_eq!(share_kind(&blank, &blank_too), None);
        let mut removed = touch.clone();
        removed.removed = true;
        assert_eq!(share_kind(&a, &removed), None);
        assert!(!ranges_overlap(
            "2026-11-26",
            "2026-11-27",
            "2026-11-28",
            "2026-11-30"
        ));
        assert!(ranges_overlap(
            "2026-11-26",
            "2026-11-28",
            "2026-11-28",
            "2026-11-30"
        ));
    }

    #[test]
    fn person_status_and_next_open_follow_contiguous_bookings() {
        let today = "2026-11-26";
        let current = booking("a", "mara", "", "2026-11-26", "2026-11-28");
        let next = booking("b", "mara", "", "2026-11-29", "2026-11-30");
        let later = booking("c", "mara", "", "2026-12-10", "2026-12-12");
        let spans = vec![
            (current.start_date.clone(), current.end_date.clone()),
            (next.start_date.clone(), next.end_date.clone()),
            (later.start_date.clone(), later.end_date.clone()),
        ];
        assert_eq!(person_status(true, true), "On site");
        assert_eq!(next_free(&spans, today).as_deref(), Some("2026-12-01"));

        let future = [("2026-12-01".to_string(), "2026-12-03".to_string())];
        assert_eq!(person_status(false, true), "Booked");
        assert_eq!(next_free(&future, today).as_deref(), Some("2026-12-04"));
        assert_eq!(person_status(false, false), "Available");
        assert_eq!(next_free(&[], today), None);
        assert_eq!(open_label(None), "Available now");

        let gapped = [
            ("2026-11-26".to_string(), "2026-11-28".to_string()),
            ("2026-12-02".to_string(), "2026-12-04".to_string()),
        ];
        assert_eq!(next_free(&gapped, today).as_deref(), Some("2026-11-29"));
    }

    #[test]
    fn equipment_in_shop_wins_and_operator_comes_from_today() {
        assert_eq!(equipment_status(true, true), "In shop");
        assert_eq!(equipment_status(false, true), "On site");
        assert_eq!(equipment_status(false, false), "Available");
        let people = vec![person("mara", "Mara Ellis"), person("ben", "Ben Holt")];
        let equipment = vec![machine("dozer", "Dozer 6", false)];
        let projects = vec![ProjectRow {
            id: "p1".into(),
            name: "South ridge".into(),
            site: "Carbon County".into(),
        }];
        let bookings = vec![
            booking("past", "ben", "dozer", "2026-11-01", "2026-11-02"),
            booking("now", "mara", "dozer", "2026-11-26", "2026-11-28"),
            booking("later", "ben", "dozer", "2026-12-01", "2026-12-02"),
        ];
        let view = booking_json(&bookings[1], &people, &equipment, &projects, &bookings);
        assert_eq!(view["person_name"], json!("Mara Ellis"));
        assert_eq!(view["overlap"], json!(false));
        let overlapping = booking("clash", "mara", "", "2026-11-27", "2026-11-27");
        let with = vec![bookings[1].clone(), overlapping];
        let flagged = booking_json(&with[0], &people, &equipment, &projects, &with);
        assert_eq!(flagged["overlap"], json!(true));
        assert_eq!(flagged["conflicts"][0]["share"], json!("person"));
    }

    #[test]
    fn build_ops_buckets_and_activity() {
        let mut fields = Vec::new();
        let push =
            |fields: &mut Vec<FieldRow>, entity: &str, eid: &str, field: &str, value: Value| {
                fields.push(FieldRow {
                    entity: entity.into(),
                    eid: eid.into(),
                    field: field.into(),
                    value,
                    hlc: "1".into(),
                    event_id: "1".into(),
                });
            };
        push(&mut fields, "project", "p1", "name", json!("South ridge"));
        push(&mut fields, "project", "p1", "site", json!("Carbon County"));
        push(&mut fields, "person", "mara", "name", json!("Mara Ellis"));
        push(
            &mut fields,
            "person",
            "mara",
            "home_base",
            json!("Rawlins yard"),
        );
        push(&mut fields, "equipment", "dozer", "name", json!("Dozer 6"));
        push(&mut fields, "equipment", "dozer", "in_shop", json!(false));
        push(
            &mut fields,
            "equipment",
            "truck",
            "name",
            json!("Haul truck"),
        );
        push(&mut fields, "equipment", "truck", "in_shop", json!(true));
        push(
            &mut fields,
            "equipment",
            "truck",
            "home_base",
            json!("Casper yard"),
        );
        push(&mut fields, "booking", "b1", "project_id", json!("p1"));
        push(&mut fields, "booking", "b1", "person_id", json!("mara"));
        push(&mut fields, "booking", "b1", "equipment_id", json!("dozer"));
        push(
            &mut fields,
            "booking",
            "b1",
            "site_location",
            json!("Carbon County"),
        );
        push(
            &mut fields,
            "booking",
            "b1",
            "start_date",
            json!("2026-11-26"),
        );
        push(
            &mut fields,
            "booking",
            "b1",
            "end_date",
            json!("2026-11-28"),
        );
        push(&mut fields, "booking", "gone", "project_id", json!("p1"));
        push(&mut fields, "booking", "gone", "person_id", json!("mara"));
        push(
            &mut fields,
            "booking",
            "gone",
            "start_date",
            json!("2026-11-26"),
        );
        push(
            &mut fields,
            "booking",
            "gone",
            "end_date",
            json!("2026-11-28"),
        );
        push(&mut fields, "booking", "gone", "removed", json!(true));
        push(&mut fields, "note", "n1", "project_id", json!("p1"));
        push(&mut fields, "note", "n1", "kind", json!("schedule"));
        push(
            &mut fields,
            "note",
            "n1",
            "body",
            json!("Booked Mara Ellis."),
        );
        push(
            &mut fields,
            "note",
            "n1",
            "created_ms",
            json!(1_763_000_000_000_u64),
        );

        let now = crate::view::civil_to_unix_ms(2026, 11, 26, 12, 0, 0, 0);
        let ops = build_ops(&fields, now, 0);
        assert_eq!(ops["today"], json!("2026-11-26"));
        assert_eq!(ops["people"][0]["status"], json!("On site"));
        assert_eq!(ops["people"][0]["current_project"], json!("South ridge"));
        assert_eq!(ops["people"][0]["next_open"], json!("11/29/2026"));
        assert_eq!(ops["equipment"][0]["name"], json!("Dozer 6"));
        assert_eq!(ops["equipment"][0]["status"], json!("On site"));
        assert_eq!(ops["equipment"][0]["current_operator"], json!("Mara Ellis"));
        let truck = ops["equipment"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == json!("Haul truck"))
            .unwrap();
        assert_eq!(truck["status"], json!("In shop"));
        assert_eq!(truck["current_operator"], json!("Unassigned"));
        assert_eq!(truck["where_now"], json!("Casper yard · In shop"));
        assert_eq!(truck["free_next"], json!("Available now"));
        assert_eq!(ops["bookings"].as_array().unwrap().len(), 1);
        assert_eq!(
            ops["project_schedule"]["p1"]["current"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(ops["activity"][0]["text"], json!("Booked Mara Ellis."));
        let conflicts = preview_conflicts(&fields, "", "mara", "", "2026-11-27", "2026-11-27");
        assert_eq!(conflicts.len(), 1);
        let ignored = preview_conflicts(&fields, "b1", "mara", "dozer", "2026-11-26", "2026-11-28");
        assert!(ignored.is_empty());
    }
}
