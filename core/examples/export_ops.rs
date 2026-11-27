//! Write one screen payload for the People, Equipment, and Calendar shots.
//! The clock is fixed so the sample bookings land in November 2026.

use std::sync::Arc;

use reclamation_core::{civil_to_unix_ms, Core, ManualClock};
use serde_json::json;

fn main() {
    let dir = tempfile::tempdir().expect("temp dir");
    let now = civil_to_unix_ms(2026, 11, 26, 12, 0, 0, 0);
    let mut core = Core::open(dir.path(), "laptop", Arc::new(ManualClock::new(now))).expect("open");
    core.seed_sample(&json!({"now_ms": now, "tz_offset_min": 0}))
        .expect("seed");
    let screen = core.screen(now, 0).expect("screen");
    println!("{}", serde_json::to_string(&screen).expect("json"));
}
