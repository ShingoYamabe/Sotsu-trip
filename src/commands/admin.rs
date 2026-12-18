//! /管理 …。すべて管理者専用(親コマンドと各サブコマンドの両方でチェックする)。
use super::{refresh_pinned, reply_ephemeral};
use crate::{access, db, error::Error, pinned, state::Context};
use poise::serenity_prelude as serenity;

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

/// 参加者を現状まとめから除外する
#[poise::command(slash_command, guild_only, rename = "除外", check = "access::admin_check")]
pub async fn admin_remove(
    ctx: Context<'_>,
    #[description = "除外する参加者"] user: serenity::User,
) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;
    let by = ctx.author().id.get().to_string();
    let done = db::deactivate_participant(&ctx.data().db, &user.id.get().to_string(), &by).await?;
    if !done {
        return reply_ephemeral(ctx, "その人は参加者として登録されていない(または除外済み)です。").await;
    }
    reply_ephemeral(ctx, format!("{} を除外しました(回答データは残しています)。", user.display_name())).await?;
    refresh_pinned(ctx).await;
    Ok(())
}

/// 日程の確定を取り消し、候補日をすべて候補に戻す
#[poise::command(slash_command, guild_only, rename = "確定取消", check = "access::admin_check")]
pub async fn admin_unconfirm(ctx: Context<'_>) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;
    let by = ctx.author().id.get().to_string();
    if !db::unconfirm(&ctx.data().db, &by).await? {
        return reply_ephemeral(ctx, "確定済みの日程はありません。").await;
    }
    reply_ephemeral(ctx, "確定を取り消しました。候補日はすべて候補に戻っています。").await?;
    refresh_pinned(ctx).await;
    Ok(())
}

/// 固定メッセージを作り直す
#[poise::command(slash_command, guild_only, rename = "固定再生成", check = "access::admin_check")]
pub async fn admin_repin(ctx: Context<'_>) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;
    let http = ctx.serenity_context().http.clone();
    pinned::recreate(http, ctx.data()).await?;
    reply_ephemeral(ctx, "固定メッセージを再生成しました。").await
}

/// 稼働確認
#[poise::command(slash_command, guild_only, rename = "稼働確認", check = "access::admin_check")]
pub async fn admin_ping(ctx: Context<'_>) -> Result<(), Error> {
    // DBへの疎通も確認する
    let one: i64 = sqlx::query_scalar("SELECT 1").fetch_one(&ctx.data().db).await?;
    reply_ephemeral(ctx, format!("稼働中です(DB: {})。", if one == 1 { "OK" } else { "NG" })).await
}
