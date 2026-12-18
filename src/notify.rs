//! 通知(通知チャンネル1つのみ)。通知するのは次の3種類だけ。回答のたびの通知はしない。
use crate::state::Data;
use anyhow::Result;
use poise::serenity_prelude as serenity;

#[allow(dead_code)]
pub enum Notice {
    DateConfirmed { summary: String },
    DateOptionsAdded { count: usize },
    PlaceAdded { name: String, by: String },
}

/// TODO: 実装(ChannelId::new(data.config.notify_channel_id).say(...))
pub async fn send(_http: &serenity::Http, _data: &Data, _notice: Notice) -> Result<()> {
    Ok(())
}
