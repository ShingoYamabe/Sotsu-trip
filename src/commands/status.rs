//! /状況。画像生成は時間がかかるので先にdeferする(3秒制約)。
use crate::{db, error::Error, pinned, render, state::Context};
use poise::serenity_prelude as serenity;

/// 現状まとめ(画像)と未決定事項を表示する
#[poise::command(slash_command, guild_only, rename = "状況")]
pub async fn status(ctx: Context<'_>) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;

    let snap = db::load_snapshot(&ctx.data().db).await?;
    let reply = match render::render_status_png_async(&snap, &ctx.data().config.font_dir).await {
        Ok(bytes) => poise::CreateReply::default()
            .attachment(serenity::CreateAttachment::bytes(bytes, "status.png"))
            .embed(pinned::status_embed(&snap, true)),
        Err(e) => {
            // 画像生成に失敗した場合はテキストEmbedで代替表示する
            tracing::error!("画像生成失敗: {e:#}");
            poise::CreateReply::default().embed(pinned::status_embed(&snap, false))
        }
    };
    ctx.send(reply.ephemeral(true)).await?;
    Ok(())
}
