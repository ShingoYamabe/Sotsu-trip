use crate::{config::Config, error::Error};
use sqlx::SqlitePool;
use std::sync::Arc;

/// 全コマンドから参照する共有状態。
pub struct Data {
    pub config: Arc<Config>,
    pub db: SqlitePool,
    /// 固定メッセージの更新を直列化する(同時回答で2通作られないように)。
    pub pinned_lock: tokio::sync::Mutex<()>,
}

pub type Context<'a> = poise::Context<'a, Data, Error>;
/// モーダルを使うコマンド用(ApplicationContext が必要)。
pub type AppContext<'a> = poise::ApplicationContext<'a, Data, Error>;
