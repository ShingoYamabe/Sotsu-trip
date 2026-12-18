//! 通知チャンネルの固定メッセージ(現状画像)の作成・更新。
use crate::state::Data;
use anyhow::Result;
use poise::serenity_prelude as serenity;

pub const KEY_CHANNEL: &str = "pinned_channel_id";
pub const KEY_MESSAGE: &str = "pinned_message_id";

/// 回答・登録・確定のたびに呼ぶ。メッセージが無ければ作成、あれば画像を差し替えて編集する。
/// TODO: 実装(load_snapshot → render → 編集。失敗時はテキストEmbedで代替)
pub async fn refresh(_http: &serenity::Http, _data: &Data) -> Result<()> {
    Ok(())
}
