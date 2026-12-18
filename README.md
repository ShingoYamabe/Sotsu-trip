# 卒業旅行調整Bot

設計は `SPEC.MD` を参照。Rust + poise(serenity) + SQLite、自宅PCで稼働。

## セットアップ
1. Developer PortalでBotを作成。Public BotとOAuth2 Code GrantをOFF、特権インテントはすべてOFF。
2. 招待スコープは `bot` と `applications.commands`。権限は SPEC.MD 3章の表の範囲のみ。
3. `cp .env.example .env` → `DISCORD_TOKEN` を設定。
4. `cp config.example.toml config.toml` → サーバーID・管理者ID・通知チャンネルIDを設定。
5. `assets/fonts/` に日本語フォントを置く。
6. `cargo run --release`

## 実装状況(SPEC.MD 12章)
- [x] 1. Bot基盤(ギルド限定登録、設定読み込み、SQLite初期化)
- [x] 2. `/場所` 系(追加・一覧・編集・削除)
- [x] 3. `/日程` 系(作成・回答・確定)
- [x] 4. 画像レンダラと `/状況`、固定メッセージの更新
- [x] 5. 通知、管理コマンド、バックアップ、自動起動(`deploy/`)
- [ ] 6. テストと試運転

## テスト
`cargo test`(集計・入力検証・SVG生成の単体テスト)
