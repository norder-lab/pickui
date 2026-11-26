# pickui設計書  

初回更新日: 2026/11/26(木)  
最終更新日: 2026/11/26(木)  


## 1. 概要  

本資料は, 「仕様書」で定義された要求仕様を実現するためのソフトウェア構造, データ型, 状態管理, および制御フローを定義する設計書です.  

本設計では, 呼び出し元アプリケーションとの高い疎結合性を維持するため, UI描画と端末制御を単一のライブラリクレート内に隠蔽し, 純粋な入力データと返却結果のみをやり取りするインターフェースを採用します.  


## 2. 技術スタックおよび設計方針  

### 2.1. 採用技術および依存クレート  

外部依存を最小限に抑え, 高速なコンパイルと軽量なバイナリサイズを維持するため, 以下の最小構成を採用します.  

- **言語:** Rust (Edition 2021 以降)  
- **TUI描画ライブラリ:** `ratatui`  
- **端末制御バックエンド:** `crossterm`  

ファジー検索などの外部ライブラリは導入せず, 標準ライブラリの文字列処理のみでフィルタリングを実装します.  

### 2.2. 基本設計方針  

1. **明示的初期化の強制:** 公開設定構造体には `Default` トレイトを実装せず, 呼び出し側で全フィールドの指定をコンパイル時に強制します.  
2. **RAIIによる安全な端末復元:** 端末のRawモードおよび代替スクリーンの切り替えを構造体のライフサイクルに紐付け, 正常終了・エラー発生を問わず確実に元の端末状態へ復元します.  
3. **関心の分離:** 状態遷移ロジック (`app`) , キー入力解釈 (`event`) , 画面描画 (`ui`) , 端末制御 (`terminal`) を独立したモジュールに分割します.  


## 3. アーキテクチャおよびモジュール構成  

クレート内部は4つの責務モジュールと, それらを統合する公開エントリーポイント (`lib.rs`) で構成します.  

```mermaid  
flowchart TD  
    Caller[呼び出し元アプリケーション] -->|MenuOptions| Lib[lib.rs: 公開API]  
    Lib --> Term[terminal.rs: 端末初期化・RAII復元]  
    Lib --> Loop[メインイベントループ]  
    Loop --> Event[event.rs: キー入力取得・解釈]  
    Event --> App[app.rs: 状態管理・フィルタリング]  
    Loop --> UI[ui.rs: レイアウト・ウィジェット描画]  
    App -->|参照| UI  
    Loop -->|MenuOutcome| Lib  
    Lib -->|Result<MenuOutcome>| Caller  
```  

| モジュール名 | 主な責務 |  
|:---|:---|  
| `lib.rs` | 公開型 (`MenuOptions`, `SelectKey`, `MenuOutcome`) およびエントリーポイント関数 `run_menu` の提供. |  
| `terminal.rs` | `crossterm` を用いたRawモード有効化, 代替スクリーン遷移, および `Drop` トレイトによる端末状態の復元. |  
| `app.rs` | アプリケーション全体の状態保持, モード遷移, カーソル移動計算, フィルタリング, コマンド分割ロジック. |  
| `event.rs` | `crossterm` のキーイベント読み取りと, `gg` などの複数キーシーケンス判定および状態操作への変換. |  
| `ui.rs` | `ratatui` を用いた画面領域の分割, 入力バー描画, および自動スクロール付きリスト描画. |  


## 4. データ構造および型設計  

### 4.1. 公開インターフェース型  

呼び出し元とやり取りする公開型は以下のように定義します.  
設定漏れを防ぐため, `MenuOptions` には `Default` を導出・実装しません.  

```rust  
/// メニュー起動時の設定パラメータ (Default 非実装)  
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
    Selected {  
        index: usize,  
        key: SelectKey,  
    },  
    Command(Vec<String>),  
    Cancelled,  
}  

/// エントリーポイント関数  
pub fn run_menu(options: MenuOptions) -> std::io::Result<MenuOutcome> {  
    // 端末初期化・イベントループ実行・結果返却  
}  
```  

### 4.2. 内部状態管理型  

コンポーネント内部でのみ使用する状態データ構造です.  
検索処理の高速化と元インデックスの維持を両立するため, 起動時に全項目をインデックスおよび小文字変換済み文字列とペアにして保持します.  

```rust  
use ratatui::widgets::ListState;  

/// 現在の入力モード  
#[derive(Debug, Clone, Copy, PartialEq, Eq)]  
pub(crate) enum InputMode {  
    Normal,  
    Filter,  
    Command,  
}  

/// 元インデックスと検索用小文字文字列を保持する内部項目  
pub(crate) struct IndexedItem {  
    pub original_index: usize,  
    pub display_text: String,  
    pub lower_text: String,  
}  

/// アプリケーション全体の実行時状態  
pub(crate) struct AppState {  
    pub title: String,  
    pub all_items: Vec<IndexedItem>,  
    pub filtered_indices: Vec<usize>,  
    pub list_state: ListState,  
    pub mode: InputMode,  
    pub input_buffer: String,  
    pub pending_g: bool,  
    pub enable_command_mode: bool,  
}  
```  


## 5. 端末ライフサイクル管理設計  

TUI表示中にエラーが発生した場合でも呼び出し元のシェル表示を破損させないよう, RAIIパターンを用いたガード構造体 `TerminalGuard` を `terminal.rs` に実装します.  

### 5.1. 初期化と復元のシーケンス  

1. **起動時 (`TerminalGuard::new`):**  
   - `crossterm::terminal::enable_raw_mode()` を呼び出します.  
   - 標準出力に対して `EnterAlternateScreen` を実行し, 独立した描画バッファへ切り替えます.  
   - `CrosstermBackend` を用いて `ratatui::Terminal` インスタンスを生成します.  
2. **終了時 (`impl Drop for TerminalGuard`):**  
   - `TerminalGuard` がスコープを抜ける際, `disable_raw_mode()` と `LeaveAlternateScreen` を順次実行します.  
   - カーソル表示状態 (`Show`) を復元し, 呼び出し元のターミナル画面へクリーンに復帰します.  

### 5.2. パニック時の安全対策  

プログラム実行中に予期しないパニックが発生した場合でもRawモードが残留しないよう, 初期化時に既存のパニックフックをラップし, パニックメッセージ出力前に端末復元処理が実行されるよう構成します.  


## 6. 状態遷移およびロジック設計  

### 6.1. 2ストロークキー (`gg`) の判定アルゴリズム  

ノーマルモードにおける `gg` 入力は, `AppState` 内の `pending_g: bool` フラグを用いてステートマシンとして処理します.  

- ノーマルモードで `KeyCode::Char('g')` を受信した際, `pending_g` が `false` であれば `pending_g = true` に設定して次の入力を待機します.  
- `pending_g` が `true` の状態で再度 `KeyCode::Char('g')` を受信した場合, カーソルを先頭へ移動し `pending_g = false` に戻します.  
- `pending_g` が `true` の状態で `'g'` 以外のキーを受信した場合は, 先に `pending_g = false` へリセットしたうえで, 受信したキー本来の処理を実行します.  

### 6.2. リアルタイムフィルタリング処理  

フィルターモードでの文字入力・削除ごとに以下の手順で `filtered_indices` を再構築します.  

1. `input_buffer` を `to_lowercase()` で小文字化します.  
2. `all_items` を走査し, `item.lower_text.contains(&query)` を満たす要素の添字 (`all_items` 上のインデックス) のみを収集して `filtered_indices` を更新します.  
3. `filtered_indices` が空でない場合は `list_state.select(Some(0))` を設定し, 空の場合は `list_state.select(None)` を設定します.  
4. 項目決定 (`o` または `O`) 時は, 現在選択中の `selected_pos` を用いて `all_items[filtered_indices[selected_pos]].original_index` を取得し, 呼び出し元へ返却します.  

### 6.3. コマンド分割ロジック  

コマンドモードで `Enter` が押下された場合, `input_buffer.split_whitespace()` を用いてトークン分割を行います.  

```rust  
let args: Vec<String> = state  
    .input_buffer  
    .split_whitespace()  
    .map(String::from)  
    .collect();  
```  

`split_whitespace()` を採用することで, 前後の余分な空白の除去と連続する空白文字の単一区切り化を標準処理として実現します.  


## 7. UI描画設計  

### 7.1. レイアウト分割  

`ui.rs` では, 端末画面全体に対して外枠となる `Block` (タイトルに `AppState.title` を表示) を配置し, その内部領域を `Layout::vertical` で上下2分割します.  

- **上部領域 (`Constraint::Length(3)`):** 枠線付きの `Paragraph` ウィジェットを使用し, 入力欄を描画します.  
- **下部領域 (`Constraint::Min(1)`):** 枠線付きの `List` ウィジェットを使用し, 選択肢一覧を描画します.  

### 7.2. モード別の入力欄表示  

現在の `InputMode` に応じて, 上部入力欄の表示テキストおよび枠線タイトルを動的に切り替えます.  

| 現在のモード | 入力欄の表示内容 | 視覚的役割 |  
|:---|:---|:---|  
| `Normal` (絞り込みなし) | 操作ガイドまたは空欄 | 待機状態であることを明示します. |  
| `Normal` (絞り込み確定中) | `[Filter] <input_buffer>` | フィルターが適用中であることを明示します. |  
| `Filter` | `/ <input_buffer>` | 検索入力中であることを示し, カーソル位置を表示します. |  
| `Command` | `: <input_buffer>` | コマンド入力中であることを示し, カーソル位置を表示します. |  

### 7.3. 自動スクロール制御  

リスト描画には `Frame::render_stateful_widget` を使用し, `AppState.list_state` の可変参照を渡します.  
`ratatui` の `ListState` が持つオフセット計算機能を利用することで, 項目数が表示領域の高さを超えた場合でも, `j` / `k` / `gg` / `G` による選択インデックス変更に追従して自動的に表示範囲がスクロールします.  


## 8. エッジケースおよびエラー処理方針  

機能仕様書で未決定となっていた境界条件および異常系については, 以下の通り設計上の解決策を定義して実装します.  

- **空リスト入力時の挙動:** 起動時に `options.items` が空である場合, `list_state.select(None)` で初期化します. この状態でカーソル移動キーや `o` / `O` が押下されても状態変更や終了は行わず無視し, `q` またはコマンドモードでのみ終了可能とします.  
- **検索結果0件時の挙動:** フィルターモードで一致項目が0件となった場合でも `Enter` によるノーマルモード復帰を許可します. 復帰後はカーソル未選択 (`None`) となるため `o` / `O` は無効化され, `Esc` による絞り込み解除または `f` による再検索を受け付けます.  
- **空白のみのコマンド確定時の挙動:** コマンドモードで `Enter` を押下した際, `split_whitespace()` の結果が空ベクターとなった場合はコマンド実行として返却せず, `input_buffer` をクリアしてノーマルモードへ復帰します.  
- **端末I/Oエラーの処理:** 描画やイベント取得で `std::io::Error` が発生した場合は, メインループを即座に中断して `Err(e)` を返却します. その際も `TerminalGuard` の `Drop` が実行されるため, 端末状態は安全に復元されます.  
