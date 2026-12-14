//! Tests for the Streaks panel.

use super::*;

const CURRENT: &str = "Current Streak: ";

const YEAR_GOAL: &str = "Year Goal (365 days @ 1mi): ";

const WEEKLY: &str = "Weekly Streak (3+ days): ";

// @spec AN-009
#[test]
fn current_streak_above_zero_is_bold_green_and_longest_streak_is_in_days() {
    let buf = draw_analytics(Analytics {
        current_streak: 3,
        longest_streak: 17,
        today_goal_met: true,
        ..Analytics::empty()
    });
    assert_eq!(style_after(&buf, CURRENT, "3 days"), (Color::Green, true));
    assert!(buffer_text(&buf).contains("Longest Streak: 17 days"));
}

// @spec AN-009
#[test]
fn current_streak_of_zero_is_red() {
    let buf = draw_analytics(Analytics {
        longest_streak: 4,
        ..Analytics::empty()
    });
    assert_eq!(style_after(&buf, CURRENT, "0 days").0, Color::Red);
}

// @spec AN-009
#[test]
fn year_goal_shows_days_remaining_and_percentage() {
    let buf = draw_analytics(Analytics {
        days_remaining_to_year_goal: 100,
        year_goal_completion_percentage: 72.6,
        ..Analytics::empty()
    });
    let (fg, _) = style_after(&buf, YEAR_GOAL, "100 days (72.6%)");
    assert_ne!(fg, Color::Yellow, "100 days remaining is not yet below 100");
    assert_ne!(fg, Color::Green);
}

// @spec AN-009
#[test]
fn year_goal_is_bold_yellow_when_fewer_than_100_days_remain() {
    let buf = draw_analytics(Analytics {
        days_remaining_to_year_goal: 99,
        year_goal_completion_percentage: 72.9,
        ..Analytics::empty()
    });
    assert_eq!(
        style_after(&buf, YEAR_GOAL, "99 days (72.9%)"),
        (Color::Yellow, true)
    );
}

// @spec AN-009
#[test]
fn year_goal_with_no_days_remaining_is_complete_in_bold_green() {
    let buf = draw_analytics(Analytics {
        days_remaining_to_year_goal: 0,
        year_goal_completion_percentage: 100.0,
        ..Analytics::empty()
    });
    let screen = buffer_text(&buf);
    let line = screen
        .lines()
        .find(|l| l.contains(YEAR_GOAL))
        .expect("year goal line");
    let compact: String = line.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        compact.contains("Goal Complete! 🎉 (100.0%)"),
        "year goal line: {line:?}"
    );
    assert_eq!(
        style_after(&buf, YEAR_GOAL, "Goal Complete!"),
        (Color::Green, true)
    );
    let (x, y) = locate(&buf, "(100.0%)");
    assert_eq!(buf[(x, y)].fg, Color::Green);
    assert!(buf[(x, y)].modifier.contains(Modifier::BOLD));
}

// @spec AN-016
#[test]
fn streak_shows_run_today_hint_until_today_is_goal_met() {
    let mut pending = analytics_screen(false);
    let buf = draw(&mut pending);
    assert_eq!(buf[locate(&buf, "(run today to extend)")].fg, Color::Yellow);

    let mut done = analytics_screen(true);
    assert!(!buffer_text(&draw(&mut done)).contains("(run today to extend)"));
}

/// The Analytics screen with the given weekly figures.
fn weekly(current: u32, longest: u32, run_days: u32) -> Buffer {
    let mut app = analytics_screen(true);
    let analytics = &mut app.analytics_state.analytics;
    analytics.current_weekly_streak = current;
    analytics.longest_weekly_streak = longest;
    analytics.week_run_days = run_days;
    draw(&mut app)
}

// @spec AN-020
#[test]
fn weekly_streaks_sit_between_longest_streak_and_year_goal() {
    let buf = weekly(6, 15, 3);
    assert_eq!(style_after(&buf, WEEKLY, "6 weeks"), (Color::Green, true));
    assert!(buffer_text(&buf).contains("Longest Weekly Streak: 15 weeks"));
    let row = |needle: &str| locate(&buf, needle).1;
    assert!(row("Longest Streak:") < row(WEEKLY));
    assert!(row(WEEKLY) < row("Longest Weekly Streak:"));
    assert!(row("Longest Weekly Streak:") < row(YEAR_GOAL));
    assert_in_streaks_panel(&buf, YEAR_GOAL);
}

// @spec AN-020
#[test]
fn weekly_streak_of_zero_is_red() {
    let buf = weekly(0, 0, 3);
    assert_eq!(style_after(&buf, WEEKLY, "0 weeks").0, Color::Red);
}

// @spec AN-021
#[test]
fn weekly_streak_shows_this_weeks_progress_until_the_week_qualifies() {
    for (run_days, streak) in [(2, 4), (1, 0)] {
        let buf = weekly(streak, streak, run_days);
        let hint = format!("({run_days} of 3 days this week)");
        let (x, y) = locate(&buf, &hint);
        assert_eq!(buf[(x, y)].fg, Color::Yellow, "{hint}");
        assert_eq!(
            y,
            locate(&buf, WEEKLY).1,
            "{hint} is not on the weekly line"
        );
    }
    assert!(!buffer_text(&weekly(1, 1, 3)).contains("days this week)"));
}

// @spec AN-013
#[test]
fn empty_history_shows_zero_weekly_streaks_and_no_run_days_this_week() {
    let screen = buffer_text(&draw_analytics(Analytics::empty()));
    assert!(
        screen.contains("Weekly Streak (3+ days): 0 weeks (0 of 3 days this week)"),
        "{screen}"
    );
    assert!(
        screen.contains("Longest Weekly Streak: 0 weeks"),
        "{screen}"
    );
}

/// Asserts `needle` is inside the Streaks panel, above its bottom border.
fn assert_in_streaks_panel(buf: &Buffer, needle: &str) {
    let (x, y) = locate(buf, "Streaks");
    let bottom = (y + 1..buf.area.height)
        .find(|&row| buf[(x - 1, row)].symbol() == "└")
        .expect("Streaks panel bottom border");
    assert!(
        locate(buf, needle).1 < bottom,
        "{needle:?} is outside Streaks"
    );
}
