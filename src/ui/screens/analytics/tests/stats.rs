//! Tests for the Totals, Last 7 Days and Last 30 Days / Year panels.

use super::*;

/// Asserts `needle` lies inside the bordered panel titled `title`.
fn assert_in_panel(buf: &Buffer, title: &str, needle: &str) {
    let (tx, ty) = locate(buf, title);
    let (nx, ny) = locate(buf, needle);
    assert!(ny > ty, "{needle:?} is not below the {title:?} title");
    // The panel's left border is the nearest `│` left of the title.
    let left = (0..tx)
        .rev()
        .find(|&x| buf[(x, ny)].symbol() == "│")
        .unwrap_or_else(|| panic!("no border left of {title:?}"));
    let right = (nx..buf.area.width)
        .find(|&x| buf[(x, ny)].symbol() == "│")
        .unwrap_or_else(|| panic!("no border right of {needle:?}"));
    let title_right = (tx..buf.area.width)
        .find(|&x| buf[(x, ty)].symbol() == "┐")
        .unwrap_or_else(|| panic!("no corner right of {title:?}"));
    assert!(
        nx > left && right == title_right,
        "{needle:?} is not inside the {title:?} panel"
    );
}

// @spec AN-010
#[test]
fn totals_week_and_period_panels_show_counts_and_two_decimal_distances() {
    let buf = draw_analytics(Analytics {
        total_runs: 42,
        total_distance: 123.456,
        average_distance: 2.9394,
        runs_this_week: 5,
        average_distance_this_week: 1.234,
        runs_this_month: 12,
        average_distance_this_month: 3.0,
        runs_this_year: 101,
        average_distance_this_year: 4.5678,
        ..Analytics::empty()
    });

    for needle in [
        "Total Runs: 42",
        "Total Distance: 123.46 mi",
        "Average: 2.94 mi",
    ] {
        assert_in_panel(&buf, "Totals", needle);
    }
    for needle in ["Runs: 5", "Avg: 1.23 mi"] {
        assert_in_panel(&buf, "Last 7 Days", needle);
    }
    for needle in [
        "Runs: 12",
        "Avg: 3.00 mi",
        "This Year",
        "Runs: 101",
        "Avg: 4.57 mi",
    ] {
        assert_in_panel(&buf, "Last 30 Days / Year", needle);
    }
    // "Last 30 Days" and "This Year" head their figures, in that order.
    let (_, title_y) = locate(&buf, "Last 30 Days / Year");
    let screen = buffer_text(&buf);
    let heading_row = |name: &str| {
        screen
            .lines()
            .enumerate()
            .skip(title_y as usize + 1)
            .find(|(_, l)| l.contains(name))
            .map(|(y, _)| y)
            .unwrap()
    };
    assert!(heading_row("Last 30 Days") < locate(&buf, "Runs: 12").1 as usize);
    assert!(heading_row("This Year") < locate(&buf, "Runs: 101").1 as usize);
    // The last 30 days come before the current year in the third panel.
    assert!(locate(&buf, "Runs: 12").1 < locate(&buf, "Runs: 101").1);
    for old in ["This Week", "This Month", "Avg Distance"] {
        assert!(!buffer_text(&buf).contains(old), "{old:?} still shown");
    }
}
