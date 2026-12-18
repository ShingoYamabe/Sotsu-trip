use crate::{error::Error, state::{Context, Data}};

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

/// 未実装コマンド用の仮応答(実装順序は SPEC.MD 12章)。
pub(crate) async fn not_implemented(ctx: Context<'_>, what: &str) -> Result<(), Error> {
    ctx.send(
        poise::CreateReply::default()
            .content(format!("`{what}` は未実装です。"))
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
