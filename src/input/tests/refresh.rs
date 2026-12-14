use super::*;
use crate::test_support::{buffer_text, draw_app};
use jiff::{
    civil::{date, Date},
    ToSpan,
};

fn day(d: i8) -> Date {
    date(2025, 6, d)
}

// @spec AN-008
#[test]
fn analytics_recompute_when_the_date_changes_while_shown() {
    let conn = memory_db();
    insert_raw(&conn, "2025-06-15", "07:00:00", 2.0);
    let mut app = App::new();
    app.switch_to_screen(Screen::Analytics);
    load_analytics_for(&mut app, &conn, day(15));
    assert_eq!(app.analytics_state.analytics.current_streak, 1);

    // Same day: nothing to do.
    refresh_analytics_if_stale(&mut app, &conn, day(15));
    assert_eq!(app.analytics_state.computed_for, Some(day(15)));

    // Two days later the streak has lapsed.
    refresh_analytics_if_stale(&mut app, &conn, day(17));
    assert_eq!(app.analytics_state.computed_for, Some(day(17)));
    assert_eq!(app.analytics_state.analytics.current_streak, 0);
}

// @spec AN-008
#[test]
fn analytics_are_not_recomputed_while_another_screen_is_shown() {
    let conn = memory_db();
    let mut app = App::new();
    app.switch_to_screen(Screen::Analytics);
    load_analytics_for(&mut app, &conn, day(15));
    app.switch_to_screen(Screen::RunList);
    refresh_analytics_if_stale(&mut app, &conn, day(17));
    assert_eq!(app.analytics_state.computed_for, Some(day(15)));
}

/// A run date `days` from the real local today, as stored in the database.
fn local_date(days: i64) -> String {
    (ZonedDateTime::now().date() + days.days())
        .strftime("%Y-%m-%d")
        .to_string()
}

// @spec AN-008
#[test]
fn opening_analytics_recomputes_from_the_full_history_as_of_today() {
    let conn = memory_db();
    insert_raw(&conn, "2001-03-04", "07:00:00", 2.0);
    // Far enough ahead to stay in the future even if midnight passes mid-test.
    insert_raw(&conn, &local_date(30), "07:00:00", 50.0);
    let mut app = App::new();

    // Esc → 3 from Quick Entry, where a bare `3` would be typed into the form.
    handle_key_event(&mut app, key(KeyCode::Esc), &conn);
    handle_key_event(&mut app, ch('3'), &conn);
    assert_eq!(app.screen, Screen::Analytics);
    assert_eq!(app.analytics_state.error_message, None);
    let a = &app.analytics_state.analytics;
    assert_eq!(
        a.total_runs, 1,
        "future runs are not part of today's history"
    );
    assert_eq!(a.total_distance, 2.0);
    let today_before = ZonedDateTime::now().date();

    // A run added later is picked up when the screen is opened again with `3`.
    insert_raw(&conn, "2001-03-05", "07:00:00", 3.0);
    handle_key_event(&mut app, ch('2'), &conn);
    assert_eq!(app.screen, Screen::RunList);
    handle_key_event(&mut app, ch('3'), &conn);
    assert_eq!(app.screen, Screen::Analytics);
    let a = &app.analytics_state.analytics;
    assert_eq!(a.total_runs, 2);
    assert_eq!(a.total_distance, 5.0);
    assert_eq!(a.longest_streak, 2);
    let trend_end = a.recent_trend.last().expect("trend").date;
    let today_after = ZonedDateTime::now().date();
    assert!(
        trend_end == today_before || trend_end == today_after,
        "trend ends {trend_end}, not today"
    );
    assert!(buffer_text(&draw_app(&mut app, 100, 50)).contains("Total Runs: 2"));
}
