//! The apps there are, from their desktop files, and starting them

use super::News;
use crate::act::Act;
use std::collections::{HashMap, HashSet};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub generic: String,
    pub comment: String,
    pub keywords: Vec<String>,
    pub categories: Vec<String>,
    pub icon: String,
    /// What its windows call themselves, if that isn't its id
    pub class: String,
    /// The program and its arguments
    pub command: Vec<String>,
    pub terminal: bool,
    pub folder: String,
}

fn folders() -> Vec<PathBuf> {
    let dirs = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    let own = std::env::var_os("XDG_DATA_HOME").map_or_else(|| najm_core::paths::home().join(".local/share"), PathBuf::from);
    std::iter::once(own).chain(dirs.split(':').filter(|d| !d.is_empty()).map(PathBuf::from)).map(|d| d.join("applications")).collect()
}

/// Read them again if something was installed or removed since the last time.
/// Asked for whenever the launcher opens, so nothing has to watch the folders in between.
pub fn refresh(news: News) {
    type Seen = Vec<(PathBuf, Option<SystemTime>)>;
    static LAST: Mutex<Option<Seen>> = Mutex::new(None);
    std::thread::spawn(move || {
        // On NixOS a folder never changes: its name leads to another one
        let seen: Seen = folders().into_iter().filter_map(|d| Some((d.canonicalize().ok()?, d.metadata().ok()?.modified().ok()))).collect();
        let Ok(mut last) = LAST.lock() else { return };
        if last.as_ref() != Some(&seen) {
            *last = Some(seen);
            news.send(Act::Apps(all(&folders()).into()));
        }
    });
}

fn all(folders: &[PathBuf]) -> Vec<Arc<App>> {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).unwrap_or_default();
    let (mut seen, mut out) = (HashSet::new(), vec![]);
    for root in folders {
        let mut todo = vec![root.clone()];
        while let Some(dir) = todo.pop() {
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = e.path();
                if path.is_dir() {
                    todo.push(path);
                } else if let Some(id) = id(root, &path)
                    // The first folder wins, even if what it says is "hide this one"
                    && seen.insert(id.clone())
                    && let Ok(text) = std::fs::read_to_string(&path)
                {
                    out.extend(parse(&text, &locale).map(|a| Arc::new(App { id, ..a })));
                }
            }
        }
    }
    out.sort_by_cached_key(|a| a.name.to_lowercase());
    out
}
/// `kde/okular.desktop` is called "kde-okular"
fn id(root: &Path, file: &Path) -> Option<String> {
    let name = file.strip_prefix(root).ok()?.to_str()?;
    Some(name.strip_suffix(".desktop")?.replace('/', "-"))
}

/// One desktop file; nothing if it isn't something to start from a menu
fn parse(text: &str, locale: &str) -> Option<App> {
    let entry: HashMap<&str, &str> = text
        .lines()
        .map(str::trim)
        .skip_while(|l| *l != "[Desktop Entry]")
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim_end(), v.trim_start())))
        .collect();
    let yes = |k: &str| entry.get(k) == Some(&"true");
    if entry.get("Type").is_some_and(|t| *t != "Application") || yes("NoDisplay") || yes("Hidden") {
        return None;
    }
    let full = locale.split(['.', '@']).next().unwrap_or("");
    let short = full.split('_').next().unwrap_or("");
    let said = |k: &str| {
        let own = [full, short].into_iter().filter(|l| !l.is_empty()).find_map(|l| entry.get(format!("{k}[{l}]").as_str()));
        own.or(entry.get(k)).map_or(String::new(), |v| unescape(v))
    };
    let list = |s: String| s.split(';').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect();
    let (name, icon) = (said("Name"), said("Icon"));
    let command = command(&unescape(entry.get("Exec")?), &name, &icon);
    if name.is_empty() || command.is_empty() {
        return None;
    }
    Some(App {
        id: String::new(),
        generic: said("GenericName"),
        comment: said("Comment"),
        keywords: list(said("Keywords")),
        categories: list(said("Categories")),
        terminal: yes("Terminal"),
        folder: said("Path"),
        class: said("StartupWMClass"),
        name,
        icon,
        command,
    })
}

/// The app a window belongs to, by what the window calls itself
pub fn of_class<'a>(all: &'a [Arc<App>], class: &str) -> Option<&'a App> {
    let same = |a: &str| a.eq_ignore_ascii_case(class);
    fn last(a: &str) -> &str {
        a.rsplit('.').next().unwrap_or(a)
    }
    let find = |f: &dyn Fn(&App) -> bool| all.iter().find(|a| f(a)).map(|a| &**a);
    if class.is_empty() {
        return None;
    }
    find(&|a| same(&a.id)).or_else(|| find(&|a| same(&a.class))).or_else(|| find(&|a| same(last(&a.id)) || same(&a.name)))
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match if c == '\\' { chars.next() } else { None } {
            None => out.push(c),
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => out.extend(['\\', other]),
        }
    }
    out
}

/// `Exec` cut into words. Codes for files to open are left out: there are none.
fn command(exec: &str, name: &str, icon: &str) -> Vec<String> {
    let mut words: Vec<(String, bool)> = vec![];
    let (mut word, mut quoted, mut any, mut was_quoted) = (String::new(), false, false, false);
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => (quoted, any, was_quoted) = (!quoted, true, true),
            '\\' if quoted => word.extend(chars.next()),
            ' ' | '\t' if !quoted => {
                if any {
                    words.push((std::mem::take(&mut word), was_quoted));
                }
                (any, was_quoted) = (false, false);
            }
            _ => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        words.push((word, was_quoted));
    }
    let mut out = vec![];
    for (w, _) in words {
        match w.as_str() {
            "%i" if icon.is_empty() => {}
            "%i" => out.extend(["--icon".into(), icon.into()]),
            "%c" => out.push(name.into()),
            w if w.len() == 2 && w.starts_with('%') && w != "%%" => {}
            w => {
                let mut clean = String::new();
                let mut chars = w.chars();
                while let Some(c) = chars.next() {
                    match if c == '%' { chars.next() } else { Some('\0') } {
                        Some('\0') => clean.push(c),
                        Some('%') => clean.push('%'),
                        Some('c') => clean.push_str(name),
                        _ => {}
                    }
                }
                out.push(clean);
            }
        }
    }
    out
}

/// Start it, apart from the shell. An app for the terminal gets one.
pub fn start(a: &App, terminal: &str) {
    let mut words = a.command.clone();
    if a.terminal {
        let terminal = if terminal.trim().is_empty() { "kitty" } else { terminal };
        words = terminal.split_whitespace().map(String::from).chain(["-e".into()]).chain(words).collect();
    }
    let Some((program, args)) = words.split_first() else { return };
    let folder = Some(PathBuf::from(&a.folder)).filter(|f| f.is_dir()).unwrap_or_else(najm_core::paths::home);
    let child = Command::new(program).args(args).current_dir(folder).process_group(0).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    match child {
        // someone has to be told when it ends, or it stays around as a zombie
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(e) => eprintln!("najm: {} doesn't start: {e}", a.name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZEN: &str = "# a comment\n[Desktop Entry]\nType=Application\nName=Zen\nName[ar]=زن\nName[de_DE]=Zen (Deutsch)\nGenericName=Web Browser\n\
        Exec=\"/opt/my apps/zen\" --name \"a \\\\\"b\\\\\"\" %U\nIcon=zen\nCategories=Network;WebBrowser;\nKeywords=web;internet;\n\n[Desktop Action new]\nName=New window\nExec=zen --new\n";

    #[test]
    fn reads_a_desktop_file() {
        let a = parse(ZEN, "en_US.UTF-8").unwrap();
        assert_eq!((a.name.as_str(), a.generic.as_str(), a.icon.as_str()), ("Zen", "Web Browser", "zen"));
        assert_eq!(a.command, ["/opt/my apps/zen", "--name", "a \"b\""]);
        assert_eq!((a.categories, a.keywords), (vec!["Network".to_string(), "WebBrowser".into()], vec!["web".to_string(), "internet".into()]));
        assert_eq!(parse(ZEN, "ar_IQ.UTF-8").unwrap().name, "زن");
        assert_eq!(parse(ZEN, "de_DE").unwrap().name, "Zen (Deutsch)");
        assert!(parse(&ZEN.replace("Icon=zen", "NoDisplay=true"), "").is_none());
        assert!(parse("[Desktop Entry]\nName=Nothing to run\n", "").is_none());
    }

    #[test]
    fn fills_in_the_codes() {
        assert_eq!(command("app %i -t %c --rate=50%% file:%f %u", "My App", "pic"), ["app", "--icon", "pic", "-t", "My App", "--rate=50%", "file:"]);
        assert_eq!(command("sh -c \"echo \\\"hi\\\" > /tmp/x\"", "", ""), ["sh", "-c", "echo \"hi\" > /tmp/x"]);
    }

    #[test]
    fn the_first_folder_wins() {
        let root = std::env::temp_dir().join(format!("najm-apps-{}", std::process::id()));
        let (a, b) = (root.join("a"), root.join("b"));
        std::fs::create_dir_all(a.join("kde")).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let app = |name: &str, more: &str| format!("[Desktop Entry]\nName={name}\nExec=x\n{more}");
        std::fs::write(a.join("one.desktop"), app("Mine", "")).unwrap();
        std::fs::write(a.join("two.desktop"), app("Hidden", "NoDisplay=true")).unwrap();
        std::fs::write(a.join("kde/okular.desktop"), app("Okular", "")).unwrap();
        std::fs::write(b.join("one.desktop"), app("Theirs", "")).unwrap();
        std::fs::write(b.join("two.desktop"), app("Shown", "")).unwrap();
        let found: Vec<_> = all(&[a, b]).iter().map(|a| (a.id.clone(), a.name.clone())).collect();
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, [("one".into(), "Mine".into()), ("kde-okular".into(), "Okular".into())]);
    }
}
