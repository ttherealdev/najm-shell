// `najm config`: read and change ~/.config/najm/config.json by "section.key".
// While the shell runs it makes the change itself, so the file isn't written from two places.

use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

fn file() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config/najm/config.json")
}

fn read() -> Result<Value> {
    let text = std::fs::read_to_string(file()).unwrap_or_else(|_| "{}".into());
    serde_json::from_str(&text).context("config.json isn't valid JSON")
}

fn split(key: &str) -> Result<(&str, Option<&str>)> {
    let mut it = key.splitn(2, '.');
    let section = it.next().filter(|s| !s.is_empty()).context("give a key like plugins.tablet")?;
    Ok((section, it.next()))
}

pub fn get(key: Option<String>) -> Result<()> {
    let all = read()?;
    let v = match key.as_deref() {
        None => all,
        Some(k) => {
            let (section, name) = split(k)?;
            let s = all.get(section).cloned().unwrap_or(Value::Null);
            match name {
                Some(n) => s.get(n).cloned().unwrap_or(Value::Null),
                None => s,
            }
        }
    };
    println!("{}", serde_json::to_string_pretty(&v)?);
    Ok(())
}

pub fn set(key: &str, value: &str) -> Result<()> {
    let (section, name) = split(key)?;
    let name = name.context("give a key like plugins.tablet")?;
    let parsed: Value = serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string()));

    if crate::shell::running() {
        let out = Command::new("qs")
            .arg("-c")
            .arg(crate::paths::shell_dir())
            .args(["ipc", "call", "config", "set", key, &parsed.to_string()])
            .output()?;
        let said = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if out.status.success() && said == "ok" {
            return Ok(());
        }
        if !said.is_empty() && said != "ok" {
            bail!("{said}");
        }
    }

    let mut all = read()?;
    let obj = all.as_object_mut().context("config.json isn't an object")?;
    let sec = obj.entry(section.to_string()).or_insert_with(|| Value::Object(Default::default()));
    sec.as_object_mut().context("not a section")?.insert(name.to_string(), parsed);
    crate::paths::write_atomic(&file(), serde_json::to_string_pretty(&all)?.as_bytes())?;
    Ok(())
}

pub fn path() -> Result<()> {
    println!("{}", file().display());
    Ok(())
}
