use crate::summary::{build_matrix, Answer, PlaceSummary, Snapshot};
use anyhow::Result;
use std::collections::HashMap;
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

// ───────────── 候補日 ─────────────

/// 回答対象の候補日(status = candidate)。
pub async fn candidate_options(pool: &SqlitePool) -> Result<Vec<(i64, String)>> {
    Ok(sqlx::query_as(
        "SELECT id, date FROM date_options
         WHERE status = 'candidate' AND deleted_at IS NULL ORDER BY date",
    )
    .fetch_all(pool)
    .await?)
}

/// 除外されていない候補日の件数(上限25件のチェック用)。
pub async fn active_option_count(pool: &SqlitePool) -> Result<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COUNT(*) FROM date_options WHERE status != 'excluded' AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?)
}

pub async fn confirmed_exists(pool: &SqlitePool) -> Result<bool> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM date_options WHERE status = 'confirmed' AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    Ok(n > 0)
}

/// 候補日を追加する。既に登録済みの日付は無視し、追加できた件数を返す。
pub async fn add_date_options(pool: &SqlitePool, dates: &[String], by: &str) -> Result<u64> {
    let ts = now();
    let mut tx = pool.begin().await?;
    let mut added = 0;
    for d in dates {
        let r = sqlx::query(
            "INSERT OR IGNORE INTO date_options (date, created_by, created_at, updated_by, updated_at)
             VALUES (?1, ?2, ?3, ?2, ?3)",
        )
        .bind(d)
        .bind(by)
        .bind(&ts)
        .execute(&mut *tx)
        .await?;
        added += r.rows_affected();
    }
    tx.commit().await?;
    Ok(added)
}

/// 自分の回答(option_id → 回答)。
pub async fn my_answers(pool: &SqlitePool, discord_id: &str) -> Result<HashMap<i64, Answer>> {
    let rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT option_id, answer FROM availability WHERE discord_id = ?1 AND deleted_at IS NULL",
    )
    .bind(discord_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(o, a)| (o, Answer::from_db(&a))).collect())
}

/// 回答をまとめてupsertする(同時更新でも主キーで競合しない)。
pub async fn save_answers(pool: &SqlitePool, discord_id: &str, answers: &[(i64, Answer)]) -> Result<()> {
    let ts = now();
    let mut tx = pool.begin().await?;
    for (opt, a) in answers {
        sqlx::query(
            "INSERT INTO availability (discord_id, option_id, answer, updated_by, updated_at)
             VALUES (?1, ?2, ?3, ?1, ?4)
             ON CONFLICT(discord_id, option_id) DO UPDATE SET
               answer = excluded.answer, updated_by = excluded.updated_by,
               updated_at = excluded.updated_at, deleted_at = NULL",
        )
        .bind(discord_id)
        .bind(opt)
        .bind(a.as_db())
        .bind(&ts)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// 日程を確定する。選ばれた日を confirmed、残りの候補を excluded にして decisions へ記録する。
/// 呼び出し側で「選んだ日がすべて候補に含まれる」ことを確認しておくこと。
pub async fn confirm_dates(pool: &SqlitePool, dates: &[String], by: &str) -> Result<()> {
    let ts = now();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE date_options SET status = 'excluded', updated_by = ?1, updated_at = ?2
         WHERE status = 'candidate' AND deleted_at IS NULL",
    )
    .bind(by)
    .bind(&ts)
    .execute(&mut *tx)
    .await?;
    for d in dates {
        sqlx::query(
            "UPDATE date_options SET status = 'confirmed', updated_by = ?1, updated_at = ?2
             WHERE date = ?3 AND deleted_at IS NULL",
        )
        .bind(by)
        .bind(&ts)
        .bind(d)
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query(
        "INSERT INTO decisions (key, value, decided_by, decided_at, updated_by, updated_at)
         VALUES ('trip_dates', ?1, ?2, ?3, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET
           value = excluded.value, decided_by = excluded.decided_by, decided_at = excluded.decided_at,
           updated_by = excluded.updated_by, updated_at = excluded.updated_at, deleted_at = NULL",
    )
    .bind(dates.join(", "))
    .bind(by)
    .bind(&ts)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// 確定を取り消し、候補日をすべて候補状態に戻す。確定済みでなければ false。
pub async fn unconfirm(pool: &SqlitePool, by: &str) -> Result<bool> {
    let ts = now();
    let mut tx = pool.begin().await?;
    let r = sqlx::query(
        "UPDATE decisions SET deleted_at = ?1, updated_by = ?2, updated_at = ?1
         WHERE key = 'trip_dates' AND deleted_at IS NULL",
    )
    .bind(&ts)
    .bind(by)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE date_options SET status = 'candidate', updated_by = ?1, updated_at = ?2
         WHERE status IN ('confirmed', 'excluded') AND deleted_at IS NULL",
    )
    .bind(by)
    .bind(&ts)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(r.rows_affected() > 0)
}

// ───────────── 参加者 ─────────────

/// 参加者を除外する(回答データは残す)。該当者がいなければ false。
pub async fn deactivate_participant(pool: &SqlitePool, discord_id: &str, by: &str) -> Result<bool> {
    let r = sqlx::query(
        "UPDATE participants SET active = 0, updated_by = ?2, updated_at = ?3
         WHERE discord_id = ?1 AND active = 1",
    )
    .bind(discord_id)
    .bind(by)
    .bind(now())
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

// ───────────── 候補地 ─────────────

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PlaceRow {
    pub id: i64,
    pub name: String,
    pub url: Option<String>,
    pub address: Option<String>,
    pub summary: Option<String>,
    pub note: Option<String>,
    pub created_by: String,
    pub created_by_name: Option<String>,
    pub version: i64,
}

const PLACE_SELECT: &str = "SELECT p.id, p.name, p.url, p.address, p.summary, p.note, p.created_by,
        pt.display_name AS created_by_name, p.version
     FROM places p LEFT JOIN participants pt ON pt.discord_id = p.created_by";

pub async fn list_places(pool: &SqlitePool) -> Result<Vec<PlaceRow>> {
    Ok(sqlx::query_as::<_, PlaceRow>(&format!("{PLACE_SELECT} WHERE p.deleted_at IS NULL ORDER BY p.id"))
        .fetch_all(pool)
        .await?)
}

pub async fn get_place(pool: &SqlitePool, id: i64) -> Result<Option<PlaceRow>> {
    Ok(sqlx::query_as::<_, PlaceRow>(&format!("{PLACE_SELECT} WHERE p.id = ?1 AND p.deleted_at IS NULL"))
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

/// 空文字はNULLとして保存する。
fn nz(s: &str) -> Option<&str> {
    let t = s.trim();
    (!t.is_empty()).then_some(t)
}

pub async fn insert_place(
    pool: &SqlitePool,
    by: &str,
    name: &str,
    url: &str,
    address: &str,
    summary: &str,
    note: &str,
) -> Result<i64> {
    let ts = now();
    Ok(sqlx::query_scalar(
        "INSERT INTO places (name, url, address, summary, note, created_by, created_at, updated_by, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?6, ?7) RETURNING id",
    )
    .bind(name.trim())
    .bind(nz(url))
    .bind(nz(address))
    .bind(nz(summary))
    .bind(nz(note))
    .bind(by)
    .bind(&ts)
    .fetch_one(pool)
    .await?)
}

/// 楽観ロック付き更新。version が一致しなければ(=他の人が先に更新した)false。
#[allow(clippy::too_many_arguments)]
pub async fn update_place(
    pool: &SqlitePool,
    id: i64,
    expected_version: i64,
    by: &str,
    name: &str,
    url: &str,
    address: &str,
    summary: &str,
    note: &str,
) -> Result<bool> {
    let r = sqlx::query(
        "UPDATE places SET name = ?1, url = ?2, address = ?3, summary = ?4, note = ?5,
           updated_by = ?6, updated_at = ?7, version = version + 1
         WHERE id = ?8 AND version = ?9 AND deleted_at IS NULL",
    )
    .bind(name.trim())
    .bind(nz(url))
    .bind(nz(address))
    .bind(nz(summary))
    .bind(nz(note))
    .bind(by)
    .bind(now())
    .bind(id)
    .bind(expected_version)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

/// 論理削除。
pub async fn delete_place(pool: &SqlitePool, id: i64, by: &str) -> Result<bool> {
    let ts = now();
    let r = sqlx::query(
        "UPDATE places SET deleted_at = ?1, updated_by = ?2, updated_at = ?1, version = version + 1
         WHERE id = ?3 AND deleted_at IS NULL",
    )
    .bind(&ts)
    .bind(by)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}
