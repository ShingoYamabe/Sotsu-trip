//! 通知チャンネルの「固定メッセージ」(現状画像)の作成・更新。
//! Discordの「ピン留め」ではなく、Botが1通だけ作って編集し続けるメッセージ(ピン留めにはメッセージ管理権限が要るため使わない)。
use crate::{db, render, state::Data, summary::Snapshot, validate::truncate_chars};
use anyhow::Result;
use poise::serenity_prelude as serenity;
use serenity::{
    ChannelId, CreateAllowedMentions, CreateAttachment, CreateEmbed, CreateEmbedFooter, CreateMessage,
    EditAttachments, EditMessage, MessageId,
};
use std::sync::Arc;

pub const KEY_CHANNEL: &str = "pinned_channel_id";
pub const KEY_MESSAGE: &str = "pinned_message_id";
const HEADER: &str = "📌 卒業旅行 現状(回答・登録・確定のたびに自動更新)";

/// 現状のEmbed。画像ありなら本体は画像、なければテキストで代替表示する。
pub fn status_embed(snap: &Snapshot, with_image: bool) -> CreateEmbed {
    let e = CreateEmbed::new().title("卒業旅行 現状まとめ");
    if with_image {
        e.image("attachment://status.png").field("未決定事項", snap.undecided_text(), false)
    } else {
        e.description(truncate_chars(&snap.as_text(), 3800))
            .field("未決定事項", snap.undecided_text(), false)
            .footer(CreateEmbedFooter::new("画像の生成に失敗したため、テキストで表示しています"))
    }
}

async fn build_payload(data: &Data, snap: &Snapshot) -> (CreateEmbed, Option<CreateAttachment>) {
    match render::render_status_png_async(snap, &data.config.font_dir).await {
        Ok(png) => (status_embed(snap, true), Some(CreateAttachment::bytes(png, "status.png"))),
        Err(e) => {
            tracing::error!("画像生成失敗(テキストで代替): {e:#}");
            (status_embed(snap, false), None)
        }
    }
}

/// 保存済みの固定メッセージID(通知チャンネルが変わっていたら無効)。
async fn stored_message(data: &Data, channel: ChannelId) -> Result<Option<MessageId>> {
    let ch = db::bot_state_get(&data.db, KEY_CHANNEL).await?;
    let msg = db::bot_state_get(&data.db, KEY_MESSAGE).await?;
    if let (Some(ch), Some(msg)) = (ch, msg) {
        if ch == channel.get().to_string() {
            if let Ok(id) = msg.parse::<u64>() {
                if id != 0 {
                    return Ok(Some(MessageId::new(id)));
                }
            }
        }
    }
    Ok(None)
}

/// メッセージが削除されていたか(その場合のみ作り直す。通信エラーで2通作らないため)。
fn is_message_gone(e: &serenity::Error) -> bool {
    let s = e.to_string();
    s.contains("Unknown Message") || s.contains("404")
}

/// 回答・登録・確定のたびに呼ぶ。メッセージが無ければ作成、あれば画像を差し替えて編集する。
pub async fn refresh(http: Arc<serenity::Http>, data: &Data) -> Result<()> {
    let _guard = data.pinned_lock.lock().await;
    let snap = db::load_snapshot(&data.db).await?;
    let (embed, attachment) = build_payload(data, &snap).await;
    let channel = ChannelId::new(data.config.notify_channel_id);

    if let Some(mid) = stored_message(data, channel).await? {
        let attachments = match &attachment {
            Some(a) => EditAttachments::new().add(a.clone()),
            None => EditAttachments::new(), // 古い画像を残さない
        };
        let edit = EditMessage::new().content(HEADER).embed(embed.clone()).attachments(attachments);
        match channel.edit_message(http.clone(), mid, edit).await {
            Ok(_) => return Ok(()),
            Err(e) if is_message_gone(&e) => tracing::warn!("固定メッセージが見つからないため作り直します"),
            Err(e) => return Err(e.into()),
        }
    }

    let mut msg = CreateMessage::new()
        .content(HEADER)
        .embed(embed)
        .allowed_mentions(CreateAllowedMentions::new());
    if let Some(a) = attachment {
        msg = msg.add_file(a);
    }
    let sent = channel.send_message(http, msg).await?;
    db::bot_state_set(&data.db, KEY_CHANNEL, &channel.get().to_string(), "bot").await?;
    db::bot_state_set(&data.db, KEY_MESSAGE, &sent.id.get().to_string(), "bot").await?;
    Ok(())
}

/// `/管理 固定再生成`: 古い固定メッセージを(できれば)消して作り直す。
pub async fn recreate(http: Arc<serenity::Http>, data: &Data) -> Result<()> {
    let channel = ChannelId::new(data.config.notify_channel_id);
    if let Some(mid) = stored_message(data, channel).await? {
        // 自分のメッセージなので追加権限なしで削除できる。失敗しても続行する。
        if let Err(e) = channel.delete_message(http.clone(), mid).await {
            tracing::warn!("古い固定メッセージを削除できませんでした: {e}");
        }
    }
    db::bot_state_set(&data.db, KEY_MESSAGE, "", "bot").await?;
    refresh(http, data).await
}
