use crate::paths::state;
use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

const MIGRATIONS: &[&str] = &[
    "CREATE TABLE recent (id TEXT PRIMARY KEY, count INTEGER NOT NULL, last INTEGER NOT NULL);
     CREATE TABLE kv (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
    "CREATE TABLE notif (id INTEGER PRIMARY KEY AUTOINCREMENT, app TEXT, summary TEXT, body TEXT, icon TEXT,
                         image TEXT, urgency INTEGER, time INTEGER, read INTEGER);
     CREATE TABLE clip (id INTEGER PRIMARY KEY AUTOINCREMENT, hash TEXT UNIQUE, kind TEXT, text TEXT, path TEXT,
                        mime TEXT, time INTEGER, pinned INTEGER);
     CREATE INDEX clip_time ON clip (pinned, time);",
];

pub fn open() -> Result<Connection> {
    let path = state().join("najm.db");
    std::fs::create_dir_all(path.parent().unwrap())?;
    let conn = Connection::open(&path).with_context(|| format!("opening {}", path.display()))?;
    // NOTE: What was copied and every notification are in here: nobody else's business.
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path.parent().unwrap(), std::fs::Permissions::from_mode(0o700));
    conn.busy_timeout(std::time::Duration::from_secs(2))?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    migrate(&conn)?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> Result<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(version.max(0) as usize) {
        conn.execute_batch(sql).with_context(|| format!("migration {}", i + 1))?;
        conn.pragma_update(None, "user_version", (i + 1) as i64)?;
        if i == 0 {
            import_old_recent(conn);
        }
    }
    Ok(())
}

fn import_old_recent(conn: &Connection) {
    let Ok(text) = std::fs::read_to_string(state().join("launcher.json")) else { return };
    let Ok(v) = serde_json::from_str::<Value>(&text) else { return };
    let now = now();
    for (i, id) in v["recent"].as_array().into_iter().flatten().filter_map(Value::as_str).enumerate() {
        let _ = conn.execute("INSERT OR IGNORE INTO recent (id, count, last) VALUES (?1, 1, ?2)", params![id, now - i as i64 * 60]);
    }
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

pub fn recent_add(id: &str) -> Result<()> {
    open()?.execute(
        "INSERT INTO recent (id, count, last) VALUES (?1, 1, ?2)
         ON CONFLICT(id) DO UPDATE SET count = count + 1, last = excluded.last",
        params![id, now()],
    )?;
    Ok(())
}

pub fn recent_list(limit: usize) -> Result<()> {
    let conn = open()?;
    let mut stmt = conn.prepare("SELECT id, count, last FROM recent")?;
    let now = now() as f64;
    let mut rows: Vec<(String, f64)> = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)))?
        .filter_map(|r| r.ok())
        .map(|(id, count, last)| {
            let age_days = ((now - last as f64) / 86400.0).max(0.0);
            (id, count as f64 * 0.5f64.powf(age_days / 7.0))
        })
        .collect();
    rows.sort_by(|a, b| b.1.total_cmp(&a.1));
    rows.truncate(limit);
    println!("{}", Value::Array(rows.into_iter().map(|(id, s)| json!({ "id": id, "score": (s * 100.0).round() / 100.0 })).collect()));
    Ok(())
}

pub fn recent_forget(id: &str) -> Result<()> {
    open()?.execute("DELETE FROM recent WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn kv_get(key: &str) -> Result<()> {
    let v: Option<String> = open()?.query_row("SELECT value FROM kv WHERE key = ?1", params![key], |r| r.get(0)).ok();
    println!("{}", json!(v));
    Ok(())
}

pub fn kv_set(key: &str, value: &str) -> Result<()> {
    open()?.execute(
        "INSERT INTO kv (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}
