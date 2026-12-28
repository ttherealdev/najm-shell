mod pages;
mod view;

pub use view::view;

use crate::act::Act;
use crate::app::Shell;
use najm_core::config::Config;
use najm_ui::input::{Key, Sym};
use pages::{Now, PAGES, Page, TABS};
use serde_json::{Map, Value, json};

#[derive(Clone, Debug)]
pub enum Do {
    Open(String),
    Close,
    Toggle,
    Tab(usize),
    Page(&'static str),
    Back,
    Search(String),
    At(usize),
    Stop,
    Jump(&'static str, String),
    There,
    Fine,
    Set(&'static str, &'static str, Value),
    Tune(&'static str, &'static str, f64),
    Preset(&'static str),
    Unmanage,
    Own(Map<String, Value>),
    Type(&'static str, String),
    Zones(String, Vec<String>),
    Zone(String),
    Run(&'static [&'static str]),
    Shoot(crate::capture::Do),
    ClearNotifs,
    CopyPath,
    OpenFile,
    Reset,
    Disarm(u32),
    Fact(&'static str, std::sync::Arc<Value>),
    Fetch(&'static str),
    Themed(String, bool),
    ApplyTheme,
    UseApp(String, String),
    Cli(Vec<String>, &'static str),
    Program(Vec<String>, &'static str),
    Trouble(String),
    Joining(String),
    Enter,
    Device(String),
    ForgetDevice(String),
    Record(String, usize),
    Recorded(Vec<String>),
    StopRecording(u32),
    Keys(String, Vec<String>),
    Plugin(String),
    Filter(&'static str),
    Install(String),
    Update(String),
    UpdateAll,
    CheckPlugins,
    SwitchPlugin(String, bool),
    PluginSet(String, String, Value),
    PluginDone(String, Result<String, String>),
    Sure(bool),
    KeepData,
    Uninstall(String),
    Copy(String),
    Monitor(String),
    ChangeMonitor(String, Value),
    KeepMonitor,
    RevertMonitor,
    MonitorTick(u32),
    Probe,
    Folders(Vec<String>),
    Source(&'static str),
    UseScheme(usize),
    CursorSoon(u32),
}
pub const GROUPS: [&str; 9] = [
    "Shell",
    "Apps",
    "Windows",
    "Focus & move",
    "Workspaces",
    "Capture",
    "Media",
    "Fn keys",
    "System",
];
pub const COLOURS: [&str; 8] = [
    "rgb.custom0",
    "rgb.custom1",
    "rgb.custom2",
    "rgb.custom3",
    "rgb.custom4",
    "rgb.custom5",
    "rgb.custom6",
    "rgb.custom7",
];
pub const FIELDS: [&str; 12] = [
    "colors.source",
    "colors.nightFrom",
    "colors.nightTo",
    "shot.dir",
    "record.dir",
    "lock.greeting",
    "night.from",
    "night.to",
    "weather.city",
    "emoji.klipyKey",
    "emoji.giphyKey",
    "rgb.address",
];
pub enum Effect {
    Set(&'static str, Map<String, Value>),
    Tune(&'static str, Map<String, Value>),
    Monitor(String),
    KeepMonitor(String, Value),
    Probe,
    Wallpapers,
    AskOwn,
    Reload,
    Zones,
    Zone(String),
    Layouts,
    Run(Vec<String>),
    Shoot(crate::capture::Do),
    ClearNotifs,
    Copy(String),
    In(u64, Do),
    Reset,
    Fetch(&'static str),
    Cli(Vec<String>, &'static str),
    UseApp(String, String),
    Program(Vec<String>, Option<String>, &'static str, String),
    Listen(bool),
    Plugin(Vec<String>, String),
    PluginSet(String, String, Value),
    Link(crate::services::links::Do),
}

pub struct Prefs {
    pub open: bool,
    page: &'static str,
    hub: bool,
    turn: u32,
    from: (f32, f32),
    searching: bool,
    query: String,
    current: usize,
    seek: Option<String>,
    glow: Option<String>,
    typed: std::collections::HashMap<&'static str, String>,
    zone: String,
    zones: Vec<String>,
    armed: bool,
    arms: u32,
    facts: std::collections::HashMap<&'static str, std::sync::Arc<Value>>,
    fine: bool,
    own: Map<String, Value>,
    trouble: String,
    joining: String,
    device: String,
    recording: Option<(String, usize)>,
    records: u32,
    plugin: Option<String>,
    filter: &'static str,
    busy: std::collections::HashSet<String>,
    notes: std::collections::HashMap<String, Result<String, String>>,
    sure: bool,
    keep_data: bool,
    monitor: String,
    pending: Option<(String, Value, Value, u32)>,
    ticks: u32,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            open: false,
            page: "frame",
            hub: true,
            turn: 0,
            from: (0.0, 0.0),
            searching: false,
            query: String::new(),
            current: 0,
            seek: None,
            glow: None,
            typed: Default::default(),
            zone: String::new(),
            zones: vec![],
            armed: false,
            arms: 0,
            facts: Default::default(),
            fine: false,
            own: Map::new(),
            trouble: String::new(),
            joining: String::new(),
            device: String::new(),
            recording: None,
            records: 0,
            plugin: None,
            filter: "all",
            busy: Default::default(),
            notes: Default::default(),
            sure: false,
            keep_data: false,
            monitor: String::new(),
            pending: None,
            ticks: 0,
        }
    }
}

fn find(key: &str) -> Option<&'static Page> {
    PAGES.iter().find(|p| p.key == key)
}
fn there(p: &Page, s: &Config) -> bool {
    match p.needs {
        "rgb" => s.plugins.rgb,
        "night" => s.plugins.night,
        "tablet" => s.plugins.tablet,
        "emoji" => s.plugins.emoji,
        "eq" => s.plugins.eq,
        _ => true,
    }
}
fn in_tab(tab: &str, s: &Config) -> Vec<&'static Page> {
    PAGES
        .iter()
        .filter(|p| p.tab == tab && there(p, s))
        .collect()
}

struct Hit {
    page: &'static Page,
    title: String,
    about: String,
    icon: &'static str,
    whole: bool,
}
fn score(text: &str, q: &str, loose: bool) -> u32 {
    let t = text.to_lowercase();
    if q.is_empty() || t.is_empty() {
        return 0;
    }
    if t.starts_with(q) {
        return 4;
    }
    if t.split(|c: char| c.is_whitespace() || "-_&·,/".contains(c))
        .any(|w| w.starts_with(q))
    {
        return 3;
    }
    if t.contains(q) {
        return 2;
    }
    let mut left = q.chars().peekable();
    for c in t.chars() {
        left.next_if_eq(&c);
    }
    (loose && q.chars().count() > 2 && left.peek().is_none()) as u32
}

impl Prefs {
    fn page(&self) -> &'static Page {
        find(self.page).unwrap_or(&PAGES[0])
    }
    fn tab(&self) -> usize {
        TABS.iter()
            .position(|t| t.key == self.page().tab)
            .unwrap_or(0)
    }
    fn now<'a>(&'a self, s: &'a Shell) -> Now<'a> {
        Now {
            s,
            p: self,
            all: serde_json::to_value(&*s.settings).unwrap_or(Value::Null),
            fine: self.fine,
        }
    }
    fn typed(&self, field: &str) -> Option<&str> {
        self.typed.get(field).map(String::as_str)
    }
    fn monitors(&self) -> Vec<&Value> {
        self.facts
            .get("monitors")
            .and_then(|f| f.as_array())
            .into_iter()
            .flatten()
            .collect()
    }
    fn monitor(&self, focused: &str) -> Option<&Value> {
        let all = self.monitors();
        let named = |n: &str| all.iter().find(|m| m["name"] == n).copied();
        named(&self.monitor)
            .or_else(|| named(focused))
            .or_else(|| all.iter().find(|m| m["focused"] == true).copied())
            .or(all.first().copied())
    }
    fn scheme(&self, name: &str, s: &Config) -> Value {
        let f = self
            .facts
            .get("scheme")
            .map_or(Value::Null, |f| (**f).clone());
        let mut all = Value::Object(crate::wallpaper::colours::snapshot(&s.colors));
        all["name"] = if name.is_empty() {
            format!("Scheme {}", s.colors.saved.len() + 1).into()
        } else {
            name.into()
        };
        if s.colors.preset.is_empty() && f["source"].is_string() {
            (all["source"], all["pick"]) = (f["source"].clone(), json!(0));
        }
        if s.colors.mode == "auto" {
            all["mode"] = if f["dark"] == true { "dark" } else { "light" }.into();
        }
        let c = &f["colors"];
        all["swatch"] = json!([
            c["primary"],
            c["secondaryContainer"],
            c["tertiary"],
            c["surfaceContainerHigh"]
        ]);
        all
    }
    pub fn sees_networks(&self) -> bool {
        self.open && (self.page == "wifi" || self.hub && self.page().tab == "connect")
    }
    pub fn sees_bluetooth(&self) -> bool {
        self.open && self.page == "bluetooth" && !self.hub
    }
    fn plugins(&self) -> &[Value] {
        self.facts
            .get("plugins")
            .and_then(|f| f["list"].as_array())
            .map_or(&[], |l| l)
    }
    fn plugin_info(&self, id: &str) -> Option<&Value> {
        self.plugins().iter().find(|p| p["id"] == id)
    }
    fn manage(&mut self, about: &str, args: &[&str], out: &mut Vec<Effect>) {
        if self.busy.insert(about.into()) {
            self.notes.remove(about);
            out.push(Effect::Plugin(
                args.iter().map(|s| s.to_string()).collect(),
                about.into(),
            ));
        }
    }
    fn go(&mut self, page: &'static str, hub: bool, from: (f32, f32)) {
        if self.page != page || self.hub != hub {
            (self.page, self.hub, self.from, self.turn) = (page, hub, from, self.turn + 1);
        }
        (self.searching, self.seek, self.glow, self.armed) = (false, None, None, false);
        self.typed.clear();
        self.trouble.clear();
        self.joining.clear();
        self.device.clear();
        (self.recording, self.plugin, self.sure) = (None, None, false);
    }
    fn show(&mut self, p: &'static Page, from: (f32, f32), out: &mut Vec<Effect>) {
        if self.page != p.key || self.hub || !self.open || self.searching {
            self.go(p.key, false, from);
            match p.key {
                "screens" => out.push(Effect::Fetch("monitors")),
                "wallpaper" => out.push(Effect::Wallpapers),
                "colours" => out.extend([Effect::Fetch("scheme"), Effect::Fetch("presets")]),
                "region" => out.push(Effect::Zones),
                "keyboard" => out.push(Effect::Layouts),
                "apps" | "tablet" | "rgb" => out.push(Effect::Fetch(p.key)),
                "plugins" => {
                    out.push(Effect::Fetch("plugins"));
                    self.manage("", &["check"], out);
                }
                "shortcuts" => out.push(Effect::Fetch("binds")),
                "themedapps" => out.push(Effect::Fetch("theme")),
                "emoji" => out.push(Effect::Fetch("fonts")),
                _ => {}
            }
        }
    }
    fn hits(&self, s: &Shell) -> Vec<Hit> {
        let q = self.query.trim().to_lowercase();
        if q.is_empty() {
            return vec![];
        }
        let now = Now {
            fine: true,
            ..self.now(s)
        };
        let mut groups: Vec<(u32, Vec<Hit>)> = vec![];
        for p in PAGES.iter().filter(|p| there(p, &s.settings)) {
            let mut rows: Vec<(u32, Hit)> = vec![];
            let mut add = |title: String, about: String, icon, whole: bool| {
                let n = (score(&title, &q, true) * 2).max(score(&about, &q, false));
                if n > 0 {
                    rows.push((
                        n + if whole { 9 } else { 0 },
                        Hit {
                            page: p,
                            title,
                            about,
                            icon,
                            whole,
                        },
                    ));
                }
            };
            add(p.title.into(), p.about.into(), p.icon, true);
            now.page(p.key)
                .into_iter()
                .flat_map(|g| g.rows)
                .filter(|r| r.title != p.title)
                .for_each(|r| add(r.title, r.about, r.icon, false));
            rows.sort_by_key(|r| std::cmp::Reverse(r.0));
            rows.truncate(8);
            if let Some(best) = rows.first().map(|r| r.0) {
                groups.push((best, rows.into_iter().map(|r| r.1).collect()));
            }
        }
        groups.sort_by_key(|g| std::cmp::Reverse(g.0));
        groups.into_iter().flat_map(|g| g.1).take(40).collect()
    }
    fn change(&self, section: &'static str, key: &str, v: Value, s: &Config) -> Map<String, Value> {
        let shells = [
            "shellBlur",
            "shellXray",
            "shellIgnoreAlpha",
            "settingsGlass",
            "settingsOpacity",
            "cursor",
            "cursorSize",
        ]
        .contains(&key);
        let mut all = if section == "look" && !shells && !s.look.managed {
            self.own.clone()
        } else {
            Map::new()
        };
        if section == "look" && !shells {
            all.insert("managed".into(), true.into());
        }
        all.insert(key.into(), v);
        all
    }

    fn relight(&self, section: &str, out: &mut Vec<Effect>) {
        if section == "rgb" {
            out.push(Effect::In(400, Do::Fetch("rgb")));
        }
    }

    pub fn act(&mut self, d: Do, s: &Config) -> Vec<Effect> {
        let mut out = vec![];
        match d {
            Do::Toggle if self.open => return self.act(Do::Close, s),
            Do::Toggle => return self.act(Do::Open(String::new()), s),
            Do::Open(at) => {
                let at = if at.is_empty() { None } else { Some(at) };
                if let Some(id) = at.as_ref().and_then(|a| a.strip_prefix("plugin-")) {
                    out.extend(self.act(Do::Page("plugins"), s));
                    self.plugin = Some(id.into());
                } else if let Some(key) = &at {
                    // NOTE: Its name before Wi-Fi, Bluetooth and Ethernet had pages of their own.
                    let key = if key == "connections" { "connect" } else { key.as_str() };
                    if let Some(p) = find(key).filter(|p| there(p, s)) {
                        self.show(p, (0.0, 26.0), &mut out);
                    } else if let Some(i) = TABS.iter().position(|t| t.key == key) {
                        out.extend(self.act(Do::Tab(i), s));
                    }
                }
                self.open = true;
                out.push(Effect::AskOwn);
            }
            Do::Close => (self.open, self.searching) = (false, false),
            Do::Tab(i) => {
                let all = in_tab(TABS[i].key, s);
                let from = (0.0, if i >= self.tab() { 26.0 } else { -26.0 });
                match all[..] {
                    [] => {}
                    [one] => self.show(one, from, &mut out),
                    [first, ..] => self.go(first.key, true, from),
                }
            }
            Do::Page(key) => {
                if let Some(p) = find(key) {
                    self.show(p, (30.0, 0.0), &mut out);
                }
            }
            Do::Back => {
                if self.searching {
                    self.searching = false;
                } else if !self.device.is_empty() {
                    self.device.clear();
                    (self.from, self.turn, self.sure) = ((-30.0, 0.0), self.turn + 1, false);
                } else if self.plugin.take().is_some() {
                    (self.from, self.turn, self.sure) = ((-30.0, 0.0), self.turn + 1, false);
                } else if !self.hub && in_tab(self.page().tab, s).len() > 1 {
                    self.go(self.page, true, (-30.0, 0.0));
                } else {
                    self.open = false;
                }
            }
            Do::Search(q) => {
                if !self.searching || self.query != q {
                    self.current = 0;
                }
                (self.searching, self.query) = (true, q);
            }
            Do::At(i) => self.current = i,
            Do::Stop => self.searching = false,
            Do::Jump(page, title) => {
                let Some(p) = find(page) else { return out };
                self.show(p, (0.0, 26.0), &mut out);
                if p.title != title {
                    self.fine |= page == "glass";
                    (self.seek, self.glow) = (Some(title.clone()), Some(title));
                }
                self.searching = false;
            }
            Do::There => self.seek = None,
            Do::Fine => self.fine = !self.fine,
            Do::Set("look", "shellBlur", v) => {
                if v == true && s.frame.opacity > 0.97 {
                    out.push(Effect::Set(
                        "frame",
                        Map::from_iter([("opacity".into(), json!(0.82))]),
                    ));
                }
                let mut all = if v == true && !s.look.blur {
                    self.change("look", "blur", json!(true), s)
                } else {
                    Map::new()
                };
                all.insert("shellBlur".into(), v);
                out.push(Effect::Set("look", all));
            }
            Do::Set(section, key, v) => {
                if key.starts_with("cursor") {
                    out.push(Effect::In(300, Do::ApplyTheme));
                }
                self.typed.remove("colors.source");
                self.typed.retain(|f, _| !f.starts_with("rgb.custom"));
                out.push(Effect::Set(section, self.change(section, key, v, s)));
                self.relight(section, &mut out);
            }
            Do::Tune(section, key, v) => {
                if key == "cursorSize" {
                    self.arms += 1;
                    out.push(Effect::In(600, Do::CursorSoon(self.arms)));
                }
                let v = if v.fract() == 0.0 {
                    json!(v as i64)
                } else {
                    json!(v)
                };
                out.push(Effect::Tune(section, self.change(section, key, v, s)));
                self.relight(section, &mut out);
            }
            Do::Preset(name) => {
                out.extend(crate::outside::preset(name).map(|all| Effect::Set("look", all)))
            }
            Do::Unmanage => {
                out.push(Effect::Set(
                    "look",
                    Map::from_iter([("managed".into(), false.into())]),
                ));
                out.push(Effect::Reload);
                out.push(Effect::AskOwn);
            }
            Do::Own(all) => self.own = all,
            Do::Type(field, text) if field.starts_with("rgb.custom") => {
                let hex = format!("#{}", text.trim().trim_start_matches('#').to_lowercase());
                let (mut all, i) = (
                    s.rgb.custom.clone(),
                    field
                        .trim_start_matches("rgb.custom")
                        .parse::<usize>()
                        .unwrap_or(0),
                );
                if let Some(c) = all
                    .get_mut(i)
                    .filter(|_| hex.len() == 7 && hex[1..].bytes().all(|b| b.is_ascii_hexdigit()))
                {
                    *c = hex;
                    out.push(Effect::Set(
                        "rgb",
                        Map::from_iter([("custom".into(), all.into())]),
                    ));
                    self.relight("rgb", &mut out);
                }
                self.typed.insert(field, text);
            }
            Do::Type("colors.source", text) => {
                let hex = format!("#{}", text.trim().trim_start_matches('#').to_lowercase());
                if hex.len() == 7 && hex[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
                    out.push(Effect::Set(
                        "colors",
                        Map::from_iter([("source".into(), hex.into())]),
                    ));
                }
                self.typed.insert("colors.source", text);
            }
            Do::Type(field, text) => {
                let fine = !(field.starts_with("night.") || field.starts_with("colors.night"))
                    || crate::services::screen::minutes(text.trim()).is_some();
                if let Some((section, key)) =
                    field.split_once('.').filter(|f| f.0 != "find" && fine)
                {
                    out.push(Effect::Tune(
                        section,
                        Map::from_iter([(key.to_string(), text.trim().into())]),
                    ));
                }
                self.typed.insert(field, text);
            }
            Do::Zones(now, all) => (self.zone, self.zones) = (now, all),
            Do::Zone(z) => out.push(Effect::Zone(z)),
            Do::Run(c) => out.push(Effect::Run(c.iter().map(|s| s.to_string()).collect())),
            Do::Shoot(d) => {
                self.open = false;
                out.push(Effect::Shoot(d));
            }
            Do::ClearNotifs => out.push(Effect::ClearNotifs),
            Do::CopyPath => out.push(Effect::Copy(
                najm_core::store::file().to_string_lossy().into_owned(),
            )),
            Do::OpenFile => out.push(Effect::Run(vec![
                "xdg-open".into(),
                najm_core::store::file().to_string_lossy().into_owned(),
            ])),
            Do::Reset if self.armed => {
                self.armed = false;
                out.push(Effect::Reset);
            }
            Do::Reset => {
                (self.armed, self.arms) = (true, self.arms + 1);
                out.push(Effect::In(3000, Do::Disarm(self.arms)));
            }
            Do::Fact(what, v) => {
                self.facts.insert(what, v);
            }
            Do::Fetch(what) => out.push(Effect::Fetch(what)),
            Do::Themed(key, on) => {
                let mut off: Vec<String> = s
                    .colors
                    .apps_off
                    .iter()
                    .filter(|o| **o != key)
                    .cloned()
                    .collect();
                if !on {
                    off.push(key.clone());
                }
                out.push(Effect::Set(
                    "colors",
                    Map::from_iter([("appsOff".into(), off.into())]),
                ));
                let how: Vec<&str> = match (on, key.as_str()) {
                    (true, "telegram") => vec!["setup", "telegram"],
                    (true, k) => vec!["theme", "apply", "--only", k],
                    (false, k) => vec!["theme", "remove", k],
                };
                out.push(Effect::Cli(
                    how.iter().map(|s| s.to_string()).collect(),
                    "theme",
                ));
            }
            Do::ApplyTheme => {
                let mut how = vec!["theme".to_string(), "apply".into()];
                if !s.colors.apps_off.is_empty() {
                    how.extend(["--skip".into(), s.colors.apps_off.join(",")]);
                }
                out.push(Effect::Cli(how, "theme"));
            }
            Do::UseApp(role, id) => {
                if let Some(f) = self.facts.get_mut("apps") {
                    for r in std::sync::Arc::make_mut(f)["roles"]
                        .as_array_mut()
                        .into_iter()
                        .flatten()
                        .filter(|r| r["key"] == role.as_str())
                    {
                        r["current"] = id.as_str().into();
                    }
                }
                if role == "terminal" {
                    out.push(Effect::Set(
                        "apps",
                        Map::from_iter([("terminal".into(), id.as_str().into())]),
                    ));
                }
                out.push(Effect::UseApp(role, id));
            }
            Do::Cli(args, then) => out.push(Effect::Cli(args, then)),
            Do::Program(c, then) => {
                self.trouble.clear();
                out.push(Effect::Program(c, None, then, self.device.clone()));
            }
            Do::Trouble(t) => {
                if t.is_empty() {
                    self.joining.clear();
                    self.typed.remove("find.wifi");
                }
                self.trouble = t;
            }
            Do::Joining(n) => {
                self.trouble.clear();
                self.typed.remove("find.wifi");
                self.joining = if self.joining == n { String::new() } else { n };
            }
            Do::Enter => {
                use crate::services::links::Do as Link;
                if let Some(code) = self.typed.remove("find.btcode") {
                    out.push(Effect::Link(Link::Answer(Some(code.trim().into()))));
                } else if let Some(name) = self.typed.remove("find.btname").filter(|n| !n.trim().is_empty()) {
                    out.push(Effect::Link(Link::Rename(String::new(), name.trim().into())));
                } else if let Some(name) = self.typed.remove("find.btdevice").filter(|_| !self.device.is_empty()) {
                    // NOTE: An empty one gives back the name the device has of its own.
                    out.push(Effect::Link(Link::Rename(self.device.clone(), name.trim().into())));
                } else if let (Some(word), false) = (self.typed.get("find.wifi"), self.joining.is_empty())
                {
                    let c = ["nmcli", "--ask", "device", "wifi", "connect", &self.joining];
                    out.push(Effect::Program(
                        c.iter().map(|s| s.to_string()).collect(),
                        Some(word.clone()),
                        "",
                        String::new(),
                    ));
                    self.trouble = "Connecting…".into();
                } else if let Some(f) = self
                    .typed
                    .remove("find.folder")
                    .map(|f| f.trim().to_string())
                    .filter(|f| !f.is_empty() && !s.wallpaper.folders.contains(f))
                {
                    return self.act(
                        Do::Folders([s.wallpaper.folders.clone(), vec![f]].concat()),
                        s,
                    );
                } else if let Some(name) = self.typed.remove("find.scheme") {
                    out.push(Effect::Set(
                        "colors",
                        Map::from_iter([(
                            "saved".into(),
                            [s.colors.saved.clone(), vec![self.scheme(name.trim(), s)]]
                                .concat()
                                .into(),
                        )]),
                    ));
                } else if let Some(link) = self
                    .typed
                    .get("find.plugins")
                    .filter(|t| is_link(t))
                    .cloned()
                {
                    return self.act(Do::Install(link), s);
                }
            }
            Do::Device(a) => {
                (self.device, self.sure) = (a, false);
                self.typed.remove("find.btdevice");
                (self.from, self.turn) = ((30.0, 0.0), self.turn + 1);
            }
            Do::ForgetDevice(path) => {
                out = self.act(Do::Back, s);
                out.push(Effect::Link(crate::services::links::Do::Forget(path)));
            }
            Do::Record(id, slot) => {
                (self.recording, self.records) = (Some((id, slot)), self.records + 1);
                out.push(Effect::Listen(true));
                // NOTE: Shortcuts come back by themselves, in case the window is forgotten while it
                // records.
                out.push(Effect::In(15_000, Do::StopRecording(self.records)));
            }
            Do::StopRecording(n) => {
                if n == self.records {
                    self.recording = None;
                    out.push(Effect::Listen(false));
                }
            }
            Do::Recorded(combo) => {
                let Some((id, slot)) = self.recording.take() else {
                    return out;
                };
                out.push(Effect::Listen(false));
                let binds = self
                    .facts
                    .get("binds")
                    .map_or(Value::Null, |f| f["binds"].clone());
                let mut keys: Vec<String> = binds
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|b| b["id"] == id.as_str())
                    .and_then(|b| b["keys"].as_array())
                    .into_iter()
                    .flatten()
                    .filter_map(|k| Some(k.as_str()?.to_string()))
                    .collect();
                match (combo.is_empty(), slot < keys.len()) {
                    (true, true) => drop(keys.remove(slot)),
                    (false, true) => keys[slot] = combo.join(" + "),
                    (false, false) => keys.push(combo.join(" + ")),
                    (true, false) => return out,
                }
                return [out, self.act(Do::Keys(id, keys), s)]
                    .into_iter()
                    .flatten()
                    .collect();
            }
            Do::Keys(id, keys) => {
                if let Some(f) = self.facts.get_mut("binds") {
                    for b in std::sync::Arc::make_mut(f)["binds"]
                        .as_array_mut()
                        .into_iter()
                        .flatten()
                        .filter(|b| b["id"] == id.as_str())
                    {
                        (b["keys"], b["changed"]) = (json!(keys), json!(true));
                    }
                }
                out.push(Effect::Cli(
                    [vec!["hypr".into(), "bind".into(), id], keys].concat(),
                    "binds",
                ));
            }
            Do::Plugin(id) => {
                self.typed.remove("find.plugins");
                (self.plugin, self.from, self.turn, self.sure) =
                    (Some(id), (30.0, 0.0), self.turn + 1, false);
            }
            Do::Filter(f) => self.filter = f,
            Do::Install(what) => self.manage(&what.clone(), &["install", what.trim()], &mut out),
            Do::Update(id) => self.manage(&id.clone(), &["update", &id], &mut out),
            Do::UpdateAll => {
                let all: Vec<String> = self
                    .plugins()
                    .iter()
                    .filter(|p| !p["update"].is_null())
                    .filter_map(|p| Some(p["id"].as_str()?.to_string()))
                    .collect();
                all.iter()
                    .for_each(|id| self.manage(id, &["update", id], &mut out));
            }
            Do::CheckPlugins => self.manage("", &["check"], &mut out),
            Do::SwitchPlugin(id, on) => {
                if self.plugin_info(&id).is_some_and(|p| p["builtin"] == true) {
                    out.push(Effect::Set("plugins", Map::from_iter([(id, on.into())])));
                } else {
                    if let Some(f) = self.facts.get_mut("plugins") {
                        for p in std::sync::Arc::make_mut(f)["list"]
                            .as_array_mut()
                            .into_iter()
                            .flatten()
                            .filter(|p| p["id"] == id.as_str())
                        {
                            p["enabled"] = on.into();
                        }
                    }
                    self.manage(&id, &[if on { "enable" } else { "disable" }, &id], &mut out);
                }
            }
            Do::PluginSet(id, key, v) => {
                if let Some(f) = self.facts.get_mut("plugins") {
                    std::sync::Arc::make_mut(f)["settings"][&id][&key] = v.clone();
                }
                out.push(Effect::PluginSet(id, key, v));
            }
            Do::PluginDone(about, answer) => {
                self.busy.remove(&about);
                if let Ok(said) = &answer {
                    let id = serde_json::from_str::<Value>(said)
                        .ok()
                        .and_then(|v| Some(v["id"].as_str()?.to_string()));
                    if let Some(id) = id.filter(|_| is_link(&about)) {
                        self.typed.remove("find.plugins");
                        return self.act(Do::Plugin(id), s);
                    }
                }
                if !about.is_empty() {
                    self.notes.insert(about, answer.map(|_| String::new()));
                }
            }
            Do::Sure(y) => self.sure = y,
            Do::KeepData => self.keep_data = !self.keep_data,
            Do::Uninstall(id) => {
                self.sure = false;
                let mut args = vec!["uninstall", id.as_str()];
                if self.keep_data {
                    args.push("--keep-data");
                }
                self.manage(&id.clone(), &args, &mut out);
            }
            Do::Copy(t) => out.push(Effect::Copy(t)),
            Do::Monitor(m) => self.monitor = m,
            Do::ChangeMonitor(key, v) => {
                let Some(m) = self.monitor("").cloned() else {
                    return out;
                };
                let (name, now) = (
                    m["name"].as_str().unwrap_or_default().to_string(),
                    setup(&m),
                );
                // NOTE: A second change before the first was kept still goes back to the beginning.
                let old = self
                    .pending
                    .take()
                    .filter(|p| p.0 == name)
                    .map_or(now.clone(), |p| p.1);
                let mut new = now;
                new[&key] = v;
                out.push(Effect::Monitor(monitor_lua(&name, &new)));
                self.pending = Some((name, old, new, 15));
                self.ticks += 1;
                out.push(Effect::In(1000, Do::MonitorTick(self.ticks)));
                out.push(Effect::In(700, Do::Fetch("monitors")));
            }
            Do::MonitorTick(n) => {
                if let Some(p) = self.pending.as_mut().filter(|_| n == self.ticks) {
                    p.3 -= 1;
                    if p.3 == 0 {
                        return self.act(Do::RevertMonitor, s);
                    }
                    out.push(Effect::In(1000, Do::MonitorTick(n)));
                }
            }
            Do::KeepMonitor => {
                out.extend(self.pending.take().map(|p| Effect::KeepMonitor(p.0, p.2)))
            }
            Do::RevertMonitor => {
                if let Some(p) = self.pending.take() {
                    out.push(Effect::Monitor(monitor_lua(&p.0, &p.1)));
                    out.push(Effect::In(700, Do::Fetch("monitors")));
                }
            }
            Do::Probe => out.push(Effect::Probe),
            Do::Folders(all) => {
                out.push(Effect::Set(
                    "wallpaper",
                    Map::from_iter([("folders".into(), all.into())]),
                ));
                out.push(Effect::Wallpapers);
            }
            Do::Source(from) => {
                let all = match from {
                    "wall" => json!({ "preset": "", "source": "", "fromWallpaper": true }),
                    "custom" => {
                        let own = self
                            .facts
                            .get("scheme")
                            .and_then(|f| f["source"].as_str())
                            .unwrap_or("#1e88e5");
                        json!({ "preset": "", "source": if s.colors.source.is_empty() { own } else { &s.colors.source } })
                    }
                    _ => {
                        json!({ "preset": if s.colors.preset.is_empty() { "catppuccin-mocha" } else { &s.colors.preset }, "accent": "" })
                    }
                };
                self.typed.remove("colors.source");
                out.extend(all.as_object().map(|a| Effect::Set("colors", a.clone())));
            }
            Do::UseScheme(i) => {
                let known = crate::wallpaper::colours::snapshot(&s.colors);
                if let Some(all) = s.colors.saved.get(i).and_then(Value::as_object) {
                    out.push(Effect::Set(
                        "colors",
                        all.iter()
                            .filter(|(k, _)| known.contains_key(*k))
                            .map(|(k, v)| (k.clone(), v.clone()))
                            .collect(),
                    ));
                }
            }
            Do::CursorSoon(n) => {
                if n == self.arms {
                    return self.act(Do::ApplyTheme, s);
                }
            }
            Do::Disarm(n) => self.armed &= n != self.arms,
        }
        out
    }

    pub fn key(&self, k: &Key) -> Option<Do> {
        let at = self.tab() as i32;
        let tab = |by: i32| Do::Tab((at + by).clamp(0, TABS.len() as i32 - 1) as usize);
        Some(match k.sym {
            Sym::Escape => Do::Back,
            Sym::slash => Do::Search(String::new()),
            Sym::f if k.ctrl => Do::Search(String::new()),
            Sym::Up => tab(-1),
            Sym::Down => tab(1),
            _ if !self.joining.is_empty() => return None,
            _ if !k.ctrl && !k.alt => {
                let t = k
                    .text
                    .as_deref()
                    .filter(|t| !t.is_empty() && t.chars().all(char::is_alphanumeric))?;
                Do::Search(if self.searching {
                    self.query.clone() + t
                } else {
                    t.into()
                })
            }
            _ => return None,
        })
    }
    pub fn first(&self, k: &Key, s: &Shell) -> Option<Do> {
        if self.recording.is_some() {
            return Some(match k.sym {
                Sym::Escape if !(k.ctrl || k.shift || k.alt || k.logo) => {
                    Do::StopRecording(self.records)
                }
                Sym::BackSpace if !(k.ctrl || k.shift || k.alt || k.logo) => Do::Recorded(vec![]),
                _ => Do::Recorded(combo(k)?),
            });
        }
        if !self.searching {
            let enter = matches!(k.sym, Sym::Return | Sym::KP_Enter);
            return (enter
                && ["find.wifi", "find.plugins", "find.folder", "find.scheme", "find.btcode", "find.btname", "find.btdevice"]
                    .iter()
                    .any(|f| self.typed.contains_key(f)))
            .then_some(Do::Enter);
        }
        let hits = || self.hits(s);
        Some(match k.sym {
            Sym::Escape if !self.query.is_empty() => Do::Search(String::new()),
            Sym::Escape => Do::Stop,
            Sym::BackSpace if self.query.is_empty() => Do::Stop,
            Sym::Return | Sym::KP_Enter => hits()
                .into_iter()
                .nth(self.current)
                .map(|h| Do::Jump(h.page.key, h.title))?,
            Sym::Down | Sym::Tab => Do::At((self.current + 1) % hits().len().max(1)),
            Sym::Up | Sym::ISO_Left_Tab => {
                Do::At((self.current + hits().len().max(1) - 1) % hits().len().max(1))
            }
            _ => return None,
        })
    }
}

fn setup(m: &Value) -> Value {
    let n = |k: &str| m[k].as_f64().unwrap_or(0.0);
    json!({
        "mode": format!("{}x{}@{:.2}", n("width"), n("height"), n("refreshRate")),
        "position": format!("{}x{}", n("x"), n("y")),
        "scale": m["scale"],
        "transform": m["transform"],
        "vrr": (m["vrr"] == true) as u8,
    })
}
fn monitor_lua(output: &str, s: &Value) -> String {
    let word = |k: &str| s[k].as_str().unwrap_or("auto").replace(['"', '\\'], "");
    let n = |k: &str| s[k].as_f64().unwrap_or(0.0);
    let output = output.replace(['"', '\\'], "");
    format!(
        "hl.monitor({{ output = \"{output}\", mode = \"{}\", position = \"{}\", scale = {:.4}, transform = {}, vrr = {} }})",
        word("mode"),
        word("position"),
        n("scale").max(0.25),
        n("transform"),
        n("vrr")
    )
}

fn combo(k: &Key) -> Option<Vec<String>> {
    let name = k.sym.name()?.trim_start_matches("XK_");
    if [
        "Shift",
        "Control",
        "Alt",
        "Super",
        "Meta",
        "ISO_Level",
        "Caps",
        "Num_Lock",
        "Hyper",
    ]
    .iter()
    .any(|m| name.starts_with(m))
    {
        return None;
    }
    let plain = match name {
        "exclam" => "1",
        "at" => "2",
        "numbersign" => "3",
        "dollar" => "4",
        "percent" => "5",
        "asciicircum" => "6",
        "ampersand" => "7",
        "asterisk" => "8",
        "parenleft" => "9",
        "parenright" => "0",
        "underscore" | "minus" => "Minus",
        "plus" | "equal" => "Equal",
        "less" | "comma" => "Comma",
        "greater" | "period" => "Period",
        "question" | "slash" => "Slash",
        "bar" | "backslash" => "Backslash",
        "braceleft" => "bracketleft",
        "braceright" => "bracketright",
        "colon" => "semicolon",
        "quotedbl" => "apostrophe",
        "asciitilde" => "grave",
        "ISO_Left_Tab" | "Tab" => "TAB",
        "space" => "Space",
        "KP_Enter" => "Return",
        "Prior" => "Page_Up",
        "Next" => "Page_Down",
        n => n,
    };
    let key = if plain.len() == 1 {
        plain.to_uppercase()
    } else {
        plain.to_string()
    };
    let mods = [
        (k.logo, "SUPER"),
        (k.ctrl, "CTRL"),
        (k.shift, "SHIFT"),
        (k.alt, "ALT"),
    ];
    Some(
        mods.iter()
            .filter(|m| m.0)
            .map(|m| m.1.to_string())
            .chain([key])
            .collect(),
    )
}
fn same_keys(a: &str, b: &str) -> bool {
    let sorted = |k: &str| {
        let mut all: Vec<String> = k
            .split('+')
            .map(|p| p.trim().to_lowercase())
            .filter(|p| !p.is_empty())
            .collect();
        all.sort();
        all
    };
    sorted(a) == sorted(b)
}
fn is_link(t: &str) -> bool {
    ["https://", "http://", "ssh://", "git@", "/", "~/"]
        .iter()
        .any(|p| t.trim().starts_with(p) && t.trim().len() > p.len())
}

pub const OPTIONS: [(&str, &str); 21] = [
    ("rounding", "decoration:rounding"),
    ("roundingPower", "decoration:rounding_power"),
    ("activeOpacity", "decoration:active_opacity"),
    ("inactiveOpacity", "decoration:inactive_opacity"),
    ("dimInactive", "decoration:dim_inactive"),
    ("dimStrength", "decoration:dim_strength"),
    ("blur", "decoration:blur:enabled"),
    ("blurSize", "decoration:blur:size"),
    ("blurPasses", "decoration:blur:passes"),
    ("blurVibrancy", "decoration:blur:vibrancy"),
    ("blurBrightness", "decoration:blur:brightness"),
    ("blurContrast", "decoration:blur:contrast"),
    ("blurNoise", "decoration:blur:noise"),
    ("blurXray", "decoration:blur:xray"),
    ("blurPopups", "decoration:blur:popups"),
    ("shadow", "decoration:shadow:enabled"),
    ("shadowRange", "decoration:shadow:range"),
    ("shadowPower", "decoration:shadow:render_power"),
    ("gapsIn", "general:gaps_in"),
    ("gapsOut", "general:gaps_out"),
    ("border", "general:border_size"),
];
pub fn own(key: &str, answer: &Value) -> Option<Value> {
    let first = |v: &Value| v.as_str()?.split_whitespace().next()?.parse::<f64>().ok();
    let v = ["int", "float", "bool"].iter().find_map(|k| {
        answer[*k]
            .as_f64()
            .or(answer[*k].as_bool().map(|b| b as u8 as f64))
    });
    let v = v
        .or_else(|| first(&answer["css"]))
        .or_else(|| first(&answer["custom"]))?;
    let like = serde_json::to_value(najm_core::config::Look::default()).ok()?;
    Some(match &like[key] {
        Value::Bool(_) => json!(v != 0.0),
        Value::Number(n) if n.is_i64() || n.is_u64() => json!(v.round() as i64),
        _ => json!((v * 1000.0).round() / 1000.0),
    })
}

fn act(d: Do) -> Act {
    Act::Prefs(d)
}

#[cfg(test)]
mod tests {
    use super::pages::Kind;
    use super::*;

    #[test]
    fn every_row_has_a_setting_behind_it() {
        let (p, s) = (
            Prefs {
                fine: true,
                ..Prefs::default()
            },
            Shell::new(&json!({})),
        );
        let all = serde_json::to_value(&*s.settings).unwrap();
        let known = |a: &Act| match a {
            Act::Prefs(Do::Set(section, key, _) | Do::Tune(section, key, _)) => {
                assert!(all[*section].get(*key).is_some(), "{section}.{key}")
            }
            _ => {}
        };
        for page in &PAGES {
            let groups = p.now(&s).page(page.key);
            assert!(
                !groups.is_empty() || page.key == "plugins",
                "{} is empty",
                page.key
            );
            for r in groups.iter().flat_map(|g| &g.rows) {
                match &r.kind {
                    Kind::Switch(_, a) => known(a),
                    Kind::Slide(s) => known(&(s.set)(s.from)),
                    Kind::Choose(all) | Kind::Chips(all) => all.iter().for_each(|c| known(&c.act)),
                    _ => {}
                }
            }
        }
        assert!(PAGES.iter().all(|p| TABS.iter().any(|t| t.key == p.tab)));
    }

    #[test]
    fn finds_rows_and_goes_there() {
        let (mut p, shell) = (Prefs::default(), Shell::new(&json!({})));
        let s = Config::default();
        p.act(Do::Search("corner smooth".into()), &s);
        let h = p.hits(&shell);
        assert_eq!(
            (h[0].title.as_str(), h[0].page.key),
            ("Corner smoothness", "windows")
        );
        p.act(Do::Jump("windows", h[0].title.clone()), &s);
        assert_eq!(
            (p.page, p.hub, p.seek.as_deref(), p.searching),
            ("windows", false, Some("Corner smoothness"), false)
        );
        p.act(Do::Back, &s);
        assert!(p.hub);
    }

    #[test]
    fn a_field_keeps_what_is_typed_but_only_sets_what_makes_sense() {
        let (mut p, s) = (Prefs::default(), Config::default());
        assert!(p.act(Do::Type("night.from", "2".into()), &s).is_empty());
        assert_eq!(p.typed("night.from"), Some("2"));
        assert!(
            matches!(&p.act(Do::Type("night.from", "21:30".into()), &s)[..], [Effect::Tune("night", m)] if m["from"] == "21:30")
        );
        assert!(p.act(Do::Type("find.zone", "cai".into()), &s).is_empty());
        assert!(
            matches!(p.act(Do::Reset, &s)[..], [Effect::In(..)])
                && matches!(p.act(Do::Reset, &s)[..], [Effect::Reset])
        );
    }

    #[test]
    fn records_keys_as_hyprland_spells_them() {
        let k = |sym, shift| Key {
            sym,
            text: None,
            ctrl: false,
            shift,
            alt: false,
            logo: true,
        };
        assert_eq!(combo(&k(Sym::s, false)).unwrap(), ["SUPER", "S"]);
        assert_eq!(
            combo(&k(Sym::exclam, true)).unwrap(),
            ["SUPER", "SHIFT", "1"]
        );
        assert_eq!(
            combo(&k(Sym::ISO_Left_Tab, true)).unwrap(),
            ["SUPER", "SHIFT", "TAB"]
        );
        assert!(combo(&k(Sym::Super_L, false)).is_none());
        assert!(same_keys("SHIFT + SUPER + s", "SUPER + SHIFT + S"));
        let (mut p, s) = (Prefs::default(), Config::default());
        p.act(
            Do::Fact(
                "binds",
                json!({ "binds": [{ "id": "a", "keys": ["SUPER + A"] }] }).into(),
            ),
            &s,
        );
        p.act(Do::Record("a".into(), 1), &s);
        let out = p.act(Do::Recorded(vec!["SUPER".into(), "B".into()]), &s);
        assert!(
            matches!(&out[..], [Effect::Listen(false), Effect::Cli(c, "binds")] if c[2..] == ["a", "SUPER + A", "SUPER + B"])
        );
    }

    #[test]
    fn a_chosen_app_shows_at_once() {
        let (mut p, s) = (Prefs::default(), Config::default());
        p.act(
            Do::Fact(
                "apps",
                json!({ "roles": [{ "key": "browser", "current": "a" }] }).into(),
            ),
            &s,
        );
        assert!(matches!(
            p.act(Do::UseApp("browser".into(), "b".into()), &s)[..],
            [Effect::UseApp(..)]
        ));
        assert_eq!(p.facts["apps"]["roles"][0]["current"], "b");
    }

    #[test]
    fn a_screen_goes_back_unless_it_is_kept() {
        let (mut p, s) = (Prefs::default(), Config::default());
        p.act(Do::Fact("monitors", json!([{ "name": "DP-1", "focused": true, "width": 1920, "height": 1080, "refreshRate": 60.0, "x": 0, "y": 0, "scale": 1.0, "transform": 0 }]).into()), &s);
        let out = p.act(Do::ChangeMonitor("scale".into(), json!(1.5)), &s);
        assert!(
            matches!(&out[0], Effect::Monitor(l) if l == "hl.monitor({ output = \"DP-1\", mode = \"1920x1080@60.00\", position = \"0x0\", scale = 1.5000, transform = 0, vrr = 0 })")
        );
        let n = p.ticks;
        for _ in 0..14 {
            p.act(Do::MonitorTick(n), &s);
        }
        assert!(p.pending.is_some());
        assert!(
            matches!(&p.act(Do::MonitorTick(n), &s)[0], Effect::Monitor(l) if l.contains("scale = 1.0000"))
        );
        p.act(Do::ChangeMonitor("scale".into(), json!(2.0)), &s);
        assert!(
            matches!(&p.act(Do::KeepMonitor, &s)[..], [Effect::KeepMonitor(o, v)] if o == "DP-1" && v["scale"] == 2.0)
        );
    }

    #[test]
    fn the_first_change_takes_the_look_over_whole() {
        let (mut p, mut s) = (Prefs::default(), Config::default());
        s.look.managed = false;
        p.act(
            Do::Own(Map::from_iter([
                ("rounding".into(), json!(20)),
                ("border".into(), json!(3)),
            ])),
            &s,
        );
        let out = p.act(Do::Tune("look", "border", 2.0), &s);
        assert!(
            matches!(&out[..], [Effect::Tune("look", m)] if m["rounding"] == 20 && m["border"] == json!(2) && m["managed"] == true)
        );
        s.look.managed = true;
        let out = p.act(Do::Tune("look", "border", 2.5), &s);
        assert!(matches!(&out[..], [Effect::Tune("look", m)] if m.len() == 2));
        assert_eq!(
            p.change("look", "shellXray", json!(true), &Config::default())
                .len(),
            1
        );
    }

    #[test]
    fn understands_hyprlands_answers() {
        assert_eq!(own("rounding", &json!({ "int": 12 })), Some(json!(12)));
        assert_eq!(own("blur", &json!({ "int": 1 })), Some(json!(true)));
        assert_eq!(
            own("gapsOut", &json!({ "custom": "14 14 14 14" })),
            Some(json!(14))
        );
        assert_eq!(
            own("activeOpacity", &json!({ "float": 0.95 })),
            Some(json!(0.95))
        );
        assert_eq!(own("border", &json!({})), None);
    }
}
