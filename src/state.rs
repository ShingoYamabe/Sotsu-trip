use crate::{config::Config, error::Error};
use sqlx::SqlitePool;
use std::sync::Arc;

/// 全コマンドから参照する共有状態。
pub struct Data {
    pub config: Arc<Config>,
    pub db: SqlitePool,
}

pub type Context<'a> = poise::Context<'a, Data, Error>;
