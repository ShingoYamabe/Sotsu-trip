//! SQLiteのバックアップ(1日1回、クラウド同期フォルダへ複製)。旅行終了後に削除する。
use crate::config::BackupConfig;
use sqlx::SqlitePool;
use std::time::Duration;

pub fn spawn(pool: SqlitePool, cfg: BackupConfig) {
    tokio::spawn(async move {
        let mut t = tokio::time::interval(Duration::from_secs(cfg.interval_hours.max(1) * 3600));
        loop {
            t.tick().await;
            if let Err(e) = run_once(&pool, &cfg).await {
                tracing::error!("バックアップ失敗: {e:#}");
            }
        }
    });
}

pub async fn run_once(pool: &SqlitePool, cfg: &BackupConfig) -> anyhow::Result<()> {
    std::fs::create_dir_all(&cfg.dir)?;
    let name = format!("bot-{}.db", chrono::Local::now().format("%Y%m%d-%H%M%S"));
    let path = cfg.dir.join(name);
    sqlx::query("VACUUM INTO ?1")
        .bind(path.to_string_lossy().to_string())
        .execute(pool)
        .await?;
    tracing::info!("バックアップ完了: {}", path.display());
    // TODO: 古い世代の削除(直近N件だけ残す)
    Ok(())
}
