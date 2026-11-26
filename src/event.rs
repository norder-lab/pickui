use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::{AppState, InputMode};
use crate::{MenuOutcome, SelectKey};

pub(crate) fn read_and_handle_event(state: &mut AppState) -> io::Result<Option<MenuOutcome>> {
    match event::read()? {
        Event::Key(key) => Ok(handle_key_event(state, key)),
        _ => Ok(None),
    }
}

pub(crate) fn handle_key_event(state: &mut AppState, key: KeyEvent) -> Option<MenuOutcome> {
    if key.kind != KeyEventKind::Press {
        return None;
    }

    match state.mode {
        InputMode::Normal => handle_normal_key(state, key),
        InputMode::Filter => handle_filter_key(state, key),
        InputMode::Command => handle_command_key(state, key),
    }
}

fn is_plain_key(key: &KeyEvent) -> bool {
    !key.modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
}

fn handle_normal_key(state: &mut AppState, key: KeyEvent) -> Option<MenuOutcome> {
    let plain = is_plain_key(&key);

    if plain && key.code == KeyCode::Char('g') {
        if state.pending_g {
            state.pending_g = false;
            state.move_top();
        } else {
            state.pending_g = true;
        }
        return None;
    }

    // 'g' 以外のキーを受信した場合は先に pending_g をリセットしたうえで本来の処理を実行する
    state.pending_g = false;

    if !plain {
        return None;
    }

    match key.code {
        KeyCode::Char('j') => {
            state.move_down();
            None
        }
        KeyCode::Char('k') => {
            state.move_up();
            None
        }
        KeyCode::Char('G') => {
            state.move_bottom();
            None
        }
        KeyCode::Char('o') => state.confirm_selection(SelectKey::LowerO),
        KeyCode::Char('O') => state.confirm_selection(SelectKey::UpperO),
        KeyCode::Char('f') => {
            state.start_filter();
            None
        }
        KeyCode::Char(':') => {
            state.start_command();
            None
        }
        KeyCode::Esc => {
            state.clear_filter();
            None
        }
        KeyCode::Char('q') => Some(MenuOutcome::Cancelled),
        _ => None,
    }
}

fn handle_filter_key(state: &mut AppState, key: KeyEvent) -> Option<MenuOutcome> {
    match key.code {
        KeyCode::Enter => {
            state.confirm_filter();
            None
        }
        KeyCode::Esc => {
            state.cancel_filter();
            None
        }
        KeyCode::Backspace => {
            state.pop_input_char();
            None
        }
        KeyCode::Char(c) if is_plain_key(&key) => {
            state.push_input_char(c);
            None
        }
        _ => None,
    }
}

fn handle_command_key(state: &mut AppState, key: KeyEvent) -> Option<MenuOutcome> {
    match key.code {
        KeyCode::Enter => state.confirm_command(),
        KeyCode::Esc => {
            state.cancel_command();
            None
        }
        KeyCode::Backspace => {
            state.pop_input_char();
            None
        }
        KeyCode::Char(c) if is_plain_key(&key) => {
            state.push_input_char(c);
            None
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state(enable_command_mode: bool) -> AppState {
        AppState::new(crate::MenuOptions {
            title: "Test Menu".to_string(),
            items: vec![
                "Rust".to_string(),
                "Python".to_string(),
                "Ruby".to_string(),
                "Go".to_string(),
            ],
            enable_command_mode,
        })
    }

    fn press(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn press_shift(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::SHIFT)
    }

    fn release(code: KeyCode) -> KeyEvent {
        KeyEvent::new_with_kind(code, KeyModifiers::NONE, KeyEventKind::Release)
    }

    #[test]
    fn normal_mode_cursor_navigation_and_bounds() {
        let mut state = sample_state(true);
        assert_eq!(state.list_state.selected(), Some(0));

        // k at top stays at 0
        assert_eq!(
            handle_key_event(&mut state, press(KeyCode::Char('k'))),
            None
        );
        assert_eq!(state.list_state.selected(), Some(0));

        // j moves down and clamps at bottom (3)
        for expected in [1, 2, 3, 3] {
            assert_eq!(
                handle_key_event(&mut state, press(KeyCode::Char('j'))),
                None
            );
            assert_eq!(state.list_state.selected(), Some(expected));
        }

        // k moves up
        assert_eq!(
            handle_key_event(&mut state, press(KeyCode::Char('k'))),
            None
        );
        assert_eq!(state.list_state.selected(), Some(2));

        // gg moves to top (0)
        assert_eq!(
            handle_key_event(&mut state, press(KeyCode::Char('g'))),
            None
        );
        assert!(state.pending_g);
        assert_eq!(state.list_state.selected(), Some(2));
        assert_eq!(
            handle_key_event(&mut state, press(KeyCode::Char('g'))),
            None
        );
        assert!(!state.pending_g);
        assert_eq!(state.list_state.selected(), Some(0));

        // Shift+G moves to bottom (3)
        assert_eq!(
            handle_key_event(&mut state, press_shift(KeyCode::Char('G'))),
            None
        );
        assert_eq!(state.list_state.selected(), Some(3));
    }

    #[test]
    fn pending_g_resets_and_executes_non_g_key() {
        let mut state = sample_state(true);

        // g followed by j resets pending_g and moves down once
        handle_key_event(&mut state, press(KeyCode::Char('g')));
        assert!(state.pending_g);
        handle_key_event(&mut state, press(KeyCode::Char('j')));
        assert!(!state.pending_g);
        assert_eq!(state.list_state.selected(), Some(1));

        // g followed by G resets pending_g and jumps to bottom
        handle_key_event(&mut state, press(KeyCode::Char('g')));
        handle_key_event(&mut state, press_shift(KeyCode::Char('G')));
        assert!(!state.pending_g);
        assert_eq!(state.list_state.selected(), Some(3));

        // g followed by q resets pending_g and cancels
        handle_key_event(&mut state, press(KeyCode::Char('g')));
        let outcome = handle_key_event(&mut state, press(KeyCode::Char('q')));
        assert!(!state.pending_g);
        assert_eq!(outcome, Some(MenuOutcome::Cancelled));
    }

    #[test]
    fn ignores_key_release_events_and_ctrl_modifiers() {
        let mut state = sample_state(true);

        // Press 'g' then Release 'g' must NOT trigger gg
        handle_key_event(&mut state, press(KeyCode::Char('g')));
        handle_key_event(&mut state, release(KeyCode::Char('g')));
        assert!(state.pending_g);

        // Press 'f' then Release 'f' must NOT insert 'f' into input_buffer
        handle_key_event(&mut state, press(KeyCode::Char('f')));
        handle_key_event(&mut state, release(KeyCode::Char('f')));
        assert_eq!(state.mode, InputMode::Filter);
        assert_eq!(state.input_buffer, "");

        // Ctrl+c in Filter mode must NOT insert 'c'
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        handle_key_event(&mut state, ctrl_c);
        assert_eq!(state.input_buffer, "");
    }

    #[test]
    fn filter_mode_preserves_original_index_and_supports_o_and_upper_o() {
        let mut state = sample_state(false);

        // Enter filter mode and type "RU" (case-insensitive -> matches "Rust"(0) and "Ruby"(2))
        handle_key_event(&mut state, press(KeyCode::Char('f')));
        assert_eq!(state.mode, InputMode::Filter);
        handle_key_event(&mut state, press_shift(KeyCode::Char('R')));
        handle_key_event(&mut state, press_shift(KeyCode::Char('U')));
        assert_eq!(state.filtered_indices, vec![0, 2]);
        assert_eq!(state.list_state.selected(), Some(0));

        // Confirm filter with Enter -> back to Normal mode
        handle_key_event(&mut state, press(KeyCode::Enter));
        assert_eq!(state.mode, InputMode::Normal);
        assert!(state.is_filtered());

        // Move down to 2nd filtered item ("Ruby", original_index = 2)
        handle_key_event(&mut state, press(KeyCode::Char('j')));
        assert_eq!(state.list_state.selected(), Some(1));

        // Confirm with LowerO and UpperO
        assert_eq!(
            handle_key_event(&mut state, press(KeyCode::Char('o'))),
            Some(MenuOutcome::Selected {
                index: 2,
                key: SelectKey::LowerO,
            })
        );
        assert_eq!(
            handle_key_event(&mut state, press_shift(KeyCode::Char('O'))),
            Some(MenuOutcome::Selected {
                index: 2,
                key: SelectKey::UpperO,
            })
        );

        // Esc in Normal mode clears confirmed filter and restores all items
        assert_eq!(handle_key_event(&mut state, press(KeyCode::Esc)), None);
        assert!(!state.is_filtered());
        assert_eq!(state.filtered_indices, vec![0, 1, 2, 3]);
        assert_eq!(state.list_state.selected(), Some(0));
    }

    #[test]
    fn filter_mode_esc_and_zero_hit_behavior() {
        let mut state = sample_state(true);

        // Filter to 0 results ("zzz") and press Enter
        handle_key_event(&mut state, press(KeyCode::Char('f')));
        for ch in ['z', 'z', 'z'] {
            handle_key_event(&mut state, press(KeyCode::Char(ch)));
        }
        assert!(state.filtered_indices.is_empty());
        assert_eq!(state.list_state.selected(), None);

        // Enter allowed on 0 hits
        handle_key_event(&mut state, press(KeyCode::Enter));
        assert_eq!(state.mode, InputMode::Normal);
        assert_eq!(state.list_state.selected(), None);

        // o, O, j, k are safely ignored when 0 hits
        for code in [
            KeyCode::Char('o'),
            KeyCode::Char('O'),
            KeyCode::Char('j'),
            KeyCode::Char('k'),
        ] {
            assert_eq!(handle_key_event(&mut state, press(code)), None);
        }

        // Re-enter filter with f, press Backspace 3 times or Esc to restore all items
        handle_key_event(&mut state, press(KeyCode::Char('f')));
        assert_eq!(state.mode, InputMode::Filter);
        handle_key_event(&mut state, press(KeyCode::Esc));
        assert_eq!(state.mode, InputMode::Normal);
        assert_eq!(state.filtered_indices.len(), 4);
        assert_eq!(state.list_state.selected(), Some(0));
    }

    #[test]
    fn command_mode_respects_flag_splits_args_and_handles_blank_input() {
        // Disabled command mode ignores ':'
        let mut disabled_state = sample_state(false);
        handle_key_event(&mut disabled_state, press(KeyCode::Char(':')));
        assert_eq!(disabled_state.mode, InputMode::Normal);

        // Enabled command mode
        let mut state = sample_state(true);
        handle_key_event(&mut state, press(KeyCode::Char(':')));
        assert_eq!(state.mode, InputMode::Command);

        // Whitespace-only input + Enter returns to Normal without exiting and clears buffer
        for ch in [' ', ' ', '\t'] {
            handle_key_event(&mut state, press(KeyCode::Char(ch)));
        }
        assert_eq!(handle_key_event(&mut state, press(KeyCode::Enter)), None);
        assert_eq!(state.mode, InputMode::Normal);
        assert_eq!(state.input_buffer, "");

        // Command input + Backspace + Esc discards command
        handle_key_event(&mut state, press(KeyCode::Char(':')));
        handle_key_event(&mut state, press(KeyCode::Char('x')));
        handle_key_event(&mut state, press(KeyCode::Esc));
        assert_eq!(state.mode, InputMode::Normal);
        assert_eq!(state.input_buffer, "");

        // Valid command with extra spaces splits cleanly
        handle_key_event(&mut state, press(KeyCode::Char(':')));
        for ch in "  add   item1  --flag  ".chars() {
            handle_key_event(&mut state, press(KeyCode::Char(ch)));
        }
        handle_key_event(&mut state, press(KeyCode::Backspace)); // removes trailing space
        let outcome = handle_key_event(&mut state, press(KeyCode::Enter));
        assert_eq!(
            outcome,
            Some(MenuOutcome::Command(vec![
                "add".to_string(),
                "item1".to_string(),
                "--flag".to_string(),
            ]))
        );
    }

    #[test]
    fn empty_items_edge_case() {
        let mut state = AppState::new(crate::MenuOptions {
            title: "Empty".to_string(),
            items: vec![],
            enable_command_mode: true,
        });
        assert_eq!(state.list_state.selected(), None);

        for code in [
            KeyCode::Char('j'),
            KeyCode::Char('k'),
            KeyCode::Char('g'),
            KeyCode::Char('g'),
            KeyCode::Char('G'),
            KeyCode::Char('o'),
            KeyCode::Char('O'),
        ] {
            assert_eq!(handle_key_event(&mut state, press(code)), None);
            assert_eq!(state.list_state.selected(), None);
        }

        assert_eq!(
            handle_key_event(&mut state, press(KeyCode::Char('q'))),
            Some(MenuOutcome::Cancelled)
        );
    }
}
