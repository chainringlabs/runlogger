//! Tests for Analytics screen rendering: the layout and error panel here, and
//! one module per panel beside the panel it tests.

use crate::app::{App, Screen};
use crate::models::analytics::{Analytics, DailyData, MonthlyData};
use crate::test_support::{assert_bold_red, buffer_text, draw_app, locate};
use jiff::{civil::date, ToSpan};
use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier},
};

mod history;
mod stats;
mod streaks;

/// Renders the whole app at 100x50.
fn draw(app: &mut App) -> Buffer {
    draw_app(app, 100, 50)
}

/// Renders the Analytics screen showing `analytics`.
fn draw_analytics(analytics: Analytics) -> Buffer {
    let mut app = App::new();
    app.switch_to_screen(Screen::Analytics);
    app.analytics_state.analytics = analytics;
    draw_app(&mut app, 100, 50)
}

/// Foreground color and boldness of the first cell of `value`, found right
/// after `label` so equal values elsewhere on screen cannot be picked up.
fn style_after(buf: &Buffer, label: &str, value: &str) -> (Color, bool) {
    let (x, y) = locate(buf, &format!("{label}{value}"));
    let cell = &buf[(x + label.chars().count() as u16, y)];
    (cell.fg, cell.modifier.contains(Modifier::BOLD))
}

fn analytics_screen(today_goal_met: bool) -> App {
    let first = date(2025, 6, 2);
    let mut recent_trend: Vec<DailyData> = (0..14)
        .map(|i| DailyData {
            date: first + i.days(),
            distance: 0.0,
        })
        .collect();
    recent_trend[13].distance = 0.1 + 0.1 + 0.1 + 0.1 + 0.1 + 0.1 + 0.1 + 0.1 + 0.1 + 0.1; // 06/15
    recent_trend[12].distance = 0.004; // 06/14
    recent_trend[11].distance = 0.5; // 06/13
    recent_trend[10].distance = 0.995; // 06/12: shown and judged at the same precision
    let mut app = App::new();
    app.switch_to_screen(Screen::Analytics);
    app.analytics_state.analytics = Analytics {
        current_streak: 3,
        today_goal_met,
        recent_trend,
        monthly_breakdown: vec![MonthlyData {
            year: 2025,
            month: 6,
            total_distance: 42.3,
            run_count: 14,
            average_distance: 3.0,
        }],
        ..Analytics::empty()
    };
    app
}

/// Style of a day's distance on the Last 14 Days chart (`MM/DD` + 7 columns).
fn day_distance_cell(buf: &Buffer, day: &str) -> ratatui::buffer::Cell {
    let (x, y) = locate(buf, day);
    buf[(x + 7, y)].clone()
}

// @spec AN-014, AN-013
#[test]
fn analytics_error_replaces_all_panels() {
    let mut app = App::new();
    app.switch_to_screen(Screen::Analytics);
    app.analytics_state.error_message = Some("Could not load analytics: boom".into());
    let buf = draw(&mut app);
    let screen = buffer_text(&buf);

    assert_bold_red(&buf, "Could not load analytics: boom");
    for panel in [
        "Streaks",
        "Totals",
        "Daily Mileage",
        "Mileage by Month",
        "No data to display",
    ] {
        assert!(!screen.contains(panel), "{panel:?} still shown:\n{screen}");
    }
}

// @spec AN-011, AN-012
#[test]
fn chart_sits_beside_a_46_column_monthly_panel() {
    let mut app = analytics_screen(true);
    let buf = draw(&mut app);
    let (chart_x, chart_y) = locate(&buf, "Last 14 Days");
    let (month_x, month_y) = locate(&buf, "Mileage by Month");
    assert_eq!(chart_y, month_y, "panels are not side by side");
    assert!(month_x > chart_x);

    let line = buffer_text(&buf)
        .lines()
        .nth(month_y as usize)
        .unwrap()
        .to_string();
    let chars: Vec<char> = line.chars().collect();
    let left = (month_x - 1) as usize; // the corner before the title
    let right = (left..chars.len()).find(|&i| chars[i] == '┐').unwrap();
    assert_eq!(right - left + 1, 46, "monthly panel width");
}

// @spec AN-011, AN-012
#[test]
fn short_terminal_keeps_today_and_the_full_monthly_header() {
    let mut app = analytics_screen(true);
    let screen = buffer_text(&draw_app(&mut app, 80, 30));

    assert!(screen.contains("06/15"), "today missing:\n{screen}");
    assert!(
        !screen.contains("06/02"),
        "oldest day shown instead of newest:\n{screen}"
    );
    assert!(
        screen.contains("Monthly Totals (Green ≥50 mi, Yellow ≥25 mi)"),
        "{screen}"
    );
}
