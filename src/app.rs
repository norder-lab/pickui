use ratatui::widgets::ListState;

use crate::{MenuOptions, MenuOutcome, SelectKey};

/// 現在の入力モード
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputMode {
    Normal,
    Filter,
    Command,
}

/// 元インデックスと検索用小文字文字列を保持する内部項目
#[derive(Debug, Clone)]
pub(crate) struct IndexedItem {
    pub original_index: usize,
    pub display_text: String,
    pub lower_text: String,
}

/// アプリケーション全体の実行時状態
#[derive(Debug)]
pub(crate) struct AppState {
    pub title: String,
    pub all_items: Vec<IndexedItem>,
    pub filtered_indices: Vec<usize>,
    pub list_state: ListState,
    pub mode: InputMode,
    pub input_buffer: String,
    pub pending_g: bool,
    pub enable_command_mode: bool,
    confirmed_filter: String,
}

impl AppState {
    pub(crate) fn new(options: MenuOptions) -> Self {
        let all_items: Vec<IndexedItem> = options
            .items
            .into_iter()
            .enumerate()
            .map(|(idx, text)| {
                let lower_text = text.to_lowercase();
                IndexedItem {
                    original_index: idx,
                    display_text: text,
                    lower_text,
                }
            })
            .collect();

        let filtered_indices: Vec<usize> = (0..all_items.len()).collect();
        let mut list_state = ListState::default();
        if !filtered_indices.is_empty() {
            list_state.select(Some(0));
        }

        Self {
            title: options.title,
            all_items,
            filtered_indices,
            list_state,
            mode: InputMode::Normal,
            input_buffer: String::new(),
            pending_g: false,
            enable_command_mode: options.enable_command_mode,
            confirmed_filter: String::new(),
        }
    }

    pub(crate) fn is_filtered(&self) -> bool {
        !self.confirmed_filter.is_empty()
    }

    pub(crate) fn move_down(&mut self) {
        let len = self.filtered_indices.len();
        if len == 0 {
            return;
        }
        let next = match self.list_state.selected() {
            Some(i) => (i + 1).min(len - 1),
            None => 0,
        };
        self.list_state.select(Some(next));
    }

    pub(crate) fn move_up(&mut self) {
        let len = self.filtered_indices.len();
        if len == 0 {
            return;
        }
        let prev = match self.list_state.selected() {
            Some(i) => i.saturating_sub(1),
            None => 0,
        };
        self.list_state.select(Some(prev));
    }

    pub(crate) fn move_top(&mut self) {
        if !self.filtered_indices.is_empty() {
            self.list_state.select(Some(0));
        }
    }

    pub(crate) fn move_bottom(&mut self) {
        let len = self.filtered_indices.len();
        if len > 0 {
            self.list_state.select(Some(len - 1));
        }
    }

    pub(crate) fn confirm_selection(&self, key: SelectKey) -> Option<MenuOutcome> {
        let selected_pos = self.list_state.selected()?;
        let &item_idx = self.filtered_indices.get(selected_pos)?;
        let original_index = self.all_items[item_idx].original_index;
        Some(MenuOutcome::Selected {
            index: original_index,
            key,
        })
    }

    pub(crate) fn start_filter(&mut self) {
        self.input_buffer = self.confirmed_filter.clone();
        self.mode = InputMode::Filter;
    }

    pub(crate) fn confirm_filter(&mut self) {
        self.confirmed_filter = self.input_buffer.clone();
        self.mode = InputMode::Normal;
    }

    pub(crate) fn cancel_filter(&mut self) {
        self.reset_filter_all();
        self.mode = InputMode::Normal;
    }

    pub(crate) fn clear_filter(&mut self) {
        if self.is_filtered() || self.filtered_indices.len() != self.all_items.len() {
            self.reset_filter_all();
        }
    }

    fn reset_filter_all(&mut self) {
        self.input_buffer.clear();
        self.confirmed_filter.clear();
        self.filtered_indices = (0..self.all_items.len()).collect();
        if self.filtered_indices.is_empty() {
            self.list_state.select(None);
        } else {
            self.list_state.select(Some(0));
        }
    }

    pub(crate) fn update_filter(&mut self) {
        let query = self.input_buffer.to_lowercase();
        self.filtered_indices = self
            .all_items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.lower_text.contains(&query))
            .map(|(idx, _)| idx)
            .collect();

        if self.filtered_indices.is_empty() {
            self.list_state.select(None);
        } else {
            self.list_state.select(Some(0));
        }
    }

    pub(crate) fn start_command(&mut self) {
        if self.enable_command_mode {
            self.input_buffer.clear();
            self.mode = InputMode::Command;
        }
    }

    pub(crate) fn cancel_command(&mut self) {
        self.input_buffer = self.confirmed_filter.clone();
        self.mode = InputMode::Normal;
    }

    pub(crate) fn confirm_command(&mut self) -> Option<MenuOutcome> {
        let args: Vec<String> = self
            .input_buffer
            .split_whitespace()
            .map(String::from)
            .collect();

        if args.is_empty() {
            self.input_buffer = self.confirmed_filter.clone();
            self.mode = InputMode::Normal;
            None
        } else {
            Some(MenuOutcome::Command(args))
        }
    }

    pub(crate) fn push_input_char(&mut self, c: char) {
        self.input_buffer.push(c);
        if self.mode == InputMode::Filter {
            self.update_filter();
        }
    }

    pub(crate) fn pop_input_char(&mut self) {
        if self.input_buffer.pop().is_some() && self.mode == InputMode::Filter {
            self.update_filter();
        }
    }
}
