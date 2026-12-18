//! /場所 追加・一覧・編集・削除(実装順序の手順2)
use super::not_implemented;
use crate::{error::Error, state::Context};

/// 行きたい場所の候補を管理する
#[poise::command(
    slash_command,
    guild_only,
    rename = "場所",
    subcommands("place_add", "place_list", "place_edit", "place_delete")
)]
pub async fn places(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// 候補地を追加する(モーダルで入力)
#[poise::command(slash_command, guild_only, rename = "追加")]
pub async fn place_add(ctx: Context<'_>) -> Result<(), Error> {
    // TODO: poise::Modal(名称・URL・所在地・概要・備考の5欄)→ validate::validate_place → INSERT
    //       → pinned::refresh、notify::send(PlaceAdded)
    not_implemented(ctx, "/場所 追加").await
}

/// 候補地を一覧表示する
#[poise::command(slash_command, guild_only, rename = "一覧")]
pub async fn place_list(ctx: Context<'_>) -> Result<(), Error> {
    // TODO: Embed一覧(ページ送り)。URLはEmbed本文に載せる(画像内URLはクリック不可)
    not_implemented(ctx, "/場所 一覧").await
}

/// 候補地を編集する(登録者・管理者)
#[poise::command(slash_command, guild_only, rename = "編集")]
pub async fn place_edit(ctx: Context<'_>) -> Result<(), Error> {
    // TODO: access::can_modify、versionによる楽観ロック(UPDATE ... WHERE id=? AND version=?)
    not_implemented(ctx, "/場所 編集").await
}

/// 候補地を削除する(登録者・管理者)
#[poise::command(slash_command, guild_only, rename = "削除")]
pub async fn place_delete(ctx: Context<'_>) -> Result<(), Error> {
    // TODO: access::can_modify、論理削除(deleted_at)
    not_implemented(ctx, "/場所 削除").await
}
