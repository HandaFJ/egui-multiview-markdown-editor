# MultiView Markdown Editor

|<img width="1034" height="1728" alt="app_0" src="https://github.com/user-attachments/assets/ca6d9bc6-0f4b-4cf0-85ac-e708107126fc" />|<img width="1034" height="1728" alt="app_1" src="https://github.com/user-attachments/assets/b3723230-8d82-4447-8bc2-28cdc5b4b524" />|
|---|---|
|編集画面|プレビュー画面|

編集ウィンドウとプレビューウィンドウを分けて使える、Rust 製のデスクトップ Markdown エディタです。
プレビューを別モニターに置いて、仕上がりを確認しながら執筆できます。

## 主な機能

- 別ウィンドウでのリアルタイムプレビュー（入力が 150ms 止まると反映）
- 見出し・リスト・表・タスクリスト・コードブロック・リンクなどの描画
- コードブロックのシンタックスハイライト
- ファイルの新規作成・読み込み・保存（UTF-8）
- 未保存の変更がある場合の確認ダイアログ
- 文字サイズと折り返しの設定、文字数・行数の表示

## 必要な環境

- デスクトップ OS（Windows / macOS / Linux）。Web / Wasm は対象外です。
- Rust の最新の安定版（[rustup](https://rustup.rs/) でインストール）
- Linux の場合は GTK3 の開発パッケージ（Ubuntu の例）

```bash
sudo apt install libgtk-3-dev
```

## ビルドと実行

リポジトリをクローンし、そのディレクトリで実行します。

```bash
cargo run --release
```

初回は依存クレートのビルドに時間がかかります。

## ショートカット

macOS では Ctrl の代わりに ⌘ を使います。メインウィンドウで有効です。

| キー             | 操作             |
| ---------------- | ---------------- |
| Ctrl + N         | 新規作成         |
| Ctrl + O         | 開く             |
| Ctrl + S         | 上書き保存       |
| Ctrl + Shift + S | 名前を付けて保存 |
| Ctrl + P         | プレビューの開閉 |

## 構成

```
src/
├── main.rs     起動処理とウィンドウ設定
├── app.rs      エディタ、状態管理、ファイル操作、プレビューの制御
├── preview.rs  Markdown の描画と共有状態
└── fonts.rs    日本語フォントの読み込み
```

プレビューは `show_viewport_deferred` で表示し、`Arc<Mutex<PreviewState>>` で状態を共有しています。

## 使用ライブラリ

| クレート                                                              | 用途                                             |
| --------------------------------------------------------------------- | ------------------------------------------------ |
| [eframe / egui](https://github.com/emilk/egui) 0.36                   | GUI・マルチウィンドウ                            |
| [egui_commonmark](https://github.com/lampsitter/egui_commonmark) 0.25 | Markdown 描画・シンタックスハイライト（syntect） |
| [rfd](https://github.com/PolyMeilex/rfd) 0.15                         | ファイルダイアログ                               |

eframe と egui_commonmark は、対応するバージョンを組み合わせて更新してください。

## 備考

- 日本語フォントは OS にインストールされたものを読み込みます。表示されない場合は `src/fonts.rs` の候補にパスを追加してください。
- 日本語が英字より少し上にずれて表示されることがあります。`FontTweak` の `y_offset_factor` で調整できます。
- 画像の表示には対応していません。
- エディタ側のシンタックスハイライトはありません。
- ウィンドウの位置とサイズは保存されません。
- 非常に長い文書では、プレビューが重くなる可能性があります。
