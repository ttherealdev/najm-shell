//! Keeping `config.json` safe.
//!
//! The file belongs to the user, and other programs (or a crash) can damage it. So:
//! * a file najm can't read is never written over: the last good one comes back, the bad one is kept;
//! * a file that suddenly has nearly everything at its default was wiped, not edited: same treatment;
//! * every change re-reads the file first, so two writers don't undo each other;
//! * the last [`KEEP`] versions stay in `~/.local/state/najm/config-history`.

use crate::config::{defaults, diff};
use crate::files::{Lock, now, read_json, write_atomic, write_if_changed, write_json};
use crate::paths;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::cmp::Reverse;
use std::fs;
use std::path::{Path, PathBuf};

const KEEP: usize = 20;
/// Changes closer together than this are one version (a slider being dragged, a page being set up)
const SAME_SITTING: u64 = 600;
/// This many settings going back to default at once, from outside, is a wipe
const WIPED: usize = 8;

pub fn file() -> PathBuf {
    paths::config().join("config.json")
}
fn history_dir() -> PathBuf {
    paths::state().join("config-history")
}
fn last_good() -> PathBuf {
    history_dir().join("last-good.json")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// The file was fine
    Ok,
    /// First run: written with the defaults
    Fresh,
    /// It was gone
    Missing,
    /// It wasn't valid JSON
    Damaged,
    /// Something reset it
    Wiped,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Checked {
    pub status: Status,
    /// How many settings came back
    pub restored: usize,
    /// Where the file that was replaced is kept
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<PathBuf>,
    #[serde(skip)]
    pub value: Value,
}

enum Found {
    Settings(Value),
    Nothing,
    Garbage,
}

fn look(path: &Path) -> Result<Found> {
    match fs::read_to_string(path) {
        Ok(t) => Ok(match serde_json::from_str::<Value>(&t) {
            Ok(v) if v.is_object() => Found::Settings(v),
            _ => Found::Garbage,
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Found::Nothing),
        // Not readable is not the same as not there: don't touch it
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Read the settings, repairing the file first if it needs it. Run before the shell starts.
pub fn check() -> Result<Checked> {
    let _lock = Lock::take("config")?;
    let good = read_json(&last_good()).filter(Value::is_object);
    let (status, broken) = match look(&file())? {
        Found::Settings(v) => {
            if !good.as_ref().is_some_and(|g| wiped(g, &v)) {
                remember(&v)?;
                return Ok(Checked { status: Status::Ok, restored: 0, kept: None, value: v });
            }
            (Status::Wiped, v)
        }
        Found::Nothing => (Status::Missing, Value::Null),
        Found::Garbage => (Status::Damaged, Value::Null),
    };
    // Whatever was there is set aside, never thrown away
    let kept = (status != Status::Missing).then(set_aside).transpose()?;

    let Some(value) = good else {
        let value = defaults();
        write_json(&file(), &value)?;
        remember(&value)?;
        let status = if status == Status::Missing { Status::Fresh } else { status };
        return Ok(Checked { status, restored: 0, kept, value });
    };
    write_json(&file(), &value)?;
    let done = Checked { status, restored: diff(&broken, &value).len(), kept, value };
    write_json(&repair_note(), &serde_json::to_value(&done)?)?;
    Ok(done)
}

fn repair_note() -> PathBuf {
    history_dir().join("repaired")
}
/// The last repair nobody was told about yet. Whoever takes it tells the user.
pub fn take_repair() -> Option<Checked> {
    let note = serde_json::from_value(read_json(&repair_note())?).ok();
    fs::remove_file(repair_note()).ok()?;
    note
}

fn wiped(good: &Value, found: &Value) -> bool {
    let not_default = diff(&defaults(), found);
    let (edited, reset): (Vec<_>, Vec<_>) = diff(good, found).into_iter().partition(|k| not_default.contains(k));
    reset.len() >= WIPED && edited.len() * 4 <= reset.len()
}

fn set_aside() -> Result<PathBuf> {
    let to = history_dir().join(format!("replaced-{}.json", now()));
    fs::create_dir_all(history_dir())?;
    fs::copy(file(), &to)?;
    prune("replaced-");
    Ok(to)
}

/// Note that these settings are good ones
fn remember(v: &Value) -> Result<()> {
    let text = serde_json::to_string_pretty(v)? + "\n";
    if !write_if_changed(&last_good(), text.as_bytes())? {
        return Ok(());
    }
    let t = now();
    let newest = versions().into_iter().next();
    let at = newest.filter(|n| t.saturating_sub(n.time) < SAME_SITTING).map_or(t, |n| n.time);
    write_atomic(&history_dir().join(format!("{at}.json")), text.as_bytes())?;
    prune("");
    Ok(())
}

fn prune(prefix: &str) {
    for old in stamped(prefix).into_iter().skip(KEEP) {
        let _ = fs::remove_file(old.path);
    }
}

#[derive(Debug, Serialize)]
pub struct Version {
    pub time: u64,
    pub path: PathBuf,
}

fn stamped(prefix: &str) -> Vec<Version> {
    let time = |name: &str| name.strip_prefix(prefix)?.strip_suffix(".json")?.parse().ok();
    let mut all: Vec<Version> = fs::read_dir(history_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some(Version { time: time(e.file_name().to_str()?)?, path: e.path() }))
        .collect();
    all.sort_by_key(|v| Reverse(v.time));
    all
}

/// Earlier settings, newest first
pub fn versions() -> Vec<Version> {
    stamped("")
}

/// The shell saved the file itself: keep that version
pub fn snapshot() -> Result<()> {
    let _lock = Lock::take("config")?;
    match look(&file())? {
        Found::Settings(v) => remember(&v),
        _ => bail!("config.json isn't valid JSON; not keeping it"),
    }
}

/// Go back to version `n` (1 = the one before now)
pub fn restore(n: usize) -> Result<Version> {
    let _lock = Lock::take("config")?;
    let all = versions();
    let have = all.len();
    let v = all.into_iter().nth(n).with_context(|| format!("there are {} earlier versions", have.saturating_sub(1)))?;
    let value = read_json(&v.path).context("that version can't be read")?;
    write_json(&file(), &value)?;
    remember(&value)?;
    Ok(v)
}

/// Change settings: `changes` is `{section: {key: value}}`. Everything else in the file stays as it is on disk.
pub fn merge(changes: &Map<String, Value>) -> Result<Value> {
    let _lock = Lock::take("config")?;
    let mut all = match look(&file())? {
        Found::Settings(v) => v,
        Found::Nothing => read_json(&last_good()).unwrap_or_else(defaults),
        Found::Garbage => read_json(&last_good()).context("config.json is damaged: run `najm config check`")?,
    };
    let root = all.as_object_mut().context("config.json isn't an object")?;
    for (section, keys) in changes {
        let into = root.entry(section.clone()).or_insert_with(|| Value::Object(Map::new()));
        let into = into.as_object_mut().with_context(|| format!("{section} isn't a section"))?;
        into.extend(keys.as_object().with_context(|| format!("{section} needs keys"))?.clone());
    }
    write_json(&file(), &all)?;
    remember(&all)?;
    Ok(all)
}

pub fn read() -> Result<Value> {
    match look(&file())? {
        Found::Settings(v) => Ok(v),
        Found::Nothing => Ok(defaults()),
        Found::Garbage => bail!("config.json isn't valid JSON: run `najm config check`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;
    use serde_json::json;

    fn mine() -> Value {
        json!({
            "bar": { "height": 32, "gap": 5, "style": "pills" }, "frame": { "size": 7, "radius": 20 },
            "wallpaper": { "path": "/a.png", "transition": "crosshatch" }, "emoji": { "skin": 1 }, "notifs": { "popupAt": "left" },
        })
    }

    #[test]
    fn a_damaged_file_comes_back_and_is_kept() {
        let _h = home();
        write_json(&file(), &mine()).unwrap();
        assert_eq!(check().unwrap().status, Status::Ok);
        fs::write(file(), "{ \"bar\": {").unwrap();
        let c = check().unwrap();
        assert_eq!((c.status, c.restored), (Status::Damaged, 9));
        assert_eq!(read().unwrap(), mine());
        assert_eq!(fs::read_to_string(c.kept.unwrap()).unwrap(), "{ \"bar\": {");
        assert_eq!(take_repair().unwrap().restored, 9);
        assert!(take_repair().is_none());
    }

    #[test]
    fn a_wipe_comes_back_but_an_edit_stays() {
        let _h = home();
        write_json(&file(), &mine()).unwrap();
        check().unwrap();
        write_json(&file(), &defaults()).unwrap();
        assert_eq!(check().unwrap().status, Status::Wiped);
        assert_eq!(read().unwrap(), mine());

        let mut edited = mine();
        edited["bar"] = json!({ "height": 50 });
        write_json(&file(), &edited).unwrap();
        assert_eq!(check().unwrap().status, Status::Ok);
        assert_eq!(read().unwrap(), edited);
    }

    #[test]
    fn first_run_and_a_deleted_file() {
        let _h = home();
        assert_eq!(check().unwrap().status, Status::Fresh);
        merge(mine().as_object().unwrap()).unwrap();
        fs::remove_file(file()).unwrap();
        assert_eq!(check().unwrap().status, Status::Missing);
        assert_eq!(read().unwrap()["bar"]["height"], 32);
    }

    #[test]
    fn a_change_keeps_what_someone_else_wrote() {
        let _h = home();
        write_json(&file(), &json!({ "bar": { "height": 32 }, "fromTheFuture": { "x": 1 } })).unwrap();
        merge(json!({ "bar": { "gap": 9 } }).as_object().unwrap()).unwrap();
        assert_eq!(read().unwrap(), json!({ "bar": { "height": 32, "gap": 9 }, "fromTheFuture": { "x": 1 } }));
    }

    #[test]
    fn history_goes_back() {
        let _h = home();
        fs::create_dir_all(history_dir()).unwrap();
        write_json(&history_dir().join("1000.json"), &mine()).unwrap();
        write_json(&file(), &json!({ "bar": { "height": 60 } })).unwrap();
        check().unwrap();
        restore(1).unwrap();
        assert_eq!(read().unwrap(), mine());
        assert!(restore(99).is_err());
    }
}
