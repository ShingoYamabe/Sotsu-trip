mod access;
mod backup;
mod commands;
mod config;
mod db;
mod error;
mod notify;
mod pinned;
mod render;
mod state;
mod summary;
mod validate;

use anyhow::Context as _;
use error::{Error, USER_FACING_RETRY};
use poise::serenity_prelude as serenity;
use state::Data;
use std::{path::PathBuf, sync::Arc};

async fn on_error(err: poise::FrameworkError<'_, Data, Error>) {
    match err {
        poise::FrameworkError::Command { error, ctx, .. } => {
            // 詳細はログへ。ユーザーには定型文のみ返す。
            tracing::error!("コマンド失敗 /{}: {error:#}", ctx.command().qualified_name);
            let _ = ctx
                .send(poise::CreateReply::default().content(USER_FACING_RETRY).ephemeral(true))
                .await;
        }
        poise::FrameworkError::CommandCheckFailed { ctx, .. } => {
            let _ = ctx
                .send(poise::CreateReply::default().content("このコマンドは実行できません。").ephemeral(true))
                .await;
        }
        other => {
            if let Err(e) = poise::builtins::on_error(other).await {
                tracing::error!("エラー処理に失敗: {e}");
            }
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // トークンは環境変数のみ。ログには出さない。
    let token = std::env::var("DISCORD_TOKEN").context("DISCORD_TOKEN が未設定です")?;
    let config_path = PathBuf::from(std::env::var("CONFIG_PATH").unwrap_or_else(|_| "config.toml".into()));
    let config = Arc::new(config::Config::load(&config_path)?);
    let pool = db::connect(&config.database_path).await?;

    if let Some(b) = config.backup.clone() {
        backup::spawn(pool.clone(), b);
    }

    let guild_id = serenity::GuildId::new(config.guild_id);
    let data_config = config.clone();

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: commands::all(),
            // 全コマンド共通: 対象サーバー以外では実行させない
            command_check: Some(|ctx| Box::pin(access::guild_check(ctx))),
            // 初回のコマンド実行時に参加者を自動登録
            pre_command: |ctx| {
                Box::pin(async move {
                    let id = ctx.author().id.get().to_string();
                    let name = ctx.author().display_name().to_string();
                    if let Err(e) = db::ensure_participant(&ctx.data().db, &id, &name).await {
                        tracing::error!("参加者の自動登録に失敗: {e:#}");
                    }
                })
            },
            on_error: |e| Box::pin(on_error(e)),
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                // コマンドは対象サーバーにのみ登録する(グローバル登録しない)
                poise::builtins::register_in_guild(ctx, &framework.options().commands, guild_id).await?;
                tracing::info!("起動しました");
                Ok(Data { config: data_config, db: pool, pinned_lock: tokio::sync::Mutex::new(()) })
            })
        })
        .build();

    // 特権インテントは使わない(GUILDSのみ)
    let intents = serenity::GatewayIntents::GUILDS;
    let mut client = serenity::ClientBuilder::new(token, intents).framework(framework).await?;
    client.start().await?;
    Ok(())
}
