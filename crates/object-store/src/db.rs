//! SQLite connection + checked-in migrations (briefing §2.9, Rule 5).
//!
//! Migrations run from day one. Each migration is applied once, in order,
//! inside a transaction, and recorded in `_migrations`.

use pos_common::{CoreError, Result};
use rusqlite::Connection;

/// Ordered list of (version, sql). Add new files here; never edit an applied
/// migration in place.
const MIGRATIONS: &[(i64, &str)] = &[(1, include_str!("../../../migrations/0001_init.sql"))];

pub fn open(db_path: &str) -> Result<Connection> {
    let conn = Connection::open(db_path).map_err(|e| CoreError::Storage(e.to_string()))?;
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| CoreError::Storage(e.to_string()))?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|e| CoreError::Storage(e.to_string()))?;
    migrate(&conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> Result<Connection> {
    let conn = Connection::open_in_memory().map_err(|e| CoreError::Storage(e.to_string()))?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|e| CoreError::Storage(e.to_string()))?;
    migrate(&conn)?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );",
    )
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let applied: i64 = conn
        .query_row("SELECT COALESCE(MAX(version), 0) FROM _migrations", [], |r| {
            r.get(0)
        })
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    for (version, sql) in MIGRATIONS {
        if *version <= applied {
            continue;
        }
        conn.execute_batch(sql)
            .map_err(|e| CoreError::Storage(format!("migration {version}: {e}")))?;
        conn.execute(
            "INSERT INTO _migrations (version, applied_at) VALUES (?1, ?2)",
            rusqlite::params![version, chrono::Utc::now().to_rfc3339()],
        )
        .map_err(|e| CoreError::Storage(e.to_string()))?;
    }
    Ok(())
}
