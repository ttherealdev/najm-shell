use crate::act::Act;
use crate::capture::{self, Capture};
use crate::clip::{self, Clips};
use crate::emoji::{self, Picker as Emoji};
use crate::icons::Icons;
use crate::launcher::{self, Launcher, Mode};
use crate::lock::{self, Lock};
use crate::battery;
use crate::calculator::{self, Calculator};
use crate::gadgets::{self, Gadgets};
use crate::overview::{self, Overview};
use crate::monitor::{self, Monitor};
use crate::notifs::{self, Do, Effect, Notifs};
use crate::osd::{self, Osd, Say};
use crate::outside::{self, Outside};
use crate::player::{self, Music};
use crate::plugins::{self, Plugins};
use crate::prefs::{self, Prefs};
use crate::quick::{self, Page, Quick, calendar};
use crate::services::apps;
use crate::services::audio::{self, Audio, Target};
use crate::services::awake::{self, Awake};
use crate::services::capture as camera;
use crate::services::cava;
use crate::services::clip as clips;
use crate::services::screen::{self, Lamps, Warmth};
use crate::services::stored::{self, LayoutNames};
use crate::services::weather::{self, Weather};
use crate::services::{
    self, Helper, News, cli, emoji as emojis, gifs, guard, hypr, hypr::Desk, links, links::Links,
    search, system, tablet, walls,
};
use crate::services::{logind, lyrics, media, pam};
use crate::theme::{Metrics, Palette};
use crate::wallpaper::{self, Walls, picker, strip};
use crate::winmenu::{self, WinMenu};
use crate::{
    bar,
    bar::tray::{self, Tray},
    frame,
};
use jiff::Zoned;
use najm_core::config::{Config, Record};
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, Ui};
use najm_ui::input::{Key, Sym};
use najm_ui::window::{Anchor, App, Cx, Keyboard, Kind, Layer, Output, Touch, Window};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

pub type Shape = najm_ui::shapes::Kind;

pub struct Shell {
    pub settings: Arc<Config>,
    pub palette: Arc<Palette>,
    pub desk: Arc<Desk>,
    pub audio: Arc<Audio>,
    pub links: Arc<Links>,
    pub lamps: Lamps,
    pub weather: Option<Arc<Weather>>,
    pub weather_busy: bool,
    weather_stale: bool,
    pub now: Zoned,
    pub focus_shape: Shape,
    pub notifs: Notifs,
    pub quick: Quick,
    pub launcher: Launcher,
    pub walls: Walls,
    pub lock: Lock,
    pub user: String,
    pub music: Music,
    // NOTE: Whether it was asked for, what does it, and what it was told last.
    eq: (bool, Option<services::Helper>, player::eq::Curve),
    cava: Option<Helper>,
    pub osd: Osd,
    pub tray: Tray,
    pub winmenu: WinMenu,
    pub clips: Clips,
    pub emoji: Emoji,
    pub monitor: Monitor,
    pub calculator: Calculator,
    pub gadgets: Gadgets,
    ear: Option<(services::gadgets::Ear, std::path::PathBuf)>,
    battery: battery::Watch,
    pub capture: Capture,
    pub overview: Overview,
    ticks: (u32, bool),
    before: Option<Arc<Config>>,
    peek: Option<najm_ui::peek::Peek>,
    outside: Outside,
    pad: Option<najm_core::config::Tablet>,
    pub plugins: Plugins,
    scans: bool,
    pub prefs: Prefs,
    tuned: Map<String, Value>,
    tunes: u32,
    replay: Option<(Helper, Record, String)>,
    known: bool,
    devices: Option<(Helper, Vec<&'static str>)>,
    system: Option<(Helper, u32)>,
    keeper: Option<(Helper, u32)>,
    pub icons: Icons,
    pub layout_names: Arc<LayoutNames>,
    pub pairing: HashMap<String, bool>,
    pub blue_trouble: Option<(String, String)>,
    pub question: Option<links::Question>,
    looks: (u32, bool),
    // NOTE: What was asked for and has not happened yet. The switches show it at once.
    wifi_turns: Option<bool>,
    blue_turns: Option<bool>,
    turns: u32,
    pub game_mode: bool,
    pub night_force: Option<bool>,
    was_night: bool,
    glow: (u32, f32),
    pub tablet_busy: bool,
    pub tablet_error: String,
    awake: Option<Awake>,
    asked: Option<i64>,
    brightness_turn: u32,
    pub screen: String,
    news: Option<News>,
}

pub struct Look<'a> {
    pub s: &'a Shell,
    pub c: Palette,
    pub m: Metrics,
}

impl Shell {
    pub fn new(settings: &Value) -> Self {
        Self {
            settings: Arc::new(Config::from_value(settings)),
            palette: Arc::new(services::files::palette()),
            desk: Arc::default(),
            audio: Arc::default(),
            links: Arc::default(),
            lamps: Lamps::default(),
            weather: None,
            weather_busy: false,
            weather_stale: false,
            now: Zoned::now(),
            focus_shape: Shape::Cookie9Sided,
            notifs: Notifs::default(),
            quick: Quick::default(),
            launcher: Launcher::default(),
            lock: Lock::default(),
            user: pam::user(),
            music: Music::default(),
            eq: (false, None, [0.0; player::eq::BANDS]),
            cava: None,
            osd: Osd::default(),
            tray: Tray::default(),
            winmenu: WinMenu::default(),
            clips: Clips::default(),
            emoji: Emoji::default(),
            monitor: Monitor::default(),
            calculator: Calculator::default(),
            gadgets: Gadgets::default(),
            ear: None,
            battery: battery::Watch::default(),
            capture: Capture::default(),
            overview: Overview::default(),
            ticks: (0, false),
            before: None,
            peek: None,
            outside: Outside::default(),
            pad: None,
            plugins: Plugins::default(),
            scans: false,
            prefs: Prefs::default(),
            tuned: Map::new(),
            tunes: 0,
            replay: None,
            known: false,
            devices: None,
            system: None,
            keeper: None,
            walls: Walls::new(services::files::scheme_tag()),
            icons: Icons::new(),
            layout_names: Arc::default(),
            pairing: HashMap::new(),
            blue_trouble: None,
            question: None,
            looks: (0, false),
            wifi_turns: None,
            blue_turns: None,
            turns: 0,
            game_mode: stored::game_mode(),
            night_force: None,
            was_night: false,
            glow: (6500, 1.0),
            tablet_busy: false,
            tablet_error: String::new(),
            awake: None,
            asked: None,
            brightness_turn: 0,
            screen: String::new(),
            news: None,
        }
    }

    fn holding(&self) -> bool {
        self.notifs.sheet.open
            || self.notifs.replying().is_some()
            || self.quick.pinned()
            || self.launcher.engaged()
            || self.winmenu.shown
            || self.tray.is_open()
            || self.clips.open
            || self.emoji.open
    }
    fn typing(&self) -> bool {
        self.notifs.sheet.open
            || self.notifs.replying().is_some()
            || matches!(self.quick.shown(), Some(Page::Calendar | Page::Walls))
            || self.launcher.shown() && !self.launcher.by_itself()
            || self.music.eq.naming.is_some()
            || self.clips.open
            || self.emoji.open
    }
    fn close_all(&mut self, cx: &mut Cx<Self>) {
        if let Some(k) = self.notifs.replying() {
            return self.notif(Do::StopReply(k), cx);
        }
        self.notif(Do::Close, cx);
        self.quick(quick::Do::Close, cx);
        self.launcher(launcher::Do::Close, cx);
        self.clips.act(clip::Do::Close);
        self.emoji.open = false;
        self.tray.act(tray::Do::Close);
        self.winmenu.act(winmenu::Do::Close, 0, 0);
    }
    fn here(&self, output: &str, all: &[Output]) -> bool {
        let known = |n: &str| all.iter().any(|o| o.name == n) || all.is_empty();
        let focused = self
            .desk
            .outputs
            .iter()
            .find(|o| o.focused)
            .map_or("", |o| o.name.as_str());
        let at = if known(&self.screen) && !self.screen.is_empty() {
            &self.screen
        } else {
            focused
        };
        at == output || at.is_empty()
    }

    fn notif(&mut self, what: Do, cx: &mut Cx<Self>) {
        let Some(news) = self.news.clone() else {
            return;
        };
        let was = self.holding();
        let open = self.notifs.sheet.open;
        for e in self
            .notifs
            .act(what, &self.settings.notifs, &self.icons, &news)
        {
            match e {
                Effect::Set(key, v) => self.set("notifs", key, v),
                Effect::In(ms, then) => cx.after(Duration::from_millis(ms), Act::Notif(then)),
            }
        }
        if self.notifs.sheet.open && !open {
            self.quick(quick::Do::Close, cx);
            self.launcher(launcher::Do::Close, cx);
            self.clip(clip::Do::Close, cx);
            self.picker(emoji::Do::Close, cx);
        }
        self.held(was);
    }
    fn quick(&mut self, what: quick::Do, cx: &mut Cx<Self>) {
        let (was, shown) = (self.holding(), self.quick.shown());
        for e in self.quick.act(what, &self.settings.bar) {
            match e {
                quick::Effect::In(ms, then) => {
                    cx.after(Duration::from_millis(ms), Act::Quick(then))
                }
                quick::Effect::Act(a) => self.act(a, cx),
            }
        }
        if self.music.shown() && self.quick.shown().is_some_and(Page::under_clock) {
            self.act(Act::Player(player::Do::Close), cx);
        }
        if shown.is_none() && self.quick.shown().is_some() {
            self.notif(Do::Close, cx);
            self.clip(clip::Do::Close, cx);
            self.picker(emoji::Do::Close, cx);
        }
        self.held(was);
    }
    fn launcher(&mut self, what: launcher::Do, cx: &mut Cx<Self>) {
        let (was, shown) = (self.holding(), self.launcher.shown());
        let night = self.night_label();
        for e in self.launcher.act(what, &self.settings, &night) {
            let Some(news) = self.news.clone() else {
                continue;
            };
            match e {
                launcher::Effect::In(ms, then) => {
                    cx.after(Duration::from_millis(ms), Act::Launcher(then))
                }
                launcher::Effect::Refresh => apps::refresh(news),
                launcher::Effect::Find(q) => search::files(q, news),
                launcher::Effect::LoadEmojis => emojis::load(news),
                launcher::Effect::LoadPresets => walls::presets(news),
                launcher::Effect::Run(r) => self.run(r, cx),
            }
        }
        if !shown && self.launcher.shown() {
            self.notif(Do::Close, cx);
            self.clip(clip::Do::Close, cx);
            self.picker(emoji::Do::Close, cx);
            self.quick(quick::Do::Close, cx);
        }
        self.held(was);
        match self.launcher.mode() {
            Mode::Walls if self.launcher.shown() => self.show_walls(cx),
            Mode::Clips if self.launcher.shown() => {
                self.launcher(launcher::Do::Close, cx);
                self.clip(clip::Do::Open, cx);
            }
            _ => {}
        }
    }
    fn prefs(&mut self, what: prefs::Do, cx: &mut Cx<Self>) {
        for e in self.prefs.act(what, &self.settings) {
            use prefs::Effect;
            match e {
                Effect::Set(section, all) => {
                    self.keep_tuned();
                    self.set_all(section, all);
                }
                Effect::Tune(section, all) => {
                    let mut now = serde_json::to_value(&*self.settings).unwrap_or(Value::Null);
                    let later = self
                        .tuned
                        .entry(section)
                        .or_insert_with(|| Value::Object(Map::new()));
                    for (k, v) in all {
                        now[section][&k] = v.clone();
                        later[&k] = v;
                    }
                    // NOTE: Seen at once, kept a moment later. What it was before is what `adopt` compares with.
                    let was = std::mem::replace(&mut self.settings, Arc::new(Config::from_value(&now)));
                    self.before.get_or_insert(was);
                    self.renew();
                    self.tunes += 1;
                    cx.after(Duration::from_millis(250), Act::KeepTuned(self.tunes));
                }
                Effect::Monitor(lua) => hypr::configure(lua, String::new()),
                Effect::KeepMonitor(output, how) => services::facts::keep_monitor(&output, how),
                Effect::Probe => {
                    if let Some(n) = self.news.clone() {
                        screen::search(n);
                    }
                }
                Effect::Wallpapers => self.wall(wallpaper::Do::Again, cx),
                Effect::AskOwn => {
                    if let Some(n) = self.news.clone() {
                        hypr::own_look(n);
                    }
                    if self.walls.list.is_empty() {
                        self.wall(wallpaper::Do::Strip(strip::Do::Find(String::new())), cx);
                    }
                }
                Effect::Reload => hypr::reload(),
                Effect::Zones => {
                    if let Some(n) = self.news.clone() {
                        services::zones::ask(n);
                    }
                }
                Effect::Zone(z) => {
                    if let Some(n) = self.news.clone() {
                        services::zones::set(z, n);
                    }
                }
                Effect::Layouts => self.act(Act::LoadLayouts, cx),
                Effect::Run(c) => {
                    services::launch(&c.iter().map(String::as_str).collect::<Vec<_>>())
                }
                Effect::Shoot(capture::Do::Now(_)) => {
                    let on = self.focused_output();
                    cx.after(
                        Duration::from_millis(500),
                        Act::Capture(capture::Do::Now(on)),
                    );
                }
                Effect::Shoot(d) => cx.after(Duration::from_millis(500), Act::Capture(d)),
                Effect::ClearNotifs => {
                    self.notif(Do::Clear, cx);
                    self.notif(Do::Clear, cx);
                }
                Effect::Copy(t) => najm_ui::window::copy(t),
                Effect::Fetch(what) => {
                    let with = serde_json::to_string(&self.settings.rgb).unwrap_or_default();
                    if let Some(n) = self.news.clone() {
                        services::facts::ask(what, with, n);
                    }
                }
                Effect::Program(c, secret, then, about) => {
                    if let Some(n) = self.news.clone() {
                        services::facts::run(c, secret, then, about, n);
                    }
                }
                Effect::Listen(on) => {
                    let map = if on { "najm_rec" } else { "reset" };
                    hypr::tell(
                        &format!("hl.dsp.submap(\"{map}\")"),
                        &format!("submap {map}"),
                    );
                }
                Effect::Plugin(args, about) => {
                    if let Some(n) = self.news.clone() {
                        services::facts::plugin(args, about, n);
                    }
                }
                Effect::PluginSet(id, key, v) => services::plugins::keep(id, key, v),
                Effect::Link(d) => self.act(Act::Link(d), cx),
                Effect::Cli(args, then) => {
                    if let Some(n) = self.news.clone() {
                        services::facts::after(args, then, n);
                    }
                }
                Effect::UseApp(role, id) => {
                    if let Some(n) = self.news.clone() {
                        services::facts::use_app(
                            role,
                            id,
                            self.settings.apps.terminal_cmd.clone(),
                            n,
                        );
                    }
                }
                Effect::In(ms, then) => cx.after(Duration::from_millis(ms), Act::Prefs(then)),
                Effect::Reset => {
                    self.tuned.clear();
                    if let Value::Object(all) = najm_core::config::defaults() {
                        for (section, v) in all {
                            if let Value::Object(v) = v {
                                self.set_all(&section, v);
                            }
                        }
                    }
                }
            }
        }
    }
    fn keep_tuned(&mut self) {
        for (section, all) in std::mem::take(&mut self.tuned) {
            if let Value::Object(all) = all {
                self.set_all(&section, all);
            }
        }
    }
    fn plugin(&mut self, what: plugins::Do, cx: &mut Cx<Self>) {
        let effects = self.plugins.act(what);
        self.plugin_effects(effects, cx);
    }
    fn plugin_effects(&mut self, effects: Vec<plugins::Effect>, cx: &mut Cx<Self>) {
        use plugins::Effect;
        use services::plugins as programs;
        for e in effects {
            let Some(news) = self.news.clone() else {
                return;
            };
            match e {
                Effect::List => programs::list(news),
                Effect::In(ms, then) => cx.after(Duration::from_millis(ms), Act::Plugin(then)),
                Effect::Start(p, run) => {
                    let line = programs::Line::open(&p, run, news);
                    let more = self.plugins.started(&p.id, line, programs::colours());
                    self.plugin_effects(more, cx);
                }
                Effect::Set(id, key, value) => programs::keep(id, key, value),
                Effect::Notify(who, title, body) => {
                    services::launch(&["notify-send", "-a", &who, "--", &title, &body])
                }
                Effect::OpenPage => self.quick(quick::Do::Press(Page::Plugin), cx),
                Effect::Commands => {
                    let night = self.night_label();
                    self.launcher
                        .set_extra(self.plugins.commands(), &self.settings, &night);
                }
            }
        }
    }
    pub fn wifi_on(&self) -> bool {
        self.wifi_turns.unwrap_or(self.links.wifi.on)
    }
    pub fn wifi_turns(&self) -> bool {
        self.wifi_turns.is_some()
    }
    pub fn blue_turns(&self) -> bool {
        self.blue_turns.is_some()
    }
    pub fn blue_on(&self) -> bool {
        self.blue_turns.unwrap_or(self.links.bluetooth.on)
    }
    pub fn wifi_words(&self) -> String {
        let w = &self.links.wifi;
        match (&w.network, self.wifi_turns) {
            _ if !w.there => "No Wi-Fi card".into(),
            (_, Some(on)) => if on { "Turning on…" } else { "Turning off…" }.into(),
            _ if !w.on => "Off".into(),
            (Some(n), _) => format!("{}  ·  signal {}%", n.name, n.strength),
            (None, _) if w.around.is_empty() => "Looking for networks…".into(),
            (None, _) => format!("Not connected  ·  {} nearby", w.around.len()),
        }
    }
    pub fn blue_words(&self) -> String {
        let b = &self.links.bluetooth;
        let used: Vec<String> = b.used().map(|d| d.battery.map_or(d.name.clone(), |n| format!("{} {n}%", d.name))).collect();
        match (self.blue_turns, b.devices.len()) {
            _ if !b.there => "No adapter, or the bluetooth service isn't running".into(),
            (Some(on), _) => if on { "Turning on…" } else { "Turning off…" }.into(),
            _ if self.blue_trouble.as_ref().is_some_and(|t| t.0.is_empty()) => self.blue_trouble.as_ref().map(|t| t.1.clone()).unwrap_or_default(),
            _ if b.turning => "Between on and off. If it stays like this, restart the computer".into(),
            _ if !b.on => "Off".into(),
            _ if !used.is_empty() => used.join("  ·  "),
            (_, 0) => "No devices yet".into(),
            (_, 1) => "1 paired device".into(),
            (_, n) => format!("{n} paired devices"),
        }
    }
    fn overview(&mut self, what: overview::Do, cx: &mut Cx<Self>) {
        if matches!(what, overview::Do::Toggle) && !self.overview.asked() {
            if self.lock.locked || self.capture.open {
                return;
            }
            self.act(Act::Away, cx);
        }
        let output = self.focused_output();
        let size = self.desk.output(&output).map_or((1920.0, 1080.0), |o| (o.area.2 as f32, o.area.3 as f32));
        for e in self.overview.act(what, size) {
            use overview::{Again, Effect};
            let Some(news) = self.news.clone() else {
                continue;
            };
            match e {
                Effect::Ask => {
                    std::thread::spawn(move || match hypr::spaces() {
                        Ok((all, focused)) => news.send(Act::Overview(overview::Do::Spaces(all.into(), focused))),
                        Err(e) => {
                            eprintln!("najm: overview: {e:#}");
                            news.send(Act::Overview(overview::Do::Failed))
                        }
                    });
                }
                Effect::Watch(wants) => self.peek.get_or_insert_with(|| najm_ui::peek::Peek::start(move |w, p| news.send(Act::Overview(overview::Do::Shot(w, Arc::new(p)))))).want(wants),
                Effect::Rest => self.peek = None,
                Effect::In(ms, Again::Begin(n)) => cx.after(Duration::from_millis(ms), Act::Overview(overview::Do::Begin(n))),
                Effect::In(ms, Again::Ask(n)) => cx.after(Duration::from_millis(ms), Act::Overview(overview::Do::Again(n))),
                // NOTE: Letting go of the keyboard makes Hyprland go back to the window it had before. Only
                // after that it can be sent somewhere else.
                Effect::Workspace(id) => {
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(60));
                        hypr::focus(id);
                    });
                }
                Effect::Focus(w) => {
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(60));
                        hypr::focus_window(&w);
                    });
                }
                Effect::Quit(w) => hypr::close_window(&w),
                Effect::Send(w, to) => hypr::send_window(&w, &to),
                Effect::Swap(a, b) => hypr::swap_windows(&a, &b),
                Effect::Place(w, x, y) => hypr::place_window(&w, x, y),
                Effect::Wake(all, on) => hypr::draw_hidden(all, on),
            }
        }
        if let Some(p) = &self.peek {
            p.rest(self.overview.busy());
        }
    }
    fn capture(&mut self, what: capture::Do, cx: &mut Cx<Self>) {
        if matches!(what, capture::Do::Open(..)) {
            self.act(Act::Away, cx);
        }
        for e in self
            .capture
            .act(what, &self.settings.shot, self.settings.record.countdown)
        {
            use capture::Effect;
            let Some(news) = self.news.clone() else {
                continue;
            };
            match e {
                Effect::Prepare(still) => camera::prepare(still, self.settings.shot.cursor, news),
                Effect::Mode(m) => self.set("shot", "mode", m.into()),
                Effect::In(ms, then) => cx.after(Duration::from_millis(ms), Act::Capture(then)),
                Effect::Shoot(output, part, frozen) => {
                    camera::shoot(self.settings.shot.clone(), output, part, frozen)
                }
                Effect::Record(target) => {
                    camera::record(self.settings.record.clone(), target, news)
                }
                Effect::Signal(pid, pause) => camera::signal(pid, pause),
            }
        }
    }
    pub fn replays(&self) -> bool {
        self.replay.is_some()
    }
    fn picker(&mut self, what: emoji::Do, cx: &mut Cx<Self>) {
        if !self.settings.plugins.emoji && matches!(what, emoji::Do::Open(_) | emoji::Do::Toggle) {
            return;
        }
        let (was, open) = (self.holding(), self.emoji.open);
        if !open {
            let recent = self
                .settings
                .emoji
                .recent
                .iter()
                .filter_map(|r| Some(r.as_str()?.to_string()))
                .collect();
            self.emoji.used_lately(recent);
        }
        for e in self.emoji.act(what, &self.settings.emoji) {
            use emoji::Effect;
            let Some(news) = self.news.clone() else {
                continue;
            };
            match e {
                Effect::In(ms, then) => cx.after(Duration::from_millis(ms), Act::Emoji(then)),
                Effect::LoadEmojis => emojis::load(news),
                Effect::Copy(t) => najm_ui::window::copy(t),
                Effect::Recent(sign) => self.used_emoji(sign),
                Effect::Skin(n) => self.set("emoji", "skin", n.into()),
                Effect::Paste => services::launch(&[
                    "sh",
                    "-c",
                    "sleep 0.22; exec ydotool key 29:1 47:1 47:0 29:0",
                ]),
                Effect::Search(q, from, turn) => {
                    gifs::search(self.settings.emoji.clone(), q, from, turn, news)
                }
                Effect::Thumbs(all) => gifs::thumbs(all, news),
                Effect::Make(g, how) => gifs::make(g, how, news),
                Effect::Link(to) if to.starts_with("https://") => {
                    services::launch(&["xdg-open", to])
                }
                Effect::Link(page) => self.act(Act::OpenPage(page), cx),
            }
        }
        if self.emoji.open && !open {
            self.notif(Do::Close, cx);
            self.quick(quick::Do::Close, cx);
            self.launcher(launcher::Do::Close, cx);
            self.clip(clip::Do::Close, cx);
        }
        self.held(was);
    }
    fn used_emoji(&mut self, sign: String) {
        let mut recent = self.settings.emoji.recent.clone();
        recent.retain(|r| *r != sign);
        recent.insert(0, sign.into());
        recent.truncate(36);
        self.set("emoji", "recent", recent.into());
    }
    fn gadget(&mut self, what: gadgets::Do, cx: &mut Cx<Self>) {
        for e in self.gadgets.act(what, &self.links) {
            let Some(news) = self.news.clone() else { continue };
            match e {
                gadgets::Effect::List => services::gadgets::list(news),
                gadgets::Effect::Run(what, port) => services::gadgets::run(what, port, news),
                gadgets::Effect::Again(ms, n) => cx.after(Duration::from_millis(ms), Act::Gadgets(gadgets::Do::Again(n))),
                gadgets::Effect::Launcher(true) => {
                    let quiet = !self.settings.devices.window || self.lock.locked || self.holding() || self.game_mode;
                    if !quiet && self.settings.launcher.device != "off" {
                        self.launcher(launcher::Do::Glance, cx);
                    }
                }
                gadgets::Effect::Launcher(false) => self.launcher(launcher::Do::Pin, cx),
                gadgets::Effect::Close => self.launcher(launcher::Do::Close, cx),
            }
        }
    }
    fn clip(&mut self, what: clip::Do, cx: &mut Cx<Self>) {
        let (was, open) = (self.holding(), self.clips.open);
        for e in self.clips.act(what) {
            let Some(news) = self.news.clone() else {
                continue;
            };
            match e {
                clip::Effect::List => clips::list(self.settings.clip.max, news),
                clip::Effect::Whole(id) => clips::whole(id, news),
                clip::Effect::Change(args) => clips::change(args, news),
                clip::Effect::Run(c) => {
                    services::launch(&c.iter().map(String::as_str).collect::<Vec<_>>())
                }
            }
        }
        if self.clips.open && !open {
            self.notif(Do::Close, cx);
            self.quick(quick::Do::Close, cx);
            self.launcher(launcher::Do::Close, cx);
            self.picker(emoji::Do::Close, cx);
        }
        self.held(was);
    }
    fn show_walls(&mut self, cx: &mut Cx<Self>) {
        let words = self.launcher.wall_words();
        let find = wallpaper::Do::Strip(strip::Do::Find(words.clone()));
        match self.settings.launcher.wall_style.as_str() {
            "gallery" => {
                self.launcher(launcher::Do::Close, cx);
                self.wall(wallpaper::Do::Picker(picker::Do::Open), cx);
            }
            "clock" => {
                self.launcher(launcher::Do::Close, cx);
                self.wall(find, cx);
                self.quick(quick::Do::Press(Page::Walls), cx);
            }
            _ if self.walls.strip.words != words
                || self.walls.strip.items.is_empty() && !self.walls.listing =>
            {
                self.wall(find, cx)
            }
            _ => {}
        }
    }
    fn run(&mut self, what: launcher::Run, cx: &mut Cx<Self>) {
        use launcher::Run;
        match what {
            Run::App(a) => {
                apps::start(&a, &self.settings.apps.terminal_cmd);
                cli::tell(&["db", "recent-add", &a.id]);
            }
            Run::Act(a) => self.act(a, cx),
            Run::Terminal => {
                if let Some(a) = self.launcher.terminal() {
                    apps::start(&a, "");
                }
            }
            Run::Query(_) => {}
            Run::Copy(text) => najm_ui::window::copy(text),
            Run::Emoji(sign, glyph) => {
                najm_ui::window::copy(glyph);
                self.used_emoji(sign);
            }
            Run::File(path) => services::launch(&["xdg-open", &path.to_string_lossy()]),
        }
    }
    fn night_label(&self) -> String {
        self.warmth().label(&self.settings.night, self.night_force)
    }

    pub fn layout_name(&self, l: &Value) -> String {
        let (code, variant) = (
            l["layout"].as_str().unwrap_or_default(),
            l["variant"].as_str().unwrap_or_default(),
        );
        let name = |k: &str| self.layout_names.get(k);
        match name(&format!("{code} {variant}")).filter(|_| !variant.is_empty()) {
            Some(n) => n.clone(),
            None if variant.is_empty() => name(code).cloned().unwrap_or_else(|| code.into()),
            None => format!("{} ({variant})", name(code).map_or(code, String::as_str)),
        }
    }
    pub fn focused_output(&self) -> String {
        self.desk
            .outputs
            .iter()
            .find(|o| o.focused)
            .map_or(String::new(), |o| o.name.clone())
    }
    pub fn warmth(&self) -> Warmth {
        let now = self.now.hour() as i32 * 60 + self.now.minute() as i32;
        let sun = self.weather.as_ref().and_then(|w| w.sun());
        screen::warmth(
            &self.settings.night,
            self.settings.plugins.night,
            self.night_force,
            sun,
            now,
        )
    }

    fn wall(&mut self, what: wallpaper::Do, cx: &mut Cx<Self>) {
        if matches!(
            what,
            wallpaper::Do::SchemeSoon(_) | wallpaper::Do::SchemeDone
        ) {
            self.walls.tag = services::files::scheme_tag();
        }
        let effects = self.walls.act(what, &self.settings, &self.now);
        self.wall_effects(effects, cx);
    }
    fn wall_effects(&mut self, effects: Vec<wallpaper::Effect>, cx: &mut Cx<Self>) {
        use wallpaper::Effect;
        let Some(news) = self.news.clone() else {
            return;
        };
        for e in effects {
            let news = news.clone();
            match e {
                Effect::In(ms, then) => cx.after(Duration::from_millis(ms), Act::Wall(then)),
                Effect::Set(section, values) => self.set_all(section, values),
                Effect::List => walls::list(self.settings.wallpaper.folders.clone(), news),
                Effect::Scheme(args) => walls::scheme(args, news),
                Effect::ThemeApps => walls::theme_apps(&self.settings.colors.apps_off),
                Effect::Remember(all) => {
                    let file = najm_core::paths::state().join("walls.json");
                    if let Err(e) = najm_core::files::write_json(&file, &all) {
                        eprintln!("najm: remembering the wallpaper's colours: {e:#}");
                    }
                }
                Effect::See(turn, files) => walls::see(turn, files, news),
                Effect::LookAt(path, args) => walls::accent(path, args, news),
                Effect::Chosen => {
                    self.launcher(launcher::Do::Close, cx);
                    self.quick(quick::Do::Close, cx);
                }
            }
        }
    }

    fn follow(&mut self, cx: &mut Cx<Self>) {
        let looking = self.launcher.shown() && self.launcher.mode() == Mode::Walls
            || self.quick.shown() == Some(Page::Walls);
        if !looking {
            self.walls.preview(None);
        }
        let effects = self.walls.follow(&self.settings, &self.now, self.game_mode);
        self.wall_effects(effects, cx);
        let mut w = self.warmth();
        if w.night != self.was_night {
            (self.was_night, self.night_force) = (w.night, None);
            w = self.warmth();
        }
        let outputs: Vec<String> = self.desk.outputs.iter().map(|o| o.name.clone()).collect();
        let glow = (
            w.kelvin,
            self.lamps
                .gamma(&self.settings.display, &outputs, &self.focused_output()),
        );
        if glow != self.glow {
            self.glow = glow;
            screen::colour(glow.0, glow.1);
        }
        if self.music.listens() != self.cava.is_some() {
            self.cava = if self.music.listens() {
                self.news.clone().and_then(cava::start)
            } else {
                None
            };
            if self.cava.is_none() {
                cx.after(Duration::ZERO, Act::Player(player::Do::Levels([].into())));
            }
        }
        let want = self.settings.plugins.eq && self.settings.eq.enabled;
        let curve = self.music.eq.now(&self.settings.eq);
        if want != self.eq.0 {
            self.eq = (want, if want { services::eq::start(&curve) } else { None }, curve);
        } else if want && curve != self.eq.2 {
            self.eq.2 = curve;
            services::eq::set(&curve);
        }
        let keep = self.settings.clip.enabled.then_some(self.settings.clip.max);
        let kept = self
            .keeper
            .as_mut()
            .and_then(|k| k.0.alive().then_some(k.1));
        if kept != keep {
            self.keeper = None;
            self.keeper = keep.and_then(|n| Some((clips::keep(n)?, n)));
        }
        if self.known && self.outside.follow(&self.settings, self.game_mode) {
            cx.after(Duration::from_millis(900), Act::LightsOut);
        }
        let on = self.focused_output();
        let film = (self.settings.record.replay && !self.game_mode && !on.is_empty())
            .then(|| self.settings.record.clone());
        let had = self
            .replay
            .as_mut()
            .and_then(|r| r.0.alive().then_some(&r.1));
        if had != film.as_ref() {
            self.replay = None;
            self.replay = film.and_then(|r| Some((camera::replay(&r, &on)?, r, on)));
        }
        let pad = self
            .desk
            .output(tablet::OUTPUT)
            .map(|_| self.settings.tablet.clone());
        if pad != self.pad {
            if let (Some(new), true) = (&pad, self.pad.is_some()) {
                tablet::apply(new, &self.desk);
            }
            self.pad = pad;
        }
        if self.prefs.sees_networks() != self.scans {
            self.scans = !self.scans;
            self.act(Act::Link(links::Do::Scan(self.scans)), cx);
        }
        if self.looks.1 && !self.prefs.sees_bluetooth() {
            self.act(Act::Link(links::Do::Look(false)), cx);
        }
        let looked = self.quick.shown() == Some(Page::Plugin);
        if looked != self.plugins.looked() {
            self.plugin(plugins::Do::Looked(looked), cx);
        }
        let d = &self.settings.devices;
        let quiet = [
            (!d.usb_removed, "--no-removed"),
            (!d.usb_inputs, "--no-inputs"),
        ];
        let how: Option<Vec<_>> = d
            .usb
            .then(|| quiet.iter().filter(|q| q.0).map(|q| q.1).collect());
        let had = self
            .devices
            .as_mut()
            .and_then(|d| d.0.alive().then(|| d.1.clone()));
        if had != how {
            self.devices = None;
            self.devices = how.and_then(|a| Some((services::gadgets::watch(&a, self.news.clone()?)?, a)));
        }
        let seconds = self.settings.region.seconds;
        if seconds != self.ticks.1 {
            self.ticks = (self.ticks.0 + 1, seconds);
            self.act(Act::Tick(self.ticks.0), cx);
        }
        let beside = self.launcher.shown() && self.settings.launcher.device != "off";
        self.gadget(gadgets::Do::Shown(beside), cx);
        let pad = self.gadgets.listens(&self.links);
        if pad.as_ref().map(|p| &p.0) != self.ear.as_ref().map(|e| &e.1) {
            self.ear = None;
            self.ear = pad.and_then(|(at, sony)| Some((services::gadgets::listen(&at, sony, self.news.clone()?)?, at)));
        }
        let every = match self.monitor.open {
            true => Some(1000),
            false => (self.settings.monitor.history && !self.links.on_battery).then_some(5000),
        };
        if self.system.as_ref().map(|s| s.1) != every {
            self.system = None;
            self.system = every.and_then(|ms| Some((system::watch(ms, self.news.clone()?)?, ms)));
        }
        if self.settings.idle.caffeine != self.awake.is_some() {
            self.awake = if self.settings.idle.caffeine {
                awake::hold()
            } else {
                None
            };
        }
    }
    fn ask_weather(&mut self, again: bool) {
        let Some(news) = self
            .news
            .clone()
            .filter(|_| self.settings.weather.enabled && !self.weather_busy)
        else {
            return;
        };
        let minute = self.now.timestamp().as_second() / 60;
        if again || self.asked.is_none_or(|m| minute - m >= 15) {
            (self.asked, self.weather_busy) = (Some(minute), true);
            weather::fetch(news, again);
        }
    }
    fn locking(&mut self, what: lock::Do, cx: &mut Cx<Self>) {
        let was = self.lock.shown();
        for e in self.lock.act(what, &self.settings.idle) {
            match e {
                lock::Effect::In(ms, then) => cx.after(Duration::from_millis(ms), Act::Lock(then)),
                lock::Effect::Check(password) => {
                    if let Some(news) = self.news.clone() {
                        pam::ask(password, news);
                    }
                }
                lock::Effect::ReadyToSleep => logind::ready_to_sleep(),
                lock::Effect::Screens(on) => hypr::screens(on),
                lock::Effect::Act(a) => self.act(a, cx),
            }
        }
        if self.lock.shown() && !was {
            self.close_all(cx);
            if self.walls.still().is_none() {
                self.wall(wallpaper::Do::Look, cx);
            }
        }
    }
    fn music(&mut self, effects: Vec<player::Effect>, cx: &mut Cx<Self>) {
        use player::Effect;
        for e in effects {
            let Some(news) = self.news.clone() else {
                return;
            };
            match e {
                Effect::In(ms, then) => cx.after(Duration::from_millis(ms), Act::Player(then)),
                Effect::Ask(p, what) => media::ask(&p, what),
                Effect::Volume(on, v) => self.volume(on, v, cx),
                Effect::Mute(on, yes) => self.act(Act::Mute(on, yes), cx),
                Effect::Picture(url) => media::picture(url, self.palette.dark(), news),
                Effect::Words(key, title, artist, browser, length) => {
                    lyrics::find(key, title, artist, browser, length, news)
                }
                Effect::Eq(all) => self.set_all("eq", all),
                Effect::Thock => services::eq::thock(),
            }
        }
    }
    fn say(&mut self, what: Say, cx: &mut Cx<Self>) {
        if self.launcher.shown()
            || self.lock.shown()
            || (self.clips.open || self.emoji.open) && self.settings.osd.position != "right"
        {
            return self.osd.blocked();
        }
        if let Some((ms, turn)) = self.osd.show(&self.settings.osd, what) {
            cx.after(Duration::from_millis(ms), Act::OsdHide(turn));
        }
    }
    fn hear(&mut self, new: Arc<Audio>, cx: &mut Cx<Self>) {
        let news = osd::heard(&self.audio, &new).filter(|_| self.settings.osd.volume);
        self.audio = new;
        if let Some(s) = news {
            self.say(s, cx);
        }
    }

    fn volume(&mut self, on: Target, v: f32, cx: &mut Cx<Self>) {
        let v = v.clamp(
            0.0,
            if on == Target::Speaker {
                self.settings.sound.max_volume as f32 / 100.0
            } else {
                1.0
            },
        );
        audio::set_volume(&self.audio, &on, v);
        let mut new = (*self.audio).clone();
        new.expect(&on, |l| (l.volume, l.muted) = (v, false));
        self.hear(new.into(), cx);
    }
    fn brightness(&mut self, v: f32, cx: &mut Cx<Self>) {
        let v = self.brighten(self.focused_output(), v, cx);
        if self.settings.osd.brightness {
            let icon = if v < 0.34 {
                "brightness_low"
            } else if v < 0.67 {
                "brightness_medium"
            } else {
                "brightness_high"
            };
            self.say(
                Say {
                    icon,
                    label: "Brightness".into(),
                    level: Some(v),
                    off: false,
                },
                cx,
            );
        }
    }
    fn brighten(&mut self, output: String, v: f32, cx: &mut Cx<Self>) -> f32 {
        let method = self.lamps.method(&self.settings.display, &output);
        let v = v.clamp(method.least(), 1.0);
        self.lamps.apply(method, &output, v);
        self.lamps.levels.insert(output, v);
        self.brightness_turn += 1;
        cx.after(
            Duration::from_millis(600),
            Act::KeepBrightness(self.brightness_turn),
        );
        v
    }
    fn held(&mut self, was: bool) {
        match (was, self.holding()) {
            (false, true) => self.screen = self.focused_output(),
            (true, false) => self.screen.clear(),
            _ => {}
        }
    }

    fn command(&mut self, words: &[String], cx: &mut Cx<Self>) -> String {
        let word = |i: usize| words.get(i).map_or("", String::as_str);
        match (word(0), word(1)) {
            ("notifs", "toggle") => self.notif(Do::Toggle, cx),
            ("notifs", "dnd") => self.act(Act::ToggleQuiet, cx),
            ("notifs", "count") => return self.notifs.unread().to_string(),
            ("lock", "lock") => self.locking(lock::Do::Lock, cx),
            ("lock", "sleep") => self.locking(lock::Do::Sleep, cx),
            ("lock", "preview") => self.locking(lock::Do::Preview(true), cx),
            ("lock", "closePreview") => self.locking(lock::Do::Preview(false), cx),
            ("lock", "status") => {
                return if self.lock.locked {
                    "locked"
                } else {
                    "unlocked"
                }
                .into();
            }
            ("media", "toggle") => self.act(Act::Player(player::Do::Toggle), cx),
            ("media", "lyrics") => self.act(Act::Player(player::Do::Words), cx),
            ("eq", _) if !self.settings.plugins.eq => return "error: the equalizer is switched off in Settings › Plugins".into(),
            ("eq", "toggle") => self.act(Act::Player(player::Do::Eq(player::eq::Do::Toggle)), cx),
            ("eq", what @ ("on" | "off")) => self.set("eq", "enabled", (what == "on").into()),
            ("eq", "preset") => {
                let name = word(2).to_string();
                let mine = player::eq::own(&self.settings.eq).iter().any(|p| p.0 == name);
                let key = if mine { format!("user:{name}") } else { name.to_lowercase() };
                if !mine && !player::eq::PRESETS.iter().any(|p| p.0 == key) {
                    return format!("error: there is no preset {name}");
                }
                self.act(Act::Player(player::Do::Eq(player::eq::Do::Use(key))), cx);
            }
            ("media", "playPause") => self.act(Act::Play(media::Do::Toggle), cx),
            ("media", "next") => self.act(Act::Play(media::Do::Next), cx),
            ("media", "previous") => self.act(Act::Play(media::Do::Previous), cx),
            ("media", "cyclePlayer") => self.act(Act::Player(player::Do::NextPlayer), cx),
            ("clip", "open") => self.clip(clip::Do::Open, cx),
            ("clip", "toggle") => self.clip(clip::Do::Toggle, cx),
            ("clip", "close") => self.clip(clip::Do::Close, cx),
            ("clip", "clear") => self.clip(clip::Do::Clear, cx),
            ("emoji", "open") => self.picker(emoji::Do::Open(emoji::Tab::Emoji), cx),
            ("emoji", "toggle") => self.picker(emoji::Do::Toggle, cx),
            ("emoji", "gif") => self.picker(emoji::Do::Open(emoji::Tab::Gifs), cx),
            ("emoji", "close") => self.picker(emoji::Do::Close, cx),
            ("devices", "show") => self.gadget(gadgets::Do::Show(word(2).into()), cx),
            ("overview", "toggle") => self.overview(overview::Do::Toggle, cx),
            ("overview", "open") if !self.overview.asked() => self.overview(overview::Do::Toggle, cx),
            ("overview", "open") => {}
            ("overview", "close") => self.overview(overview::Do::Close, cx),
            ("calculator", "open") => self.act(Act::Calculator(calculator::Do::Open), cx),
            ("calculator", "toggle") => self.act(Act::Calculator(calculator::Do::Toggle), cx),
            ("calculator", "close") => self.act(Act::Calculator(calculator::Do::Close), cx),
            ("monitor", "open") => self.act(Act::Monitor(monitor::Do::Open), cx),
            ("monitor", "toggle") => self.act(Act::Monitor(monitor::Do::Toggle), cx),
            ("monitor", "close") => self.act(Act::Monitor(monitor::Do::Close), cx),
            ("screenshot", "open") => self.capture(capture::Do::Open(None, false), cx),
            ("screenshot", "region") => self.capture(capture::Do::Open(Some("region"), false), cx),
            ("screenshot", "window") => self.capture(capture::Do::Open(Some("window"), false), cx),
            ("screenshot", "screen") => self.capture(capture::Do::Open(Some("screen"), false), cx),
            ("screenshot", "now") => self.capture(capture::Do::Now(self.focused_output()), cx),
            ("screenshot", "close") => self.capture(capture::Do::Close, cx),
            ("record", "open") => self.capture(capture::Do::Open(None, true), cx),
            ("record", "screen") => self.capture(capture::Do::Film(self.focused_output()), cx),
            ("record", "stop") => self.capture(capture::Do::Stop, cx),
            ("record", "toggle") => self.capture(capture::Do::Toggle, cx),
            ("record", "pause") => self.capture(capture::Do::Pause, cx),
            ("settings", "open") => self.prefs(prefs::Do::Open(word(2).into()), cx),
            ("settings", "toggle") => self.prefs(prefs::Do::Toggle, cx),
            ("settings", "close") => {
                self.prefs(prefs::Do::Close, cx);
            }
            ("record", "replay") => self.act(Act::SaveReplay, cx),
            ("plugins", "refresh") => self.plugin(plugins::Do::Refresh, cx),
            ("plugins", "list") => return self.plugins.state(),
            ("plugins", "do") => self.plugin(
                plugins::Do::Press(word(2).into(), word(3).into(), serde_json::Value::Null),
                cx,
            ),
            ("plugins", "page") => self.plugin(plugins::Do::Page(word(2).into()), cx),
            ("look", "preset") => match outside::preset(word(2)) {
                Some(all) => self.act(Act::Set("look", all.into()), cx),
                None => {
                    return format!(
                        "error: there is no look {}: {}",
                        word(2),
                        outside::PRESETS.join(", ")
                    );
                }
            },
            ("look", "reset") => {
                self.set("look", "managed", false.into());
                hypr::reload();
            }
            ("window", "menu") => self.act(Act::WinMenu(winmenu::Do::Toggle), cx),
            ("wallpaper", "set") => self.wall(wallpaper::Do::Set(word(2).into()), cx),
            ("wallpaper", "random") => self.wall(wallpaper::Do::Random, cx),
            ("wallpaper", "next") => self.wall(wallpaper::Do::Next, cx),
            ("wallpaper", "get") => return self.settings.wallpaper.path.clone(),
            ("wallpaper", "pick") => self.launcher(launcher::Do::Search(">wall ".into()), cx),
            ("wallpaper", "gallery") => self.wall(wallpaper::Do::Picker(picker::Do::Toggle), cx),
            ("wallpaper", "galleryClose") => {
                self.wall(wallpaper::Do::Picker(picker::Do::Cancel), cx)
            }
            ("launcher", "toggle") => self.launcher(launcher::Do::Toggle, cx),
            ("launcher", "open") => self.launcher(launcher::Do::Search(String::new()), cx),
            ("launcher", "search") => self.launcher(launcher::Do::Search(word(2).into()), cx),
            ("quick", "toggle") => self.quick(quick::Do::Press(Page::Quick), cx),
            ("quick", "power") => self.quick(quick::Do::Press(Page::Power), cx),
            ("quick", "page") => match Page::named(word(2)) {
                Some(p) => self.quick(quick::Do::Press(p), cx),
                None => return format!("error: there is no page {}", word(2)),
            },
            ("volume", "up") => self.act(Act::VolumeBy(self.settings.sound.step as i32), cx),
            ("volume", "down") => self.act(Act::VolumeBy(-(self.settings.sound.step as i32)), cx),
            ("volume", "mute") => {
                self.act(Act::Mute(Target::Speaker, !self.audio.level().muted), cx)
            }
            ("volume", "mic") => {
                let muted = self.audio.microphone().is_some_and(|m| m.level.muted);
                self.act(Act::Mute(Target::Microphone, !muted), cx);
            }
            ("volume", "set") => match word(2).parse::<f32>() {
                Ok(v) => self.act(Act::Volume(Target::Speaker, v / 100.0), cx),
                Err(_) => return "error: a number from 0 to 100".into(),
            },
            ("volume", "get") => {
                return format!(
                    "{}{}",
                    self.audio.percent(),
                    if self.audio.level().muted {
                        " muted"
                    } else {
                        ""
                    }
                );
            }
            ("night", "toggle") => self.act(Act::ToggleNight, cx),
            ("night", "status") => return self.night_label(),
            ("caffeine", what @ ("toggle" | "on" | "off" | "status")) => {
                let on = self.settings.idle.caffeine;
                if what == "toggle" || what == "on" && !on || what == "off" && on {
                    self.act(Act::ToggleCaffeine, cx);
                }
                return if self.settings.idle.caffeine {
                    "on"
                } else {
                    "off"
                }
                .into();
            }
            ("game", what @ ("toggle" | "on" | "off")) => {
                if what == "toggle" || (what == "on") != self.game_mode {
                    self.act(Act::ToggleGame, cx);
                }
                return if self.game_mode { "on" } else { "off" }.into();
            }
            ("game", "status") => return if self.game_mode { "on" } else { "off" }.into(),
            ("keyboard", "next") => self.act(Act::NextLayout, cx),
            ("keyboard", "current") => return self.desk.layout.clone(),
            ("config", "get") => {
                return najm_core::store::read().map_or(String::new(), |v| {
                    let (section, key) = word(2).split_once('.').unwrap_or((word(2), ""));
                    (if key.is_empty() {
                        &v[section]
                    } else {
                        &v[section][key]
                    })
                    .to_string()
                });
            }
            ("config", "set") => {
                let Some((section, key)) = word(2).split_once('.') else {
                    return "error: give a key like bar.height".into();
                };
                let value = serde_json::from_str(word(3)).unwrap_or_else(|_| word(3).into());
                self.set(section, key, value);
            }
            ("shell", "quit") => cx.quit(),
            ("shell", "status") => {}
            (target, function) => return format!("error: there is no {target} {function}"),
        }
        "ok".into()
    }

    fn set(&mut self, section: &str, key: &str, value: Value) {
        self.set_all(section, Map::from_iter([(key.to_string(), value)]));
    }
    fn set_all(&mut self, section: &str, values: Map<String, Value>) {
        match najm_core::store::merge(&Map::from_iter([(
            section.to_string(),
            Value::Object(values),
        )])) {
            Ok(all) => self.adopt(Arc::new(Config::from_value(&all))),
            Err(e) => eprintln!("najm: saving {section}: {e:#}"),
        }
    }
    // NOTE: The one way in for new settings, whether they were changed here or in the file. What has to
    // happen after a change belongs here, or it happens for one of the two only.
    fn adopt(&mut self, new: Arc<Config>) {
        let was = std::mem::replace(&mut self.settings, new);
        let old = self.before.take().unwrap_or(was);
        self.renew();
        if old.weather != self.settings.weather {
            (self.asked, self.weather_stale) = (None, self.weather_busy);
            if !self.settings.weather.enabled || old.weather.city != self.settings.weather.city {
                self.weather = None;
            }
            self.ask_weather(false);
        }
    }
    fn renew(&mut self) {
        if self.launcher.shown() {
            let night = self.night_label();
            self.launcher.renew(&self.settings, &night);
        }
    }
}

const TOP: Anchor = Anchor::TOP.union(Anchor::LEFT).union(Anchor::RIGHT);
const SIDES: [(&str, Anchor); 3] = [
    (
        "side-left",
        Anchor::LEFT.union(Anchor::TOP).union(Anchor::BOTTOM),
    ),
    (
        "side-right",
        Anchor::RIGHT.union(Anchor::TOP).union(Anchor::BOTTOM),
    ),
    (
        "side-bottom",
        Anchor::BOTTOM.union(Anchor::LEFT).union(Anchor::RIGHT),
    ),
];

impl App for Shell {
    type Act = Act;

    fn locked(&mut self, yes: bool) -> Option<Act> {
        Some(Act::Lock(lock::Do::Held(yes)))
    }
    fn idle(&self) -> Vec<(&'static str, Duration)> {
        lock::waits(&self.settings.idle, self.lock.locked)
    }
    fn idled(&mut self, name: &'static str, yes: bool) -> Option<Act> {
        Some(Act::Lock(lock::Do::Idle(name, yes)))
    }

    fn windows(&self, outputs: &[Output]) -> Vec<Window> {
        let m = Metrics::new(&self.settings);
        let mut all = vec![];
        for o in outputs {
            let shell = Window {
                key: "shell",
                output: o.name.clone(),
                kind: Kind::Layer,
                namespace: "quickshell:shell",
                layer: Layer::Top,
                anchor: Anchor::all(),
                size: (0, 0),
                reserve: -1,
                opaque: false,
                touch: Touch::Elements,
                keyboard: if self.typing() && self.here(&o.name, outputs) {
                    Keyboard::Exclusive
                } else {
                    Keyboard::None
                },
                keeps_shortcuts: false,
            };
            let edge = |key, anchor, room: f32| {
                let (w, h) = (room.max(1.0) as u32, room.max(1.0) as u32);
                let size = if anchor == TOP || key == "side-bottom" {
                    (0, h)
                } else {
                    (w, 0)
                };
                Window {
                    key,
                    namespace: "quickshell:frame-side",
                    anchor,
                    size,
                    reserve: room as i32,
                    touch: Touch::Nowhere,
                    ..shell.clone()
                }
            };
            all.push(edge("top", TOP, m.reserve()));
            if m.frame > 0.0 {
                all.extend(SIDES.map(|(key, anchor)| edge(key, anchor, m.frame)));
            }
            all.push(Window {
                key: "wallpaper",
                namespace: "quickshell:wallpaper",
                layer: Layer::Background,
                opaque: true,
                touch: Touch::Nowhere,
                keyboard: Keyboard::None,
                ..shell.clone()
            });
            let front = Window {
                layer: Layer::Overlay,
                keyboard: Keyboard::Exclusive,
                ..shell.clone()
            };
            if self.lock.locked {
                all.push(Window {
                    key: "lock",
                    kind: Kind::Lock,
                    opaque: true,
                    ..front.clone()
                });
            } else if self.lock.preview && self.here(&o.name, outputs) {
                all.push(Window {
                    key: "lock-preview",
                    namespace: "najm-lock-preview",
                    opaque: true,
                    ..front.clone()
                });
            } else if self.lock.warning.is_some() && self.here(&o.name, outputs) {
                all.push(Window {
                    key: "sleepy",
                    namespace: "najm-idle-toast",
                    keyboard: Keyboard::None,
                    ..front.clone()
                });
            }
            if self.overview.shown() && self.here(&o.name, outputs) {
                // NOTE: On the way out the window below already has the keyboard and the pointer.
                let (keyboard, touch) = if self.overview.open() { (Keyboard::Exclusive, Touch::All) } else { (Keyboard::None, Touch::Nowhere) };
                all.push(Window {
                    key: "overview",
                    namespace: "najm-overview",
                    keeps_shortcuts: self.overview.open(),
                    keyboard,
                    touch,
                    ..front.clone()
                });
            }
            if self.capture.open && o.name == self.capture.output() {
                all.push(Window {
                    key: "capture",
                    namespace: "bar-capture",
                    ..front.clone()
                });
            }
            if self.capture.left > 0 && self.here(&o.name, outputs) {
                all.push(Window {
                    key: "countdown",
                    namespace: "bar-capture",
                    keyboard: Keyboard::None,
                    touch: Touch::Nowhere,
                    ..front.clone()
                });
            }
            if self.walls.picker.is_some() && self.here(&o.name, outputs) {
                all.push(Window {
                    key: "picker",
                    namespace: "quickshell:gallery",
                    ..front
                });
            }
            all.push(shell);
        }
        let own = |key, title, size, least| Window {
            key,
            output: String::new(),
            kind: Kind::Normal(title, least),
            namespace: "org.quickshell",
            layer: Layer::Top,
            anchor: Anchor::empty(),
            size,
            reserve: 0,
            opaque: true,
            touch: Touch::All,
            keyboard: Keyboard::OnDemand,
            keeps_shortcuts: false,
        };
        if self.monitor.open {
            all.push(own("monitor", "System monitor", (1180, 820), (900, 640)));
        }
        if self.calculator.open {
            all.push(own("calculator", "Calculator", (360, 690), (320, 540)));
        }
        if self.prefs.open {
            all.push(Window { opaque: !self.settings.look.settings_glass, ..own("prefs", "Settings", (1100, 740), (900, 600)) });
        }
        all
    }

    fn view(&mut self, window: &Window, ui: &mut Ui<Act>) -> El<Act> {
        if !matches!(
            window.key,
            "shell"
                | "monitor"
                | "calculator"
                | "prefs"
                | "capture"
                | "overview"
                | "countdown"
                | "wallpaper"
                | "picker"
                | "lock"
                | "lock-preview"
                | "sleepy"
        ) {
            return najm_ui::el::stack();
        }
        let c = fade(ui, &self.palette);
        let look = Look {
            s: self,
            c,
            m: Metrics::new(&self.settings),
        };
        match window.key {
            "wallpaper" => {
                let w = &self.settings.wallpaper;
                ui.pause_videos(
                    !w.animated || self.game_mode || w.pause_on_battery && self.links.on_battery,
                );
                return wallpaper::view(&look, ui, &self.walls);
            }
            "lock" | "lock-preview" => return lock::view(&look, ui, &self.lock),
            "sleepy" => return lock::toast(&look, ui, self.lock.warning.unwrap_or(0)),
            "overview" => return overview::view(&look, ui),
            "capture" => return capture::view(&look, ui, &self.capture),
            "countdown" => return capture::countdown(&look, ui, self.capture.left),
            "monitor" => return monitor::view(&look, ui),
            "calculator" => return calculator::view(&look, ui),
            "prefs" => return prefs::view(&look, ui),
            "picker" => {
                return self
                    .walls
                    .picker
                    .as_ref()
                    .map_or_else(najm_ui::el::stack, |p| picker::view(&look, ui, p));
            }
            _ => {}
        }
        let output = look.s.desk.output(&window.output);
        let here = self.here(&window.output, &[]);
        let sheet = if here {
            notifs::sheet::view(&look, ui)
        } else {
            None
        };
        let from = self.settings.notifs.popup_at.as_str();
        let taken = self
            .quick
            .shown()
            .is_some_and(|p| from == if p.under_clock() { "clock" } else { "right" })
            || self.winmenu.shown && from == "left"
            || self.music.shown() && from == "clock";
        let popups = notifs::popups::view(&look, ui, !here || sheet.is_some() || taken);
        let quick = if here { quick::view(&look, ui) } else { None };
        let (edge, launcher) = launcher::view(&look, ui);
        let music = if here { player::view(&look, ui) } else { None };
        let clip = if here { clip::view(&look, ui) } else { None };
        ui.fonts.use_emoji(&look.s.settings.emoji.font);
        let emoji = if here { emoji::view(&look, ui) } else { None };
        let menu = if here { winmenu::view(&look, ui) } else { None };
        let osd = if here { osd::view(&look, ui) } else { None };
        let islands = bar::islands(&look, ui, output);

        let (mut panels, mut hangs) = (vec![], vec![]);
        for (el, hang) in [
            quick,
            sheet,
            menu,
            popups,
            clip,
            emoji,
            launcher.filter(|_| here),
            music,
            osd,
        ]
        .into_iter()
        .flatten()
        {
            panels.push(el);
            hangs.push(hang);
        }
        let mut all = najm_ui::el::stack().fill_w().fill_h();
        if self.holding() && here {
            all = all.kid(najm_ui::el::stack().fill_w().fill_h().click(Act::Away));
        }
        all.kid(frame::surface(&look, ui.size, hangs))
            .kids(islands)
            .kid(edge)
            .kids(panels)
            .kids(bar::tray::over(&look, ui).filter(|_| here))
    }

    fn closed(&mut self, window: &Window) -> Option<Act> {
        match window.key {
            "monitor" => Some(Act::Monitor(monitor::Do::Close)),
            "calculator" => Some(Act::Calculator(calculator::Do::Close)),
            "prefs" => Some(Act::Prefs(prefs::Do::Close)),
            _ => None,
        }
    }

    fn first(&mut self, window: &Window, key: &Key) -> Option<Act> {
        if window.key == "monitor" && key.sym == Sym::Delete {
            return self.monitor.end_picked().map(Act::Monitor);
        }
        if window.key == "overview" {
            return self.overview.key(key).map(Act::Overview);
        }
        if window.key == "calculator" {
            return self.calculator.first(key).map(Act::Calculator);
        }
        let launcher = self.launcher.shown() && self.launcher.mode() == Mode::Walls;
        if window.key == "prefs" {
            return self.prefs.first(key, self).map(Act::Prefs);
        }
        if self.emoji.open && window.key == "shell" {
            return self
                .emoji
                .first(key, self.settings.emoji.skin)
                .map(Act::Emoji);
        }
        if self.clips.open && window.key == "shell" {
            return self.clips.first(key).map(Act::Clip);
        }
        if window.key != "shell" || !launcher && self.quick.shown() != Some(Page::Walls) {
            return None;
        }
        let (at, far) = (self.walls.strip.index, if launcher { 10 } else { 5 });
        Some(strip::act(match key.sym {
            Sym::Right => strip::Do::Step(1),
            Sym::Left => strip::Do::Step(-1),
            Sym::Up => strip::Do::Step(if launcher { 1 } else { -1 }),
            Sym::Down => strip::Do::Step(if launcher { -1 } else { 1 }),
            Sym::Home => strip::Do::First,
            Sym::End => strip::Do::Last,
            Sym::Page_Down => strip::Do::Jump(at + far),
            Sym::Page_Up => strip::Do::Jump(at.saturating_sub(far)),
            Sym::Return | Sym::KP_Enter => strip::Do::Apply(None),
            Sym::Escape if launcher => {
                return Some(Act::Launcher(launcher::Do::Query(String::new())));
            }
            Sym::Escape if self.walls.strip.words.is_empty() => {
                return Some(Act::Quick(quick::Do::Close));
            }
            Sym::Escape => strip::Do::Find(String::new()),
            _ => return None,
        }))
    }

    fn key(&mut self, window: &Window, key: &Key) -> Option<Act> {
        if matches!(window.key, "lock" | "lock-preview") {
            return Some(Act::Lock(match key.sym {
                Sym::Return | Sym::KP_Enter => lock::Do::Submit,
                Sym::Escape => lock::Do::Escape,
                Sym::BackSpace => lock::Do::Erase(key.ctrl),
                Sym::u if key.ctrl => lock::Do::Erase(true),
                _ => lock::Do::Type(key.text.clone().filter(|t| {
                    !key.ctrl && !key.alt && !t.is_empty() && !t.chars().any(char::is_control)
                })?),
            }));
        }
        if window.key == "capture" {
            return self.capture.key(key).map(Act::Capture);
        }
        if window.key == "prefs" {
            return self.prefs.key(key).map(Act::Prefs);
        }
        if window.key == "monitor" {
            return self.monitor.key(key).map(Act::Monitor);
        }
        if window.key == "picker" {
            return self
                .walls
                .picker
                .as_ref()?
                .key(key)
                .map(|d| Act::Wall(wallpaper::Do::Picker(d)));
        }
        if let Some(k) = self.notifs.replying() {
            return match key.sym {
                Sym::Return | Sym::KP_Enter => Some(Act::Notif(Do::SendReply(k))),
                Sym::Escape => Some(Act::Notif(Do::StopReply(k))),
                _ => None,
            };
        }
        if self.music.eq.naming.is_some() {
            use player::eq::Do as Eq;
            let d = match key.sym {
                Sym::Return | Sym::KP_Enter => Eq::Keep,
                Sym::Escape => Eq::Naming(None),
                _ => return None,
            };
            return Some(Act::Player(player::Do::Eq(d)));
        }
        if self.clips.open {
            return self.clips.key(key).map(Act::Clip);
        }
        if self.launcher.shown() {
            return self.launcher.key(key).map(Act::Launcher);
        }
        if self.quick.shown() == Some(Page::Calendar) {
            return match key.sym {
                Sym::Return | Sym::KP_Enter if self.quick.calendar.writing() => {
                    Some(Act::Quick(quick::Do::Calendar(calendar::Do::Add)))
                }
                Sym::Escape => Some(Act::Quick(quick::Do::Close)),
                _ => None,
            };
        }
        self.notifs
            .sheet
            .open
            .then(|| notifs::sheet::key(&self.notifs, key))
            .flatten()
            .map(Act::Notif)
    }

    fn act(&mut self, act: Act, cx: &mut Cx<Self>) {
        match act {
            Act::Reloaded => self.outside.forgotten(),
            Act::LightsOut => self.outside.let_go(&self.settings),
            Act::Settings(_) if !self.tuned.is_empty() => {}
            Act::Settings(s) => {
                self.known = true;
                self.adopt(s);
            }
            Act::Palette(p) => {
                self.outside.recoloured();
                self.plugin(plugins::Do::Coloured, cx);
                if self.prefs.open {
                    self.prefs(prefs::Do::Fetch("scheme"), cx);
                }
                let turned = p.dark() != self.palette.dark();
                self.palette = p;
                if turned {
                    let again = self.music.repaint().into_iter().collect();
                    self.music(again, cx);
                }
            }
            Act::Desk(d) => {
                if d.focused() != self.desk.focused() {
                    self.focus_shape = bar::workspaces::another_shape(
                        self.focus_shape,
                        self.now.subsec_nanosecond() as usize + d.focused() as usize,
                    );
                }
                if self
                    .desk
                    .outputs
                    .iter()
                    .map(|o| &o.name)
                    .ne(d.outputs.iter().map(|o| &o.name))
                    && !self.desk.outputs.is_empty()
                    && let Some(news) = self.news.clone()
                {
                    screen::search(news);
                }
                let spoke = self.settings.osd.keyboard
                    && !self.desk.layout.is_empty()
                    && self.desk.layout != d.layout;
                self.desk = d;
                if spoke {
                    let label = self.desk.layout.clone();
                    self.say(
                        Say {
                            icon: "keyboard",
                            label,
                            level: None,
                            off: false,
                        },
                        cx,
                    );
                }
            }
            Act::Audio(a) => self.hear(a, cx),
            Act::Media(players) => {
                let effects = self.music.heard(players);
                self.music(effects, cx);
            }
            Act::Art(url, file, palette) => self.music.pictured(&url, file, palette),
            Act::Lock(d) => self.locking(d, cx),
            Act::Player(d) => {
                let was = self.music.shown();
                let effects = self.music.act(d, &self.settings, &self.audio);
                self.music(effects, cx);
                // NOTE: Both come out from under the clock.
                if self.music.shown() && !was && self.quick.shown().is_some_and(Page::under_clock) {
                    self.quick(quick::Do::Close, cx);
                }
                if self.music.shown() != was {
                    self.held(was);
                }
            }
            Act::Clip(d) => self.clip(d, cx),
            Act::Emoji(d) => self.picker(d, cx),
            Act::Capture(d) => self.capture(d, cx),
            Act::Overview(d) => self.overview(d, cx),
            Act::Plugin(d) => self.plugin(d, cx),
            Act::Prefs(d) => self.prefs(d, cx),
            Act::KeepTuned(n) => {
                if n == self.tunes {
                    self.keep_tuned();
                }
            }
            Act::OpenPlugin(id) => {
                self.quick(quick::Do::Close, cx);
                self.prefs(prefs::Do::Open(format!("plugin-{id}")), cx);
            }
            Act::SaveReplay => {
                if let Some(r) = &self.replay {
                    r.0.signal(libc::SIGUSR1);
                }
            }
            Act::Gadgets(d) => self.gadget(d, cx),
            Act::Calculator(d) => {
                for e in self.calculator.act(d) {
                    match e {
                        calculator::Effect::Copy(t) => najm_ui::window::copy(t),
                        calculator::Effect::In(ms, then) => cx.after(Duration::from_millis(ms), Act::Calculator(then)),
                    }
                }
            }
            Act::Monitor(d) => {
                if let Some(e) = self.monitor.act(d, self.launcher.apps()) {
                    services::cli::tell(&e.0.iter().map(String::as_str).collect::<Vec<_>>());
                }
            }
            Act::Emojis(e) => {
                self.emoji.learned(e.clone());
                self.launcher(launcher::Do::Emojis(e), cx);
            }
            Act::Tray(items) => self.tray.listed(items),
            Act::TrayMenu(of, entries) => {
                let was = self.holding();
                self.tray.opened(of, entries);
                self.held(was);
            }
            Act::TrayDo(d) => {
                let was = self.holding();
                self.tray.act(d);
                self.held(was);
            }
            Act::Ask(d) => services::tray::ask(d),
            Act::WinMenu(d) => {
                let was = self.holding();
                let look = self
                    .winmenu
                    .act(d, self.desk.hidden.len(), self.desk.focused());
                if let Some(news) = self.news.clone().filter(|_| look) {
                    hypr::front(news);
                }
                self.held(was);
            }
            Act::Play(what) => {
                if let Some(p) = self.music.player() {
                    media::ask(p, what);
                }
            }
            Act::OsdWake => self.osd.wake(),
            Act::OsdHide(turn) => self.osd.hide(turn),
            Act::Links(l) => {
                let there = |path: &str, on: bool| {
                    l.bluetooth
                        .devices
                        .iter()
                        .any(|d| d.path == path && d.connected == on)
                };
                self.pairing.retain(|path, want| !there(path, *want));
                self.wifi_turns = self.wifi_turns.filter(|w| *w != l.wifi.on);
                self.blue_turns = self.blue_turns.filter(|w| *w != l.bluetooth.on);
                self.links = l;
                for e in self.battery.look(&self.links, &self.settings.battery) {
                    match e {
                        battery::Effect::Profile(p) => links::ask(links::Do::Profile(p)),
                        battery::Effect::Say { title, text, urgent, icon } => services::launch(&["notify-send", "-a", "Battery", "-i", icon, "-u", if urgent { "critical" } else { "normal" }, "--", &title, &text]),
                    }
                }
            }
            Act::Lamps(l) => self.lamps = (*l).clone(),
            Act::Weather(w) => {
                self.weather_busy = false;
                // NOTE: The settings changed while this was on its way: it answers an old question.
                if std::mem::take(&mut self.weather_stale) {
                    self.asked = None;
                    self.ask_weather(false);
                } else {
                    self.weather = self.settings.weather.enabled.then_some(w);
                }
            }
            Act::Tablet(error) => {
                (self.tablet_busy, self.tablet_error) = (false, error);
                if self.prefs.open {
                    self.prefs(prefs::Do::Fetch("tablet"), cx);
                }
            }
            Act::Notes(n) => (self.quick.calendar.notes, self.quick.calendar.loaded) = (n, true),
            Act::Apps(all) => {
                let night = self.night_label();
                self.launcher.set_apps(&all, &self.settings, &night);
            }
            Act::LayoutNames(n) => self.layout_names = n,
            Act::Tick(n) if n != self.ticks.0 => {}
            Act::Tick(n) => {
                self.now = Zoned::now();
                self.notifs.wake_due(&self.settings.notifs);
                self.ask_weather(false);
                cx.after(
                    services::until_next(&self.now, self.ticks.1),
                    Act::Tick(n),
                );
            }

            Act::News(n) => {
                apps::refresh(n.clone());
                stored::load_recent(n.clone());
                self.news = Some(n);
                guard::look();
                self.plugin(plugins::Do::Refresh, cx);
                cx.after(Duration::from_millis(1500), Act::OsdWake);
                if lock::was_locked() {
                    // NOTE: The shell before this one died while it was locked: stay locked.
                    self.locking(lock::Do::Lock, cx);
                }
            }
            Act::Notif(d) => self.notif(d, cx),
            Act::Ipc(words, answer) => {
                let said = self.command(&words, cx);
                let _ = answer.send(said);
            }
            Act::Away => self.close_all(cx),

            Act::Quick(d) => self.quick(d, cx),
            Act::Launcher(d) => self.launcher(d, cx),
            Act::Wall(d) => self.wall(d, cx),
            Act::Set(section, values) => self.set_all(section, (*values).clone()),
            Act::Workspace(id) => hypr::focus(id),
            Act::VolumeBy(by) => self.volume(
                Target::Speaker,
                self.audio.level().volume + by as f32 / 100.0,
                cx,
            ),
            Act::Volume(on, v) => self.volume(on, v, cx),
            Act::Mute(on, mute) => {
                audio::set_mute(&self.audio, &on, mute);
                let mut new = (*self.audio).clone();
                new.expect(&on, |l| l.muted = mute);
                self.hear(new.into(), cx);
            }
            Act::UseDevice(output, key) => audio::use_device(output, &key),
            Act::Link(d) => {
                let (path, connect, wait) = match &d {
                    links::Do::Pair(p, on) => (Some(p), *on, 40),
                    links::Do::PairNew(p) => (Some(p), true, 90),
                    _ => (None, false, 0),
                };
                if let Some(path) = path {
                    self.blue_trouble = None;
                    self.pairing.insert(path.clone(), connect);
                    cx.after(Duration::from_secs(wait), Act::Unpair(path.clone()));
                }
                let turns = match d {
                    links::Do::WifiOn(on) => Some((&mut self.wifi_turns, on)),
                    links::Do::BluetoothOn(on) => Some((&mut self.blue_turns, on)),
                    _ => None,
                };
                if let Some((to, on)) = turns {
                    (*to, self.blue_trouble) = (Some(on), None);
                    self.turns += 1;
                    cx.after(Duration::from_secs(8), Act::TurnedLong(self.turns));
                }
                if let links::Do::Look(on) = d {
                    self.looks = (self.looks.0 + 1, on);
                    cx.after(Duration::from_secs(60), Act::LookedLong(self.looks.0));
                }
                links::ask(d);
            }
            Act::Unpair(path) => drop(self.pairing.remove(&path)),
            Act::TurnedLong(n) => {
                if n == self.turns {
                    if self.blue_turns.take().is_some() {
                        self.blue_trouble = Some((String::new(), links::STUCK.into()));
                    }
                    self.wifi_turns = None;
                }
            }
            Act::Tried(path, trouble) => {
                if path.is_empty() && trouble.is_some() {
                    self.blue_turns = None;
                }
                self.pairing.remove(&path);
                self.question = None;
                self.blue_trouble = trouble.map(|t| (path, t));
            }
            Act::Asked(q) => {
                // NOTE: Nobody can say yes to a code in front of a locked screen.
                if self.lock.locked && q.is_some() {
                    return links::ask(links::Do::Answer(None));
                }
                self.question = q;
                if self.question.is_some() && !self.prefs.sees_bluetooth() {
                    self.act(Act::OpenPage("bluetooth"), cx);
                }
            }
            Act::UseHeadset(card, way) => audio::use_headset(&card, &way),
            // NOTE: Searching makes headphones stutter: it ends by itself, and with the page.
            Act::LookedLong(n) => {
                if n == self.looks.0 && self.looks.1 {
                    self.act(Act::Link(links::Do::Look(false)), cx);
                }
            }
            Act::NextLayout => hypr::next_layout(),
            Act::UseLayout(i) => hypr::use_layout(i),
            Act::ToggleCaffeine => {
                self.set("idle", "caffeine", (!self.settings.idle.caffeine).into())
            }
            Act::ToggleNight => {
                let w = self.warmth();
                if self.settings.night.enabled && w.amount > 0.0 {
                    self.night_force = Some(false);
                } else {
                    self.set("night", "enabled", true.into());
                    self.night_force = if w.night || self.settings.night.schedule == "always" {
                        None
                    } else {
                        Some(true)
                    };
                }
            }
            Act::ToggleQuiet => {
                let q = if notifs::quiet(&self.settings.notifs) {
                    notifs::Quiet::Off
                } else {
                    notifs::Quiet::Always
                };
                self.notif(Do::Quiet(q), cx);
            }
            Act::ToggleGame => {
                self.game_mode = !self.game_mode;
                stored::set_game_mode(self.game_mode);
            }
            Act::ToggleTablet => {
                if let Some(news) = self.news.clone().filter(|_| !self.tablet_busy) {
                    self.tablet_busy = true;
                    let on = self.desk.output(tablet::OUTPUT).is_none();
                    tablet::switch(on, &self.settings.tablet, &self.desk, news);
                }
            }
            Act::Brightness(v) => self.brightness(v, cx),
            Act::BrightnessOf(output, v) => {
                self.brighten(output, v, cx);
            }
            Act::KeepBrightness(turn) if turn == self.brightness_turn => {
                let mut all = self.settings.display.brightness.clone();
                let round = |v: f32| (v as f64 * 100.0).round() / 100.0;
                all.extend(
                    self.lamps
                        .levels
                        .iter()
                        .map(|(o, v)| (o.clone(), round(*v).into())),
                );
                self.set("display", "brightness", all.into());
            }
            Act::KeepBrightness(_) => {}
            Act::Power(what) => match what {
                "lock" => self.locking(lock::Do::Lock, cx),
                "sleep" => self.locking(lock::Do::Sleep, cx),
                "suspend" => services::launch(&["systemctl", "suspend"]),
                "reboot" => services::launch(&["systemctl", "reboot"]),
                "off" => services::launch(&["systemctl", "poweroff"]),
                "logout" => hypr::leave(),
                _ => {}
            },
            Act::Open("gallery") => {
                self.quick(quick::Do::Close, cx);
                self.wall(wallpaper::Do::Picker(picker::Do::Open), cx);
            }
            Act::Open("monitor") => {
                self.quick(quick::Do::Close, cx);
                self.act(Act::Monitor(monitor::Do::Open), cx);
            }
            Act::Open("overview") => {
                self.launcher(launcher::Do::Close, cx);
                self.overview(overview::Do::Toggle, cx);
            }
            Act::Open("calculator") => {
                self.quick(quick::Do::Close, cx);
                self.act(Act::Calculator(calculator::Do::Open), cx);
            }
            Act::Open("settings") => self.act(Act::OpenPage(""), cx),
            Act::Open(window) => {
                self.quick(quick::Do::Close, cx);
                services::cli::tell(&[window]);
            }
            Act::OpenPage(page) => {
                self.quick(quick::Do::Close, cx);
                self.prefs(prefs::Do::Open(page.into()), cx);
            }

            Act::LoadNotes => {
                if let Some(news) = self.news.clone().filter(|_| !self.quick.calendar.loaded) {
                    stored::load_notes(news);
                }
            }
            Act::LoadLayouts => {
                if let Some(news) = self.news.clone().filter(|_| self.layout_names.is_empty()) {
                    stored::load_layouts(news);
                }
            }
            Act::SaveNotes(notes) => stored::save_notes(&notes),
            Act::AskWeather(again) => self.ask_weather(again),
        }
        self.follow(cx);
    }
}

fn fade(ui: &mut Ui<Act>, to: &Palette) -> Palette {
    thread_local!(static LAST: std::cell::Cell<Option<(Palette, Palette, u32)>> = const { std::cell::Cell::new(None) });
    let (mut from, mut now, mut turn) = LAST.get().unwrap_or((*to, *to, 0));
    if now != *to {
        (from, now, turn) = (now, *to, turn + 1);
        LAST.set(Some((from, now, turn)));
    } else if LAST.get().is_none() {
        LAST.set(Some((from, now, turn)));
    }
    if turn == 0 {
        return *to;
    }
    let k = ui.glide_in(
        Id::new(("palette", turn)),
        0.0,
        1.0,
        Tween::new(450.0, Curve::OutCubic),
    );
    from.mix(&now, k)
}
