//! /状況(実装順序の手順4)。画像生成は時間がかかるので先にdeferする(3秒制約)。
use crate::{db, error::Error, render, state::Context};
use poise::serenity_prelude as serenity;

/// 現状まとめ(画像)と未決定事項を表示する
#[poise::command(slash_command, guild_only, rename = "状況")]
pub async fn status(ctx: Context<'_>) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;

    let snap = db::load_snapshot(&ctx.data().db).await?;
    let font_dir = ctx.data().config.font_dir.clone();
    let snap_for_render = snap.clone();
    let png = tokio::task::spawn_blocking(move || render::render_status_png(&snap_for_render, &font_dir))
        .await
        .map_err(anyhow::Error::from)
        .and_then(|r| r);

    let undecided = if snap.undecided.is_empty() {
        "なし".to_string()
    } else {
        snap.undecided.iter().map(|u| format!("・{u}")).collect::<Vec<_>>().join("\n")
    };
    let embed = serenity::CreateEmbed::new().title("未決定事項").description(undecided);

    let reply = match png {
        Ok(bytes) => poise::CreateReply::default()
            .attachment(serenity::CreateAttachment::bytes(bytes, "status.png"))
            .embed(embed),
        Err(e) => {
            // 画像生成に失敗した場合はテキストEmbedで代替表示する
            tracing::error!("画像生成失敗: {e:#}");
            poise::CreateReply::default().embed(embed.footer(serenity::CreateEmbedFooter::new("画像の生成に失敗したため、テキストで表示しています")))
            // TODO: 参加者×候補日のテキスト版を追加
        }
    };
    ctx.send(reply.ephemeral(true)).await?;
    Ok(())
}
