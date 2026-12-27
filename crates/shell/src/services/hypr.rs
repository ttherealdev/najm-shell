//! Hyprland: workspaces, the focused window, the keyboard layout

use super::News;
use crate::act::Act;
use anyhow::{Context, Result};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    pub name: String,
    pub workspace: i32,
    pub focused: bool,
    /// x, y, width and height as windows see them
    pub area: (i32, i32, i32, i32),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Focused {
    pub app: String,
    pub title: String,
}
/// One window, as Hyprland describes it
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Win {
    pub address: String,
    pub class: String,
    pub title: String,
    pub workspace: i32,
    pub floating: bool,
    pub pinned: bool,
    /// 0 not, 1 maximised, 2 all of the screen
    pub fullscreen: i32,
    /// x, y, width, height
    pub area: (i32, i32, i32, i32),
}
impl Win {
    fn read(v: &Value) -> Option<Self> {
        let int = |v: &Value| v.as_i64().unwrap_or(0) as i32;
        let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        Some(Self {
            address: text("address"),
            class: text("class"),
            title: text("title"),
            workspace: int(&v["workspace"]["id"]),
            floating: v["floating"] == true,
            pinned: v["pinned"] == true,
            fullscreen: int(&v["fullscreen"]),
            area: (int(&v["at"][0]), int(&v["at"][1]), int(&v["size"][0]), int(&v["size"][1])),
        })
        .filter(|w| !w.address.is_empty())
    }
}

/// Where windows go that are out of the way but still there
const HIDDEN: &str = "special:minimized";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desk {
    pub outputs: Vec<Output>,
    /// Workspaces with windows on them
    pub used: Vec<i32>,
    pub urgent: Vec<i32>,
    /// Windows that were put out of sight
    pub hidden: Vec<Win>,
    pub window: Option<Focused>,
    /// The layout's long name: "English (US)"
    pub layout: String,
    pub layout_index: usize,
}

impl Desk {
    pub fn output(&self, name: &str) -> Option<&Output> {
        self.outputs.iter().find(|o| o.name == name)
    }
    pub fn focused(&self) -> i32 {
        self.outputs.iter().find(|o| o.focused).map_or(1, |o| o.workspace)
    }
    pub fn layout_short(&self, layouts: &[Value]) -> String {
        let l = layouts.get(self.layout_index).or(layouts.first()).and_then(|l| l["layout"].as_str()).unwrap_or_default();
        l.chars().take(2).collect::<String>().to_uppercase()
    }
}

fn socket(name: &str) -> Result<UnixStream> {
    let run = std::env::var_os("XDG_RUNTIME_DIR").context("no XDG_RUNTIME_DIR")?;
    let me = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").context("not in a Hyprland session")?;
    Ok(UnixStream::connect(PathBuf::from(run).join("hypr").join(me).join(name))?)
}
fn ask(request: &str) -> Result<String> {
    let mut s = socket(".socket.sock")?;
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    s.write_all(request.as_bytes())?;
    let mut answer = String::new();
    s.read_to_string(&mut answer)?;
    Ok(answer)
}
fn ask_json(what: &str) -> Result<Value> {
    Ok(serde_json::from_str(&ask(&format!("j/{what}"))?)?)
}

/// Dispatchers are spelled in Lua when the config is
fn dispatch(lua: &str, old: &str) {
    let (lua, old) = (format!("/dispatch {lua}"), format!("/dispatch {old}"));
    std::thread::spawn(move || {
        if ask(&lua).is_ok_and(|a| a.trim() != "ok") {
            let _ = ask(&old);
        }
    });
}
/// Do something with a dispatcher: as Lua, and as it was called before
pub fn tell(lua: &str, old: &str) {
    dispatch(lua, old);
}
/// The window in front, right now
pub fn front(news: News) {
    std::thread::spawn(move || {
        // what was just asked for takes a moment
        std::thread::sleep(Duration::from_millis(60));
        let win = ask_json("activewindow").ok().as_ref().and_then(Win::read);
        news.send(Act::WinMenu(crate::winmenu::Do::Now(win)));
    });
}
pub fn focus(workspace: i32) {
    dispatch(&format!("hl.dsp.focus({{ workspace = \"{workspace}\" }})"), &format!("workspace {workspace}"));
}
/// Go to a window of this app, if it has one
pub fn focus_app(app: &str) {
    let name: String = app.chars().filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-')).collect();
    if !name.is_empty() {
        let class = format!("class:(?i).*{name}.*");
        dispatch(&format!("hl.dsp.focus({{ window = \"{class}\" }})"), &format!("focuswindow {class}"));
    }
}
/// Change Hyprland's settings while it runs. `old` is the same for a config that isn't in Lua.
pub fn configure(lua: String, old: String) {
    std::thread::spawn(move || {
        if ask(&format!("/eval {lua}")).is_ok_and(|a| a.trim() != "ok") && !old.is_empty() {
            let _ = ask(&format!("[[BATCH]]{old}"));
        }
    });
}
/// What Hyprland's config says about how windows look
pub fn own_look(news: News) {
    std::thread::spawn(move || {
        let one = |(key, option): &(&str, &str)| Some((key.to_string(), crate::prefs::own(key, &ask_json(&format!("getoption {option}")).ok()?)?));
        news.send(Act::Prefs(crate::prefs::Do::Own(crate::prefs::OPTIONS.iter().filter_map(one).collect())));
    });
}
/// Turn all screens on or off
pub fn screens(on: bool) {
    let how = if on { "on" } else { "off" };
    dispatch(&format!("hl.dsp.dpms({{ action = \"{how}\" }})"), &format!("dpms {how}"));
}
pub fn reload() {
    std::thread::spawn(|| ask("/reload"));
}
pub fn leave() {
    dispatch("hl.dsp.exit()", "exit");
}
pub fn use_layout(i: usize) {
    std::thread::spawn(move || ask(&format!("/switchxkblayout all {i}")));
}
pub fn next_layout() {
    std::thread::spawn(|| ask("/switchxkblayout all next"));
}

fn app_name(class: &str) -> String {
    // The desktop file knows how the app is called; its class is only the fallback
    let dirs = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/share".into());
    let own = najm_core::paths::home().join(".local/share");
    let dirs = std::iter::once(own).chain(dirs.split(':').map(PathBuf::from));
    let lower = class.to_lowercase();
    dirs.flat_map(|d| [format!("{class}.desktop"), format!("{lower}.desktop")].map(|f| d.join("applications").join(f)))
        .find_map(|p| std::fs::read_to_string(p).ok()?.lines().find_map(|l| l.strip_prefix("Name=").map(String::from)))
        .unwrap_or_else(|| class.to_string())
}

fn look(urgent: &[i32], names: &mut std::collections::HashMap<String, String>) -> Result<Desk> {
    let int = |v: &Value| v.as_i64().unwrap_or(0) as i32;
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let (monitors, spaces, window, devices) = (ask_json("monitors")?, ask_json("workspaces")?, ask_json("activewindow")?, ask_json("devices")?);
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut used: Vec<i32> = list(&spaces).iter().filter(|w| int(&w["windows"]) > 0).map(|w| int(&w["id"])).filter(|i| *i > 0).collect();
    used.sort_unstable();
    let hidden = if list(&spaces).iter().any(|w| w["name"] == HIDDEN && int(&w["windows"]) > 0) {
        list(&ask_json("clients")?).iter().filter(|c| c["workspace"]["name"] == HIDDEN).filter_map(Win::read).collect()
    } else {
        vec![]
    };
    let keyboards = list(&devices["keyboards"]);
    let main = keyboards.iter().find(|k| k["main"] == true).or(keyboards.first()).cloned().unwrap_or_default();
    let class = text(&window["class"]);
    let outputs: Vec<Output> = list(&monitors)
        .iter()
        .map(|m| {
            let scale = m["scale"].as_f64().unwrap_or(1.0).max(0.1);
            let (w, h) = ((int(&m["width"]) as f64 / scale) as i32, (int(&m["height"]) as f64 / scale) as i32);
            // turned by a quarter, it is as wide as it was high
            let (w, h) = if int(&m["transform"]) % 2 == 1 { (h, w) } else { (w, h) };
            Output { name: text(&m["name"]), workspace: int(&m["activeWorkspace"]["id"]), focused: m["focused"] == true, area: (int(&m["x"]), int(&m["y"]), w, h) }
        })
        .collect();
    let seen: Vec<i32> = outputs.iter().map(|o| o.workspace).collect();
    Ok(Desk {
        used,
        hidden,
        urgent: urgent.iter().copied().filter(|u| !seen.contains(u)).collect(),
        window: (!class.is_empty()).then(|| Focused { app: names.entry(class.clone()).or_insert_with(|| app_name(&class)).clone(), title: text(&window["title"]) }),
        layout: text(&main["active_keymap"]),
        layout_index: int(&main["active_layout_index"]).max(0) as usize,
        outputs,
    })
}

pub fn watch(news: News) {
    let mut names = Default::default();
    let mut last = Desk::default();
    let mut urgent: Vec<i32> = vec![];
    loop {
        // Listen first, then look: whatever changes in between is heard
        let events = socket(".socket2.sock");
        let mut tell = |urgent: &mut Vec<i32>| {
            if let Ok(desk) = look(urgent, &mut names) {
                *urgent = desk.urgent.clone();
                if desk != last {
                    last = desk.clone();
                    return news.send(Act::Desk(Arc::new(desk)));
                }
            }
            true
        };
        if !tell(&mut urgent) {
            return;
        }
        let Ok(events) = events else {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        let mut lines = BufReader::new(events);
        let mut line = String::new();
        while lines.read_line(&mut line).is_ok_and(|n| n > 0) {
            // Several events usually come at once (a new workspace, a new window…): one look answers them all
            let mut names = vec![std::mem::take(&mut line)];
            while !lines.buffer().is_empty() && lines.read_line(&mut line).is_ok_and(|n| n > 0) {
                names.push(std::mem::take(&mut line));
            }
            for (_, address) in names.iter().filter_map(|l| l.split_once(">>")).filter(|(n, _)| *n == "urgent") {
                urgent.extend(workspace_of(address.trim()));
            }
            if names.iter().any(|l| l.starts_with("configreloaded>>")) && !news.send(Act::Reloaded) {
                return;
            }
            let matters = |l: &String| !matches!(l.split(">>").next(), Some("openlayer" | "closelayer" | "submap" | "screencast" | "bell"));
            if names.iter().any(matters) && !tell(&mut urgent) {
                return;
            }
        }
    }
}
fn workspace_of(address: &str) -> Option<i32> {
    let clients = ask_json("clients").ok()?;
    let c = clients.as_array()?.iter().find(|c| c["address"].as_str().is_some_and(|a| a.trim_start_matches("0x") == address))?;
    c["workspace"]["id"].as_i64().map(|i| i as i32)
}
