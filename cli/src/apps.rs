use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

struct Role {
    key: &'static str,

    mimes: &'static [&'static str],

    categories: &'static [&'static str],
}

const ROLES: &[Role] = &[
    Role {
        key: "browser",
        mimes: &["x-scheme-handler/http", "x-scheme-handler/https", "text/html", "application/xhtml+xml", "application/x-extension-html"],
        categories: &["WebBrowser"],
    },
    Role { key: "terminal", mimes: &[], categories: &["TerminalEmulator"] },
    Role { key: "files", mimes: &["inode/directory"], categories: &["FileManager"] },
    Role {
        key: "editor",
        mimes: &[
            "text/plain",
            "text/markdown",
            "application/json",
            "text/x-csrc",
            "text/x-python",
            "application/x-shellscript",
            "text/x-rust",
            "application/toml",
        ],
        categories: &["TextEditor"],
    },
    Role {
        key: "images",
        mimes: &["image/png", "image/jpeg", "image/webp", "image/gif", "image/bmp", "image/svg+xml", "image/avif"],
        categories: &["WebBrowser"],
    },
    Role { key: "video", mimes: &["video/mp4", "video/x-matroska", "video/webm", "video/quicktime", "video/x-msvideo"], categories: &[] },
    Role { key: "music", mimes: &["audio/mpeg", "audio/flac", "audio/ogg", "audio/x-wav", "audio/mp4", "audio/aac"], categories: &[] },
    Role { key: "pdf", mimes: &["application/pdf"], categories: &["WebBrowser"] },
    Role { key: "mail", mimes: &["x-scheme-handler/mailto"], categories: &["Email"] },
];

struct Entry {
    id: String,
    name: String,
    icon: String,
    exec: String,
    terminal: bool,
    nodisplay: bool,
    mimes: BTreeSet<String>,
    categories: BTreeSet<String>,
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}
fn config() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"))
}

fn entries() -> BTreeMap<String, Entry> {
    let mut dirs = vec![home().join(".local/share/applications")];
    for d in std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/share".into()).split(':') {
        dirs.push(Path::new(d).join("applications"));
    }
    let mut out = BTreeMap::new();
    for dir in dirs {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let Some(id) = p.file_name().and_then(|n| n.to_str()).filter(|n| n.ends_with(".desktop")).map(String::from) else { continue };
            if out.contains_key(&id) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            let mut in_main = false;
            let (mut name, mut icon, mut exec, mut mimes, mut cats) =
                (String::new(), String::new(), String::new(), BTreeSet::new(), BTreeSet::new());
            let (mut hidden, mut nodisplay, mut terminal) = (false, false, false);
            for line in text.lines() {
                let l = line.trim();
                if l.starts_with('[') {
                    in_main = l == "[Desktop Entry]";
                    continue;
                }
                if !in_main {
                    continue;
                }
                let Some((k, v)) = l.split_once('=') else { continue };
                match k.trim() {
                    "Name" => name = v.trim().to_string(),
                    "Icon" => icon = v.trim().to_string(),
                    "Exec" => exec = v.trim().to_string(),
                    "MimeType" => mimes = v.split(';').filter(|s| !s.is_empty()).map(String::from).collect(),
                    "Categories" => cats = v.split(';').filter(|s| !s.is_empty()).map(String::from).collect(),
                    "Hidden" => hidden |= v.trim() == "true",
                    "NoDisplay" => nodisplay = v.trim() == "true",
                    "Terminal" => terminal = v.trim() == "true",
                    _ => {}
                }
            }
            if hidden || name.is_empty() {
                continue;
            }
            out.insert(id.clone(), Entry { id, name, icon, exec, terminal, nodisplay, mimes, categories: cats });
        }
    }
    out
}

fn mimeapps() -> PathBuf {
    config().join("mimeapps.list")
}

fn defaults() -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(mimeapps()).unwrap_or_default();
    let mut in_def = false;
    let mut out = BTreeMap::new();
    for l in text.lines() {
        let l = l.trim();
        if l.starts_with('[') {
            in_def = l == "[Default Applications]";
            continue;
        }
        if in_def
            && let Some((k, v)) = l.split_once('=') {
                out.insert(k.to_string(), v.split(';').next().unwrap_or("").to_string());
            }
    }
    out
}

fn najm_apps() -> serde_json::Map<String, Value> {
    let p = config().join("najm/config.json");
    std::fs::read_to_string(p)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["apps"].as_object().cloned())
        .unwrap_or_default()
}

pub fn list() -> Result<()> {
    let all = entries();
    let def = defaults();
    let mine = najm_apps();
    let roles: Vec<Value> = ROLES
        .iter()
        .map(|r| {
            let current =
                if r.mimes.is_empty() { mine.get(r.key).and_then(|v| v.as_str()).map(String::from) } else { def.get(r.mimes[0]).cloned() };
            let mut ordered: Vec<&Entry> = all.values().collect();
            ordered.sort_by_key(|e| e.nodisplay);
            let choices: Vec<Value> = ordered
                .into_iter()
                .filter(|e| {
                    let by_mime = r.mimes.iter().any(|m| e.mimes.contains(*m));
                    if e.nodisplay {
                        let viewer = ["Viewer", "Player", "AudioVideo", "Audio", "Video"].iter().any(|c| e.categories.contains(*c));
                        return by_mime && viewer && ["images", "video", "music", "pdf"].contains(&r.key);
                    }
                    by_mime || r.categories.iter().any(|c| e.categories.contains(*c))
                })
                .filter(|e| !e.terminal || r.key == "editor" || r.key == "files")
                .filter({
                    let mut seen = BTreeSet::new();
                    move |e| seen.insert(e.name.clone())
                })
                .map(|e| json!({ "id": e.id, "name": e.name, "icon": e.icon, "terminal": e.terminal }))
                .collect();
            json!({ "key": r.key, "current": current, "choices": choices })
        })
        .collect();
    println!("{}", json!({ "roles": roles }));
    Ok(())
}

// NOTE: NixOS apps may name their exact build, which stays the old version after an update.
fn lasting(program: &str, on_path: impl Fn(&str) -> bool) -> &str {
    let name = program.strip_prefix("/nix/store/").and_then(|p| p.split_once("/bin/")).map(|(_, name)| name);
    name.filter(|n| on_path(n)).unwrap_or(program)
}

fn command_of(e: &Entry, terminal: Option<&str>) -> String {
    let mut cmd: Vec<&str> = e.exec.split_whitespace().filter(|w| !w.starts_with('%')).collect();
    if let Some(program) = cmd.first_mut() {
        *program = lasting(program, crate::doctor::have);
    }
    let cmd = cmd.join(" ");
    match (e.terminal, terminal) {
        (true, Some(t)) => format!("{t} -e {cmd}"),
        _ => cmd,
    }
}

pub fn set(role: &str, id: &str) -> Result<()> {
    let r = ROLES.iter().find(|r| r.key == role).with_context(|| format!("no role {role}"))?;
    let all = entries();
    let e = all.get(id).with_context(|| format!("no app {id}"))?;

    if !r.mimes.is_empty() {
        let text = std::fs::read_to_string(mimeapps()).unwrap_or_default();
        let mut lines: Vec<String> = text.lines().map(String::from).collect();
        if !lines.iter().any(|l| l.trim() == "[Default Applications]") {
            lines.insert(0, "[Default Applications]".into());
            lines.insert(1, String::new());
        }
        let start = lines.iter().position(|l| l.trim() == "[Default Applications]").unwrap();

        let mut i = start + 1;
        while i < lines.len() && !lines[i].trim_start().starts_with('[') {
            if r.mimes.iter().any(|m| lines[i].starts_with(&format!("{m}="))) {
                lines.remove(i);
            } else {
                i += 1;
            }
        }
        for (k, m) in r.mimes.iter().enumerate() {
            lines.insert(start + 1 + k, format!("{m}={id}"));
        }
        crate::paths::write_atomic(&mimeapps(), (lines.join("\n") + "\n").as_bytes())?;
    }

    let term = std::env::var("NAJM_TERMINAL").ok();
    println!("{}", json!({ "role": role, "id": id, "name": e.name, "command": command_of(e, term.as_deref()) }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nix_build_becomes_the_installed_program() {
        let there = |n: &str| n == "strata";
        assert_eq!(lasting("/nix/store/abc-strata-1.5.1/bin/strata", there), "strata");
        assert_eq!(lasting("/nix/store/abc-other-1/bin/other", there), "/nix/store/abc-other-1/bin/other");
        assert_eq!(lasting("/opt/app/bin/strata", there), "/opt/app/bin/strata");
        assert_eq!(lasting("kitty", there), "kitty");
    }
}
