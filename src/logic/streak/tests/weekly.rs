use super::run;
use crate::logic::streak::calculate_analytics;
use crate::models::analytics::Analytics;
use crate::models::run::Run;
use jiff::{
    civil::{date, Date},
    ToSpan,
};

/// A fixed Wednesday; its week runs Mon 2025-06-16 to Sun 2025-06-22.
fn today() -> Date {
    date(2025, 6, 18)
}

fn runs_on(days: &[Date]) -> Vec<Run> {
    days.iter().map(|&d| run(d, 2.0)).collect()
}

fn analytics(runs: &[Run], today: Date) -> Analytics {
    calculate_analytics(runs, today)
}

/// Mon, Wed and Fri of the week starting `monday`.
fn qualifying_week(monday: Date) -> Vec<Date> {
    vec![monday, monday + 2.days(), monday + 4.days()]
}

// @spec AN-017
#[test]
fn three_run_days_of_any_distance_qualify_a_week() {
    let mut runs = runs_on(&[date(2025, 6, 9), date(2025, 6, 11)]);
    runs.push(run(date(2025, 6, 15), 0.1)); // Sunday, a short run
    let a = analytics(&runs, today());
    assert_eq!(a.current_weekly_streak, 1);
    assert_eq!(a.longest_weekly_streak, 1);
}

// @spec AN-017
#[test]
fn several_runs_on_one_date_are_one_run_day() {
    let mut runs = runs_on(&[date(2025, 6, 9); 3]);
    runs.extend(runs_on(&[date(2025, 6, 10)]));
    let a = analytics(&runs, today());
    assert_eq!(a.current_weekly_streak, 0);
    assert_eq!(a.longest_weekly_streak, 0);
}

// @spec AN-017
#[test]
fn weeks_run_monday_through_sunday() {
    // Sat, Sun, then Mon: two run days in one week and one in the next.
    let runs = runs_on(&[date(2025, 6, 7), date(2025, 6, 8), date(2025, 6, 9)]);
    let a = analytics(&runs, today());
    assert_eq!(a.longest_weekly_streak, 0);

    // Mon through Sun of a single week: Sunday belongs to the Monday before it.
    let runs = runs_on(&[date(2025, 6, 9), date(2025, 6, 12), date(2025, 6, 15)]);
    assert_eq!(analytics(&runs, today()).longest_weekly_streak, 1);
}

// @spec AN-018
#[test]
fn an_unfinished_current_week_does_not_break_the_weekly_streak() {
    let mut days = qualifying_week(date(2025, 6, 2));
    days.extend(qualifying_week(date(2025, 6, 9)));
    days.push(date(2025, 6, 16)); // one run day so far this week
    let a = analytics(&runs_on(&days), today());
    assert_eq!(a.current_weekly_streak, 2);
    assert_eq!(a.week_run_days, 1);
}

// @spec AN-018
#[test]
fn a_qualifying_current_week_extends_the_weekly_streak() {
    let mut days = qualifying_week(date(2025, 6, 9));
    days.extend([date(2025, 6, 16), date(2025, 6, 17), date(2025, 6, 18)]);
    let a = analytics(&runs_on(&days), today());
    assert_eq!(a.current_weekly_streak, 2);
    assert_eq!(a.week_run_days, 3);
}

// @spec AN-018
#[test]
fn a_short_previous_week_breaks_the_weekly_streak() {
    let mut days = qualifying_week(date(2025, 5, 26));
    days.extend(qualifying_week(date(2025, 6, 2)));
    days.extend([date(2025, 6, 9), date(2025, 6, 10)]); // only two run days
    let a = analytics(&runs_on(&days), today());
    assert_eq!(a.current_weekly_streak, 0);
    assert_eq!(a.longest_weekly_streak, 2);
}

// @spec AN-019
#[test]
fn longest_weekly_streak_is_the_longest_run_of_consecutive_weeks() {
    let mut days = Vec::new();
    for monday in [date(2025, 4, 7), date(2025, 4, 14), date(2025, 4, 21)] {
        days.extend(qualifying_week(monday));
    }
    // Week of 04/28 skipped; then two more qualifying weeks.
    for monday in [date(2025, 5, 5), date(2025, 5, 12)] {
        days.extend(qualifying_week(monday));
    }
    let a = analytics(&runs_on(&days), today());
    assert_eq!(a.longest_weekly_streak, 3);
    assert_eq!(a.current_weekly_streak, 0);
}

// @spec AN-019
#[test]
fn weekly_streaks_run_across_a_year_boundary() {
    // The week of Mon 2025-12-29 spans New Year; Mon 2026-01-05 follows it.
    let days = [
        date(2025, 12, 22),
        date(2025, 12, 24),
        date(2025, 12, 26),
        date(2025, 12, 29),
        date(2025, 12, 31),
        date(2026, 1, 2),
        date(2026, 1, 5),
        date(2026, 1, 6),
        date(2026, 1, 7),
    ];
    let a = analytics(&runs_on(&days), date(2026, 1, 7));
    assert_eq!(a.current_weekly_streak, 3);
    assert_eq!(a.longest_weekly_streak, 3);
}

// @spec AN-019
#[test]
fn longest_weekly_streak_includes_a_qualifying_current_week() {
    let days = [date(2025, 6, 16), date(2025, 6, 17), date(2025, 6, 18)];
    assert_eq!(analytics(&runs_on(&days), today()).longest_weekly_streak, 1);
}

// @spec AN-015, AN-018
#[test]
fn future_runs_add_no_run_days_to_the_current_week() {
    let runs = runs_on(&[date(2025, 6, 16), date(2025, 6, 19), date(2025, 6, 20)]);
    let a = analytics(&runs, today());
    assert_eq!(a.week_run_days, 1);
    assert_eq!(a.current_weekly_streak, 0);
    assert_eq!(a.longest_weekly_streak, 0);
}

// @spec AN-013
#[test]
fn an_empty_history_has_no_weekly_streaks() {
    let a = analytics(&[], today());
    assert_eq!(
        (
            a.current_weekly_streak,
            a.longest_weekly_streak,
            a.week_run_days
        ),
        (0, 0, 0)
    );
}
