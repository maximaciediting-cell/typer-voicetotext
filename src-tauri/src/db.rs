use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dictation {
    pub id: i64,
    pub created_at: String,
    pub raw_text: String,
    pub cleaned_text: String,
    pub source_app: Option<String>,
    pub duration_ms: Option<i64>,
    pub model: Option<String>,
}

pub fn open(path: &PathBuf) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS dictations (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            created_at   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            raw_text     TEXT NOT NULL,
            cleaned_text TEXT NOT NULL,
            source_app   TEXT,
            duration_ms  INTEGER,
            model        TEXT
        );",
    )?;
    Ok(conn)
}

pub fn insert(
    conn: &Connection,
    raw_text: &str,
    cleaned_text: &str,
    source_app: Option<&str>,
    duration_ms: Option<i64>,
    model: Option<&str>,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO dictations (raw_text, cleaned_text, source_app, duration_ms, model)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![raw_text, cleaned_text, source_app, duration_ms, model],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn list(conn: &Connection) -> Result<Vec<Dictation>> {
    let mut stmt = conn.prepare(
        "SELECT id, created_at, raw_text, cleaned_text, source_app, duration_ms, model
         FROM dictations ORDER BY created_at DESC, id DESC LIMIT 500",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Dictation {
            id: row.get(0)?,
            created_at: row.get(1)?,
            raw_text: row.get(2)?,
            cleaned_text: row.get(3)?,
            source_app: row.get(4)?,
            duration_ms: row.get(5)?,
            model: row.get(6)?,
        })
    })?;
    rows.collect()
}

pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM dictations WHERE id = ?1", params![id])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_memory() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE dictations (
                id           INTEGER PRIMARY KEY AUTOINCREMENT,
                created_at   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                raw_text     TEXT NOT NULL,
                cleaned_text TEXT NOT NULL,
                source_app   TEXT,
                duration_ms  INTEGER,
                model        TEXT
            );",
        ).unwrap();
        conn
    }

    #[test]
    fn insert_and_list() {
        let conn = in_memory();
        insert(&conn, "um hello world", "Hello, world.", Some("Slack"), Some(1500), Some("base")).unwrap();
        let rows = list(&conn).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].cleaned_text, "Hello, world.");
        assert_eq!(rows[0].source_app.as_deref(), Some("Slack"));
    }

    #[test]
    fn delete_removes_row() {
        let conn = in_memory();
        let id = insert(&conn, "raw", "clean", None, None, None).unwrap();
        delete(&conn, id).unwrap();
        assert_eq!(list(&conn).unwrap().len(), 0);
    }

    #[test]
    fn list_returns_newest_first() {
        let conn = in_memory();
        insert(&conn, "first", "First.", None, None, None).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));
        insert(&conn, "second", "Second.", None, None, None).unwrap();
        let rows = list(&conn).unwrap();
        assert_eq!(rows[0].cleaned_text, "Second.");
    }
}
