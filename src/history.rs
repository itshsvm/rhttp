use crate::models::Snapshot;
use anyhow::Result;
use rusqlite::{params, Connection};
use std::fs;

fn connection() -> Result<Connection> {
    fs::create_dir_all("rhttp-data")?;
    let connection = Connection::open("rhttp-data/history.sqlite")?;
    connection.execute(
        "CREATE TABLE IF NOT EXISTS requests (
            id INTEGER PRIMARY KEY,
            method TEXT NOT NULL,
            url TEXT NOT NULL,
            status INTEGER NOT NULL,
            elapsed_ms INTEGER NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;
    Ok(connection)
}

pub fn save(snapshot: &Snapshot) -> Result<()> {
    connection()?.execute(
        "INSERT INTO requests(method, url, status, elapsed_ms) VALUES (?1, ?2, ?3, ?4)",
        params![
            snapshot.method,
            snapshot.url,
            snapshot.status,
            snapshot.elapsed_ms as i64
        ],
    )?;
    Ok(())
}

pub fn print_recent(limit: usize) -> Result<()> {
    let connection = connection()?;
    let mut statement = connection.prepare(
        "SELECT id, method, url, status, elapsed_ms, created_at
         FROM requests ORDER BY id DESC LIMIT ?1",
    )?;
    let rows = statement.query_map([limit as i64], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, String>(5)?,
        ))
    })?;

    for row in rows {
        let (id, method, url, status, elapsed, created) = row?;
        println!("#{id} {method} {status} {elapsed}ms {created}\n  {url}");
    }
    Ok(())
}
