use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, HighlightSpacing, List, ListItem, Paragraph};

use crate::app::{AppState, InputMode};

const POPUP_WIDTH_PERCENT: u16 = 70;
const POPUP_HEIGHT_PERCENT: u16 = 70;
const POPUP_MIN_WIDTH: u16 = 40;
const POPUP_MIN_HEIGHT: u16 = 10;

fn centered_rect(area: Rect) -> Rect {
    let width = ((u32::from(area.width) * u32::from(POPUP_WIDTH_PERCENT)) / 100) as u16;
    let height = ((u32::from(area.height) * u32::from(POPUP_HEIGHT_PERCENT)) / 100) as u16;
    let popup_width = width.max(POPUP_MIN_WIDTH).min(area.width);
    let popup_height = height.max(POPUP_MIN_HEIGHT).min(area.height);

    let [area] = Layout::horizontal([Constraint::Length(popup_width)])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::vertical([Constraint::Length(popup_height)])
        .flex(Flex::Center)
        .areas(area);
    area
}

pub(crate) fn render(frame: &mut Frame, state: &mut AppState) {
    let popup_area = centered_rect(frame.area());
    let outer_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(state.title.as_str());

    let inner_area = outer_block.inner(popup_area);
    frame.render_widget(outer_block, popup_area);

    let [input_area, list_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
    ])
    .areas(inner_area);

    render_input_bar(frame, state, input_area);
    render_item_list(frame, state, list_area);
}

fn render_input_bar(frame: &mut Frame, state: &AppState, area: ratatui::layout::Rect) {
    let (input_title, input_text, show_cursor) = match state.mode {
        InputMode::Normal => {
            if state.is_filtered() {
                (
                    " Normal (Filtered) ",
                    format!("[Filter] {}", state.input_buffer),
                    false,
                )
            } else {
                let guide = if state.enable_command_mode {
                    "j/k: move  gg/G: top/bottom  o/O: select  f: filter  :: cmd  q: quit"
                } else {
                    "j/k: move  gg/G: top/bottom  o/O: select  f: filter  q: quit"
                };
                (" Normal ", guide.to_string(), false)
            }
        }
        InputMode::Filter => (" Filter ", format!("/ {}", state.input_buffer), true),
        InputMode::Command => (" Command ", format!(": {}", state.input_buffer), true),
    };

    let input_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(input_title);
    let input_inner = input_block.inner(area);
    let text_width = Line::raw(input_text.as_str()).width() as u16;

    let scroll_x = if show_cursor && input_inner.width > 0 && text_width >= input_inner.width {
        text_width - input_inner.width + 1
    } else {
        0
    };

    let paragraph = Paragraph::new(input_text)
        .block(input_block)
        .scroll((0, scroll_x));
    frame.render_widget(paragraph, area);

    if show_cursor && input_inner.width > 0 && input_inner.height > 0 {
        let cursor_x = input_inner.x + text_width.saturating_sub(scroll_x);
        frame.set_cursor_position((cursor_x, input_inner.y));
    }
}

fn render_item_list(frame: &mut Frame, state: &mut AppState, area: ratatui::layout::Rect) {
    let items: Vec<ListItem> = state
        .filtered_indices
        .iter()
        .map(|&idx| ListItem::new(state.all_items[idx].display_text.as_str()))
        .collect();

    let list_title = format!(
        " Items ({}/{}) ",
        state.filtered_indices.len(),
        state.all_items.len()
    );

    let list = List::new(items)
        .block(Block::bordered()
            .border_type(BorderType::Rounded)
            .title(list_title))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD))
        .highlight_symbol("> ")
        .highlight_spacing(HighlightSpacing::Always);

    frame.render_stateful_widget(list, area, &mut state.list_state);
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::layout::Position;

    use super::*;
    use crate::MenuOptions;

    fn buffer_to_string(terminal: &Terminal<TestBackend>) -> String {
        let buf = terminal.backend().buffer();
        let area = buf.area;
        let mut out = String::new();
        for y in 0..area.height {
            let mut x = 0;
            while x < area.width {
                let sym = buf[(x, y)].symbol();
                out.push_str(sym);
                let w = Line::raw(sym).width().max(1) as u16;
                x += w;
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn renders_modes_and_cjk_cursor_position() {
        let mut state = AppState::new(MenuOptions {
            title: "MyLauncher".to_string(),
            items: vec!["項目A".to_string(), "ItemB".to_string()],
            enable_command_mode: true,
        });
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();

        // 1. Normal (unfiltered)
        terminal.draw(|f| render(f, &mut state)).unwrap();
        let screen = buffer_to_string(&terminal);
        assert!(screen.contains("MyLauncher"));
        assert!(screen.contains("項目A"));
        assert!(screen.contains("ItemB"));

        // 2. Filter mode with Japanese characters ("日本語" = 6 display columns, "/ " = 2 columns)
        state.start_filter();
        for c in "日本語".chars() {
            state.push_input_char(c);
        }
        terminal.draw(|f| render(f, &mut state)).unwrap();
        let pos = terminal.get_cursor_position().unwrap();
        // Popup on 60x12 is 42x10 centered at (9, 1).
        // Outer border (+1) + Input block border (+1) => inner (11, 3); "/ 日本語" width = 8 => (19, 3)
        assert_eq!(pos, Position::new(19, 3));
        let screen = buffer_to_string(&terminal);
        assert!(screen.contains("/ 日本語"));

        // 3. Confirmed filter in Normal mode shows "[Filter] 日本語"
        state.confirm_filter();
        terminal.draw(|f| render(f, &mut state)).unwrap();
        let screen = buffer_to_string(&terminal);
        assert!(screen.contains("[Filter] 日本語"));

        // 4. Command mode shows ": cmd" and preserves confirmed filter on cancel
        state.start_command();
        for c in "run".chars() {
            state.push_input_char(c);
        }
        terminal.draw(|f| render(f, &mut state)).unwrap();
        let screen = buffer_to_string(&terminal);
        assert!(screen.contains(": run"));

        state.cancel_command();
        terminal.draw(|f| render(f, &mut state)).unwrap();
        let screen = buffer_to_string(&terminal);
        assert!(screen.contains("[Filter] 日本語"));
    }

    #[test]
    fn auto_scrolls_long_list_and_survives_tiny_terminals() {
        let items: Vec<String> = (0..20).map(|i| format!("Entry-{i:02}")).collect();
        let mut state = AppState::new(MenuOptions {
            title: "ScrollTest".to_string(),
            items,
            enable_command_mode: false,
        });

        // Height 10 => outer inner = 8 => input = 3, list = 5 => list inner = 3 visible rows
        let mut terminal = Terminal::new(TestBackend::new(40, 10)).unwrap();
        terminal.draw(|f| render(f, &mut state)).unwrap();
        let screen = buffer_to_string(&terminal);
        assert!(screen.contains("Entry-00"));
        assert!(!screen.contains("Entry-19"));

        // Move to bottom (G) -> Entry-19 becomes visible
        state.move_bottom();
        terminal.draw(|f| render(f, &mut state)).unwrap();
        let screen = buffer_to_string(&terminal);
        assert!(screen.contains("Entry-19"));
        assert!(!screen.contains("Entry-00"));

        // Move back to top (gg) -> Entry-00 becomes visible again
        state.move_top();
        terminal.draw(|f| render(f, &mut state)).unwrap();
        let screen = buffer_to_string(&terminal);
        assert!(screen.contains("Entry-00"));

        // Tiny terminal sizes must never panic
        for (w, h) in [(0, 0), (1, 1), (3, 3), (5, 4)] {
            state.start_filter();
            state.push_input_char('a');
            let mut tiny = Terminal::new(TestBackend::new(w, h)).unwrap();
            tiny.draw(|f| render(f, &mut state)).unwrap();
        }
    }
}
