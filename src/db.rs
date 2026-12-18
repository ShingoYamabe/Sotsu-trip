use crate::summary::{build_matrix, Answer, PlaceSummary, Snapshot};
use anyhow::Result;
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    SqlitePool,
};
use std::path::Path;

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

pub async fn connect(path: &Path) -> Result<SqlitePool> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let opts = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new().max_connections(5).connect_with(opts).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// 初回のコマンド実行時に参加者を自動登録(表示名は毎回更新)。
pub async fn ensure_participant(pool: &SqlitePool, discord_id: &str, display_name: &str) -> Result<()> {
    let ts = now();
    sqlx::query(
        "INSERT INTO participants (discord_id, display_name, joined_at, updated_by, updated_at)
         VALUES (?1, ?2, ?3, ?1, ?3)
         ON CONFLICT(discord_id) DO UPDATE SET
           display_name = excluded.display_name,
           updated_at   = excluded.updated_at",
    )
    .bind(discord_id)
    .bind(display_name)
    .bind(&ts)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn bot_state_get(pool: &SqlitePool, key: &str) -> Result<Option<String>> {
    Ok(sqlx::query_scalar::<_, String>("SELECT value FROM bot_state WHERE key = ?1")
        .bind(key)
        .fetch_optional(pool)
        .await?)
}

pub async fn bot_state_set(pool: &SqlitePool, key: &str, value: &str, by: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO bot_state (key, value, updated_by, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value,
           updated_by = excluded.updated_by, updated_at = excluded.updated_at",
    )
    .bind(key)
    .bind(value)
    .bind(by)
    .bind(now())
    .execute(pool)
    .await?;
    Ok(())
}

/// 現状まとめ用のスナップショットを読み込む。
pub async fn load_snapshot(pool: &SqlitePool) -> Result<Snapshot> {
    let participants: Vec<(String, String)> = sqlx::query_as(
        "SELECT discord_id, display_name FROM participants
         WHERE active = 1 AND deleted_at IS NULL ORDER BY joined_at",
    )
    .fetch_all(pool)
    .await?;

    let options: Vec<(i64, String)> = sqlx::query_as(
        "SELECT id, date FROM date_options
         WHERE status != 'excluded' AND deleted_at IS NULL ORDER BY date",
    )
    .fetch_all(pool)
    .await?;

    let raw: Vec<(String, i64, String)> = sqlx::query_as(
        "SELECT discord_id, option_id, answer FROM availability WHERE deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await?;
    let answers: Vec<(String, i64, Answer)> =
        raw.into_iter().map(|(u, o, a)| (u, o, Answer::from_db(&a))).collect();

    let (rows, tallies) = build_matrix(&participants, &options, &answers);

    let places: Vec<(String, String)> = sqlx::query_as(
        "SELECT p.name, COALESCE(pt.display_name, '')
         FROM places p LEFT JOIN participants pt ON pt.discord_id = p.created_by
         WHERE p.deleted_at IS NULL ORDER BY p.id",
    )
    .fetch_all(pool)
    .await?;

    let decided: Vec<(String, String)> =
        sqlx::query_as("SELECT key, value FROM decisions WHERE deleted_at IS NULL ORDER BY key")
            .fetch_all(pool)
            .await?;

    let mut undecided = Vec::new();
    if !decided.iter().any(|(k, _)| k == "trip_dates") {
        undecided.push("旅行日程".to_string());
    }
    // TODO: 行き先など、他の未決定事項の定義(decisions のキー設計)

    Ok(Snapshot {
        dates: options.into_iter().map(|(_, d)| d).collect(),
        rows,
        tallies,
        places: places
            .into_iter()
            .map(|(name, created_by_name)| PlaceSummary { name, created_by_name })
            .collect(),
        decided,
        undecided,
    })
}
