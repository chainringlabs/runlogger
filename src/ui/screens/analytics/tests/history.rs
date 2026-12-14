//! Tests for the Last 14 Days chart and the Mileage by Month panel.

use super::*;

// @spec AN-011
#[test]
fn chart_shows_fourteen_days_colored_by_rounded_total() {
    let mut app = analytics_screen(true);
    let buf = draw(&mut app);
    let screen = buffer_text(&buf);

    assert!(screen.contains("Last 14 Days"), "{screen}");
    for day in 2..=15 {
        let label = format!("06/{day:02}");
        assert!(screen.contains(&label), "{label} missing:\n{screen}");
    }
    let met = day_distance_cell(&buf, "06/15");
    assert_eq!(
        (met.fg, met.modifier.contains(Modifier::BOLD)),
        (Color::Green, true)
    );
    assert_eq!(day_distance_cell(&buf, "06/13").fg, Color::Yellow);
    assert_eq!(day_distance_cell(&buf, "06/14").fg, Color::Red);
}

// @spec AN-011, AN-001
#[test]
fn chart_distance_agrees_with_goal_status() {
    let mut app = analytics_screen(true);
    let buf = draw(&mut app);
    let screen = buffer_text(&buf);
    let line = screen.lines().find(|l| l.contains("06/12")).unwrap();
    assert!(line.contains("1.00 mi"), "{line}");
    assert_eq!(day_distance_cell(&buf, "06/12").fg, Color::Green);
}

fn month(month: u32, total: f64) -> MonthlyData {
    MonthlyData {
        year: 2025,
        month,
        total_distance: total,
        run_count: 10,
        average_distance: total / 10.0,
    }
}

// @spec AN-012
#[test]
fn month_colors_follow_the_displayed_total() {
    let buf = draw_analytics(Analytics {
        monthly_breakdown: vec![month(6, 49.96), month(5, 24.96), month(4, 24.94)],
        ..Analytics::empty()
    });
    let screen = buffer_text(&buf);
    let total_cell = |label: &str| {
        let (x, y) = locate(&buf, label);
        let line: Vec<char> = screen.lines().nth(y as usize).unwrap().chars().collect();
        let offset = (x as usize..line.len())
            .find(|&i| line[i].is_ascii_digit() && i > x as usize + 8)
            .unwrap();
        (
            line[offset..offset + 4].iter().collect::<String>(),
            buf[(offset as u16, y)].clone(),
        )
    };

    let (june, june_cell) = total_cell("Jun 2025");
    assert_eq!(june, "50.0");
    assert_eq!(
        (june_cell.fg, june_cell.modifier.contains(Modifier::BOLD)),
        (Color::Green, true)
    );
    let (may, may_cell) = total_cell("May 2025");
    assert_eq!(may, "25.0");
    assert_eq!(may_cell.fg, Color::Yellow);
    let (april, april_cell) = total_cell("Apr 2025");
    assert_eq!(april, "24.9");
    assert_eq!(april_cell.fg, Color::White);
}
