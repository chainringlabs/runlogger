//! Tests for Quick Entry key handling and submit flow.

use super::*;

use crate::test_support::{ch, insert_raw, key, memory_db, press, type_text};
use jiff::{
    civil::{date, time, Date, DateTime},
    ZonedDateTime,
};

mod form;
mod submit;

/// Asserts `date`/`time` are strictly `YYYY-MM-DD`/`HH:MM:SS` and within a few
/// seconds of the local clock (tolerant of midnight and second boundaries).
fn assert_is_now(date: &str, time: &str) {
    assert_eq!(date.len(), 10, "{date:?}");
    assert_eq!(time.len(), 8, "{time:?}");
    let shown = DateTime::strptime("%Y-%m-%d %H:%M:%S", format!("{date} {time}"))
        .unwrap_or_else(|e| panic!("{date:?} {time:?}: {e}"));
    let now = ZonedDateTime::now().datetime();
    let gap = now.duration_since(shown).as_secs().abs();
    assert!(gap <= 5, "{shown} is {gap}s away from {now}");
}

fn snapshot(state: &QuickEntryState) -> (String, String, String, String, Option<i64>) {
    (
        state.date.clone(),
        state.time.clone(),
        state.distance.clone(),
        state.note.clone(),
        state.editing_run_id,
    )
}

fn fill(app: &mut App, date: &str, time: &str, distance: &str, note: &str) {
    let state = &mut app.quick_entry_state;
    state.date = date.to_string();
    state.time = time.to_string();
    state.distance = distance.to_string();
    state.note = note.to_string();
}
