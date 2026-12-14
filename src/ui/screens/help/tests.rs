//! Tests for the Help screen.

use crate::app::{App, Screen};
use crate::test_support::{buffer_text, draw_app};

/// The whole app showing Help at 100x40.
fn help_screen(db_location: Option<&str>) -> String {
    let mut app = App::new();
    app.db_location = db_location.map(String::from);
    app.switch_to_screen(Screen::Help);
    buffer_text(&draw_app(&mut app, 100, 40))
}

// @spec NAV-016
#[test]
fn help_describes_esc_commands_and_where_direct_keys_work() {
    let help = help_screen(None);
    assert!(help.contains("[Esc] then [h] or [?]"), "{help}");
    assert!(help.contains("not in Quick Entry"), "{help}");
    assert!(!help.contains("works from any screen"), "{help}");
}

// @spec NAV-015
#[test]
fn help_covers_navigation_quick_entry_run_list_goal_and_data_location() {
    let help = help_screen(Some("/scratch/runlogger/runs.db"));
    let topics: [(&str, &[&str]); 6] = [
        (
            "navigation keys",
            &[
                "Navigation:",
                "[Esc] then [1/2/3] - Quick Entry / Run List / Analytics",
                "[Esc] then [h] or [?] - This help screen",
                "[1-3], [h], [?] - Same, directly",
                "[q] - Quit (not in Quick Entry)",
                "[Ctrl+Q] or [Ctrl+C] - Quit from anywhere",
            ],
        ),
        (
            "Quick Entry keys and behavior",
            &[
                "Quick Entry Screen:",
                "[Tab] / [Shift+Tab] - Next / previous field",
                "[Enter] - Save the run",
                "[Backspace] - Delete last character",
                "[Esc] [Esc] - Clear the form",
                "Date and time are pre-filled; Time resets to now after each save",
                "Runs cannot be dated or timed in the future",
            ],
        ),
        (
            "Run List keys",
            &[
                "Run List Screen:",
                "[Up/Down] - Select a run",
                "[e] - Edit the selected run",
                "[d] - Delete the selected run",
            ],
        ),
        (
            "1-mile daily goal and streak rule",
            &[
                "Your Goal:",
                "Run at least 1 mile every day; runs on the same day add up.",
                "Your streak counts through yesterday until today's mile is logged.",
            ],
        ),
        (
            "weekly streak rule",
            &["Weekly streak: back-to-back Mon–Sun weeks with runs on 3+ days."],
        ),
        ("database location in use", &["/scratch/runlogger/runs.db"]),
    ];
    for (topic, lines) in topics {
        for line in lines {
            assert!(help.contains(line), "{topic}: {line:?} missing:\n{help}");
        }
    }
}
