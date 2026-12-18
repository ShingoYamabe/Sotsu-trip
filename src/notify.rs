//! 通知(通知チャンネル1つのみ)。通知するのは次の3種類だけ。回答のたびの通知はしない。
use crate::{state::Data, summary::fmt_date};
use anyhow::Result;
use poise::serenity_prelude as serenity;
use std::sync::Arc;

pub enum Notice {
    /// 確定した日付(YYYY-MM-DD)の一覧
    DateConfirmed { dates: Vec<String> },
    DateOptionsAdded { count: u64 },
    PlaceAdded { name: String, by: String },
}

impl Notice {
    fn text(&self) -> String {
        match self {
            Notice::DateConfirmed { dates } => format!(
                "📅 **旅行日程が確定しました**: {}",
                dates.iter().map(|d| fmt_date(d)).collect::<Vec<_>>().join("、")
            ),
            Notice::DateOptionsAdded { count } => {
                format!("🗓️ 候補日が{count}件追加されました。`/日程 回答` で回答してください。")
            }
            Notice::PlaceAdded { name, by } => format!("📍 候補地が追加されました: **{name}**(登録: {by})"),
        }
    }
}

pub async fn send(http: Arc<serenity::Http>, data: &Data, notice: Notice) -> Result<()> {
    let channel = serenity::ChannelId::new(data.config.notify_channel_id);
    // 表示名に @everyone 等が含まれてもメンションが飛ばないようにする
    let msg = serenity::CreateMessage::new()
        .content(notice.text())
        .allowed_mentions(serenity::CreateAllowedMentions::new());
    channel.send_message(http, msg).await?;
    Ok(())
}
