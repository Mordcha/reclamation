//! What the screens show. Built from the change log's current fields.
//!
//! Dates are friendly words ("Due Mon, Dec 14", "in 3 weeks", "2 days overdue").
//! Nothing here invents a permit number, a bond amount, or a project.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::error::Result;
use crate::index::{FieldRow, Index};

pub const PHASES: [&str; 9] = [
    "Planning",
    "Getting approvals",
    "Building",
    "Running",
    "Early cleanup",
    "Closing earthwork",
    "Final reseeding",
    "Watching regrowth",
    "Bond release",
];

const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

struct Record {
    eid: String,
    fields: BTreeMap<String, Value>,
}

pub fn build_screen(
    fields: &[FieldRow],
    index: &Index,
    now_ms: u64,
    tz_offset_min: i32,
    version: &str,
    stored_bytes: u64,
) -> Result<Value> {
    let mut grouped = group(fields);
    let mut projects = grouped.remove("project").unwrap_or_default();
    let todos = grouped.remove("todo").unwrap_or_default();
    let photos = grouped.remove("photo").unwrap_or_default();
    let notes = grouped.remove("note").unwrap_or_default();
    let approvals = grouped.remove("approval").unwrap_or_default();
    let people = grouped.remove("person").unwrap_or_default();
    let pairs = grouped.remove("pair").unwrap_or_default();
    let projects_with_pairs = pair_projects(fields);

    let mut project_views = Vec::new();
    let mut needs = Vec::new();
    let mut overdue = Vec::new();
    let mut week = Vec::new();
    let mut later = Vec::new();
    let mut photo_cards = Vec::new();

    projects.sort_by(|a, b| {
        text(&a.fields, "name")
            .cmp(text(&b.fields, "name"))
            .then(a.eid.cmp(&b.eid))
    });

    for project in &projects {
        let name = text(&project.fields, "name").to_string();
        let phase_name = {
            let raw = text(&project.fields, "phase");
            if PHASES.contains(&raw) {
                raw.to_string()
            } else if raw.is_empty() {
                "Planning".to_string()
            } else {
                raw.to_string()
            }
        };
        let phase = phase_index(&phase_name);
        let own_todos: Vec<&Record> = todos
            .iter()
            .filter(|t| text(&t.fields, "project_id") == project.eid)
            .collect();
        let own_photos: Vec<&Record> = photos
            .iter()
            .filter(|p| text(&p.fields, "project_id") == project.eid)
            .collect();
        let own_notes: Vec<&Record> = notes
            .iter()
            .filter(|n| text(&n.fields, "project_id") == project.eid)
            .collect();
        let own_approvals: Vec<&Record> = approvals
            .iter()
            .filter(|a| text(&a.fields, "project_id") == project.eid)
            .collect();
        let own_people: Vec<&Record> = people
            .iter()
            .filter(|p| text(&p.fields, "project_id") == project.eid)
            .collect();
        let mut own_pairs: Vec<&Record> = pairs
            .iter()
            .filter(|p| text(&p.fields, "project_id") == project.eid)
            .collect();
        own_pairs.sort_by(|a, b| {
            num_u64(&a.fields, "created_ms")
                .cmp(&num_u64(&b.fields, "created_ms"))
                .then(a.eid.cmp(&b.eid))
        });

        let mut related = vec![project.eid.clone()];
        for rec in own_todos
            .iter()
            .chain(own_photos.iter())
            .chain(own_notes.iter())
            .chain(own_approvals.iter())
            .chain(own_people.iter())
            .chain(own_pairs.iter())
        {
            related.push(rec.eid.clone());
        }
        let wall = index.max_wall_ms(&related)?;
        let updated = if wall == 0 {
            "Updated: just now".to_string()
        } else {
            format!("Updated: {}", day_words(wall, tz_offset_min))
        };

        let open = open_todos(&own_todos);
        let dated: Vec<OpenTodo> = open
            .iter()
            .filter(|t| t.due_ms.is_some())
            .cloned()
            .collect();
        let (next, when, left, status, next_todo, mark_done) =
            next_item(phase, &project.fields, &dated, now_ms, tz_offset_min);

        for item in &open {
            let card = match item.due_ms {
                Some(due) => {
                    let friendly = friendly_due(due, now_ms, tz_offset_min);
                    json!({
                        "project_eid": project.eid,
                        "project_name": name,
                        "todo_eid": item.eid,
                        "status": friendly.status,
                        "what": item.title,
                        "when": need_when(&friendly),
                        "delta": friendly.delta,
                    })
                }
                None => json!({
                    "project_eid": project.eid,
                    "project_name": name,
                    "todo_eid": item.eid,
                    "status": "ok",
                    "what": item.title,
                    "when": "No date yet",
                    "delta": 10_000,
                }),
            };
            match item.due_ms {
                Some(due) => {
                    let delta = day_delta(due, now_ms, tz_offset_min);
                    if delta < 0 {
                        overdue.push(card.clone());
                        needs.push(card);
                    } else if delta <= 7 {
                        week.push(card.clone());
                        needs.push(card);
                    } else {
                        later.push(card);
                    }
                }
                None => later.push(card),
            }
        }

        let mut photo_rows: Vec<&Record> = own_photos.clone();
        photo_rows.sort_by(|a, b| {
            num_u64(&a.fields, "taken_ms")
                .cmp(&num_u64(&b.fields, "taken_ms"))
                .then(a.eid.cmp(&b.eid))
        });
        let hero = text(&project.fields, "hero_sha256");
        let hero_sha = if !hero.is_empty() {
            Some(hero.to_string())
        } else {
            photo_rows
                .first()
                .map(|p| text(&p.fields, "sha256").to_string())
                .filter(|s| !s.is_empty())
        };

        if let Some(sha) = &hero_sha {
            let when = photo_rows
                .iter()
                .find(|p| text(&p.fields, "sha256") == sha)
                .and_then(|p| num_u64(&p.fields, "taken_ms"))
                .map(|ms| day_words(ms, tz_offset_min))
                .unwrap_or_else(|| "Photo date".to_string());
            photo_cards.push(json!({
                "project_eid": project.eid,
                "name": name,
                "sha": sha,
                "when": when,
                "scene": scene_for(&project.eid),
                "green": phase >= 4,
            }));
        }

        let groups = photo_groups(phase, &photo_rows, tz_offset_min);
        let (before, after) = before_after(&photo_rows, tz_offset_min);
        let pair_rows = pair_list(
            &own_pairs,
            &photo_rows,
            projects_with_pairs.contains(&project.eid),
            tz_offset_min,
        );

        let lat = num_f64(&project.fields, "lat");
        let lon = num_f64(&project.fields, "lon");
        let land = text(&project.fields, "land_manager");
        let bond = json!({
            "holder": text(&project.fields, "bond_holder"),
            "type": text(&project.fields, "bond_type"),
            "amount": text(&project.fields, "bond_amount"),
            "posted": text(&project.fields, "bond_posted"),
        });
        let bond_empty = ["bond_holder", "bond_type", "bond_amount", "bond_posted"]
            .iter()
            .all(|key| text(&project.fields, key).is_empty());
        let mut fill = Vec::new();
        let placed = (lat.is_some() && lon.is_some())
            || !text(&project.fields, "location_text").trim().is_empty();
        if !placed {
            fill.push("Add the location");
        }
        if land.is_empty() {
            fill.push("Add the land manager");
        }
        if own_approvals.is_empty() {
            fill.push("Add the permit date");
        }
        if bond_empty {
            fill.push("Add the bond details");
        }
        if text(&project.fields, "key_dates").is_empty() && dated.is_empty() {
            fill.push("Add key dates");
        }

        let approval_rows: Vec<Value> = own_approvals
            .iter()
            .map(|rec| {
                let word = {
                    let status = text(&rec.fields, "status");
                    if status.is_empty() {
                        "Waiting"
                    } else {
                        status
                    }
                };
                json!({
                    "eid": rec.eid,
                    "title": text(&rec.fields, "title"),
                    "issuer": text(&rec.fields, "issuer"),
                    "status": word,
                    "kind": status_kind(word),
                    "needed_by": text(&rec.fields, "needed_by"),
                })
            })
            .collect();
        let people_rows: Vec<Value> = own_people
            .iter()
            .map(|rec| json!({"eid": rec.eid, "role": text(&rec.fields, "role"), "name": text(&rec.fields, "name")}))
            .collect();
        let note_rows: Vec<Value> = own_notes
            .iter()
            .map(|rec| {
                let when = num_u64(&rec.fields, "created_ms")
                    .map(|ms| day_words(ms, tz_offset_min))
                    .unwrap_or_default();
                json!({
                    "eid": rec.eid,
                    "title": text(&rec.fields, "title"),
                    "body": text(&rec.fields, "body"),
                    "kind": text(&rec.fields, "kind"),
                    "when": when,
                })
            })
            .collect();

        project_views.push(json!({
            "eid": project.eid,
            "name": name,
            "site": text(&project.fields, "site"),
            "phase": phase,
            "phase_name": phase_name,
            "status": status,
            "next": next,
            "when": when,
            "left": left,
            "updated": updated,
            "hero_sha": hero_sha,
            "scene": scene_for(&project.eid),
            "green": phase >= 4,
            "lat": lat.map(|n| json!(n)).unwrap_or(Value::Null),
            "lon": lon.map(|n| json!(n)).unwrap_or(Value::Null),
            "location_text": text(&project.fields, "location_text"),
            "land_manager": land,
            "bond": bond,
            "key_dates": text(&project.fields, "key_dates"),
            "fill": fill,
            "next_todo": next_todo,
            "mark_done": mark_done,
            "approvals": approval_rows,
            "people": people_rows,
            "notes": note_rows,
            "groups": groups,
            "before": before,
            "after": after,
            "pairs": pair_rows,
            "metric": metric_line(phase, &project.fields),
        }));
    }

    sort_cards(&mut needs);
    sort_cards(&mut overdue);
    sort_cards(&mut week);
    sort_cards(&mut later);
    if needs.len() > 5 {
        needs.truncate(5);
    }
    strip_delta(&mut needs);
    strip_delta(&mut overdue);
    strip_delta(&mut week);
    strip_delta(&mut later);

    Ok(json!({
        "version": version,
        "sync": {
            "kind": "info",
            "word": "Not set up yet",
            "detail": "Sync will be set up later",
        },
        "storage": storage_line(stored_bytes),
        "projects": project_views,
        "needs": needs,
        "coming": {"overdue": overdue, "week": week, "later": later},
        "photo_cards": photo_cards,
    }))
}

fn strip_delta(cards: &mut [Value]) {
    for card in cards {
        if let Some(obj) = card.as_object_mut() {
            obj.remove("delta");
        }
    }
}

fn sort_cards(cards: &mut [Value]) {
    cards.sort_by(|a, b| {
        let da = a.get("delta").and_then(|v| v.as_i64()).unwrap_or(0);
        let db = b.get("delta").and_then(|v| v.as_i64()).unwrap_or(0);
        let na = a.get("project_name").and_then(|v| v.as_str()).unwrap_or("");
        let nb = b.get("project_name").and_then(|v| v.as_str()).unwrap_or("");
        let ta = a.get("what").and_then(|v| v.as_str()).unwrap_or("");
        let tb = b.get("what").and_then(|v| v.as_str()).unwrap_or("");
        da.cmp(&db).then(na.cmp(nb)).then(ta.cmp(tb))
    });
}

#[derive(Clone)]
struct OpenTodo {
    eid: String,
    title: String,
    due_ms: Option<u64>,
}

fn open_todos(todos: &[&Record]) -> Vec<OpenTodo> {
    let mut out = Vec::new();
    for todo in todos {
        if todo.fields.get("done").and_then(|v| v.as_bool()) == Some(true) {
            continue;
        }
        out.push(OpenTodo {
            eid: todo.eid.clone(),
            title: {
                let title = text(&todo.fields, "title");
                if title.is_empty() {
                    "Task".to_string()
                } else {
                    title.to_string()
                }
            },
            due_ms: num_u64(&todo.fields, "due_ms"),
        });
    }
    out.sort_by(|a, b| a.eid.cmp(&b.eid));
    out
}

fn next_item(
    phase: usize,
    fields: &BTreeMap<String, Value>,
    dated: &[OpenTodo],
    now_ms: u64,
    tz_offset_min: i32,
) -> (String, String, String, &'static str, Option<String>, bool) {
    if let Some(item) = dated.iter().min_by_key(|item| {
        let due = item.due_ms.unwrap_or(0);
        (day_delta(due, now_ms, tz_offset_min), item.eid.clone())
    }) {
        let friendly = friendly_due(item.due_ms.unwrap_or(0), now_ms, tz_offset_min);
        return (
            item.title.clone(),
            friendly.when,
            friendly.left,
            friendly.status,
            Some(item.eid.clone()),
            true,
        );
    }
    let metric = metric_line(phase, fields);
    let when = if metric.is_empty() {
        String::new()
    } else {
        metric
    };
    (
        phase_label(phase).to_string(),
        when,
        String::new(),
        "ok",
        None,
        false,
    )
}

fn phase_label(phase: usize) -> &'static str {
    match phase {
        0 => "Next study due",
        1 => "Approval needed by",
        2 => "Last inspection",
        3 => "Next inspection",
        4 => "Weed and erosion check",
        5 => "Regrading",
        6 => "Seeding window",
        7 => "Next monitoring visit",
        _ => "Agency visit",
    }
}

fn metric_line(phase: usize, fields: &BTreeMap<String, Value>) -> String {
    match phase {
        0 => text(fields, "studies_done").to_string(),
        2 => join_pair(
            text(fields, "acres_disturbed"),
            text(fields, "acres_planned"),
            "disturbed",
            "planned",
        ),
        3 => join_pair(
            text(fields, "acres_in_use"),
            text(fields, "acres_reseeded"),
            "in use",
            "reseeded",
        ),
        4 => text(fields, "acres_reseeded").to_string(),
        5 => text(fields, "regrading_done").to_string(),
        6 => text(fields, "seed_applied").to_string(),
        7 => text(fields, "seasons_done").to_string(),
        8 => text(fields, "release_requested").to_string(),
        _ => String::new(),
    }
}

fn join_pair(left: &str, right: &str, left_word: &str, right_word: &str) -> String {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => String::new(),
        (false, true) => format!("{left} {left_word}"),
        (true, false) => format!("{right} {right_word}"),
        (false, false) => format!("{left} {left_word} · {right} {right_word}"),
    }
}

fn photo_groups(phase: usize, photos: &[&Record], tz_offset_min: i32) -> Vec<Value> {
    let mut by_phase: BTreeMap<usize, Vec<Value>> = BTreeMap::new();
    for photo in photos {
        let sha = text(&photo.fields, "sha256");
        if sha.is_empty() {
            continue;
        }
        let name = text(&photo.fields, "phase");
        let idx = if name.is_empty() {
            phase
        } else {
            phase_index(name)
        };
        let when = num_u64(&photo.fields, "taken_ms")
            .map(|ms| day_words(ms, tz_offset_min))
            .unwrap_or_else(|| "Photo date".to_string());
        by_phase.entry(idx).or_default().push(json!({
            "eid": photo.eid,
            "sha": sha,
            "caption": text(&photo.fields, "caption"),
            "when": when,
            "scene": scene_for(&photo.eid),
            "green": idx >= 4,
        }));
    }
    by_phase
        .into_iter()
        .map(|(idx, rows)| {
            let label = if idx == phase {
                "This phase"
            } else if idx < phase {
                "Earlier"
            } else {
                "Later"
            };
            let phase_name = PHASES.get(idx).copied().unwrap_or("Planning");
            json!({"phase": idx, "phase_name": phase_name, "label": label, "photos": rows})
        })
        .collect()
}

fn pair_projects(fields: &[FieldRow]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for row in fields {
        if row.entity == "pair" && row.field == "project_id" {
            if let Some(id) = row.value.as_str() {
                if !id.is_empty() {
                    out.insert(id.to_string());
                }
            }
        }
    }
    out
}

fn pair_list(
    pairs: &[&Record],
    photos: &[&Record],
    already_recorded: bool,
    tz_offset_min: i32,
) -> Vec<Value> {
    let mut out: Vec<Value> = pairs
        .iter()
        .map(|pair| {
            json!({
                "eid": pair.eid,
                "label": text(&pair.fields, "label"),
                "legacy": false,
                "before": pair_side(photos, text(&pair.fields, "before_eid"), false, tz_offset_min),
                "after": pair_side(photos, text(&pair.fields, "after_eid"), true, tz_offset_min),
            })
        })
        .collect();
    if out.is_empty() && !already_recorded {
        if let Some(legacy) = legacy_pair(photos, tz_offset_min) {
            out.push(legacy);
        }
    }
    out
}

fn pair_side(photos: &[&Record], eid: &str, green: bool, tz_offset_min: i32) -> Value {
    if eid.is_empty() {
        return Value::Null;
    }
    let Some(photo) = photos.iter().find(|photo| photo.eid == eid) else {
        return Value::Null;
    };
    if text(&photo.fields, "sha256").is_empty() {
        return Value::Null;
    }
    photo_end(photo, green, tz_offset_min)
}

fn legacy_pair(photos: &[&Record], tz_offset_min: i32) -> Option<Value> {
    if photos.len() < 2 {
        return None;
    }
    let first = photos.first()?;
    let last = photos.last()?;
    if first.eid == last.eid {
        return None;
    }
    Some(json!({
        "eid": "",
        "label": "",
        "legacy": true,
        "before": photo_end(first, false, tz_offset_min),
        "after": photo_end(last, true, tz_offset_min),
    }))
}

fn before_after(photos: &[&Record], tz_offset_min: i32) -> (Value, Value) {
    if photos.len() < 2 {
        return (Value::Null, Value::Null);
    }
    let first = photos.first().unwrap();
    let last = photos.last().unwrap();
    if first.eid == last.eid {
        return (Value::Null, Value::Null);
    }
    (
        photo_end(first, false, tz_offset_min),
        photo_end(last, true, tz_offset_min),
    )
}

fn photo_end(photo: &Record, green: bool, tz_offset_min: i32) -> Value {
    let when = num_u64(&photo.fields, "taken_ms")
        .map(|ms| day_words(ms, tz_offset_min))
        .unwrap_or_else(|| "Photo date".to_string());
    json!({
        "eid": photo.eid,
        "sha": text(&photo.fields, "sha256"),
        "when": when,
        "scene": scene_for(&photo.eid),
        "green": green,
    })
}

fn need_when(friendly: &Friendly) -> String {
    if friendly.status == "late" {
        friendly.left.clone()
    } else {
        friendly.when.clone()
    }
}

struct Friendly {
    when: String,
    left: String,
    status: &'static str,
    delta: i64,
}

fn friendly_due(due_ms: u64, now_ms: u64, tz_offset_min: i32) -> Friendly {
    let delta = day_delta(due_ms, now_ms, tz_offset_min);
    let when = format!("Due {}", day_words(due_ms, tz_offset_min));
    let (left, status) = if delta < 0 {
        let days = -delta;
        let left = if days == 1 {
            "1 day overdue".to_string()
        } else {
            format!("{days} days overdue")
        };
        (left, "late")
    } else if delta == 0 {
        ("Due today".to_string(), "soon")
    } else if delta == 1 {
        ("in 1 day".to_string(), "soon")
    } else if delta < 7 {
        (format!("in {delta} days"), "soon")
    } else {
        let weeks = delta / 7;
        let left = if weeks == 1 {
            "in 1 week".to_string()
        } else {
            format!("in {weeks} weeks")
        };
        let status = if delta <= 7 { "info" } else { "ok" };
        (left, status)
    };
    Friendly {
        when,
        left,
        status,
        delta,
    }
}

fn day_delta(due_ms: u64, now_ms: u64, tz_offset_min: i32) -> i64 {
    day_index(due_ms, tz_offset_min) - day_index(now_ms, tz_offset_min)
}

fn day_index(ms: u64, tz_offset_min: i32) -> i64 {
    let adjusted = ms as i64 + i64::from(tz_offset_min) * 60_000;
    adjusted.div_euclid(86_400_000)
}

pub fn day_words(ms: u64, tz_offset_min: i32) -> String {
    let (y, m, d, weekday) = parts(ms, tz_offset_min);
    let month = MONTHS
        .get((m as usize).wrapping_sub(1))
        .copied()
        .unwrap_or("Jan");
    let day_name = WEEKDAYS.get(weekday).copied().unwrap_or("Sun");
    let _ = y;
    format!("{day_name}, {month} {d}")
}

fn parts(ms: u64, tz_offset_min: i32) -> (i32, u32, u32, usize) {
    let days = day_index(ms, tz_offset_min);
    let (y, m, d) = civil_from_days(days);
    let weekday = (days + 4).rem_euclid(7) as usize;
    (y, m, d, weekday)
}

pub fn civil_to_unix_ms(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    tz_offset_min: i32,
) -> u64 {
    let days = days_from_civil(year, month, day);
    let local = days * 86_400_000
        + i64::from(hour) * 3_600_000
        + i64::from(minute) * 60_000
        + i64::from(second) * 1000;
    let utc = local - i64::from(tz_offset_min) * 60_000;
    utc.max(0) as u64
}

pub(crate) fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let mut y = i64::from(year);
    let m = i64::from(month);
    let d = i64::from(day);
    if m <= 2 {
        y -= 1;
    }
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let month_adj = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * month_adj + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy as u64;
    era * 146097 + doe as i64 - 719468
}

pub(crate) fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

fn storage_line(bytes: u64) -> String {
    if bytes < 1024 {
        return "Under 1 KB on this device".to_string();
    }
    let kb = bytes / 1024;
    if kb < 1024 {
        return format!("{kb} KB on this device");
    }
    let tenths = (bytes * 10) / (1024 * 1024);
    format!("{}.{} MB on this device", tenths / 10, tenths % 10)
}

fn phase_index(name: &str) -> usize {
    PHASES.iter().position(|phase| *phase == name).unwrap_or(0)
}

fn status_kind(word: &str) -> &'static str {
    match word.to_ascii_lowercase().as_str() {
        "overdue" => "late",
        "due soon" => "soon",
        "this week" => "info",
        "on track" | "synced" => "ok",
        "done" | "approved" => "done",
        "waiting" => "info",
        _ => "info",
    }
}

fn scene_for(eid: &str) -> u32 {
    let mut n = 0u32;
    for byte in eid.bytes() {
        n = n.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    n % 4
}

fn group(fields: &[FieldRow]) -> BTreeMap<String, Vec<Record>> {
    let mut by_key: BTreeMap<(String, String), BTreeMap<String, Value>> = BTreeMap::new();
    for row in fields {
        by_key
            .entry((row.entity.clone(), row.eid.clone()))
            .or_default()
            .insert(row.field.clone(), row.value.clone());
    }
    let mut out: BTreeMap<String, Vec<Record>> = BTreeMap::new();
    for ((entity, eid), fields) in by_key {
        if fields.get("_deleted").and_then(|v| v.as_bool()) == Some(true) {
            continue;
        }
        out.entry(entity).or_default().push(Record { eid, fields });
    }
    out
}

fn text<'a>(fields: &'a BTreeMap<String, Value>, key: &str) -> &'a str {
    fields.get(key).and_then(|v| v.as_str()).unwrap_or("")
}

fn num_u64(fields: &BTreeMap<String, Value>, key: &str) -> Option<u64> {
    fields.get(key).and_then(|v| v.as_u64())
}

fn num_f64(fields: &BTreeMap<String, Value>, key: &str) -> Option<f64> {
    fields.get(key).and_then(|v| v.as_f64())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_epoch_and_known_monday() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        let dec14 = civil_to_unix_ms(2026, 12, 14, 12, 0, 0, 0);
        assert_eq!(day_words(dec14, 0), "Mon, Dec 14");
        let now = civil_to_unix_ms(2026, 11, 21, 12, 0, 0, 0);
        let friendly = friendly_due(dec14, now, 0);
        assert_eq!(friendly.when, "Due Mon, Dec 14");
        assert_eq!(friendly.left, "in 3 weeks");
        assert_eq!(friendly.status, "ok");
        assert_eq!(friendly.delta, 23);
    }

    #[test]
    fn overdue_uses_plain_words() {
        let now = civil_to_unix_ms(2026, 11, 21, 12, 0, 0, 0);
        let due = civil_to_unix_ms(2026, 11, 19, 8, 0, 0, 0);
        let friendly = friendly_due(due, now, 0);
        assert_eq!(friendly.left, "2 days overdue");
        assert_eq!(friendly.status, "late");
        let one = civil_to_unix_ms(2026, 11, 20, 8, 0, 0, 0);
        assert_eq!(friendly_due(one, now, 0).left, "1 day overdue");
    }
}
