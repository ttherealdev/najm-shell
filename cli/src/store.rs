use crate::db::open;
use crate::paths::cache;
use anyhow::{Context, Result};
use rusqlite::{OptionalExtension, params};
use serde_json::{Value, json};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

pub fn notif_add() -> Result<()> {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s)?;
    let v: Value = serde_json::from_str(&s).context("notif add: expected JSON on stdin")?;
    let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let conn = open()?;
    conn.execute(
        "INSERT INTO notif (app, summary, body, icon, image, urgency, time, read) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0)",
        params![t("app"), t("summary"), t("body"), t("icon"), t("image"), v["urgency"].as_i64().unwrap_or(1), now()],
    )?;
    let id = conn.last_insert_rowid();

    conn.execute("DELETE FROM notif WHERE id NOT IN (SELECT id FROM notif ORDER BY id DESC LIMIT 500)", [])?;
    println!("{id}");
    Ok(())
}

pub fn notif_list(limit: usize) -> Result<()> {
    let conn = open()?;
    let mut st = conn.prepare("SELECT id, app, summary, body, icon, image, urgency, time, read FROM notif ORDER BY id DESC LIMIT ?1")?;
    let rows: Vec<Value> = st
        .query_map(params![limit as i64], |r| {
            Ok(json!({
                "hid": r.get::<_, i64>(0)?, "app": r.get::<_, String>(1)?, "summary": r.get::<_, String>(2)?,
                "body": r.get::<_, String>(3)?, "icon": r.get::<_, String>(4)?, "image": r.get::<_, String>(5)?,
                "urgency": r.get::<_, i64>(6)?, "time": r.get::<_, i64>(7)?, "read": r.get::<_, i64>(8)? != 0,
            }))
        })?
        .filter_map(|r| r.ok())
        .collect();
    println!("{}", Value::Array(rows));
    Ok(())
}

pub fn notif_rm(id: i64) -> Result<()> {
    open()?.execute("DELETE FROM notif WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn notif_read(which: &str) -> Result<()> {
    let conn = open()?;
    if which == "all" {
        conn.execute("UPDATE notif SET read = 1", [])?;
    } else {
        conn.execute("UPDATE notif SET read = 1 WHERE id = ?1", params![which.parse::<i64>()?])?;
    }
    Ok(())
}

pub fn notif_clear(app: Option<String>) -> Result<()> {
    let conn = open()?;
    match app {
        Some(a) => conn.execute("DELETE FROM notif WHERE app = ?1", params![a])?,
        None => conn.execute("DELETE FROM notif", [])?,
    };
    Ok(())
}

// NOTE: The type is whatever the program says that copied it: `image/../../x` must not become a path.
fn ending(mime: &str) -> String {
    let kind: String = mime.trim_start_matches("image/").chars().take_while(char::is_ascii_alphanumeric).take(8).collect::<String>().to_lowercase();
    match kind.as_str() {
        "" => "img".into(),
        "jpeg" => "jpg".into(),
        _ => kind,
    }
}

fn types() -> Vec<String> {
    Command::new("wl-paste")
        .arg("--list-types")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(str::to_string).collect())
        .unwrap_or_default()
}

pub fn clip_store(max: usize) -> Result<()> {
    let mut data = Vec::new();
    std::io::stdin().read_to_end(&mut data)?;
    if data.is_empty() || data.len() > 32 * 1024 * 1024 {
        return Ok(());
    }
    let ts = types();

    if ts.iter().any(|t| t == "x-kde-passwordManagerHint") {
        return Ok(());
    }
    let image = ts.iter().find(|t| t.starts_with("image/")).cloned();
    let mut h = DefaultHasher::new();
    data.hash(&mut h);
    let hash = format!("{:016x}", h.finish());
    let conn = open()?;

    if conn.query_row("SELECT id FROM clip WHERE hash = ?1", params![hash], |r| r.get::<_, i64>(0)).optional()?.is_some() {
        conn.execute("UPDATE clip SET time = ?1 WHERE hash = ?2", params![now(), hash])?;
        return Ok(());
    }
    let (kind, text, path, mime) = match image {
        Some(m) => {
            let p = cache("clip").join(format!("{hash}.{}", ending(&m)));
            std::fs::create_dir_all(p.parent().unwrap())?;
            std::fs::write(&p, &data)?;
            ("image", String::new(), p.to_string_lossy().into_owned(), m)
        }
        None => {
            let t = String::from_utf8_lossy(&data).into_owned();
            if t.trim().is_empty() {
                return Ok(());
            }
            ("text", t, String::new(), "text/plain;charset=utf-8".to_string())
        }
    };
    conn.execute(
        "INSERT INTO clip (hash, kind, text, path, mime, time, pinned) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
        params![hash, kind, text, path, mime, now()],
    )?;

    let mut st = conn.prepare("SELECT id, path FROM clip WHERE pinned = 0 ORDER BY time DESC LIMIT -1 OFFSET ?1")?;
    let old: Vec<(i64, String)> = st.query_map(params![max as i64], |r| Ok((r.get(0)?, r.get(1)?)))?.filter_map(|r| r.ok()).collect();
    for (id, p) in old {
        if !p.is_empty() {
            let _ = std::fs::remove_file(p);
        }
        conn.execute("DELETE FROM clip WHERE id = ?1", params![id])?;
    }
    Ok(())
}

fn kind_of(text: &str) -> &'static str {
    let t = text.trim();
    let one_line = !t.contains('\n');
    if one_line && (t.starts_with("http://") || t.starts_with("https://") || t.starts_with("www.")) && !t.contains(' ') {
        return "link";
    }
    let hex = t.trim_start_matches('#');
    if one_line
        && ((t.starts_with('#') && (hex.len() == 3 || hex.len() == 6 || hex.len() == 8) && hex.chars().all(|c| c.is_ascii_hexdigit()))
            || ((t.starts_with("rgb(") || t.starts_with("rgba(") || t.starts_with("hsl(")) && t.ends_with(')')))
    {
        return "color";
    }
    if one_line && (t.starts_with('/') || t.starts_with("~/") || t.starts_with("file://")) && !t.contains("  ") {
        return "path";
    }
    let lines = t.lines().count();
    let codey = t.matches(['{', '}', ';', '(', ')', '=', '<', '>']).count();
    let indented = t.lines().filter(|l| l.starts_with("    ") || l.starts_with('\t')).count();
    if (lines >= 2 && (codey >= 4 || indented >= 1))
        || t.starts_with("$ ")
        || t.starts_with("fn ")
        || t.starts_with("def ")
        || t.starts_with("import ")
    {
        return "code";
    }
    "text"
}

pub fn clip_get(id: i64) -> Result<()> {
    let text: String = open()?.query_row("SELECT text FROM clip WHERE id = ?1", params![id], |r| r.get(0))?;
    print!("{text}");
    Ok(())
}

pub fn clip_list(limit: usize) -> Result<()> {
    let conn = open()?;
    let mut st = conn.prepare("SELECT id, kind, text, path, time, pinned FROM clip ORDER BY pinned DESC, time DESC LIMIT ?1")?;
    let rows: Vec<Value> = st
        .query_map(params![limit as i64], |r| {
            let text: String = r.get(2)?;
            let kind: String = r.get(1)?;
            let path: String = r.get(3)?;
            let preview: String = text.chars().take(600).collect();
            let (w, h) = if kind == "image" { image::image_dimensions(&path).unwrap_or((0, 0)) } else { (0, 0) };
            let bytes = if kind == "image" { std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) } else { text.len() as u64 };
            Ok(json!({
                "id": r.get::<_, i64>(0)?, "kind": kind, "type": if kind == "image" { "image" } else { kind_of(&text) },
                "text": preview, "lines": text.lines().count(), "chars": text.chars().count(),
                "path": path, "w": w, "h": h, "bytes": bytes,
                "time": r.get::<_, i64>(4)?, "pinned": r.get::<_, i64>(5)? != 0,
            }))
        })?
        .filter_map(|r| r.ok())
        .collect();
    println!("{}", Value::Array(rows));
    Ok(())
}

pub fn clip_copy(id: i64) -> Result<()> {
    let conn = open()?;
    let (kind, text, path, mime): (String, String, String, String) =
        conn.query_row("SELECT kind, text, path, mime FROM clip WHERE id = ?1", params![id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?;
    let data = if kind == "image" { std::fs::read(&path)? } else { text.into_bytes() };
    let mut c = Command::new("wl-copy").args(["--type", &mime]).stdin(Stdio::piped()).spawn().context("running wl-copy")?;
    c.stdin.take().unwrap().write_all(&data)?;
    c.wait()?;
    Ok(())
}

pub fn clip_rm(id: i64) -> Result<()> {
    let conn = open()?;
    if let Some(p) = conn.query_row("SELECT path FROM clip WHERE id = ?1", params![id], |r| r.get::<_, String>(0)).optional()?
        && !p.is_empty() {
            let _ = std::fs::remove_file(p);
        }
    conn.execute("DELETE FROM clip WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn clip_pin(id: i64) -> Result<()> {
    open()?.execute("UPDATE clip SET pinned = 1 - pinned WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn clip_clear() -> Result<()> {
    let conn = open()?;
    let mut st = conn.prepare("SELECT path FROM clip WHERE pinned = 0 AND path != ''")?;
    for p in st.query_map([], |r| r.get::<_, String>(0))?.filter_map(|r| r.ok()) {
        let _ = std::fs::remove_file(p);
    }
    conn.execute("DELETE FROM clip WHERE pinned = 0", [])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copied_picture_stays_in_its_folder() {
        assert_eq!(["image/png", "image/jpeg", "image/svg+xml", "image/"].map(ending), ["png", "jpg", "svg", "img"]);
        for bad in ["image/../../../.bashrc", "image/x/../../y", "image//etc/x", "image/..", "image/png\0/../x"] {
            let name = format!("0123.{}", ending(bad));
            assert!(!name.contains('/') && !name.ends_with('.'), "{bad} gave {name}");
        }
    }
}
