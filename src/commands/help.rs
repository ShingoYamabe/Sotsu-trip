use crate::{error::Error, state::Context};

/// コマンド一覧と使い方
#[poise::command(slash_command, guild_only, rename = "ヘルプ")]
pub async fn help(ctx: Context<'_>) -> Result<(), Error> {
    let text = "\
**日程**
`/日程 回答` ○の日・△の日を選ぶ(未選択は×。再実行で変更可)
`/日程 作成` `/日程 確定` 管理者用

**場所**
`/場所 追加` `/場所 一覧` `/場所 編集` `/場所 削除`

**その他**
`/状況` 現状まとめを表示 / `/ヘルプ` この画面";
    ctx.send(poise::CreateReply::default().content(text).ephemeral(true)).await?;
    Ok(())
}
