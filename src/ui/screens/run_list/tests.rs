//! Tests for Run List screen rendering.

use super::render;
use crate::app::{App, RunListState, Screen};
use crate::models::run::Run;
use crate::test_support::{assert_bold_red, buffer_text, draw_app, locate};
use jiff::{civil, ToSpan};
use ratatui::{
    backend::TestBackend,
    buffer::Buffer,
    style::{Color, Modifier},
    Terminal,
};

/// Renders only the Run List screen (no app header/footer) at 100x30.
fn draw(state: &mut RunListState) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|f| render(f, f.area(), state)).unwrap();
    terminal.backend().buffer().clone()
}

fn run(id: i64, date: (i16, i8, i8), time: (i8, i8, i8), miles: f64, note: Option<&str>) -> Run {
    let date = civil::date(date.0, date.1, date.2);
    let time = civil::time(time.0, time.1, time.2, 0);
    let mut run = Run::new(date, time, miles, note.map(String::from)).unwrap();
    run.id = Some(id);
    run
}

fn three_runs() -> RunListState {
    let mut state = RunListState::new();
    state.runs = vec![
        run(3, (2026, 10, 3), (6, 5, 9), 3.1, Some("tempo run")),
        run(2, (2026, 10, 2), (19, 45, 0), 2.456, None),
        run(1, (2026, 9, 30), (7, 0, 0), 10.0, Some("long")),
    ];
    state
}

/// The text of screen row `y`, trimmed of the table borders and padding.
fn row_text(buf: &Buffer, y: u16) -> String {
    let line = buffer_text(buf)
        .lines()
        .nth(y as usize)
        .unwrap()
        .to_string();
    line.trim_matches(|c: char| c == '│' || c.is_whitespace())
        .to_string()
}

/// Splits a row on runs of 2+ spaces into its visible cells.
fn cells(row: &str) -> Vec<String> {
    row.split("  ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

fn assert_style(buf: &Buffer, needle: &str, fg: Color, bold: bool) {
    let cell = &buf[locate(buf, needle)];
    assert_eq!(cell.fg, fg, "{needle:?} colour");
    assert_eq!(
        cell.modifier.contains(Modifier::BOLD),
        bold,
        "{needle:?} bold"
    );
}

// @spec RL-002
#[test]
fn table_is_titled_with_run_count() {
    let mut state = three_runs();
    let screen = buffer_text(&draw(&mut state));
    assert!(screen.contains("Run List (3 runs)"), "{screen}");

    state.runs.truncate(2);
    let screen = buffer_text(&draw(&mut state));
    assert!(screen.contains("Run List (2 runs)"), "{screen}");
}

// @spec RL-002
#[test]
fn table_has_date_time_distance_and_note_columns() {
    let mut state = three_runs();
    let buf = draw(&mut state);

    let (_, header_y) = locate(&buf, "Date");
    assert_eq!(
        cells(&row_text(&buf, header_y)),
        ["Date", "Time", "Distance (mi)", "Note"]
    );

    let (_, y) = locate(&buf, "2026-10-03");
    assert_eq!(
        cells(&row_text(&buf, y)),
        ["2026-10-03", "06:05:09", "3.10", "tempo run"]
    );
    let (_, y) = locate(&buf, "2026-09-30");
    assert_eq!(
        cells(&row_text(&buf, y)),
        ["2026-09-30", "07:00:00", "10.00", "long"]
    );
}

// @spec RL-002
#[test]
fn distance_rounds_to_two_places_and_missing_note_is_blank() {
    let mut state = three_runs();
    let buf = draw(&mut state);

    let (_, y) = locate(&buf, "2026-10-02");
    assert_eq!(
        cells(&row_text(&buf, y)),
        ["2026-10-02", "19:45:00", "2.46"],
        "note column must be blank"
    );
}

// @spec RL-003
#[test]
fn selected_row_is_bold_yellow_and_others_are_not() {
    let mut state = three_runs();
    state.selected_index = 1;
    let buf = draw(&mut state);

    for needle in ["2026-10-02", "19:45:00", "2.46"] {
        assert_style(&buf, needle, Color::Yellow, true);
    }
    for needle in ["2026-10-03", "tempo run", "2026-09-30", "10.00"] {
        assert_style(&buf, needle, Color::Reset, false);
    }

    state.selected_index = 0;
    let buf = draw(&mut state);
    for needle in ["2026-10-03", "06:05:09", "3.10", "tempo run"] {
        assert_style(&buf, needle, Color::Yellow, true);
    }
    assert_style(&buf, "2026-10-02", Color::Reset, false);
}

const HINTS: &str = "[↑↓] Navigate  [e] Edit  [d] Delete  [Esc→1/2/3] Switch screens";

// @spec RL-005
#[test]
fn actions_panel_lists_hints_below_the_table() {
    let mut state = three_runs();
    let buf = draw(&mut state);

    let (_, table_y) = locate(&buf, "Run List (3 runs)");
    let (_, last_row_y) = locate(&buf, "2026-09-30");
    let (_, actions_y) = locate(&buf, "Actions");
    let (_, hints_y) = locate(&buf, HINTS);
    assert!(actions_y > table_y && actions_y > last_row_y);
    assert_eq!(hints_y, actions_y + 1, "hints sit inside the Actions panel");
}

// @spec RL-005
#[test]
fn actions_panel_is_shown_when_the_history_is_empty() {
    let mut state = RunListState::new();
    let buf = draw(&mut state);

    let (_, empty_y) = locate(&buf, "No runs logged yet.");
    let (_, actions_y) = locate(&buf, "Actions");
    let (_, hints_y) = locate(&buf, HINTS);
    assert!(actions_y > empty_y);
    assert_eq!(hints_y, actions_y + 1);
}

// @spec RL-002
#[test]
fn title_uses_singular_for_one_run() {
    let mut state = RunListState::new();
    state.runs = vec![run(1, (2026, 10, 1), (7, 0, 0), 2.0, None)];
    let screen = buffer_text(&draw(&mut state));
    assert!(screen.contains("Run List (1 run)"), "{screen}");
    assert!(!screen.contains("(1 runs)"), "{screen}");
}

// @spec RL-012, RL-013
#[test]
fn long_error_wraps_and_is_shown_in_full() {
    let mut state = RunListState::new();
    let message = format!(
        "Could not load runs: {} END-OF-MESSAGE",
        "Run 12 has an unreadable date: \"2026-13-45\" ".repeat(4)
    );
    assert!(
        message.len() > 100,
        "message must be longer than the 100-column screen"
    );
    state.error_message = Some(message);
    let screen = buffer_text(&draw(&mut state));
    assert!(screen.contains("END-OF-MESSAGE"), "{screen}");
}

/// `n` runs on consecutive days from 2026-01-01, ids 1 to `n`.
fn many_runs(n: i64) -> Vec<Run> {
    let first = civil::date(2026, 1, 1);
    (0..n)
        .map(|i| {
            let date = first + i.days();
            let time = civil::time(7, 0, 0, 0);
            let mut run = Run::new(date, time, 1.0, None).unwrap();
            run.id = Some(i + 1);
            run
        })
        .collect()
}

// @spec RL-012, RL-004
#[test]
fn run_list_load_error_shows_in_bold_red_without_empty_history_message() {
    let mut app = App::new();
    app.switch_to_screen(Screen::RunList);
    app.run_list_state.error_message = Some("Could not load runs: boom".into());
    let buf = draw_app(&mut app, 100, 50);

    assert_bold_red(&buf, "Could not load runs: boom");
    assert!(!buffer_text(&buf).contains("No runs logged yet"));
}

// @spec RL-004
#[test]
fn run_list_empty_history_message_shows_after_successful_load() {
    let mut app = App::new();
    app.switch_to_screen(Screen::RunList);
    assert!(buffer_text(&draw_app(&mut app, 100, 50)).contains("No runs logged yet"));
}

// @spec RL-007
#[test]
fn run_list_scrolls_to_keep_the_selection_visible() {
    let mut app = App::new();
    app.switch_to_screen(Screen::RunList);
    app.run_list_state.runs = many_runs(40);
    let date_of = |app: &App, i: usize| {
        app.run_list_state.runs[i]
            .date
            .strftime("%Y-%m-%d")
            .to_string()
    };

    for i in [35, 39, 20, 0] {
        app.run_list_state.selected_index = i;
        let expected = date_of(&app, i);
        let screen = buffer_text(&draw_app(&mut app, 100, 50));
        assert!(
            screen.contains(&expected),
            "selected run {i} ({expected}) not visible:\n{screen}"
        );
    }
}
