mod app;
mod event;
mod terminal;
mod ui;

use std::io;

use app::AppState;
use terminal::TerminalGuard;

/// メニュー起動時の設定パラメータ (`Default` 非実装)
///
/// 設定漏れによる意図しない挙動を防ぐため、`Default` トレイトは実装されていません。
///
/// ```compile_fail
/// let _ = pickui::MenuOptions::default();
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuOptions {
    pub title: String,
    pub items: Vec<String>,
    pub enable_command_mode: bool,
}

/// 項目決定時に押下されたキー種別
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectKey {
    LowerO,
    UpperO,
}

/// メニュー終了時に呼び出し元へ返却される結果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuOutcome {
    Selected { index: usize, key: SelectKey },
    Command(Vec<String>),
    Cancelled,
}

/// セレクトメニューを起動し、ユーザーの操作結果を返却するエントリーポイント関数
///
/// ```no_run
/// use pickui::{MenuOptions, MenuOutcome, run_menu};
///
/// let options = MenuOptions {
///     title: "Main Menu".to_string(),
///     items: vec!["Run".to_string(), "Settings".to_string()],
///     enable_command_mode: true,
/// };
///
/// let outcome = run_menu(options)?;
/// if let MenuOutcome::Selected { index, key } = outcome {
///     println!("Selected {index} with {key:?}");
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn run_menu(options: MenuOptions) -> io::Result<MenuOutcome> {
    let mut state = AppState::new(options);
    let mut guard = TerminalGuard::new()?;

    loop {
        guard
            .terminal_mut()
            .draw(|frame| ui::render(frame, &mut state))?;

        if let Some(outcome) = event::read_and_handle_event(&mut state)? {
            return Ok(outcome);
        }
    }
}
