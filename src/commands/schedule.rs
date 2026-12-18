//! /日程 作成・回答・確定(実装順序の手順3)
use super::not_implemented;
use crate::{access, error::Error, state::Context};

/// 旅行の日程を調整する
#[poise::command(
    slash_command,
    guild_only,
    rename = "日程",
    subcommands("schedule_create", "schedule_answer", "schedule_confirm")
)]
pub async fn schedule(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// 候補日を登録する(管理者・最大25件)
#[poise::command(slash_command, guild_only, rename = "作成", check = "access::admin_check")]
pub async fn schedule_create(ctx: Context<'_>) -> Result<(), Error> {
    // TODO: validate::parse_date_options → date_options へINSERT → notify(DateOptionsAdded)
    not_implemented(ctx, "/日程 作成").await
}

/// 自分の都合を回答する(○の日・△の日。未選択は×)
#[poise::command(slash_command, guild_only, rename = "回答")]
pub async fn schedule_answer(ctx: Context<'_>) -> Result<(), Error> {
    // TODO: ephemeralで2つのマルチセレクト+確定ボタン。availabilityへupsert → pinned::refresh
    not_implemented(ctx, "/日程 回答").await
}

/// 旅行日程を確定して通知する(管理者)
#[poise::command(slash_command, guild_only, rename = "確定", check = "access::admin_check")]
pub async fn schedule_confirm(ctx: Context<'_>) -> Result<(), Error> {
    // TODO: decisions(trip_dates)保存 → date_options.status=confirmed → notify(DateConfirmed) → pinned::refresh
    not_implemented(ctx, "/日程 確定").await
}
