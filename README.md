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
- [ ] 2. `/場所` 系(コマンドの枠のみ)
- [ ] 3. `/日程` 系(コマンドの枠のみ)
- [~] 4. 画像レンダラと `/状況`(SVG生成・PNG化・`/状況`は実装済み、固定メッセージ更新は未実装)
- [~] 5. 通知(枠のみ)、管理コマンド(`稼働確認`のみ)、バックアップ(実装済み)、自動起動(`deploy/`)
- [ ] 6. テストと試運転

## テスト
`cargo test`(集計・入力検証・SVG生成の単体テスト)
