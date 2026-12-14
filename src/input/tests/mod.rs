use super::*;
use crate::test_support::{block_writes, ch, insert_raw, key, memory_db, press, type_text};

mod edit_flow;
mod errors;
mod refresh;
mod routing;

fn run_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM runs", [], |r| r.get(0))
        .unwrap()
}

fn rl_error(app: &App) -> &str {
    app.run_list_state.error_message.as_deref().unwrap_or("")
}

fn qe(app: &App) -> &crate::app::QuickEntryState {
    &app.quick_entry_state
}

const ALL_SCREENS: [Screen; 4] = [
    Screen::QuickEntry,
    Screen::RunList,
    Screen::Analytics,
    Screen::Help,
];

const OTHER_SCREENS: [Screen; 3] = [Screen::RunList, Screen::Analytics, Screen::Help];

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

fn app_on(screen: Screen) -> App {
    let mut app = App::new();
    app.switch_to_screen(screen);
    app
}
