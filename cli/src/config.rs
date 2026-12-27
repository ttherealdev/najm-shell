// `najm config`: read and change ~/.config/najm/config.json by "section.key".
// While the shell runs it makes the change itself, so the file isn't written from two places.

use anyhow::{Context, Result, bail};
use najm_core::store;
use serde_json::{Map, Value, json};

fn split(key: &str) -> Result<(&str, Option<&str>)> {
    let mut it = key.splitn(2, '.');
    let section = it.next().filter(|s| !s.is_empty()).context("give a key like plugins.tablet")?;
    Ok((section, it.next()))
}

pub fn get(key: Option<String>) -> Result<()> {
    let all = store::read()?;
    let v = match key.as_deref().map(split).transpose()? {
        None => &all,
        Some((section, None)) => &all[section],
        Some((section, Some(name))) => &all[section][name],
    };
    println!("{}", serde_json::to_string_pretty(v)?);
    Ok(())
}

pub fn set(key: &str, value: &str) -> Result<()> {
    let (section, name) = split(key)?;
    let name = name.context("give a key like plugins.tablet")?;
    let parsed: Value = serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string()));

    if crate::shell::running() {
        let out = crate::shell::call("config", "set")
            .args([key, &parsed.to_string()])
            .output()?;
        let said = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if out.status.success() && said == "ok" {
            return Ok(());
        }
        if !said.is_empty() && said != "ok" {
            bail!("{said}");
        }
    }
    store::merge(&Map::from_iter([(section.to_string(), json!({ name: parsed }))])).map(drop)
}

pub fn path() -> Result<()> {
    println!("{}", store::file().display());
    Ok(())
}

pub fn check() -> Result<()> {
    println!("{}", serde_json::to_string(&store::check()?)?);
    Ok(())
}

pub fn history() -> Result<()> {
    let now = store::read().unwrap_or(Value::Null);
    let all: Vec<Value> = store::versions()
        .iter()
        .enumerate()
        .map(|(n, v)| {
            let then = najm_core::files::read_json(&v.path).unwrap_or(Value::Null);
            json!({ "n": n, "time": v.time, "different": najm_core::config::diff(&now, &then) })
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&all)?);
    Ok(())
}

pub fn restore(n: usize) -> Result<()> {
    let v = store::restore(n)?;
    println!("{}", json!({ "restored": v.time }));
    Ok(())
}
