//! Tests for reading and writing runs.

use super::*;
use crate::test_support::{insert_raw, memory_db, raw_row, raw_text, raw_time, scalar};
use jiff::civil;

fn run_at(time: Time) -> Run {
    Run::new(civil::date(2026, 10, 1), time, 2.0, None).unwrap()
}

fn run_on(date: (i16, i8, i8), time: (i8, i8, i8), miles: f64, note: Option<&str>) -> Run {
    Run::new(
        civil::date(date.0, date.1, date.2),
        civil::time(time.0, time.1, time.2, 0),
        miles,
        note.map(str::to_string),
    )
    .unwrap()
}

/// Ids of every stored run, in the order the full history returns them.
fn history_ids(conn: &Connection) -> Vec<i64> {
    let runs = get_all_runs(conn).unwrap();
    runs.iter().map(|r| r.id.unwrap()).collect()
}

// @spec STORE-013
#[test]
fn read_accepts_fractional_start_times_and_truncates_them() {
    let conn = memory_db();
    insert_raw(&conn, "2026-10-01", "11:51:04.165846", 1.5);
    let runs = get_all_runs(&conn).unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].time_started, civil::time(11, 51, 4, 0));
    assert_eq!(runs[0].time_started.subsec_nanosecond(), 0);
}

// @spec STORE-015
#[test]
fn unreadable_row_fails_the_read_naming_id_field_and_value() {
    let conn = memory_db();
    insert_raw(&conn, "2026-10-01", "07:00:00", 1.0);
    let bad = insert_raw(&conn, "2026-13-45", "07:00:00", 1.0);
    let err = format!("{:#}", get_all_runs(&conn).unwrap_err());
    assert!(err.contains(&format!("Run {bad}")), "{err}");
    assert!(err.contains("date"), "{err}");
    assert!(err.contains("\"2026-13-45\""), "{err}");
}

// @spec STORE-015
#[test]
fn unreadable_value_is_quoted_with_control_characters_escaped() {
    let conn = memory_db();
    insert_raw(&conn, "2026-10-01", "bad\nvalue", 1.0);
    let err = format!("{:#}", get_all_runs(&conn).unwrap_err());
    assert!(err.contains("start time"), "{err}");
    assert!(err.contains("\"bad\\nvalue\""), "{err}");
    assert!(!err.contains('\n'), "{err}");
}

// @spec STORE-012
#[test]
fn full_history_is_ordered_by_date_then_start_time_descending() {
    let conn = memory_db();
    let a = insert_run(&conn, &run_on((2026, 10, 1), (18, 0, 0), 1.0, None)).unwrap();
    let b = insert_run(&conn, &run_on((2026, 10, 3), (6, 0, 0), 1.0, None)).unwrap();
    let c = insert_run(&conn, &run_on((2026, 10, 1), (6, 0, 0), 1.0, None)).unwrap();
    let d = insert_run(&conn, &run_on((2026, 10, 3), (19, 30, 0), 1.0, None)).unwrap();
    let e = insert_run(&conn, &run_on((2025, 12, 31), (23, 0, 0), 1.0, None)).unwrap();
    assert_eq!(history_ids(&conn), vec![d, b, a, c, e]);
}

// @spec STORE-015
#[test]
fn unreadable_distance_fails_the_read_naming_the_run() {
    let conn = memory_db();
    conn.execute(
        "INSERT INTO runs (date, time_started, distance_miles, note, created_at)
         VALUES ('2026-10-01', '07:00:00', 'abc', NULL, '2026-01-01T00:00:00+00:00')",
        [],
    )
    .unwrap();
    let id = conn.last_insert_rowid();
    let err = format!("{:#}", get_all_runs(&conn).unwrap_err());
    assert!(
        err.contains(&format!("Run {id} has an unreadable distance")),
        "{err}"
    );
    assert!(err.contains("\"abc\""), "{err}");
}

// @spec STORE-008
#[test]
fn read_accepts_creation_timestamps_with_z_or_numeric_utc_offset() {
    let conn = memory_db();
    conn.execute_batch(
        "INSERT INTO runs (date, time_started, distance_miles, note, created_at) VALUES
             ('2026-10-01', '07:00:00', 1.0, NULL, '2026-01-01T12:30:00.25Z'),
             ('2026-10-02', '07:00:00', 1.0, NULL, '2026-01-01T12:30:00.25+00:00'),
             ('2026-10-03', '07:00:00', 1.0, NULL, '2026-01-01T07:30:00.25-05:00');",
    )
    .unwrap();
    let runs = get_all_runs(&conn).unwrap();
    assert_eq!(runs.len(), 3);
    assert_eq!(runs[0].created_at, runs[1].created_at);
    assert_eq!(runs[1].created_at, runs[2].created_at);
}

/// The write was rejected as a duplicate of an existing run's date and start time.
fn assert_duplicate(err: &anyhow::Error, (y, m, d): (i16, i8, i8), (h, min, sec): (i8, i8, i8)) {
    match err.downcast_ref::<StorageError>() {
        Some(StorageError::DuplicateStart { date, time }) => {
            assert_eq!(*date, civil::date(y, m, d));
            assert_eq!(*time, civil::time(h, min, sec, 0));
        }
        _ => panic!("not a DuplicateStart error: {err:#}"),
    }
}

// @spec STORE-007
#[test]
fn insert_and_update_store_whole_second_start_times() {
    let conn = memory_db();
    let precise = civil::time(7, 15, 30, 165_846_000);
    let id = insert_run(&conn, &run_at(precise)).unwrap();
    assert_eq!(raw_time(&conn, id), "07:15:30");

    let mut edited = run_at(civil::time(8, 0, 1, 5));
    edited.id = Some(id);
    update_run(&conn, &edited).unwrap();
    assert_eq!(raw_time(&conn, id), "08:00:01");
}

// @spec STORE-004
#[test]
fn schema_requires_every_field_except_the_note() {
    let conn = memory_db();
    let columns = scalar(
        &conn,
        "SELECT group_concat(name || ' ' || type || ' ' || \"notnull\" || ' ' || pk, ', ')
         FROM pragma_table_info('runs')",
    );
    assert_eq!(
        columns,
        "id INTEGER 0 1, date TEXT 1 0, time_started TEXT 1 0, \
         distance_miles REAL 1 0, note TEXT 0 0, created_at TEXT 1 0"
    );

    let sql = "INSERT INTO runs (date, time_started, distance_miles, created_at) VALUES";
    for values in [
        "NULL, 't', 1, 'c'",
        "'d', NULL, 1, 'c'",
        "'d', 't', NULL, 'c'",
        "'d', 't', 1, NULL",
    ] {
        let result = conn.execute(&format!("{sql} ({values})"), []);
        assert!(result.is_err(), "accepted {values}");
    }
}

// @spec STORE-005
#[test]
fn insert_with_duplicate_date_and_start_time_is_rejected() {
    let conn = memory_db();
    insert_run(&conn, &run_on((2026, 10, 1), (7, 0, 0), 1.0, None)).unwrap();
    let dup = run_on((2026, 10, 1), (7, 0, 0), 5.0, Some("again"));
    let err = insert_run(&conn, &dup).unwrap_err();
    assert_duplicate(&err, (2026, 10, 1), (7, 0, 0));
    assert_eq!(history_ids(&conn).len(), 1);
}

// @spec STORE-005
#[test]
fn update_onto_another_runs_date_and_start_time_is_rejected() {
    let conn = memory_db();
    insert_run(&conn, &run_on((2026, 10, 1), (7, 0, 0), 1.0, None)).unwrap();
    let id = insert_run(&conn, &run_on((2026, 10, 2), (8, 0, 0), 2.0, None)).unwrap();
    let mut edited = run_on((2026, 10, 1), (7, 0, 0), 2.0, None);
    edited.id = Some(id);
    let err = update_run(&conn, &edited).unwrap_err();
    assert_duplicate(&err, (2026, 10, 1), (7, 0, 0));
    assert_eq!(raw_text(&conn, id, "date"), "2026-10-02");
    assert_eq!(raw_time(&conn, id), "08:00:00");
}

// @spec STORE-006
#[test]
fn date_is_stored_as_zero_padded_local_calendar_text() {
    let conn = memory_db();
    let id = insert_run(&conn, &run_on((2026, 3, 5), (23, 59, 59), 1.0, None)).unwrap();
    assert_eq!(raw_text(&conn, id, "date"), "2026-03-05");

    let mut edited = run_on((2027, 1, 9), (0, 0, 0), 1.0, None);
    edited.id = Some(id);
    update_run(&conn, &edited).unwrap();
    assert_eq!(raw_text(&conn, id, "date"), "2027-01-09");
}

// @spec STORE-008
#[test]
fn creation_timestamp_is_stored_as_utc_rfc3339_at_creation() {
    let conn = memory_db();
    let before = Timestamp::now();
    let run = run_on((2026, 10, 1), (7, 0, 0), 1.0, None);
    let after = Timestamp::now();
    let id = insert_run(&conn, &run).unwrap();

    let stored = raw_text(&conn, id, "created_at");
    let parsed: Timestamp = stored.parse().unwrap();
    assert_eq!(parsed, run.created_at);
    assert!(before <= run.created_at && run.created_at <= after);
}

// @spec STORE-008
#[test]
fn creation_timestamp_is_written_with_a_z_suffix() {
    let conn = memory_db();
    let id = insert_run(&conn, &run_on((2026, 10, 1), (7, 0, 0), 1.0, None)).unwrap();
    let stored = raw_text(&conn, id, "created_at");
    assert!(stored.ends_with('Z'), "{stored}");
}

// @spec STORE-009
#[test]
fn saving_a_new_run_inserts_it_with_a_new_id() {
    let conn = memory_db();
    let first = insert_run(&conn, &run_on((2026, 10, 1), (7, 0, 0), 1.0, None)).unwrap();
    let second = insert_run(&conn, &run_on((2026, 10, 2), (7, 0, 0), 2.0, None)).unwrap();
    assert_ne!(first, second);
    assert_eq!(history_ids(&conn), vec![second, first]);
}

// @spec STORE-010
#[test]
fn update_changes_fields_by_id_and_keeps_id_and_creation_timestamp() {
    let conn = memory_db();
    let other = insert_run(&conn, &run_on((2026, 9, 1), (6, 0, 0), 1.0, Some("keep"))).unwrap();
    let id = insert_run(&conn, &run_on((2026, 10, 1), (7, 0, 0), 1.0, None)).unwrap();
    let other_before = raw_row(&conn, other);
    let created = raw_text(&conn, id, "created_at");

    let mut edited = run_on((2026, 10, 4), (9, 15, 30), 6.5, Some("tempo"));
    edited.id = Some(id);
    edited.created_at = "2030-01-01T00:00:00Z".parse().unwrap();
    update_run(&conn, &edited).unwrap();

    let expected = format!("2026-10-04 09:15:30 6.5 tempo {created}");
    assert_eq!(raw_row(&conn, id), expected);
    assert_eq!(raw_row(&conn, other), other_before);
    assert_eq!(history_ids(&conn), vec![id, other]);
}

// @spec STORE-011
#[test]
fn delete_removes_only_the_run_with_that_id() {
    let conn = memory_db();
    let keep = insert_run(&conn, &run_on((2026, 10, 1), (7, 0, 0), 1.0, None)).unwrap();
    let gone = insert_run(&conn, &run_on((2026, 10, 2), (7, 0, 0), 2.0, None)).unwrap();
    delete_run(&conn, gone).unwrap();
    assert_eq!(history_ids(&conn), vec![keep]);
}
