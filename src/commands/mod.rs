use crate::{error::Error, notify::{self, Notice}, pinned, state::{Context, Data}};

mod admin;
mod help;
mod places;
mod schedule;
mod status;

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![
        schedule::schedule(),
        places::places(),
        status::status(),
        admin::admin(),
        help::help(),
    ]
}

/// 固定メッセージを更新する。失敗してもコマンド自体は成功扱い(ログだけ残す)。
pub(crate) async fn refresh_pinned(ctx: Context<'_>) {
    let http = ctx.serenity_context().http.clone();
    if let Err(e) = pinned::refresh(http, ctx.data()).await {
        tracing::error!("固定メッセージの更新に失敗: {e:#}");
    }
}

/// 通知チャンネルへ通知する。失敗してもコマンド自体は成功扱い。
pub(crate) async fn send_notice(ctx: Context<'_>, notice: Notice) {
    let http = ctx.serenity_context().http.clone();
    if let Err(e) = notify::send(http, ctx.data(), notice).await {
        tracing::error!("通知の送信に失敗: {e:#}");
    }
}

/// 本人にだけ見えるメッセージを返す。
pub(crate) async fn reply_ephemeral(ctx: Context<'_>, text: impl Into<String>) -> Result<(), Error> {
    ctx.send(poise::CreateReply::default().content(text).ephemeral(true)).await?;
    Ok(())
}
