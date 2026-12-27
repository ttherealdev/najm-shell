// NOTE: A new version is prepared beside the old one and swapped in at the end, so a failed update leaves
// the old one working.

use crate::files::{Lock, now, read_json, write_json};
use crate::paths;
use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const NETWORK_LIMIT: Duration = Duration::from_secs(60);
const ORIGIN: &str = ".najm.json";

pub fn dir() -> PathBuf {
    paths::data().join("plugins")
}
fn data_dir(id: &str) -> PathBuf {
    paths::state().join("plugins").join(id)
}
fn switches_file() -> PathBuf {
    paths::config().join("plugins.json")
}
fn settings_file() -> PathBuf {
    paths::config().join("plugin-settings.json")
}
fn updates_file() -> PathBuf {
    paths::state().join("plugin-updates.json")
}

// NOTE: Ids become folder names, so nothing else may pass as one.
fn valid_id(id: &str) -> Result<&str> {
    let ok = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(id)
    } else {
        bail!("\"{id}\" can't be a plugin's id: only a-z, 0-9 and -")
    }
}

fn object(path: &Path) -> Map<String, Value> {
    read_json(path)
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}
fn change(path: &Path, f: impl FnOnce(&mut Map<String, Value>)) -> Result<()> {
    let before = object(path);
    let mut after = before.clone();
    f(&mut after);
    if after == before {
        Ok(())
    } else {
        write_json(path, &Value::Object(after))
    }
}

pub fn catalog() -> Vec<Value> {
    read_json(&paths::shell_dir().join("plugins/catalog.json"))
        .and_then(|v| v["plugins"].as_array().cloned())
        .unwrap_or_default()
}
pub fn builtin(id: &str) -> Option<Value> {
    catalog()
        .into_iter()
        .find(|p| p["id"] == id && p["builtin"] == true)
}

fn manifest(dir: &Path) -> Result<Value> {
    let text = fs::read_to_string(dir.join("plugin.json")).context("there is no plugin.json")?;
    let m: Value = serde_json::from_str(&text).context("plugin.json isn't valid JSON")?;
    valid_id(m["id"].as_str().context("plugin.json needs an \"id\"")?)?;
    m["name"].as_str().context("plugin.json needs a \"name\"")?;
    if let Some(main) = m["main"].as_str() {
        if !Path::new(main)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        {
            bail!("plugin.json's main has to be a file inside the plugin");
        }
        if !dir.join(main).is_file() {
            bail!("plugin.json says main is {main}, but it isn't there");
        }
    }
    if !m["run"].is_null() && command(&m).is_empty() {
        bail!(
            "plugin.json's run has to be a list: the program and its arguments, like [\"python3\", \"main.py\"]"
        );
    }
    Ok(m)
}
fn command(manifest: &Value) -> Vec<String> {
    let all = manifest["run"].as_array().map(|a| {
        a.iter()
            .map(|v| v.as_str().map(String::from))
            .collect::<Option<Vec<_>>>()
    });
    all.flatten()
        .filter(|c| c.first().is_some_and(|p| !p.is_empty()))
        .unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub dir: PathBuf,
    pub data: PathBuf,
    pub command: Vec<String>,
    pub background: bool,
    pub settings: Map<String, Value>,
    pub shown: Value,
    pub stamp: Value,
}
pub fn programs() -> Vec<Program> {
    let (switches, chosen) = (object(&switches_file()), object(&settings_file()));
    let one = |i: Installed| {
        let m = i.manifest.ok()?;
        let on = switches.get(&i.id).and_then(Value::as_bool).unwrap_or(true);
        let command = Some(command(&m)).filter(|c| on && !c.is_empty())?;
        let own = |s: &Value| {
            let key = s["key"].as_str()?;
            let v = chosen
                .get(&i.id)
                .and_then(|c| c.get(key))
                .unwrap_or(&s["default"]);
            Some((key.to_string(), v.clone()))
        };
        Some(Program {
            name: m["name"].as_str().unwrap_or(&i.id).into(),
            icon: m["icon"].as_str().unwrap_or("extension").into(),
            data: data_dir(&i.id),
            background: m["background"] == true,
            settings: m["settings"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(own)
                .collect(),
            shown: json!({ "commands": m["commands"], "tile": m["tile"], "bar": m["bar"], "page": m["page"] }),
            stamp: read_json(&i.dir.join(ORIGIN)).map_or(Value::Null, |o| o["installed"].clone()),
            command,
            dir: i.dir,
            id: i.id,
        })
    };
    installed().into_iter().filter_map(one).collect()
}
pub fn set(id: &str, key: &str, value: Value) -> Result<()> {
    let _lock = Lock::take("plugins")?;
    let m = manifest(&dir().join(valid_id(id)?))?;
    if !m["settings"]
        .as_array()
        .is_some_and(|a| a.iter().any(|s| s["key"] == key))
    {
        bail!("{id} has no setting \"{key}\"");
    }
    change(&settings_file(), |s| {
        let mine = s.entry(id).or_insert_with(|| json!({}));
        if !mine.is_object() {
            *mine = json!({});
        }
        mine[key] = value;
    })
}

struct Installed {
    id: String,
    dir: PathBuf,
    manifest: Result<Value>,
}

fn installed() -> Vec<Installed> {
    let mut all: Vec<Installed> = fs::read_dir(dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let id = e
                .file_name()
                .into_string()
                .ok()
                .filter(|n| valid_id(n).is_ok())?;
            Some(Installed {
                id,
                dir: e.path(),
                manifest: manifest(&e.path()),
            })
        })
        .collect();
    all.sort_by(|a, b| a.id.cmp(&b.id));
    all
}

pub fn list(settings: &Value) -> Vec<Value> {
    let lister = Lister {
        settings,
        switches: object(&switches_file()),
        updates: object(&updates_file()),
        system: System::detect(),
    };
    let mut here = installed();
    let mut out: Vec<Value> = catalog()
        .iter()
        .map(|entry| {
            let local = here
                .iter()
                .position(|i| entry["id"] == i.id.as_str())
                .map(|at| here.remove(at));
            lister.describe(entry, local.as_ref())
        })
        .collect();
    out.extend(
        here.iter()
            .map(|i| lister.describe(&json!({ "id": i.id, "name": i.id }), Some(i))),
    );
    out
}

struct Lister<'a> {
    settings: &'a Value,
    switches: Map<String, Value>,
    updates: Map<String, Value>,
    system: System,
}

impl Lister<'_> {
    fn describe(&self, entry: &Value, local: Option<&Installed>) -> Value {
        let mut p = entry.as_object().cloned().unwrap_or_default();
        if let Some(Ok(m)) = local.map(|l| &l.manifest) {
            p.extend(m.as_object().cloned().unwrap_or_default());
        }
        let id = p["id"].as_str().unwrap_or_default().to_string();
        let builtin = entry["builtin"] == true;
        let broken = local
            .and_then(|l| l.manifest.as_ref().err())
            .map(|e| format!("{e:#}"));
        let on = if builtin {
            self.settings["plugins"][&id]
                .as_bool()
                .or(entry["default"].as_bool())
                .unwrap_or(false)
        } else {
            local.is_some()
                && broken.is_none()
                && self
                    .switches
                    .get(&id)
                    .and_then(Value::as_bool)
                    .unwrap_or(true)
        };

        let strings = |v: &Value| -> Vec<String> {
            v.as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        };
        let v = Value::Object(p.clone());
        let needs: Vec<Value> = strings(&v["needs"])
            .iter()
            .map(|b| json!({ "bin": b, "have": have(b) }))
            .collect();
        let mut missing: Vec<Value> = needs
            .iter()
            .filter(|n| n["have"] == false)
            .map(|n| n["bin"].clone())
            .collect();
        if let (Some(l), Some(program)) = (local, command(&v).first())
            && !l.dir.join(program).is_file()
            && !have(program)
            && !missing.iter().any(|m| m == program)
        {
            missing.push(program.clone().into());
        }
        let optional: Vec<Value> = v["optional"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|o| json!({ "bin": o["bin"], "why": o["why"], "have": have(o["bin"].as_str().unwrap_or_default()) }))
            .collect();
        let data = strings(&v["data"])
            .iter()
            .map(|d| size(&paths::expand(d)))
            .sum::<u64>()
            + size(&data_dir(&id));

        let origin = local
            .and_then(|l| read_json(&l.dir.join(ORIGIN)))
            .unwrap_or_default();
        let more = json!({
            "builtin": builtin,
            "installed": builtin || local.is_some(),
            "enabled": on,
            "broken": broken,
            "needs": needs,
            "missing": missing,
            "optional": optional,
            "install": self.system.install_command(&v),
            "dataBytes": data,
            "dataDir": data_dir(&id),
            "dir": local.map(|l| &l.dir),
            "from": origin["source"],
            "stamp": origin["installed"],
            "update": local.and_then(|l| self.update_for(entry, l)),
        });
        p.extend(more.as_object().cloned().unwrap_or_default());
        Value::Object(p)
    }

    fn update_for(&self, entry: &Value, local: &Installed) -> Option<Value> {
        let mine = local
            .manifest
            .as_ref()
            .ok()
            .map_or(Value::Null, |m| m["version"].clone());
        if let Some(shipped) = shipped_dir(entry) {
            let theirs = manifest(&shipped).ok()?["version"].clone();
            return (theirs != mine).then(|| json!({ "from": mine, "to": theirs }));
        }
        let seen = self.updates.get(&local.id)?["commit"].as_str()?;
        let have = read_json(&local.dir.join(ORIGIN))?;
        (have["commit"].as_str()? != seen).then(|| json!({ "from": mine, "to": seen.get(..7) }))
    }
}

fn shipped_dir(entry: &Value) -> Option<PathBuf> {
    entry["source"]
        .as_str()
        .filter(|s| !is_link(s))
        .map(|s| paths::shell_dir().join(s))
}
fn is_link(s: &str) -> bool {
    ["https://", "http://", "git@", "ssh://", "file://"]
        .iter()
        .any(|p| s.starts_with(p))
}

fn have(bin: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file()))
}
fn size(p: &Path) -> u64 {
    match fs::symlink_metadata(p) {
        Ok(m) if m.is_dir() => fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| size(&e.path()))
            .sum(),
        Ok(m) if m.is_file() => m.len(),
        _ => 0,
    }
}

pub fn install(target: &str) -> Result<String> {
    let _lock = Lock::take("plugins")?;
    let source = match catalog().into_iter().find(|p| p["id"] == target) {
        Some(p) => p["source"]
            .as_str()
            .context("this plugin has no source")?
            .to_string(),
        None => target.to_string(),
    };
    let id = fetch(&source, None)?;
    change(&switches_file(), |s| {
        s.insert(id.clone(), true.into());
    })?;
    Ok(id)
}

pub fn update(id: &str) -> Result<bool> {
    let _lock = Lock::take("plugins")?;
    let here = dir().join(valid_id(id)?);
    if !here.is_dir() {
        bail!("{id} isn't installed");
    }
    let origin = read_json(&here.join(ORIGIN));
    let shipped = catalog()
        .iter()
        .find(|p| p["id"] == id)
        .and_then(|p| p["source"].as_str().map(String::from));
    let source = shipped.or_else(|| origin.as_ref()?["source"].as_str().map(String::from));
    let source = source
        .context("najm doesn't know where this plugin came from; install it again from its link")?;
    let version = |d: &Path| {
        (
            manifest(d).ok().map(|m| m["version"].clone()),
            read_json(&d.join(ORIGIN)).map(|o| o["commit"].clone()),
        )
    };
    let before = version(&here);
    fetch(&source, Some(id))?;
    change(&updates_file(), |u| {
        u.remove(id);
    })?;
    Ok(version(&here) != before)
}

pub fn check() -> Result<Vec<String>> {
    let git: Vec<(String, String)> = installed()
        .iter()
        .filter_map(|i| {
            Some((
                i.id.clone(),
                read_json(&i.dir.join(ORIGIN))?["source"]
                    .as_str()
                    .filter(|s| is_link(s))?
                    .to_string(),
            ))
        })
        .collect();
    let seen: Vec<(String, Option<String>)> = std::thread::scope(|s| {
        let asked: Vec<_> = git
            .into_iter()
            .map(|(id, url)| s.spawn(move || (id, remote_commit(&url))))
            .collect();
        asked.into_iter().filter_map(|t| t.join().ok()).collect()
    });
    let _lock = Lock::take("plugins")?;
    change(&updates_file(), |u| {
        for (id, commit) in seen {
            if let Some(commit) = commit {
                u.insert(id, json!({ "commit": commit, "checked": now() }));
            }
        }
    })?;
    Ok(list(&Value::Null)
        .iter()
        .filter(|p| !p["update"].is_null())
        .filter_map(|p| p["id"].as_str().map(String::from))
        .collect())
}

pub fn uninstall(id: &str, keep_data: bool) -> Result<()> {
    let _lock = Lock::take("plugins")?;
    let here = dir().join(valid_id(id)?);
    match fs::symlink_metadata(&here) {
        // NOTE: May be a link to someone's working copy: remove the link, never what it points to.
        Ok(m) if m.is_symlink() => fs::remove_file(&here)?,
        Ok(_) => fs::remove_dir_all(&here)?,
        Err(_) => bail!("{id} isn't installed"),
    }
    let forget = |s: &mut Map<String, Value>| {
        s.remove(id);
    };
    change(&switches_file(), forget)?;
    change(&updates_file(), forget)?;
    if !keep_data {
        let _ = fs::remove_dir_all(data_dir(id));
        change(&settings_file(), forget)?;
    }
    Ok(())
}

pub fn enable(id: &str, on: bool) -> Result<()> {
    let _lock = Lock::take("plugins")?;
    if !dir().join(valid_id(id)?).is_dir() {
        bail!("{id} isn't installed: najm plugin install {id}");
    }
    change(&switches_file(), |s| {
        s.insert(id.into(), on.into());
    })
}

pub fn dependencies(id: &str) -> Result<String> {
    let p = catalog().into_iter().find(|p| p["id"] == id);
    let p = p
        .or_else(|| installed().into_iter().find(|i| i.id == id)?.manifest.ok())
        .context("no such plugin")?;
    Ok(System::detect().install_command(&p))
}

fn fetch(source: &str, expect: Option<&str>) -> Result<String> {
    // NOTE: A plugin is a program: on the way through plain http anybody could swap it for another.
    if source.starts_with("http://") {
        bail!("that link isn't safe (http): use https");
    }
    fs::create_dir_all(dir())?;
    let stage = Stage(dir().join(format!(".new-{}", std::process::id())));
    let _ = fs::remove_dir_all(&stage.0);

    let commit = if is_link(source) {
        let to = stage.0.to_string_lossy();
        git(&["clone", "--depth", "1", "--quiet", "--", source, &to])
            .with_context(|| format!("couldn't download {source}"))?;
        let head = git(&["-C", &to, "rev-parse", "HEAD"])?;
        fs::remove_dir_all(stage.0.join(".git"))?;
        Some(head.trim().to_string())
    } else {
        let shipped = paths::shell_dir().join(source);
        let from = if shipped.join("plugin.json").is_file() {
            shipped
        } else {
            paths::expand(source)
        };
        if !from.join("plugin.json").is_file() {
            bail!(
                "no plugin called \"{source}\": give its id, a git link, or a folder with a plugin.json"
            );
        }
        copy_dir(&from, &stage.0)?;
        None
    };

    let m = manifest(&stage.0)?;
    let id = m["id"].as_str().unwrap_or_default().to_string();
    if builtin(&id).is_some() {
        bail!("\"{id}\" is a built-in plugin's name");
    }
    if expect.is_some_and(|e| e != id) {
        bail!("that is a different plugin now ({id}); nothing changed");
    }
    write_json(
        &stage.0.join(ORIGIN),
        &json!({ "source": source, "commit": commit, "installed": now() }),
    )?;

    let (to, old) = (dir().join(&id), Stage(dir().join(format!(".old-{id}"))));
    let _ = fs::remove_dir_all(&old.0);
    let had = to.exists();
    if had {
        fs::rename(&to, &old.0)?;
    }
    if let Err(e) = fs::rename(&stage.0, &to) {
        if had {
            fs::rename(&old.0, &to)?;
        }
        return Err(e).context("couldn't put the plugin in place");
    }
    Ok(id)
}

struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)?.flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if e.file_name() == ".git" {
            continue;
        }
        if e.file_type()?.is_symlink() {
            std::os::unix::fs::symlink(fs::read_link(&src)?, &dst)?
        } else if src.is_dir() {
            copy_dir(&src, &dst)?
        } else {
            fs::copy(&src, &dst).map(drop)?
        }
    }
    Ok(())
}

fn remote_commit(url: &str) -> Option<String> {
    git(&["ls-remote", "--", url, "HEAD"])
        .ok()?
        .split_whitespace()
        .next()
        .map(String::from)
}

// NOTE: Git may only answer or fail: no password prompt to wait on, and a time limit.
fn git(args: &[&str]) -> Result<String> {
    let mut child = Command::new("git")
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS", "")
        .env(
            "GIT_SSH_COMMAND",
            "ssh -o BatchMode=yes -o ConnectTimeout=15",
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("git isn't installed")?;
    let since = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if since.elapsed() > NETWORK_LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            bail!("it took more than {} seconds", NETWORK_LIMIT.as_secs());
        }
        std::thread::sleep(Duration::from_millis(30));
    };
    let (mut out, mut err) = (String::new(), String::new());
    if let (Some(o), Some(e)) = (&mut child.stdout, &mut child.stderr) {
        o.read_to_string(&mut out)?;
        e.read_to_string(&mut err)?;
    }
    if status.success() {
        return Ok(out);
    }
    if err.contains("terminal prompts disabled") || err.contains("Permission denied") {
        bail!("it doesn't exist, or it's private");
    }
    bail!(
        "{}",
        err.lines()
            .last()
            .unwrap_or("git failed")
            .trim_start_matches("fatal: ")
    )
}

#[derive(Clone, Copy, PartialEq)]
enum System {
    Nix,
    Arch,
    Fedora,
    Debian,
    Other,
}

impl System {
    fn detect() -> Self {
        if Path::new("/etc/NIXOS").exists() {
            return Self::Nix;
        }
        let os = fs::read_to_string("/etc/os-release")
            .unwrap_or_default()
            .to_lowercase();
        let ids: Vec<&str> = os
            .lines()
            .filter(|l| l.starts_with("id=") || l.starts_with("id_like="))
            .collect();
        let is = |names: &[&str]| ids.iter().any(|l| names.iter().any(|n| l.contains(n)));
        match () {
            () if is(&["arch"]) => Self::Arch,
            () if is(&["fedora", "rhel"]) => Self::Fedora,
            () if is(&["debian", "ubuntu"]) => Self::Debian,
            () => Self::Other,
        }
    }

    fn install_command(self, p: &Value) -> String {
        let key = match self {
            Self::Nix => "nix",
            Self::Arch => "arch",
            Self::Fedora => "fedora",
            Self::Debian | Self::Other => "debian",
        };
        let listed: Vec<&str> = p["packages"][key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let names = listed
            .iter()
            .map(|n| n.trim_end_matches(" (AUR)"))
            .collect::<Vec<_>>()
            .join(" ");
        if self == Self::Nix {
            let packages = (!names.is_empty())
                .then(|| format!("environment.systemPackages = with pkgs; [ {names} ];"));
            return packages
                .into_iter()
                .chain(p["nix"].as_str().map(String::from))
                .collect::<Vec<_>>()
                .join("\n");
        }
        if names.is_empty() {
            return names;
        }
        let tool = match self {
            Self::Arch if listed.iter().any(|n| n.ends_with("(AUR)")) => "yay -S --needed",
            Self::Arch => "sudo pacman -S --needed",
            Self::Fedora => "sudo dnf install",
            Self::Debian => "sudo apt install",
            _ => "install:",
        };
        format!("{tool} {names}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;

    fn make(dir: &Path, id: &str, version: &str) {
        fs::create_dir_all(dir).unwrap();
        write_json(
            &dir.join("plugin.json"),
            &json!({ "id": id, "name": "Demo", "version": version, "main": "main.qml" }),
        )
        .unwrap();
        fs::write(dir.join("main.qml"), "Item {}").unwrap();
    }
    fn repo(dir: &Path) {
        for args in [
            &["init", "-q"][..],
            &["add", "-A"],
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@localhost",
                "commit",
                "-qm",
                "x",
            ],
        ] {
            assert!(
                Command::new("git")
                    .arg("-C")
                    .arg(dir)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        }
    }
    fn find(id: &str) -> Value {
        list(&json!({}))
            .into_iter()
            .find(|p| p["id"] == id)
            .unwrap_or_default()
    }

    #[test]
    fn programs_come_with_their_settings() {
        let h = home();
        let src = h.path.join("src");
        fs::create_dir_all(&src).unwrap();
        let m = |run: Value| json!({ "id": "timer", "name": "Timer", "run": run, "tile": { "title": "T" }, "settings": [{ "key": "focus", "default": 25 }, { "key": "rest", "default": 5 }] });
        write_json(&src.join("plugin.json"), &m(json!("sh x"))).unwrap();
        assert!(
            install(&src.to_string_lossy()).is_err(),
            "a line for a shell isn't a program"
        );
        write_json(&src.join("plugin.json"), &m(json!(["./no-such-thing"]))).unwrap();
        install(&src.to_string_lossy()).unwrap();
        assert_eq!(find("timer")["missing"], json!(["./no-such-thing"]));

        set("timer", "rest", json!(10)).unwrap();
        assert!(set("timer", "other", json!(1)).is_err());
        let all = programs();
        assert_eq!(
            Value::from(all[0].settings.clone()),
            json!({ "focus": 25, "rest": 10 })
        );
        assert_eq!(
            (all[0].command.len(), &all[0].shown["tile"]["title"]),
            (1, &json!("T"))
        );
        enable("timer", false).unwrap();
        assert!(programs().is_empty());
    }

    #[test]
    fn a_whole_life() {
        let h = home();
        let src = h.path.join("src");
        make(&src, "demo", "1.0");
        repo(&src);
        let url = format!("file://{}", src.display());
        assert_eq!(install(&url).unwrap(), "demo");
        assert_eq!(
            (
                find("demo")["enabled"].clone(),
                find("demo")["update"].clone()
            ),
            (json!(true), Value::Null)
        );
        enable("demo", false).unwrap();
        assert_eq!(find("demo")["enabled"], false);

        make(&src, "demo", "2.0");
        repo(&src);
        assert_eq!(check().unwrap(), ["demo"]);
        assert!(update("demo").unwrap());
        let p = find("demo");
        assert_eq!(
            (&p["version"], &p["update"], &p["enabled"]),
            (&json!("2.0"), &Value::Null, &json!(false))
        );
        assert!(!update("demo").unwrap());

        uninstall("demo", false).unwrap();
        assert_eq!(find("demo"), Value::Null);
        assert_eq!(fs::read_dir(dir()).unwrap().count(), 0);
    }

    #[test]
    fn a_bad_update_leaves_the_old_version() {
        let h = home();
        let src = h.path.join("src");
        make(&src, "demo", "1.0");
        install(&src.to_string_lossy()).unwrap();
        fs::remove_file(src.join("main.qml")).unwrap();
        assert!(update("demo").is_err());
        assert_eq!(find("demo")["version"], "1.0");
        assert!(dir().join("demo/main.qml").is_file());
    }

    #[test]
    fn a_broken_plugin_is_listed_and_can_go() {
        let _h = home();
        fs::create_dir_all(dir().join("oops")).unwrap();
        fs::write(dir().join("oops/plugin.json"), "{").unwrap();
        let p = find("oops");
        assert_eq!(
            (p["enabled"].clone(), p["broken"].as_str().is_some()),
            (json!(false), true)
        );
        uninstall("oops", false).unwrap();
        assert_eq!(find("oops"), Value::Null);
    }

    #[test]
    fn ids_and_main_stay_inside() {
        let h = home();
        assert!(uninstall("../../config", false).is_err());
        assert!(uninstall("", false).is_err());
        let src = h.path.join("src");
        make(&src, "demo", "1.0");
        write_json(
            &src.join("plugin.json"),
            &json!({ "id": "demo", "name": "D", "main": "../secret" }),
        )
        .unwrap();
        assert!(install(&src.to_string_lossy()).is_err());
    }

    #[test]
    fn uninstalling_a_linked_plugin_keeps_the_original() {
        let h = home();
        let src = h.path.join("src");
        make(&src, "demo", "1.0");
        fs::create_dir_all(dir()).unwrap();
        std::os::unix::fs::symlink(&src, dir().join("demo")).unwrap();
        uninstall("demo", false).unwrap();
        assert!(src.join("main.qml").is_file());
    }
}
