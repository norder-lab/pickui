# pickui 汎用TUIセレクトメニューライブラリ / pickui Generic TUI Select Menu Library  

初回更新日: 2026/11/27(金)  
最終更新日: 2026/11/27(金)  
作成者: norder  


## 1. 概要  

`pickui` は, Rust 製の TUI / CLI アプリケーション向けに提供する, 汎用セレクトメニューライブラリです.  

文字列リストと最小限の設定を渡すだけで, Vim 風キーバインドによる項目選択, リアルタイム絞り込み, およびコマンド入力を備えた選択画面を呼び出せます.  
終了時には端末状態を自動で復元し, 選択結果のみを呼び出し元へ返却するため, ランチャーや設定画面などの基盤として疎結合に組み込めます.  


## 2. 主な特徴  

- **Vim 風の操作体系:** `j` / `k` / `gg` / `G` によるリスト移動と自動スクロールに対応しています.  
- **リアルタイムフィルター:** `f` キーで入力欄へ移行し, 小文字化による部分一致で即座に項目を絞り込めます.  
- **元インデックスの保持:** 絞り込み後に選択した場合でも, 元のリスト基準のインデックスを返却します.  
- **コマンドモード対応:** `:` キーから任意のコマンド文字列を受け取り, スペース区切りの配列として返却できます (設定で ON / OFF 切替可能).  
- **明示的な設定:** `MenuOptions` には `Default` を実装せず, 全項目の手動指定によって設定漏れを防止します.  


## 3. 導入方法  

利用するプロジェクトの `Cargo.toml` に, 依存関係として `pickui` を追記します.  

ローカルパスから参照する場合の例は以下の通りです.  

```toml  
[dependencies]  
pickui = { path = "../pickui" }  
```  

Git リポジトリから参照する場合は, リポジトリ URL を指定します.  

```toml  
[dependencies]  
pickui = { git = "[https://github.com/](https://github.com/)<owner>/pickui" }  
```  


## 4. 基本的な使い方  

`MenuOptions` を生成して `pickui::run_menu` を呼び出し, 返却された `MenuOutcome` を分岐処理します.  

```rust  
use pickui::{MenuOptions, MenuOutcome, SelectKey};  

fn main() -> std::io::Result<()> {  
    let options = MenuOptions {  
        title: "Select an item".to_string(),  
        items: vec![  
            "Apple".to_string(),  
            "Banana".to_string(),  
            "Cherry".to_string(),  
        ],  
        enable_command_mode: true,  
    };  

    match pickui::run_menu(options)? {  
        MenuOutcome::Selected { index, key } => {  
            let action = match key {  
                SelectKey::LowerO => "opened",  
                SelectKey::UpperO => "opened in alt mode",  
            };  
            println!("Item {} {}", index, action);  
        }  
        MenuOutcome::Command(args) => println!("Command: {:?}", args),  
        MenuOutcome::Cancelled => println!("Cancelled"),  
    }  

    Ok(())  
}  
```  


## 5. キーバインド  

### 5.1. ノーマルモード  

| キー | 動作 |  
|:---|:---|  
| `j` / `k` | カーソルを 1 つ下 / 上へ移動します. |  
| `gg` / `G` | リストの先頭 / 末尾へ移動します. |  
| `o` / `O` | 選択中の項目を決定し, 元インデックスと押下キーを返却して終了します. |  
| `f` | フィルターモードへ移行します. |  
| `:` | コマンドモードへ移行します (有効時のみ). |  
| `Esc` | 確定済みのフィルター絞り込み状態を解除します. |  
| `q` | 選択せずにキャンセル終了します. |  

### 5.2. フィルターモード / コマンドモード  

| モード | キー | 動作 |  
|:---|:---|:---|  
| フィルターモード | `Enter` | 絞り込み状態を確定してノーマルモードへ戻ります. |  
| フィルターモード | `Esc` | 検索入力を破棄し, 全件表示に戻してノーマルモードへ戻ります. |  
| コマンドモード | `Enter` | 入力文字列を空白区切りで分割して返却し, 終了します. |  
| コマンドモード | `Esc` | コマンド入力を破棄してノーマルモードへ戻ります. |  
