//! /管理 …(実装順序の手順5)。すべて管理者専用。
use super::not_implemented;
use crate::{access, error::Error, state::Context};

/// 管理者用コマンド
#[poise::command(
    slash_command,
    guild_only,
    rename = "管理",
    check = "access::admin_check",
    subcommands("admin_remove", "admin_unconfirm", "admin_repin", "admin_ping")
)]
pub async fn admin(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// 参加者を除外する
#[poise::command(slash_command, guild_only, rename = "除外", check = "access::admin_check")]
pub async fn admin_remove(ctx: Context<'_>) -> Result<(), Error> {
    not_implemented(ctx, "/管理 除外").await
}

/// 確定を取り消す
#[poise::command(slash_command, guild_only, rename = "確定取消", check = "access::admin_check")]
pub async fn admin_unconfirm(ctx: Context<'_>) -> Result<(), Error> {
    not_implemented(ctx, "/管理 確定取消").await
}

/// 固定メッセージを再生成する
#[poise::command(slash_command, guild_only, rename = "固定再生成", check = "access::admin_check")]
pub async fn admin_repin(ctx: Context<'_>) -> Result<(), Error> {
    not_implemented(ctx, "/管理 固定再生成").await
}

/// 稼働確認
#[poise::command(slash_command, guild_only, rename = "稼働確認", check = "access::admin_check")]
pub async fn admin_ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.send(poise::CreateReply::default().content("稼働中です。").ephemeral(true)).await?;
    Ok(())
}
