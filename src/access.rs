//! アクセス制御。Discord側のコマンド表示設定には頼らず、コード側で必ず確認する。
use crate::{error::Error, state::Context};

/// 実行場所が設定の対象サーバーか。全コマンド共通(FrameworkOptions::command_check)。
pub async fn guild_check(ctx: Context<'_>) -> Result<bool, Error> {
    Ok(ctx.guild_id().map(|g| g.get()) == Some(ctx.data().config.guild_id))
}

/// 管理者か。管理者専用コマンドに `check = "crate::access::admin_check"` で付ける。
pub async fn admin_check(ctx: Context<'_>) -> Result<bool, Error> {
    Ok(ctx.data().config.is_admin(ctx.author().id.get()))
}

/// 登録者本人か管理者か(`/場所 編集` `/場所 削除` の実行時に使う)。
pub fn can_modify(ctx: Context<'_>, created_by: &str) -> bool {
    let me = ctx.author().id.get();
    ctx.data().config.is_admin(me) || created_by == me.to_string()
}
