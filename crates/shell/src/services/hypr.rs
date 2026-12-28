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
    pub area: (i32, i32, i32, i32),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Focused {
    pub app: String,
    pub title: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Win {
    pub address: String,
    pub class: String,
    pub title: String,
    pub workspace: i32,
    pub floating: bool,
    pub pinned: bool,
    pub fullscreen: i32,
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

const HIDDEN: &str = "special:minimized";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desk {
    pub outputs: Vec<Output>,
    pub used: Vec<i32>,
    pub urgent: Vec<i32>,
    pub hidden: Vec<Win>,
    pub window: Option<Focused>,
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
    read_json(&ask(&format!("j/{what}"))?)
}
// NOTE: Of a keyboard without a layout, as tools that type make one, Hyprland says "none". That isn't JSON.
fn read_json(said: &str) -> Result<Value> {
    Ok(serde_json::from_str(said).or_else(|_| serde_json::from_str(&said.replace("\": none", "\": null")))?)
}

// NOTE: Dispatchers are spelled in Lua when Hyprland's config is.
fn dispatch(lua: &str, old: &str) {
    let (lua, old) = (format!("/dispatch {lua}"), format!("/dispatch {old}"));
    std::thread::spawn(move || {
        if ask(&lua).is_ok_and(|a| a.trim() != "ok") {
            let _ = ask(&old);
        }
    });
}
pub fn tell(lua: &str, old: &str) {
    dispatch(lua, old);
}
pub fn front(news: News) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(60));
        let win = ask_json("activewindow").ok().as_ref().and_then(Win::read);
        news.send(Act::WinMenu(crate::winmenu::Do::Now(win)));
    });
}
pub fn focus(workspace: i32) {
    dispatch(&format!("hl.dsp.focus({{ workspace = \"{workspace}\" }})"), &format!("workspace {workspace}"));
}
pub fn focus_app(app: &str) {
    let name: String = app.chars().filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-')).collect();
    if !name.is_empty() {
        let class = format!("class:(?i).*{name}.*");
        dispatch(&format!("hl.dsp.focus({{ window = \"{class}\" }})"), &format!("focuswindow {class}"));
    }
}
pub fn configure(lua: String, old: String) {
    std::thread::spawn(move || {
        if ask(&format!("/eval {lua}")).is_ok_and(|a| a.trim() != "ok") && !old.is_empty() {
            let _ = ask(&format!("[[BATCH]]{old}"));
        }
    });
}
pub fn own_look(news: News) {
    std::thread::spawn(move || {
        let one = |(key, option): &(&str, &str)| Some((key.to_string(), crate::prefs::own(key, &ask_json(&format!("getoption {option}")).ok()?)?));
        news.send(Act::Prefs(crate::prefs::Do::Own(crate::prefs::OPTIONS.iter().filter_map(one).collect())));
    });
}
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
        // NOTE: Listen first, then look, so changes in between are heard.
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

// NOTE: Every workspace with what is on it, for the overview. The windows come from the back to the front.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Space {
    pub id: i32,
    pub name: String,
    pub area: (i32, i32, i32, i32),
    pub windows: Vec<(Win, i32)>,
}
// NOTE: Newer versions of Hyprland give a workspace with a name no number. It gets one here, below zero.
fn space_id(w: &Value) -> i32 {
    match w["id"].as_i64() {
        Some(i) if i != 0 => i as i32,
        _ => -1 - (w["name"].as_str().unwrap_or_default().bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 1_000_000_000) as i32,
    }
}
pub fn spaces() -> Result<(Vec<Space>, i32)> {
    let int = |v: &Value| v.as_i64().unwrap_or(0) as i32;
    let list = |v: Value| v.as_array().cloned().unwrap_or_default();
    let (desk, clients) = (look(&[], &mut Default::default())?, list(ask_json("clients")?));
    let area = |output: &str| desk.output(output).or(desk.outputs.first()).map(|o| o.area).unwrap_or_default();
    let mut all: Vec<Space> = list(ask_json("workspaces")?)
        .iter()
        .map(|w| Space { id: space_id(w), name: w["name"].as_str().unwrap_or_default().into(), area: area(w["monitor"].as_str().unwrap_or_default()), windows: vec![] })
        .collect();
    for c in clients.iter().filter(|c| c["mapped"] != false && c["hidden"] != true) {
        let Some(w) = Win::read(c) else { continue };
        if let Some(s) = all.iter_mut().find(|s| s.id == space_id(&c["workspace"])) {
            s.windows.push((w, int(&c["focusHistoryID"])));
        }
    }
    all.iter_mut().for_each(|s| s.windows.sort_by_key(|(w, recent)| (w.fullscreen > 0, w.floating, -recent)));
    all.sort_by_key(|s| (s.id < 0, s.id.abs()));
    Ok((all, desk.focused()))
}
pub fn focus_window(address: &str) {
    dispatch(&format!("hl.dsp.focus({{ window = \"address:{address}\" }})"), &format!("focuswindow address:{address}"));
}
pub fn close_window(address: &str) {
    dispatch(&format!("hl.dsp.window.close({{ window = \"address:{address}\" }})"), &format!("closewindow address:{address}"));
}
pub fn send_window(address: &str, workspace: &str) {
    dispatch(
        &format!("hl.dsp.window.move({{ workspace = \"{workspace}\", follow = false, window = \"address:{address}\" }})"),
        &format!("movetoworkspacesilent {workspace},address:{address}"),
    );
}
pub fn swap_windows(a: &str, b: &str) {
    dispatch(&format!("hl.dsp.window.swap({{ target = \"address:{b}\", window = \"address:{a}\" }})"), &format!("swapwindow address:{b}"));
}
pub fn place_window(address: &str, x: i32, y: i32) {
    let address = address.to_string();
    std::thread::spawn(move || {
        // NOTE: After it has arrived on the workspace it may just have been sent to.
        std::thread::sleep(Duration::from_millis(40));
        dispatch(
            &format!("hl.dsp.window.move({{ x = {x}, y = {y}, relative = false, window = \"address:{address}\" }})"),
            &format!("movewindowpixel exact {x} {y},address:{address}"),
        );
    });
}
pub fn draw_hidden(all: Vec<String>, on: bool) {
    let value = if on { "1" } else { "unset" };
    std::thread::spawn(move || {
        for a in all {
            let lua = format!("/dispatch hl.dsp.window.set_prop({{ window = \"address:{a}\", prop = \"render_unfocused\", value = \"{value}\" }})");
            if ask(&lua).is_ok_and(|said| said.trim() != "ok") {
                let _ = ask(&format!("/dispatch setprop address:{a} render_unfocused {value}"));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_a_keyboard_without_a_layout() {
        let v = read_json("{ \"name\": \"a: none\", \"active_layout_index\": none, \"main\": false }").unwrap();
        assert_eq!((&v["active_layout_index"], &v["name"]), (&Value::Null, &Value::from("a: none")));
        assert!(read_json("{").is_err());
    }

    #[test]
    fn tells_workspaces_without_a_number_apart() {
        let id = |v: Value| space_id(&v);
        assert_eq!((id(serde_json::json!({ "id": 3, "name": "3" })), id(serde_json::json!({ "id": -98, "name": "special:music" }))), (3, -98));
        let (a, b) = (id(serde_json::json!({ "name": "special:music" })), id(serde_json::json!({ "name": "special:todo" })));
        assert!(a < 0 && b < 0 && a != b);
    }
}
