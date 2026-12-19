//! SQLite storage of the settings, the paired computers and their syncs.

use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub max_send_kbps: u32,
    pub max_recv_kbps: u32,
    pub rescan_minutes: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            max_send_kbps: 0,
            max_recv_kbps: 0,
            rescan_minutes: 60,
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        if self.max_send_kbps > 10_000_000 || self.max_recv_kbps > 10_000_000 {
            return Err("A limit goes up to 10000000 KiB/s.".into());
        }
        if !(1..=1440).contains(&self.rescan_minutes) {
            return Err("The full rescan runs every 1 to 1440 minutes.".into());
        }
        Ok(())
    }
}

pub async fn settings(pool: &SqlitePool) -> Result<Settings, sqlx::Error> {
    let row: Option<(i64, i64, i64)> = sqlx::query_as(
        "SELECT max_send_kbps, max_recv_kbps, rescan_minutes FROM settings WHERE id = 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(
        row.map_or_else(Settings::default, |(send, receive, rescan)| Settings {
            max_send_kbps: u32::try_from(send).unwrap_or_default(),
            max_recv_kbps: u32::try_from(receive).unwrap_or_default(),
            rescan_minutes: u32::try_from(rescan).unwrap_or(60),
        }),
    )
}

pub async fn save_settings(pool: &SqlitePool, settings: Settings) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT OR REPLACE INTO settings (id, max_send_kbps, max_recv_kbps, rescan_minutes) \
         VALUES (1, ?, ?, ?)",
    )
    .bind(i64::from(settings.max_send_kbps))
    .bind(i64::from(settings.max_recv_kbps))
    .bind(i64::from(settings.rescan_minutes))
    .execute(pool)
    .await
    .map(drop)
}

/// A computer paired with the NAS.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    pub client_version: String,
    pub paired_at: i64,
}

pub async fn devices(pool: &SqlitePool) -> Result<Vec<Device>, sqlx::Error> {
    sqlx::query_as("SELECT id, name, client_version, paired_at FROM devices ORDER BY paired_at, id")
        .fetch_all(pool)
        .await
}

pub async fn device(pool: &SqlitePool, id: &str) -> Result<Option<Device>, sqlx::Error> {
    sqlx::query_as("SELECT id, name, client_version, paired_at FROM devices WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Pairs a computer, or updates its name and version when it pairs again.
pub async fn pair(pool: &SqlitePool, device: &Device) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO devices (id, name, client_version, paired_at) VALUES (?, ?, ?, ?) \
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, client_version = excluded.client_version",
    )
    .bind(&device.id)
    .bind(&device.name)
    .bind(&device.client_version)
    .bind(device.paired_at)
    .execute(pool)
    .await
    .map(drop)
}

/// Deletes a computer together with all its syncs.
pub async fn unpair(pool: &SqlitePool, id: &str) -> Result<bool, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    sqlx::query("DELETE FROM syncs WHERE device = ?")
        .bind(id)
        .execute(&mut *transaction)
        .await?;
    let gone = sqlx::query("DELETE FROM devices WHERE id = ?")
        .bind(id)
        .execute(&mut *transaction)
        .await?
        .rows_affected()
        > 0;
    transaction.commit().await?;
    Ok(gone)
}

/// A sync between a folder of a computer and a folder of a data disk.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Sync {
    pub id: String,
    pub device: String,
    pub name: String,
    /// Logical NAS folder in the form `<disk>/<folder>`.
    pub nas_path: String,
    /// Computer folder as reported by the client.
    pub pc_path: String,
    pub mode: String,
    pub paused: bool,
    pub revoked: bool,
    pub created_at: i64,
}

pub async fn syncs(pool: &SqlitePool) -> Result<Vec<Sync>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, device, name, nas_path, pc_path, mode, paused, revoked, created_at \
         FROM syncs ORDER BY created_at, id",
    )
    .fetch_all(pool)
    .await
}

pub async fn sync(pool: &SqlitePool, id: &str) -> Result<Option<Sync>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, device, name, nas_path, pc_path, mode, paused, revoked, created_at \
         FROM syncs WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// Inserts a new sync, which starts without files, or updates an existing one. The last alignment
/// and what is known of its files are kept.
pub async fn save_sync(pool: &SqlitePool, sync: &Sync) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO syncs \
         (id, device, name, nas_path, pc_path, mode, paused, revoked, created_at, files_known) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 1) \
         ON CONFLICT(id) DO UPDATE SET device = excluded.device, name = excluded.name, \
         nas_path = excluded.nas_path, pc_path = excluded.pc_path, mode = excluded.mode, \
         paused = excluded.paused, revoked = excluded.revoked, created_at = excluded.created_at",
    )
    .bind(&sync.id)
    .bind(&sync.device)
    .bind(&sync.name)
    .bind(&sync.nas_path)
    .bind(&sync.pc_path)
    .bind(&sync.mode)
    .bind(sync.paused)
    .bind(sync.revoked)
    .bind(sync.created_at)
    .execute(pool)
    .await
    .map(drop)
}

/// Notes that a sync is aligned now, at most twice a minute.
pub async fn mark_synced(pool: &SqlitePool, id: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE syncs SET synced_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ? \
         AND (synced_at IS NULL OR synced_at < strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-30 seconds'))",
    )
    .bind(id)
    .execute(pool)
    .await
    .map(drop)
}

/// When a sync was last aligned, in UTC.
pub async fn synced_at(pool: &SqlitePool, id: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT synced_at FROM syncs WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map(Option::flatten)
}

/// A file that Syncthing wrote or deleted in the folder of a sync.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, sqlx::FromRow)]
pub struct Change {
    #[serde(skip)]
    pub sync: String,
    pub path: String,
    /// `added`, `modified` or `deleted`.
    pub action: String,
    pub time: String,
}

const CHANGES_KEPT: i64 = 100;

/// Active syncs whose files are not all known.
pub async fn syncs_to_learn(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM syncs WHERE files_known = 0 AND revoked = 0")
        .fetch_all(pool)
        .await
}

/// Notes the files a sync has.
pub async fn learn_files(pool: &SqlitePool, id: &str, paths: &[String]) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    if sqlx::query("UPDATE syncs SET files_known = 1 WHERE id = ?")
        .bind(id)
        .execute(&mut *transaction)
        .await?
        .rows_affected()
        > 0
    {
        for path in paths {
            sqlx::query("INSERT OR IGNORE INTO files (sync, path) VALUES (?, ?)")
                .bind(id)
                .bind(path)
                .execute(&mut *transaction)
                .await?;
        }
    }
    transaction.commit().await
}

/// The files of every sync have to be read again, after some changes were missed.
pub async fn forget_files_known(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE syncs SET files_known = 0")
        .execute(pool)
        .await
        .map(drop)
}

/// Records changes, oldest first. A written file is `added` when the sync did not have it.
pub async fn record_changes(pool: &SqlitePool, changes: &[Change]) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    for change in changes {
        let known: Option<i64> = sqlx::query_scalar("SELECT 1 FROM syncs WHERE id = ?")
            .bind(&change.sync)
            .fetch_optional(&mut *transaction)
            .await?;
        if known.is_none() {
            continue;
        }
        let action = if change.action == "deleted" {
            sqlx::query("DELETE FROM files WHERE sync = ? AND path = ?")
                .bind(&change.sync)
                .bind(&change.path)
                .execute(&mut *transaction)
                .await?;
            "deleted"
        } else if sqlx::query("INSERT OR IGNORE INTO files (sync, path) VALUES (?, ?)")
            .bind(&change.sync)
            .bind(&change.path)
            .execute(&mut *transaction)
            .await?
            .rows_affected()
            > 0
        {
            "added"
        } else {
            "modified"
        };
        sqlx::query("INSERT INTO changes (sync, path, action, time) VALUES (?, ?, ?, ?)")
            .bind(&change.sync)
            .bind(&change.path)
            .bind(action)
            .bind(&change.time)
            .execute(&mut *transaction)
            .await?;
    }
    let touched: std::collections::BTreeSet<&str> =
        changes.iter().map(|change| change.sync.as_str()).collect();
    for id in touched {
        sqlx::query(
            "DELETE FROM changes WHERE sync = ?1 AND id <= \
             (SELECT id FROM changes WHERE sync = ?1 ORDER BY id DESC LIMIT 1 OFFSET ?2)",
        )
        .bind(id)
        .bind(CHANGES_KEPT)
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await
}

/// The latest changes of a sync, newest first.
pub async fn changes(pool: &SqlitePool, id: &str, count: i64) -> Result<Vec<Change>, sqlx::Error> {
    sqlx::query_as(
        "SELECT sync, path, action, time FROM changes WHERE sync = ? ORDER BY id DESC LIMIT ?",
    )
    .bind(id)
    .bind(count)
    .fetch_all(pool)
    .await
}

pub async fn delete_sync(pool: &SqlitePool, id: &str) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query("DELETE FROM syncs WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected()
        > 0)
}

#[cfg(test)]
#[path = "../tests/unit/axum/store.rs"]
mod tests;
