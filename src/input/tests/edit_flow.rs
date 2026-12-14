//! Editing a run across screens: Run List hands a run to Quick Entry, and
//! leaving Quick Entry mid-edit cancels it.

use super::*;

// @spec QE-023
#[test]
fn switching_to_another_screen_mid_edit_cancels_the_edit() {
    let conn = memory_db();
    let id = insert_raw(&conn, "2026-10-01", "07:00:00", 2.0);
    let mut app = App::new();
    press(&mut app, &conn, &[key(KeyCode::Esc), ch('2'), ch('e')]);
    assert!(qe(&app).is_editing());
    press(
        &mut app,
        &conn,
        &[key(KeyCode::Esc), ch('3'), key(KeyCode::Esc), ch('1')],
    );

    assert!(!qe(&app).is_editing());
    assert!(qe(&app).distance.is_empty());
    type_text(&mut app, &conn, "3");
    press(&mut app, &conn, &[key(KeyCode::Enter)]);
    assert_eq!(run_count(&conn), 2);
    let original: f64 = conn
        .query_row("SELECT distance_miles FROM runs WHERE id = ?1", [id], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(original, 2.0);
}

// @spec QE-023
#[test]
fn help_keeps_the_edit_but_a_later_switch_cancels_it() {
    let conn = memory_db();
    insert_raw(&conn, "2026-10-01", "07:00:00", 2.0);
    let mut app = App::new();
    press(&mut app, &conn, &[key(KeyCode::Esc), ch('2'), ch('e')]);
    app.switch_to_screen(Screen::Help);
    assert!(qe(&app).is_editing());
    app.switch_to_screen(Screen::QuickEntry);
    assert!(qe(&app).is_editing());
    app.switch_to_screen(Screen::Help);
    app.switch_to_screen(Screen::Analytics);
    assert!(!qe(&app).is_editing());
}

// @spec RL-011, QE-017
#[test]
fn saving_an_edit_returns_to_run_list_with_the_edited_run_selected() {
    let conn = memory_db();
    insert_raw(&conn, "2026-10-03", "07:00:00", 1.0);
    insert_raw(&conn, "2026-10-02", "07:00:00", 1.0);
    let edited = insert_raw(&conn, "2026-10-01", "07:00:00", 1.0);
    let mut app = App::new();
    press(
        &mut app,
        &conn,
        &[
            key(KeyCode::Esc),
            ch('2'),
            key(KeyCode::Down),
            key(KeyCode::Down),
            ch('e'),
        ],
    );
    press(&mut app, &conn, &[key(KeyCode::Backspace)]);
    type_text(&mut app, &conn, "4");
    press(&mut app, &conn, &[key(KeyCode::Enter)]);

    assert_eq!(app.screen, Screen::RunList);
    let state = &app.run_list_state;
    let selected = &state.runs[state.selected_index];
    assert_eq!(selected.id, Some(edited));
    assert_eq!(selected.distance_miles, 4.0);
}

// @spec NAV-018, QE-023
#[test]
fn esc_h_mid_edit_keeps_the_edit() {
    let conn = memory_db();
    insert_raw(&conn, "2026-10-01", "07:00:00", 2.0);
    let mut app = App::new();
    press(
        &mut app,
        &conn,
        &[
            key(KeyCode::Esc),
            ch('2'),
            ch('e'),
            key(KeyCode::Esc),
            ch('h'),
        ],
    );
    assert_eq!(app.screen, Screen::Help);
    assert!(qe(&app).is_editing());
    assert!(!qe(&app).distance.is_empty());
}
