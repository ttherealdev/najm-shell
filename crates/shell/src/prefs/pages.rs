use super::{Do, Prefs, act};
use crate::quick::clocks;
use crate::act::Act;
use crate::app::{Shape, Shell};
use crate::services::audio::Target;
use crate::{capture, clip, clock, lock, notifs};
use serde_json::{Map, Value, json};
use std::rc::Rc;
use std::sync::Arc;

pub struct Tab {
    pub key: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub icon: &'static str,
    pub shape: Shape,
}
pub struct Page {
    pub key: &'static str,
    pub tab: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub icon: &'static str,
    pub shape: Shape,
    pub needs: &'static str,
}
const fn tab(key: &'static str, title: &'static str, about: &'static str, icon: &'static str, shape: Shape) -> Tab {
    Tab { key, title, about, icon, shape }
}
const fn page(key: &'static str, tab: &'static str, title: &'static str, about: &'static str, icon: &'static str, shape: Shape) -> Page {
    Page { key, tab, title, about, icon, shape, needs: "" }
}
const fn part(needs: &'static str, p: Page) -> Page {
    Page { needs, ..p }
}

pub const TABS: [Tab; 12] = [
    tab("look", "Appearance", "Frame, bar, windows, glass, motion", "palette", Shape::Flower),
    tab("wallpaper", "Wallpaper & colours", "Pictures, colours, themed apps", "wallpaper", Shape::Arch),
    tab("display", "Display", "Brightness, resolution, night light, tablet", "desktop_windows", Shape::Square),
    tab("panels", "Launcher, emoji & player", "Apps, maths, files, emoji, GIFs, music", "apps", Shape::Cookie4Sided),
    tab("notifs", "Notifications", "Pop-ups, volume & brightness level, clipboard", "notifications", Shape::Sunny),
    tab("connect", "Connections", "Wi-Fi, Bluetooth, Ethernet", "wifi", Shape::SoftBurst),
    tab("sound", "Sound", "Output, microphone, apps", "volume_up", Shape::Sunny),
    tab("power", "Power & capture", "Profiles, lock, screenshots", "power_settings_new", Shape::Cookie6Sided),
    tab("input", "Keyboard & input", "Layouts, region, shortcuts", "keyboard", Shape::Pill),
    tab("apps", "Default apps", "Browser, terminal, files, editor, viewers", "apps", Shape::Clover4Leaf),
    tab("plugins", "Plugins", "Install, switch and remove extras", "extension", Shape::Puffy),
    tab("about", "About", "Config file, reset", "info", Shape::Clover4Leaf),
];
pub const PAGES: [Page; 29] = [
    page("frame", "look", "Frame & bar", "Style, frame, melt", "crop_free", Shape::Flower),
    page("bar", "look", "Bar", "Height, corners, spacing", "toolbar", Shape::Pill),
    page("windows", "look", "Windows", "Presets, corners, gaps, dimming, shadow", "select_window", Shape::Gem),
    page("glass", "look", "Glass & blur", "See-through shell and windows, blur strength", "blur_on", Shape::Cookie12Sided),
    page("motion", "look", "Motion", "How fast things move", "animation", Shape::SoftBurst),
    page("wallpaper", "wallpaper", "Wallpaper", "Pictures, folders, animated, rotation", "wallpaper", Shape::Arch),
    page("colours", "wallpaper", "Colours", "Source, mode, variant, tuning, per wallpaper, my schemes", "palette", Shape::Flower),
    page("themedapps", "wallpaper", "Themed apps", "Which apps follow the colours", "format_paint", Shape::Cookie9Sided),
    part("rgb", page("rgb", "wallpaper", "RGB lighting", "OpenRGB lights in the wallpaper's colours", "lightbulb", Shape::SoftBurst)),
    page("screens", "display", "Screens", "Brightness, resolution, refresh rate, scale, cursor", "desktop_windows", Shape::Square),
    part("night", page("night", "display", "Night light", "Warmer colours in the evening", "nightlight", Shape::Arch)),
    part("tablet", page("tablet", "display", "Tablet as a screen", "Your tablet as a second monitor, through Moonlight", "tablet_android", Shape::Cookie4Sided)),
    page("launcher", "panels", "Launcher", "Apps, > commands, maths, : emoji, / files", "apps", Shape::Cookie4Sided),
    part("emoji", page("emoji", "panels", "Emoji & GIFs", "Style, skin tone, GIF search key", "mood", Shape::Sunny)),
    page("player", "panels", "Music player", "The song in the bar, opening, cover", "music_note", Shape::Sunny),
    part("eq", page("equalizer", "panels", "Equalizer", "On or off, presets, the sound it makes", "graphic_eq", Shape::Cookie9Sided)),
    page("notifications", "notifs", "Notifications", "Pop-ups, volume & brightness level, do not disturb, clipboard", "notifications", Shape::Cookie4Sided),
    page("wifi", "connect", "Wi-Fi", "Networks nearby, passwords, saved ones", "wifi", Shape::SoftBurst),
    page("bluetooth", "connect", "Bluetooth", "Headphones, controllers, phones, keyboards", "bluetooth", Shape::Cookie9Sided),
    page("ethernet", "connect", "Ethernet", "The cable, address, speed", "lan", Shape::Cookie4Sided),
    page("sound", "sound", "Sound", "Output, microphone, apps", "volume_up", Shape::Sunny),
    page("power", "power", "Power & lock", "Profiles, caffeine, game mode, idle, lock screen", "power_settings_new", Shape::Cookie6Sided),
    page("capture", "power", "Screenshot & record", "Capture, recording, instant replay", "screenshot_region", Shape::Cookie9Sided),
    page("keyboard", "input", "Keyboard", "Layouts, the switch key, key repeat", "keyboard", Shape::Pill),
    page("region", "input", "Region & time", "Time zone, clock, date", "public", Shape::Sunny),
    page("shortcuts", "input", "Shortcuts", "Every keybind; press new keys to change one", "keyboard_command_key", Shape::Cookie6Sided),
    page("apps", "apps", "Default apps", "Browser, terminal, files, editor, viewers", "apps", Shape::Clover4Leaf),
    page("plugins", "plugins", "All plugins", "Search, install, switch, or add one from a link", "extension", Shape::Puffy),
    page("about", "about", "About", "Config file, reset", "info", Shape::Clover4Leaf),
];

pub struct Choice {
    pub name: String,
    pub icon: &'static str,
    pub on: bool,
    pub act: Act,
    pub app: String,
    pub dots: Vec<String>,
}
fn choice(name: impl Into<String>, icon: &'static str, on: bool, act: Act) -> Choice {
    Choice { name: name.into(), icon, on, act, app: String::new(), dots: vec![] }
}
pub struct Slide {
    pub value: f64,
    pub from: f64,
    pub to: f64,
    pub step: f64,
    pub scale: f64,
    pub unit: String,
    pub reset: Option<f64>,
    pub set: Rc<dyn Fn(f64) -> Act>,
}
impl Slide {
    pub fn at(&self, k: f64) -> f64 {
        let raw = self.from + k * (self.to - self.from);
        let v = ((raw / self.step).round() * self.step).clamp(self.from, self.to);
        (v * 10_000.0).round() / 10_000.0
    }
    pub fn words(&self) -> String {
        let digits = if self.step * self.scale < 1.0 { 1 } else { 0 };
        format!("{:.digits$}{}", self.value * self.scale, self.unit)
    }
}
pub enum Kind {
    Switch(bool, Act),
    Slide(Slide),
    Choose(Vec<Choice>),
    Go(Act),
    One(bool, Act),
    Buttons(Vec<(&'static str, bool, Act)>),
    // NOTE: Pressing it goes somewhere; the buttons and the switch on it do something right here.
    Open(Act, Vec<(&'static str, bool, Act)>, Option<(bool, Act)>),
    Chips(Vec<Choice>),
    Text(&'static str, String, String),
    Wide(&'static str, String, String),
    Reset,
    Styles,
    Keys(String, Vec<String>, bool, bool),
    Plain,
}
pub struct Row {
    pub icon: &'static str,
    pub title: String,
    pub about: String,
    pub on: bool,
    pub kind: Kind,
    pub dots: Vec<String>,
}
impl Row {
    fn on(self, on: bool) -> Self {
        Self { on, ..self }
    }
    fn about(self, about: impl Into<String>) -> Self {
        Self { about: about.into(), ..self }
    }
    fn dots(self, all: &Value) -> Self {
        Self { dots: all.as_array().into_iter().flatten().filter_map(|c| Some(c.as_str()?.to_string())).collect(), ..self }
    }
    fn reset(mut self, to: f64) -> Self {
        if let Kind::Slide(s) = &mut self.kind {
            s.reset = Some(to);
        }
        self
    }
}
pub struct Group {
    pub title: &'static str,
    pub note: String,
    pub presets: bool,
    pub rows: Vec<Row>,
}
fn row(icon: &'static str, title: impl Into<String>, about: impl Into<String>, kind: Kind) -> Option<Row> {
    Some(Row { icon, title: title.into(), about: about.into(), on: true, kind, dots: vec![] })
}
fn percents(mut r: Row) -> Row {
    if let Kind::Slide(s) = &mut r.kind {
        s.unit = " %".into();
    }
    r
}
fn group(title: &'static str, note: impl Into<String>, rows: impl IntoIterator<Item = Option<Row>>) -> Group {
    Group { title, note: note.into(), presets: false, rows: rows.into_iter().flatten().collect() }
}

pub struct Now<'a> {
    pub s: &'a Shell,
    pub p: &'a Prefs,
    pub all: Value,
    pub fine: bool,
}
type Name = (&'static str, &'static str);
impl Now<'_> {
    fn at(&self, (section, key): Name) -> &Value {
        let own = (section == "look" && self.all["look"]["managed"] == false).then(|| self.p.own.get(key)).flatten();
        own.unwrap_or(&self.all[section][key])
    }
    pub fn yes(&self, n: Name) -> bool {
        self.at(n).as_bool().unwrap_or(false)
    }
    pub fn number(&self, n: Name) -> f64 {
        self.at(n).as_f64().unwrap_or(0.0)
    }
    pub fn word(&self, n: Name) -> &str {
        self.at(n).as_str().unwrap_or_default()
    }

    fn switch(&self, n: Name, icon: &'static str, title: &'static str, about: &str) -> Option<Row> {
        let on = self.yes(n);
        row(icon, title, about, Kind::Switch(on, act(Do::Set(n.0, n.1, (!on).into()))))
    }
    #[allow(clippy::too_many_arguments)]
    fn slide(&self, n: Name, icon: &'static str, title: &'static str, about: &str, (from, to): (f64, f64), step: f64, unit: &'static str) -> Option<Row> {
        let scale = if unit.contains('%') { 100.0 } else { 1.0 };
        let set: Rc<dyn Fn(f64) -> Act> = Rc::new(move |v| act(Do::Tune(n.0, n.1, v)));
        row(icon, title, about, Kind::Slide(Slide { value: self.number(n), from, to, step, scale, unit: unit.into(), reset: None, set }))
    }
    fn choose(&self, n: Name, icon: &'static str, title: &'static str, about: &str, all: &[(&'static str, &'static str, &'static str)]) -> Option<Row> {
        let now = self.word(n);
        let one = |(key, name, icon): &(&'static str, &'static str, &'static str)| choice(name.to_string(), icon, now == *key, act(Do::Set(n.0, n.1, (*key).into())));
        row(icon, title, about, Kind::Choose(all.iter().map(one).collect()))
    }

    pub fn page(&self, key: &str) -> Vec<Group> {
        match key {
            "frame" => self.frame(),
            "bar" => self.bar(),
            "windows" => self.windows(),
            "glass" => self.glass(),
            "motion" => self.motion(),
            "launcher" => self.launcher(),
            "player" => self.player(),
            "equalizer" => self.equalizer(),
            "notifications" => self.notifications(),
            "capture" => self.capture(),
            "power" => self.power(),
            "sound" => self.sound(),
            "night" => self.night(),
            "keyboard" => self.keyboard(),
            "region" => self.region(),
            "about" => self.about(),
            "emoji" => self.emoji(),
            "themedapps" => self.themed(),
            "apps" => self.apps(),
            "tablet" => self.tablet(),
            "rgb" => self.rgb(),
            "wifi" => self.wifi(),
            "bluetooth" => self.bluetooth(),
            "ethernet" => self.ethernet(),
            "shortcuts" => self.shortcuts(),
            "plugins" => self.plugin(),
            "screens" => self.screens(),
            "wallpaper" => self.wallpaper(),
            "colours" => self.colours().into_iter().filter(|g| !g.rows.is_empty()).collect(),
            _ => vec![],
        }
    }

    fn frame(&self) -> Vec<Group> {
        let on = self.yes(("frame", "enabled"));
        let styles = row("dashboard", "Frame and bar style", "How the bar sits on the frame around your screen", Kind::Styles);
        vec![
            group("Style", "", [styles]),
            group("Frame", "", [
                self.switch(("frame", "enabled"), "crop_free", "Frame around the screen", "A border of shell colour on every side; windows sit inside it"),
                self.slide(("frame", "size"), "border_outer", "Thickness", "The gap between the screen edge and your windows", (2.0, 40.0), 1.0, " px").map(|r| r.on(on)),
                self.slide(("frame", "radius"), "rounded_corner", "Inner corners", "How round the corners of the window area are", (0.0, 48.0), 1.0, " px").map(|r| r.on(on)),
            ]),
            group("Surface", "", [self.slide(("bar", "flare"), "water_drop", "Melt", "How far islands and the player melt into the frame, like liquid", (0.0, 36.0), 1.0, " px")]),
        ]
    }

    fn bar(&self) -> Vec<Group> {
        let layout = self.word(("bar", "layout"));
        let (icon, about) = match layout {
            "left" => ("align_horizontal_left", "All three together on the left"),
            "right" => ("align_horizontal_right", "All three together on the right"),
            "center" => ("align_horizontal_center", "Together, around the clock"),
            "inset" => ("padding", "In from the edges"),
            _ => ("width_full", "At the edges, the clock in the middle"),
        };
        let layouts = [("spread", "Edges", "width_full"), ("inset", "Inset", "padding"), ("left", "Left", "align_horizontal_left"), ("center", "Centre", "align_horizontal_center"), ("right", "Right", "align_horizontal_right")];
        let pills = self.word(("bar", "style")) == "pills";
        let (press, tray) = (self.word(("bar", "popouts")) == "press", self.yes(("bar", "tray")));
        let panels = if self.word(("bar", "panels")) == "morph" { "The island itself grows into the panel" } else { "The panel melts out from under the island" };
        let opens = if press { "Press a status icon; click elsewhere to close" } else { "Rest the pointer on the status icons; pressing pins it open" };
        vec![
            group("Layout", "Where the three islands sit on the top edge", [
                self.choose(("bar", "layout"), icon, "Islands", about, &layouts),
                self.slide(("bar", "inset"), "padding", "Distance from the edges", "", (0.0, 600.0), 10.0, " px").filter(|_| layout == "inset"),
                self.slide(("bar", "islandGap"), "space_bar", "Space between the islands", "", (0.0, 80.0), 2.0, " px").filter(|_| ["center", "left", "right"].contains(&layout)),
                self.switch(("bar", "mirror"), "swap_horiz", "Swap sides", "Workspaces on the right, status icons on the left"),
                self.switch(("bar", "shadow"), "blur_on", "Shadow", "Under the bar, the frame and every panel"),
            ]),
            group("Size", "", [
                self.slide(("bar", "height"), "height", "Height", "Windows move down to make room", (32.0, 56.0), 1.0, " px"),
                self.slide(("bar", "radius"), "rounded_corner", "Corners", "The round bottom corners of each island", (6.0, 28.0), 1.0, " px"),
            ]),
            group("Pills", if pills { "" } else { "Only for the Pills style" }, [
                self.slide(("bar", "gap"), "vertical_align_top", "Float gap", "How far the pills float off the frame", (0.0, 20.0), 1.0, " px").map(|r| r.on(pills)),
            ]),
            group("Panels", "How quick settings, the window menu and notifications come out of the bar", [
                self.choose(("bar", "panels"), "view_agenda", "Panel style", panels, &[("morph", "Morph", "expand_content"), ("melt", "Melt", "water_drop")]),
            ]),
            group("Quick panel", "Wi-Fi, Bluetooth, sound and battery, out of the bar's status icons", [
                self.choose(("bar", "popouts"), "ads_click", "Opens on", opens, &[("hover", "Hover", "mouse"), ("press", "Press", "touch_app")]),
                self.slide(("bar", "popoutDelay"), "timer", "Hover delay", "", (0.0, 600.0), 20.0, " ms").filter(|_| !press),
            ]),
            group("Left island", "", [
                self.switch(("bar", "showLogo"), "apps", "Launcher logo", "The logo that opens the launcher"),
                self.slide(("bar", "workspaces"), "grid_view", "Workspaces shown", "At least this many; more appear when they have windows", (1.0, 10.0), 1.0, ""),
                self.switch(("bar", "wsJelly"), "bubble_chart", "Jelly workspace pill", "The active pill stretches thin as it slides, then springs back"),
                self.switch(("bar", "wsScroll"), "swap_vert", "Scroll to switch", "Scrolling on the workspaces moves between them"),
                self.switch(("bar", "showTitle"), "title", "Window title", "The focused app and its title"),
                self.slide(("bar", "titleWidth"), "width", "Title width", "", (60.0, 400.0), 10.0, " px").filter(|_| self.yes(("bar", "showTitle"))),
            ]),
            group("Right island", "", [
                self.switch(("bar", "tray"), "apps", "App tray", "Discord, Steam, OpenRGB… click the app, right-click its menu"),
                self.slide(("bar", "trayMax"), "more_horiz", "Tray icons before folding", "", (1.0, 12.0), 1.0, "").filter(|_| tray),
                self.switch(("bar", "trayPassive"), "visibility", "Show idle ones too", "Apps that say there's nothing to show").filter(|_| tray),
                self.slide(("bar", "rightGap"), "space_bar", "Gap between items", "Space between the icons in the right island", (0.0, 16.0), 1.0, " px"),
                self.switch(("bar", "showLabels"), "percent", "Percentages", "Volume and battery numbers next to their icons"),
                self.switch(("bar", "indicators"), "coffee", "Mode icons", "A coffee or gamepad shows while caffeine or game mode is on"),
            ]),
        ]
    }

    fn windows(&self) -> Vec<Group> {
        let (round, managed) = (self.number(("look", "rounding")), self.all["look"]["managed"] == true);
        let smooth = if round < 14.0 { format!("Shows from about 15 px corners: yours are {round:.0} px") } else { "2 is a circle; higher flows in gently, like a squircle".into() };
        let give = if managed { "Hand these back to najm/vars.lua and your hypr.lua" } else { "Your config decides now; move anything above to take over" };
        let back = row("settings_backup_restore", "Use my Hyprland config", give, Kind::Go(act(Do::Unmanage))).map(|r| r.on(managed));
        let shadow = self.yes(("look", "shadow"));
        vec![
            Group { presets: true, ..group("Presets", "One click; fine-tune below", []) },
            group("Windows", "", [
                self.slide(("look", "rounding"), "rounded_corner", "Corners", "", (0.0, 30.0), 1.0, " px"),
                self.slide(("look", "roundingPower"), "interests", "Corner smoothness", "", (1.0, 10.0), 0.5, "").map(|r| r.about(smooth)),
                self.slide(("look", "border"), "border_style", "Border", "", (0.0, 6.0), 1.0, " px"),
                self.slide(("look", "gapsIn"), "space_bar", "Gaps between windows", "", (0.0, 30.0), 1.0, " px"),
                self.slide(("look", "gapsOut"), "fit_screen", "Gaps at the edges", "With two or more windows", (0.0, 60.0), 1.0, " px"),
                self.slide(("look", "singleGaps"), "crop_free", "Gaps with one window", "A window alone on its workspace (the usual case)", (0.0, 80.0), 1.0, " px"),
                self.switch(("look", "dimInactive"), "gradient", "Dim other windows", "The one you use stands out"),
                self.slide(("look", "dimStrength"), "contrast", "Dim strength", "", (0.05, 0.7), 0.01, " %").filter(|_| self.yes(("look", "dimInactive"))),
            ]),
            group("Shadow", "", [
                self.switch(("look", "shadow"), "ev_shadow", "Window shadow", ""),
                self.slide(("look", "shadowRange"), "blur_circular", "Shadow size", "", (1.0, 60.0), 1.0, " px").filter(|_| shadow),
                self.slide(("look", "shadowPower"), "opacity", "Falloff", "Higher fades out faster", (1.0, 4.0), 1.0, "").filter(|_| shadow),
            ]),
            group("", "", [back]),
        ]
    }

    fn glass(&self) -> Vec<Group> {
        let (blur, frost, fine) = (self.yes(("look", "blur")), self.yes(("look", "shellBlur")), self.fine);
        let solid = self.number(("frame", "opacity")) >= 0.99;
        let see = if solid && frost { "At 100 % there's nothing to see through, so blur can't show" } else { "Below 100 % the shell turns to glass" };
        let behind = if frost && !blur { "Turn Blur on below too" } else { "Windows and wallpaper blur behind the shell's glass" };
        let closed = self.number(("look", "activeOpacity")) >= 1.0 && self.number(("look", "inactiveOpacity")) >= 1.0;
        let grain = if closed { "Shows on the blur behind see-through windows: yours are solid" } else { "Film grain on the blur; a little hides banding" };
        let more = row(if fine { "expand_less" } else { "tune" }, "Fine-tune", "Vibrancy, brightness, contrast, x-ray, menus", Kind::Go(act(Do::Fine)));
        vec![
            group("The shell", "Bar, frame and every panel are one surface", [
                self.slide(("frame", "opacity"), "opacity", "Opacity", see, (0.3, 1.0), 0.01, "%").map(|r| r.reset(1.0)),
                self.switch(("look", "shellBlur"), "blur_linear", "Frost what's behind it", behind),
                self.switch(("look", "shellXray"), "filter_b_and_w", "Only the wallpaper", "Blur the wallpaper behind the shell, not your windows (lighter on the GPU)").filter(|_| frost),
                self.switch(("look", "settingsGlass"), "side_navigation", "See-through sidebar", if blur { "The sidebar of this window, with what is behind it blurred" } else { "The sidebar of this window. Turn Blur on below to soften what is behind it" }),
                self.slide(("look", "settingsOpacity"), "opacity", "Sidebar opacity", "", (0.1, 0.95), 0.01, "%").map(|r| r.reset(0.55)).filter(|_| self.yes(("look", "settingsGlass"))),
                self.slide(("look", "shellIgnoreAlpha"), "deblur", "Edge", "Parts fainter than this aren't blurred: raise it if soft shadows get a blurry halo", (0.0, 0.6), 0.01, "%").map(|r| r.reset(0.2)).filter(|_| frost),
            ]),
            group("Windows", "", [
                self.slide(("look", "activeOpacity"), "select_window", "Focused window", "How solid the window you're using is", (0.3, 1.0), 0.01, " %"),
                self.slide(("look", "inactiveOpacity"), "filter_none", "Other windows", "", (0.3, 1.0), 0.01, " %"),
            ]),
            group("Blur", "One blur for everything: see-through windows, menus and the shell", [
                self.switch(("look", "blur"), "blur_on", "Blur", ""),
                self.slide(("look", "blurSize"), "lens_blur", "Blur size", "How far each pass reaches", (1.0, 20.0), 1.0, "").filter(|_| blur),
                self.slide(("look", "blurPasses"), "layers", "Passes", "Smoother, and heavier on the GPU", (1.0, 4.0), 1.0, "").filter(|_| blur),
                self.slide(("look", "blurNoise"), "grain", "Grain", grain, (0.0, 0.5), 0.005, " %").filter(|_| blur),
                more.filter(|_| blur),
                self.slide(("look", "blurVibrancy"), "palette", "Vibrancy", "Colours stay alive through the blur", (0.0, 1.0), 0.01, " %").filter(|_| blur && fine),
                self.slide(("look", "blurBrightness"), "brightness_6", "Brightness", "", (0.5, 1.5), 0.01, " %").filter(|_| blur && fine),
                self.slide(("look", "blurContrast"), "contrast", "Contrast", "", (0.5, 1.5), 0.01, " %").filter(|_| blur && fine),
                self.switch(("look", "blurXray"), "filter_b_and_w", "X-ray", "Floating windows blur only the wallpaper (cheaper)").filter(|_| blur && fine),
                self.switch(("look", "blurPopups"), "menu_open", "Blur menus and popups", "").filter(|_| blur && fine),
            ]),
        ]
    }

    fn motion(&self) -> Vec<Group> {
        let speed = self.number(("motion", "speed"));
        let pace = |name: &str, v: f64| choice(name, "", (speed - v).abs() < 0.026, act(Do::Set("motion", "speed", json!(v))));
        let paces = Kind::Choose(vec![pace("Snappy", 0.65), pace("Normal", 1.0), pace("Relaxed", 1.4)]);
        vec![
            group("Speed", "", [
                row("speed", "Pace", "A quick pick; fine-tune below", paces),
                self.slide(("motion", "speed"), "slow_motion_video", "Animation length", "Every animation's duration × this", (0.5, 1.6), 0.05, "%"),
            ]),
            group("Jelly", "", [self.slide(("motion", "deform"), "bubble_chart", "Jelly", "How much panels stretch with their speed and wobble as they land. 100% is caelestia's", (0.0, 3.0), 0.05, "%")]),
        ]
    }

    fn launcher(&self) -> Vec<Group> {
        let style = match self.word(("launcher", "wallStyle")) {
            "gallery" => "Full screen slanted cards with colour filters",
            "dock" => "A strip of thumbnails at the bottom; they swell under the pointer",
            _ => "A wide panel that drops from the clock",
        };
        let keys = "Type to search · arrows move · Tab category · Enter open · > commands · : emoji · / files · = maths · Esc clears, then closes";
        vec![
            group("Opening", "", [
                self.switch(("launcher", "hoverOpen"), "back_hand", "Open on hover", "Rest the pointer on the middle of the bottom edge. Off: drag it up, or use the shortcut"),
                self.slide(("launcher", "hoverDelay"), "timer", "Hover delay", "Longer = brushing past the bottom edge does nothing", (0.0, 800.0), 10.0, " ms").map(|r| r.on(self.yes(("launcher", "hoverOpen")))),
            ]),
            group("Look", "", [
                self.switch(("launcher", "categories"), "category", "Categories", "Chips above the search: Internet, Develop, Games, …"),
                self.choose(("launcher", "device"), "devices", "What is plugged in", "A phone, controller, USB stick or headphones, beside the apps", &[("left", "Left", ""), ("right", "Right", ""), ("off", "Off", "")]),
                self.switch(("launcher", "popIn"), "auto_awesome", "Pop in", "Apps pop in one after another when it opens"),
            ]),
            group("Wallpaper picker", "Type >wall in the launcher, or bind najm ipc wallpaper pick", [
                self.choose(("launcher", "wallStyle"), "wallpaper", "Opens as", style, &[("gallery", "Gallery", "view_carousel"), ("clock", "From the clock", "schedule"), ("dock", "Dock strip", "call_to_action")]),
                self.switch(("launcher", "wallPreview"), "preview", "Preview on the desktop", "The wallpaper you rest on shows behind; Esc puts yours back"),
            ]),
            group("Search for more", "Start what you type with one of these", [
                self.switch(("launcher", "calc"), "calculate", "Maths", "Type a sum like 2^10/3 or sqrt(2)*pi and Enter copies the answer. Start with = to force it"),
                self.switch(("launcher", "emoji"), "mood", ":  Emoji", ":fire finds 🔥; Enter copies it. The full picker is Super + ."),
                self.switch(("launcher", "files"), "folder_open", "/  Files", "/ report finds files and folders in your home; Enter opens"),
            ]),
            group("Keys", "", [row("keyboard", "In the launcher", keys, Kind::Plain)]),
        ]
    }

    fn player(&self) -> Vec<Group> {
        vec![
            group("Opening", "Super + M, or press the song in the bar", [
                self.switch(("player", "inBar"), "music_note", "Song in the bar", "Its cover and name beside the clock. Scroll on it for the volume, right-click pauses"),
                self.switch(("player", "hoverOpen"), "back_hand", "Open on hover", "Rest the pointer on the song in the bar. Off: press it"),
                self.slide(("player", "hoverDelay"), "timer", "Hover delay", "Longer = brushing past it does nothing", (0.0, 800.0), 10.0, " ms").map(|r| r.on(self.yes(("player", "hoverOpen")))),
            ]),
            group("Feel", "", [self.switch(("player", "drift"), "panorama", "Drifting cover", "The cover moves slowly while music plays")]),
        ]
    }

    fn equalizer(&self) -> Vec<Group> {
        use crate::player::{Do as Play, Tab, eq};
        let s = &self.s.settings.eq;
        let does = |d: eq::Do| Act::Player(Play::Eq(d));
        let one = |key: String, name: String, mine: bool| choice(name, if mine { "star" } else { "" }, s.preset == key, does(eq::Do::Use(key)));
        let mut all: Vec<Choice> = eq::own(s).into_iter().map(|p| one(format!("user:{}", p.0), p.0, true)).collect();
        all.extend(eq::PRESETS.iter().map(|p| one(p.0.into(), p.1.into(), false)));
        if s.preset == "custom" {
            all.insert(0, choice("Your curve", "", true, does(eq::Do::Use("custom".into()))));
        }
        vec![
            group("", "For everything you hear, on any output", [
                row("graphic_eq", "Equalizer", if s.enabled { "On: it sits between your apps and the output" } else { "Off, and nothing of it is running" }, Kind::Switch(s.enabled, does(eq::Do::Toggle))),
                row("tune", "Presets", "Drag the curve in the music player to make your own", Kind::Chips(all)),
                row("open_in_new", "Open the curve", "In the music player, under the clock", Kind::Go(Act::Player(Play::Show(Tab::Sound)))),
            ]),
            group("Feel", "", [self.switch(("eq", "sound"), "touch_app", "A soft tick", "With each step of a band, and when you choose a preset")]),
        ]
    }

    fn numbers(&self, n: Name, icon: &'static str, title: &'static str, about: &str, unit: &str, all: &[u32]) -> Option<Row> {
        let now = self.number(n) as u32;
        let name = |v: u32| if v == 0 { "None".into() } else { format!("{v}{unit}") };
        let all = all.iter().map(|v| choice(name(*v), "", now == *v, act(Do::Set(n.0, n.1, (*v).into())))).collect();
        row(icon, title, about, Kind::Choose(all))
    }
    fn write(&self, n: Name, icon: &'static str, title: &'static str, about: &str, hint: impl Into<String>) -> Option<Row> {
        row(icon, title, about, Kind::Text(self.name(n), self.p.typed(self.name(n)).unwrap_or(self.word(n)).into(), hint.into()))
    }
    fn name(&self, n: Name) -> &'static str {
        super::FIELDS.iter().find(|f| f.split_once('.') == Some(n)).copied().unwrap_or_default()
    }

    fn notifications(&self) -> Vec<Group> {
        let (usb, osd) = (self.yes(("devices", "usb")), self.yes(("osd", "enabled")));
        let tall = self.word(("osd", "position")) == "right";
        let muted: Vec<Option<Row>> = self.s.settings.notifs.muted.iter().map(|m| {
            let name = m.to_string();
            row("notifications_off", name.clone(), "", Kind::Buttons(vec![("close", false, Act::Notif(notifs::Do::Mute(name)))]))
        }).collect();
        let hint = if muted.is_empty() { "Right-click an app in the centre's filters to mute it" } else { "They never pop up, but stay in the centre" };
        let osd_time = self.slide(("osd", "timeout"), "timer", "Stays for", "", (600.0, 4000.0), 100.0, " s").map(|mut r| {
            if let Kind::Slide(s) = &mut r.kind {
                (s.scale, s.reset) = (0.001, Some(1400.0));
            }
            r
        });
        vec![
            group("Pop-ups", "Click the bell or Super + N for the centre", [
                self.switch(("notifs", "dnd"), "do_not_disturb_on", "Do not disturb", "No pop-ups; critical ones still come, everything waits in the centre"),
                self.choose(("notifs", "popupAt"), "vertical_align_top", "Pop up from", "They melt out of that island", &[("left", "Left", "west"), ("clock", "Clock", "schedule"), ("right", "Right", "east")]),
                self.slide(("notifs", "timeout"), "timer", "Stay for", "", (2.0, 20.0), 1.0, " s"),
                self.slide(("notifs", "maxPopups"), "stacks", "At most at once", "", (1.0, 5.0), 1.0, ""),
                self.switch(("notifs", "criticalStays"), "priority_high", "Critical ones stay", "Until you close them"),
                self.switch(("notifs", "privacy"), "visibility_off", "Private pop-ups", "Show only the app; read it in the centre"),
                self.switch(("notifs", "showImages"), "image", "Pictures", "Avatars and previews the app sends"),
                row("science", "Try it", "Send a test notification", Kind::Go(act(Do::Run(&["notify-send", "-a", "najm", "-A", "ok=Nice", "Hello", "This is how a pop-up looks"])))),
            ]),
            group("USB devices", "With buttons to open or eject a drive", [
                self.switch(("devices", "usb"), "usb", "Tell me when I plug something in", ""),
                self.switch(("devices", "usbRemoved"), "usb_off", "And when I unplug it", "").filter(|_| usb),
                self.switch(("devices", "usbInputs"), "keyboard", "Keyboards and mice too", "").filter(|_| usb),
                self.switch(("devices", "window"), "smartphone", "Show phones and tablets at once", "The launcher comes up when you plug one in, and leaves by itself").filter(|_| usb),
            ]),
            group("Volume & brightness pop-up", "A small level that melts out of the frame when you change them", [
                self.switch(("osd", "enabled"), "tune", "Show it", ""),
                self.choose(("osd", "position"), "place_item", "Where", if tall { "A tall bar on the right edge" } else { "A wide bar at the bottom edge" }, &[("bottom", "Bottom", "call_to_action"), ("right", "Right", "view_sidebar")]).filter(|_| osd),
                self.switch(("osd", "volume"), "volume_up", "Volume and microphone", "").filter(|_| osd),
                self.switch(("osd", "brightness"), "brightness_6", "Brightness", "").filter(|_| osd),
                self.switch(("osd", "keyboard"), "keyboard", "Keyboard layout", "When you switch between your layouts").filter(|_| osd),
                osd_time.filter(|_| osd),
            ]),
            group("Muted apps", hint, muted),
            group("History", "", [
                self.switch(("notifs", "history"), "history", "Keep them", "In the centre after they pop, and after restarts"),
                row("delete_sweep", "Clear the history", format!("{} kept", self.s.notifs.list.len()), Kind::Go(act(Do::ClearNotifs))),
            ]),
            group("Clipboard", "Super + V, or >clip in the launcher", [
                self.switch(("clip", "enabled"), "content_paste", "Remember what you copy", "Text and pictures; password managers are skipped"),
                self.slide(("clip", "max"), "format_list_numbered", "Keep", "", (20.0, 1000.0), 10.0, " items"),
                row("delete_sweep", "Clear the clipboard history", "Pinned ones stay", Kind::Go(Act::Clip(clip::Do::Clear))),
            ]),
        ]
    }

    fn capture(&self) -> Vec<Group> {
        use capture::Do::*;
        let film = self.s.capture.film.as_ref();
        let about = film.map_or("Pick what to record, then a countdown".into(), |f| format!("Recording · {}{}", f.clock(), if f.paused { " · paused" } else { "" }));
        let buttons = match film {
            None => vec![("fiber_manual_record", true, act(Do::Shoot(Open(None, true))))],
            Some(f) => vec![(if f.paused { "play_arrow" } else { "pause" }, false, Act::Capture(Pause)), ("stop", true, Act::Capture(Stop))],
        };
        let folder = self.word(("shot", "dir"));
        let codec = match self.word(("record", "codec")) {
            "h264" => "Plays everywhere",
            "hevc" => "Smaller files, newer players",
            _ => "Smallest files, needs a recent GPU",
        };
        let kind = if self.word(("record", "container")) == "mkv" { "Survives a crash mid-recording" } else { "Opens anywhere" };
        let keep = if self.s.replays() { format!("Keeping the last {} s", self.number(("record", "replaySecs"))) } else { "Off".into() };
        vec![
            group("Take one now", "najm shot [region | window | screen | now]   ·   najm record [stop | pause | replay]", [
                row("screenshot_region", "Screenshot", "Region, window or the whole screen", Kind::Buttons(vec![("screenshot_region", false, act(Do::Shoot(Open(None, false)))), ("fullscreen", false, act(Do::Shoot(Now(String::new()))))])),
                row("videocam", "Record the screen", about, Kind::Buttons(buttons)),
            ]),
            group("Screenshots", "", [
                self.choose(("shot", "mode"), "crop_free", "Starts in", "", &[("region", "Region", "screenshot_region"), ("window", "Window", "select_window"), ("screen", "Screen", "fullscreen")]),
                self.switch(("shot", "copy"), "content_copy", "Copy to the clipboard", ""),
                self.switch(("shot", "save"), "save", "Save a file", if folder.is_empty() { "Pictures/Screenshots" } else { folder }),
                self.switch(("shot", "edit"), "edit", "Open the editor afterwards", "swappy: arrows, text, blur, crop"),
                self.switch(("shot", "freeze"), "ac_unit", "Freeze the screen while choosing", "Menus and hovers stay put; off: the picture is taken live"),
                self.switch(("shot", "cursor"), "arrow_selector_tool", "Include the pointer", ""),
                self.switch(("shot", "loupe"), "zoom_in", "Magnifier", "A loupe next to the pointer while you pick a region"),
                self.choose(("shot", "ratio"), "aspect_ratio", "Region shape", "Lock the box to an aspect ratio", &[("free", "Free", ""), ("1:1", "1:1", ""), ("4:3", "4:3", ""), ("3:2", "3:2", ""), ("16:9", "16:9", ""), ("9:16", "9:16", "")]),
                self.numbers(("shot", "delay"), "timer", "Delay", "Wait before taking it (a countdown shows)", " s", &[0, 3, 5, 10]),
                self.choose(("shot", "format"), "image", "Format", "", &[("png", "PNG", ""), ("jpg", "JPG", "")]),
                self.slide(("shot", "quality"), "high_quality", "JPG quality", "", (40.0, 100.0), 1.0, "").filter(|_| self.word(("shot", "format")) == "jpg"),
                self.write(("shot", "dir"), "folder", "Screenshot folder", "", "~/Pictures/Screenshots"),
            ]),
            group("Recording", "Encoded on the graphics card, so games keep their frame rate", [
                self.switch(("record", "desktop"), "volume_up", "PC sound", ""),
                self.switch(("record", "mic"), "mic", "Microphone", ""),
                self.switch(("record", "cursor"), "arrow_selector_tool", "Show the pointer", ""),
                self.numbers(("record", "fps"), "speed", "Frame rate", "", "", &[30, 60, 120, 144]),
                self.choose(("record", "quality"), "high_quality", "Quality", "Higher = bigger files", &[("medium", "Medium", ""), ("high", "High", ""), ("very_high", "Very high", ""), ("ultra", "Ultra", "")]),
                self.choose(("record", "codec"), "movie", "Codec", codec, &[("h264", "H.264", ""), ("hevc", "HEVC", ""), ("av1", "AV1", "")]),
                self.choose(("record", "container"), "video_file", "File type", kind, &[("mp4", "MP4", ""), ("mkv", "MKV", "")]),
                self.numbers(("record", "countdown"), "timer", "Countdown", "", " s", &[0, 3, 5]),
                self.switch(("record", "copy"), "content_copy", "Copy the file when saved", "Paste it straight into a chat"),
                self.write(("record", "dir"), "folder", "Recording folder", "", "~/Videos/Recordings"),
            ]),
            group("Instant replay", "Keeps the last seconds in memory; save them with the replay icon in the bar", [
                self.switch(("record", "replay"), "replay", "Instant replay", &keep),
                self.slide(("record", "replaySecs"), "history", "Keep the last", "", (10.0, 300.0), 5.0, " s"),
            ]),
        ]
    }

    fn power(&self) -> Vec<Group> {
        let (links, awake) = (&self.s.links, self.yes(("idle", "caffeine")));
        let now = links.profile.as_str();
        let (icon, about) = match now {
            "performance" => ("bolt", "Fastest, uses the most power"),
            "power-saver" => ("energy_savings_leaf", "Slower, quieter, saves power"),
            _ if links.profiles.is_empty() => ("balance", "Not available"),
            _ => ("balance", "Fast when needed, saves power when not"),
        };
        let all = [("power-saver", "Saver", "energy_savings_leaf"), ("balanced", "Balanced", "balance"), ("performance", "Performance", "bolt")];
        let there = |k: &str| links.profiles.is_empty() || links.profiles.iter().any(|p| p == k);
        let profiles = all.iter().filter(|p| there(p.0)).map(|(k, name, icon)| choice(name.to_string(), icon, now == *k, Act::Link(crate::services::links::Do::Profile(k.to_string())))).collect();
        let mins = |k: &'static str| match self.number(("idle", k)) as i64 {
            0 => "Never".to_string(),
            m if m < 60 => format!("{m} min"),
            m if m % 60 == 0 => format!("{} h", m / 60),
            m => format!("{:.1} h", m as f64 / 60.0),
        };
        let game = self.s.game_mode;
        let gaming = if game { "Hyprland animations, blur, shadows and gaps off · wallpaper paused · instant replay off" } else { "Everything that costs frames gets out of the way" };
        let staying = if awake { "Staying awake: no lock, screen-off or sleep" } else { "The PC idles as set below" };
        vec![
            group("Power", if links.profiles.is_empty() { "Power profiles need power-profiles-daemon" } else { "" }, [
                row(icon, "Power profile", about, Kind::Choose(profiles)).map(|r| r.on(!links.profiles.is_empty())),
                row("coffee", "Caffeine", staying, Kind::Switch(awake, Act::ToggleCaffeine)),
                row("sports_esports", "Game mode", gaming, Kind::Switch(game, Act::ToggleGame)),
            ]),
            group("Battery warnings", if links.battery.is_some() { "" } else { "This computer has no battery; the last one is for you" }, [
                self.switch(("battery", "warn"), "battery_alert", "Warn when it is low", "Once when it gets low, and once more when it is almost empty").filter(|_| links.battery.is_some()),
                self.slide(("battery", "low"), "battery_2_bar", "Low at", "", (10.0, 50.0), 5.0, "").map(percents).filter(|_| links.battery.is_some()),
                self.slide(("battery", "empty"), "battery_0_bar", "Almost empty at", "", (3.0, 15.0), 1.0, "").map(percents).filter(|_| links.battery.is_some()),
                self.switch(("battery", "saver"), "energy_savings_leaf", "Save power when low", "Switches to the power saver, and back when you plug it in").filter(|_| links.battery.is_some() && !links.profiles.is_empty()),
                self.switch(("battery", "devices"), "headphones", "Headphones, mouse, keyboard", "Also when a Bluetooth device is running out"),
            ]),
            group("System monitor", "Ctrl + Shift + Esc", [
                self.switch(("monitor", "history"), "history", "Remember the last 5 minutes", "So you can open it after a lag and still see what did it. A look every 5 seconds, never on battery"),
            ]),
            group("When you're away", if awake { "Caffeine is on: none of this happens until you turn it off" } else { "Apps playing video or games hold the PC awake by themselves" }, [
                self.slide(("idle", "lockAfter"), "lock_clock", "Lock after", &mins("lockAfter"), (0.0, 60.0), 1.0, " min"),
                self.slide(("idle", "screenOffAfter"), "desktop_access_disabled", "Screen off after", &mins("screenOffAfter"), (0.0, 60.0), 1.0, " min"),
                self.slide(("idle", "sleepAfter"), "bedtime", "Sleep after", &mins("sleepAfter"), (0.0, 180.0), 5.0, " min"),
                self.switch(("idle", "warn"), "timer", "Warn before sleeping", "A 30 second countdown; moving the mouse cancels it").filter(|_| self.number(("idle", "sleepAfter")) > 0.0),
                self.switch(("idle", "lockBeforeSleep"), "lock", "Lock before sleeping", "Also when the lid closes or something else suspends the PC"),
            ]),
            group("Lock screen", "Checks your password with PAM · najm lock", [
                row("preview", "Try it", "Shows the lock screen without locking; Esc closes it", Kind::Buttons(vec![("visibility", false, Act::Lock(lock::Do::Preview(true))), ("lock", true, Act::Power("lock"))])),
                self.switch(("lock", "blur"), "blur_on", "Blur the wallpaper", "Off: your wallpaper, sharp"),
                self.slide(("lock", "dim"), "contrast", "Darken", "", (0.0, 0.8), 0.02, " %"),
                self.switch(("lock", "shapes"), "interests", "Drifting shapes", "Big slow shapes behind the clock"),
            ]),
            group("Clock", "The same everywhere: lock screen, bar and calendar", [
                self.switch(("region", "clock24"), "schedule", "24-hour clock", ""),
                self.switch(("region", "seconds"), "timer_10", "Seconds", ""),
                self.switch(("region", "showDate"), "calendar_today", "Date", "Next to the time in the bar, under it on the lock screen"),
            ]),
            group("On the lock screen", "", [
                self.switch(("lock", "showMedia"), "music_note", "What's playing", "With previous, play / pause and next"),
                self.switch(("lock", "showPower"), "power_settings_new", "Sleep, restart, shut down", "Restart and shut down ask twice"),
                self.switch(("lock", "showBattery"), "battery_full", "Battery", "").filter(|_| links.battery.is_some()),
                self.write(("lock", "greeting"), "waving_hand", "A line under your name", "", "Welcome back"),
            ]),
        ]
    }

    fn sound(&self) -> Vec<Group> {
        let a = &self.s.audio;
        let level = |on: Target, icon, title: String, about: &str, v: f32, most: f64| {
            let set: Rc<dyn Fn(f64) -> Act> = Rc::new(move |v| Act::Volume(on.clone(), v as f32));
            row(icon, title, about, Kind::Slide(Slide { value: v as f64, from: 0.0, to: most, step: 0.01, scale: 100.0, unit: " %".into(), reset: None, set }))
        };
        let (out, mic) = (a.level(), a.microphone());
        let most = self.number(("sound", "maxVolume")) / 100.0;
        let mut outputs = vec![
            level(Target::Speaker, a.icon(), a.speaker().map_or("No output".into(), |d| d.name.clone()), if out.muted { "Muted" } else { "" }, out.volume, most),
            row("volume_off", "Mute", "", Kind::Switch(out.muted, Act::Mute(Target::Speaker, !out.muted))),
        ];
        let device = |d: &crate::services::audio::Device, output: bool, on: bool, used: &str, other: &str| row(d.icon, d.name.clone(), if on { used } else { other }, Kind::One(on, Act::UseDevice(output, d.key.clone())));
        outputs.extend(a.outputs.iter().map(|d| device(d, true, d.key == a.output, "Playing here", "Click to play here")));
        let mut inputs = vec![];
        if let Some(m) = mic {
            inputs.push(level(Target::Microphone, if m.level.muted { "mic_off" } else { "mic" }, m.name.clone(), "", m.level.volume, 1.0));
            inputs.push(row("mic_off", "Mute the microphone", "", Kind::Switch(m.level.muted, Act::Mute(Target::Microphone, !m.level.muted))));
            inputs.extend(a.inputs.iter().map(|d| device(d, false, d.key == a.input, "In use", "Click to use")));
        }
        let apps: Vec<_> = a.apps.iter().map(|p| {
            let l = p.streams.first().map_or_else(Default::default, |s| s.1);
            level(Target::App(p.name.clone()), if l.muted { "volume_off" } else { "graphic_eq" }, p.name.clone(), "", l.volume, 1.0)
        }).collect();
        vec![
            group("Output", "", outputs),
            group("Microphone", if mic.is_some() { "" } else { "No microphone found" }, inputs),
            group("Apps", if apps.is_empty() { "Nothing is playing sound" } else { "" }, apps),
            group("Volume in the bar", "", [
                self.slide(("sound", "maxVolume"), "volume_up", "Loudest", if most > 1.0 { "Over-amplified: may distort" } else { "Sliders and scrolling stop here" }, (100.0, 150.0), 5.0, " ").map(percent),
                self.slide(("sound", "scrollStep"), "swap_vert", "Scroll step", "Scrolling on the volume icon", (1.0, 20.0), 1.0, " ").map(percent),
            ]),
        ]
    }

    fn night(&self) -> Vec<Group> {
        let (w, sun) = (self.s.warmth(), self.s.weather.as_ref().and_then(|w| w.sun()));
        let (on, how) = (self.yes(("night", "enabled")), self.word(("night", "schedule")));
        let at = |m: i32| format!("{:02}:{:02}", m.rem_euclid(1440) / 60, m.rem_euclid(60));
        let active = w.amount > 0.0;
        let about = match (how, sun) {
            ("sun", Some((down, up))) => format!("Sunset {} to sunrise {} where you are", at(down), at(up)),
            ("sun", None) => "Needs the weather on to know your sunset; uses the hours below until then".into(),
            ("times", _) => format!("From {} to {}", self.word(("night", "from")), self.word(("night", "to"))),
            _ => "All the time".into(),
        };
        let hours = how == "times" || how == "sun" && sun.is_none();
        let (icon, title, until) = if active { ("light_mode", "Turn off for now", format!("Comes back by itself at {}", at(w.from))) } else { ("dark_mode", "Turn on now", format!("Until {}", at(w.to))) };
        vec![
            group("Night light", "", [
                self.switch(("night", "enabled"), "nightlight", "Night light", "Warmer colours in the evening, easier on the eyes and on sleep"),
                row(icon, title, until, Kind::Go(Act::ToggleNight)).filter(|_| on && how != "always"),
                self.slide(("night", "temperature"), "thermostat", "Warmth", "Left is warmer and more orange", (2000.0, 6000.0), 100.0, " K").map(|r| r.reset(4000.0)),
            ]),
            group("When", "", [
                self.choose(("night", "schedule"), "schedule", "Schedule", &about, &[("sun", "Sunset", "wb_twilight"), ("times", "Hours", "schedule"), ("always", "Always", "all_inclusive")]),
                self.write(("night", "from"), "bedtime", "From", "24-hour, like 20:30", "20:00").filter(|_| hours),
                self.write(("night", "to"), "wb_sunny", "To", "", "07:00").filter(|_| hours),
                self.slide(("night", "fade"), "gradient", "Fade", "How slowly it warms up and cools down at the edges", (0.0, 120.0), 5.0, " min").map(|r| r.reset(30.0)).filter(|_| how != "always"),
            ]),
        ]
    }

    fn keyboard(&self) -> Vec<Group> {
        let (k, names) = (&self.s.settings.keyboard, &self.s.layout_names);
        let known = |code: &str| names.get(code.trim()).cloned().unwrap_or_else(|| code.trim().to_string());
        let code = |l: &Value| format!("{} {}", l["layout"].as_str().unwrap_or_default(), l["variant"].as_str().unwrap_or_default());
        let used = self.s.desk.layout_index;
        let n = k.layouts.len();
        let mut mine: Vec<_> = k.layouts.iter().enumerate().map(|(i, l)| {
            let (code, on) = (code(l), i == used);
            let mut buttons = vec![];
            if i > 0 {
                let mut to = k.layouts.clone();
                to.swap(i - 1, i);
                buttons.push(("arrow_upward", false, act(Do::Set("keyboard", "layouts", to.into()))));
            }
            if n > 1 {
                let mut to = k.layouts.clone();
                to.remove(i);
                buttons.push(("delete", false, act(Do::Set("keyboard", "layouts", to.into()))));
            }
            buttons.push((if on { "check_circle" } else { "radio_button_unchecked" }, on, Act::UseLayout(i)));
            row("language", known(&code), format!("{}{}", code.trim(), if on { "  ·  in use" } else { "" }), Kind::Buttons(buttons))
        }).collect();
        let find = self.p.typed("find.layout").unwrap_or_default();
        mine.push(row("add", "Add a layout", format!("{} to choose from", names.len()), Kind::Wide("find.layout", find.into(), "Arabic, French, German, de, ru…".into())));
        if !find.trim().is_empty() {
            let q = find.trim().to_lowercase();
            let mut hits: Vec<_> = names.iter().filter(|(c, name)| **c == q || name.to_lowercase().contains(&q)).collect();
            hits.sort_by_key(|(c, name)| (**c != q, !name.to_lowercase().starts_with(&q), name.len(), c.to_string()));
            mine.extend(hits.into_iter().take(12).map(|(c, name)| {
                let (layout, variant) = c.split_once(' ').unwrap_or((c, ""));
                let mut to = k.layouts.clone();
                to.push(json!({ "layout": layout, "variant": variant }));
                row("keyboard", name.clone(), c.clone(), Kind::Buttons(vec![("add", true, act(Do::Set("keyboard", "layouts", to.into())))]))
            }));
        }
        let switches = [
            ("", "Nothing"), ("grp:caps_toggle", "Caps Lock"), ("grp:alt_shift_toggle", "Alt + Shift"), ("grp:win_space_toggle", "Super + Space"), ("grp:ctrl_shift_toggle", "Ctrl + Shift"),
            ("grp:shifts_toggle", "Both Shifts"), ("grp:toggle", "Right Alt"), ("grp:lalt_toggle", "Left Alt"), ("grp:alt_caps_toggle", "Alt + Caps Lock"), ("grp:menu_toggle", "Menu"), ("grp:rctrl_toggle", "Right Ctrl"),
        ];
        let chips = switches.iter().map(|(c, name)| choice(name.to_string(), "", k.switch_key == *c, act(Do::Set("keyboard", "switchKey", (*c).into())))).collect();
        vec![
            group("Layouts", format!("On now: {}", self.s.desk.layout), mine),
            group("Switching", "", [
                row("swap_horiz", "Switch with", "Or click the layout in the bar", Kind::Chips(chips)),
                self.switch(("keyboard", "showLayout"), "translate", "Show the layout in the bar", "With two or more; click it to switch"),
            ]),
            group("Typing", "", [
                self.slide(("keyboard", "repeatDelay"), "hourglass_top", "Repeat after", "How long a key is held before it repeats", (150.0, 800.0), 10.0, " ms"),
                self.slide(("keyboard", "repeatRate"), "speed", "Repeat speed", "", (10.0, 80.0), 1.0, " a second"),
                self.switch(("keyboard", "numlock"), "dialpad", "Num Lock on at start", ""),
                row("edit_note", "Test here", "", Kind::Wide("find.test", self.p.typed("find.test").unwrap_or_default().into(), "Type to try the layout and the repeat".into())),
            ]),
        ]
    }

    fn region(&self) -> Vec<Group> {
        let (s, r) = (self.s, &self.s.settings.region);
        let time = clock::format(&s.now, if r.clock24 { "HH:mm" } else { "h:mm AP" });
        let find = self.p.typed("find.zone").unwrap_or_default();
        let mut zones = vec![row("public", self.p.zone.clone(), format!("It's {time} here"), Kind::Wide("find.zone", find.into(), "Find a city: Cairo, Riyadh, Berlin…".into()))];
        let q = find.trim().to_lowercase().replace(' ', "_");
        if q.len() > 1 {
            zones.extend(self.p.zones.iter().filter(|z| z.to_lowercase().contains(&q)).take(12).map(|z| {
                row("schedule", z.rsplit('/').next().unwrap_or(z).replace('_', " "), z.clone(), Kind::One(*z == self.p.zone, act(Do::Zone(z.clone()))))
            }));
        }
        let mut others: Vec<Option<Row>> = vec![];
        for (i, z) in r.clocks.iter().enumerate() {
            let time = clocks::there(&s.now, z).map_or("Unknown time zone".into(), |t| clock::format(&t, if r.clock24 { "HH:mm  ·  dddd" } else { "h:mm AP  ·  dddd" }));
            let less: Vec<&String> = r.clocks.iter().enumerate().filter(|(k, _)| *k != i).map(|c| c.1).collect();
            others.push(row("schedule", clocks::city(z), time, Kind::Buttons(vec![("close", false, act(Do::Set("region", "clocks", serde_json::json!(less))))])));
        }
        if r.clocks.len() < clocks::MOST {
            let find = self.p.typed("find.clock").unwrap_or_default();
            others.push(row("add", "Add a city", if r.clocks.is_empty() { "Its time shows in the calendar" } else { "" }, Kind::Wide("find.clock", find.into(), "New York, Cairo, Tokyo…".into())));
            let q = find.trim().to_lowercase().replace(' ', "_");
            if q.len() > 1 {
                others.extend(self.p.zones.iter().filter(|z| z.to_lowercase().contains(&q) && !r.clocks.contains(z)).take(8).map(|z| {
                    let more: Vec<&String> = r.clocks.iter().chain([z]).collect();
                    let time = clocks::there(&s.now, z).map_or(String::new(), |t| clock::format(&t, if r.clock24 { "HH:mm" } else { "h:mm AP" }));
                    row("public", clocks::city(z), format!("{time}  ·  {z}"), Kind::Buttons(vec![("add", true, act(Do::Set("region", "clocks", serde_json::json!(more))))]))
                }));
            }
        }
        others.push(self.switch(("region", "clocksInBar"), "width_full", "Next to the clock", "The first two, in the bar").filter(|_| !r.clocks.is_empty()));
        let on = s.settings.weather.enabled;
        let sky = match &s.weather {
            _ if !on => "Off".into(),
            Some(w) => match w.now() {
                Some(n) => format!("{:.0}°  {}  ·  {}", n.temp, n.text, w.place),
                None => w.error.clone(),
            },
            None => "Reading the sky…".into(),
        };
        let formats = ["ddd d MMM", "dddd d MMMM", "d MMM", "dd/MM/yyyy", "MM/dd/yyyy", "yyyy-MM-dd", "ddd dd.MM"];
        let formats = formats.iter().map(|f| choice(clock::format(&s.now, f), "", r.date_format == *f, act(Do::Set("region", "dateFormat", (*f).into())))).collect();
        vec![
            group("Time zone", "A small terminal asks for your password · on NixOS, time.timeZone in your config wins", zones),
            group("Clocks of other cities", "Under the calendar: click the clock", others),
            group("Weather", "From Open-Meteo: free, no account. Only the city name is sent, and only while this is on", [
                self.switch(("weather", "enabled"), "partly_cloudy_day", "Weather", &sky),
                self.write(("weather", "city"), "location_on", "City", "Empty: from your time zone", "Auto").map(|r| r.on(on)),
                self.choose(("weather", "units"), "thermostat", "Units", "", &[("metric", "°C · km/h", "public"), ("imperial", "°F · mph", "flag")]).map(|r| r.on(on)),
                self.switch(("weather", "inBar"), "schedule", "Next to the clock", "Click it for the full forecast").map(|r| r.on(on)),
            ]),
            group("Clock", "", [
                self.switch(("region", "clock24"), "schedule", "24-hour clock", &time),
                self.switch(("region", "seconds"), "timer", "Seconds", ""),
                self.switch(("region", "showDate"), "calendar_today", "Date next to the clock", ""),
                row("event", "Date", clock::format(&s.now, &r.date_format), Kind::Chips(formats)).map(|w| w.on(r.show_date)),
            ]),
        ]
    }

    fn about(&self) -> Vec<Group> {
        let file = najm_core::store::file().to_string_lossy().into_owned();
        let armed = self.p.armed;
        vec![
            group("Your settings", "", [
                row("description", "Config file", format!("{file}\nEverything here is saved there; edits to the file apply live too"), Kind::Buttons(vec![("content_copy", false, act(Do::CopyPath)), ("open_in_new", true, act(Do::OpenFile))])),
                row("restart_alt", "Reset to defaults", if armed { "Click again to reset everything" } else { "Every setting back to how it shipped" }, Kind::Reset),
            ]),
            group("How it draws", "", [
                row("water_drop", "Liquid surface", "Frame, bar and panels are one shader pass: signed distance fields with a smooth union, so they melt together", Kind::Plain),
                row("palette", "Colours", "najm's own engine: Material 3 schemes from the wallpaper; the player takes its colours from the album cover", Kind::Plain),
                row("memory", "The shell", "Written in Rust, with a small toolkit of its own on Wayland and OpenGL. It draws nothing while nothing moves", Kind::Plain),
            ]),
        ]
    }

    fn fact(&self, what: &str) -> &Value {
        self.p.facts.get(what).map_or(&Value::Null, |v| v)
    }

    fn emoji(&self) -> Vec<Group> {
        let e = &self.s.settings.emoji;
        let fonts: Vec<&str> = self.fact("fonts").as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let used = if e.font.is_empty() { fonts.first().copied().unwrap_or_default() } else { &e.font };
        let style = |f: &str| match f {
            "Noto Color Emoji" => "Google".to_string(),
            "Twitter Color Emoji" => "Twemoji".into(),
            "Apple Color Emoji" => "WhatsApp".into(),
            "OpenMoji Color" => "OpenMoji".into(),
            "Blobmoji" => "Blobs".into(),
            "SerenityOS Emoji" => "Pixel".into(),
            f => f.replace(" Color Emoji", "").replace(" Emoji", "").replace(" Color", ""),
        };
        let styles = fonts.iter().map(|f| choice(style(f), "", *f == used, act(Do::Set("emoji", "font", (*f).into())))).collect();
        let about = if fonts.len() > 1 { "The emoji font, in the picker and the rest of najm" } else { "More styles: add twitter-color-emoji, whatsapp-emoji-font, openmoji-color, noto-fonts-emoji-blob-bin or serenityos-emoji-font to your fonts" };
        let hands = ["👋", "👋🏻", "👋🏼", "👋🏽", "👋🏾", "👋🏿"].iter().enumerate().map(|(i, h)| choice(*h, "", e.skin as usize == i, act(Do::Set("emoji", "skin", i.into())))).collect();
        let giphy = e.gif_provider == "giphy";
        let (key, title, who) = if giphy { ("giphyKey", "GIPHY key", "GIPHY · a free key allows about 100 searches an hour") } else { ("klipyKey", "Klipy key", "Klipy · free, a test key allows 100 searches an hour") };
        let ready = !self.word(("emoji", key)).is_empty();
        let (site, at): (&[&str], _) = if giphy { (&["xdg-open", "https://developers.giphy.com/dashboard/"], "developers.giphy.com › Create an API key") } else { (&["xdg-open", "https://partner.klipy.com/api-keys"], "partner.klipy.com › API keys (sign up at klipy.com/developers)") };
        let take = match self.word(("emoji", "gifCopy")) {
            "link" => "Chats turn it into the GIF",
            "mp4" => "MP4: much smaller, plays the same",
            "sticker" => "Animated 512 px WebP for WhatsApp’s Create sticker",
            _ => "The animation itself, as a file",
        };
        vec![
            group("Emoji", "", [
                row("mood", "Style", about, Kind::Chips(styles)),
                row("front_hand", "Skin tone", "For hands and people. Ctrl+T in the picker switches it", Kind::Choose(hands)),
                self.switch(("emoji", "paste"), "content_paste_go", "Paste right away", "After picking, type it into the window you were in (Ctrl+V through ydotool). Off: it's only copied"),
                row("history", "Forget recent emoji", format!("{} remembered", e.recent.len()), Kind::Go(act(Do::Set("emoji", "recent", json!([]))))).map(|r| r.on(!e.recent.is_empty())),
            ]),
            group("GIFs", "Tenor's API closed in 2026; Klipy speaks the same language, GIPHY works too", [
                self.choose(("emoji", "gifProvider"), "cloud", "Search with", who, &[("klipy", "Klipy", ""), ("giphy", "GIPHY", "")]),
                self.write(("emoji", key), "key", title, if ready { "Saved on this computer only" } else { "Paste it here" }, "your key"),
                row("open_in_new", "Get a free key", at, Kind::Go(act(Do::Run(site)))),
                self.choose(("emoji", "gifCopy"), "content_copy", "Enter or a click", &format!("{take}. Right-click a GIF for all the others"), &[("gif", "GIF", ""), ("link", "Link", ""), ("mp4", "Video", ""), ("sticker", "Sticker", "")]),
                row("sticky_note_2", "Stickers", "WhatsApp only takes stickers through its own button: 😊 › Stickers › Create, then pick the file. Telegram: send the .webm to @Stickers. All are kept in Pictures › Stickers", Kind::Go(act(Do::Run(&["sh", "-c", "xdg-open ~/Pictures/Stickers"])))),
                self.choose(("emoji", "rating"), "shield", "Content", "The most a result may be rated", &[("g", "G", ""), ("pg", "PG", ""), ("pg-13", "PG-13", ""), ("r", "R", "")]),
            ]),
        ]
    }

    fn themed(&self) -> Vec<Group> {
        let (all, c) = (self.fact("theme"), &self.s.settings.colors);
        let list = |k: &str| all[k].as_array().cloned().unwrap_or_default();
        let name = |a: &Value| a["name"].as_str().unwrap_or_default().to_string();
        let (there, missing): (Vec<Value>, Vec<Value>) = list("apps").into_iter().partition(|a| a["installed"] == true);
        let is_on = |a: &Value| c.apps && !c.apps_off.iter().any(|o| a["key"] == o.as_str());
        let n = there.iter().filter(|a| is_on(a)).count();
        let about = if c.apps { format!("{n} of {} apps get your colours on every wallpaper or scheme change", there.len()) } else { "Off: apps keep whatever najm last wrote; switch an app off below to undo it".into() };
        let one = |a: &Value| {
            let key = a["key"].as_str().unwrap_or_default().to_string();
            let (icon, what) = match key.as_str() {
                "kitty" => ("terminal", "Terminal colours and the 16 ANSI colours every terminal app uses"),
                "gtk" => ("widgets", "GTK 3 / 4 apps, the dark / light preference and the cursor"),
                "zen" => ("public", "Toolbars, tabs, url bar and menus, on its next start"),
                "nvim" => ("code", "Editor, statusline and syntax, live"),
                "zed" => ("edit_note", "A najm theme that Zed reloads live"),
                "strata" => ("folder_open", "The file manager and its file picker"),
                "telegram" => ("send", "Colours and a star-sky chat background (najm setup telegram once)"),
                "vesktop" => ("forum", "Discord through Vencord's theme folder, live"),
                "swayimg" => ("image", "Viewer and gallery background, thumbnails, text, on its next start"),
                "cava" => ("graphic_eq", "Bar gradient in the terminal visualiser, live"),
                "yazi" => ("folder_special", "Terminal file manager and its code previews, on its next start"),
                "mpv" => ("movie", "Video controls and messages, on its next start"),
                "fuzzel" => ("search", "Launcher colours, on its next start"),
                _ => ("apps", ""),
            };
            let on = is_on(a);
            let state = if !on { "off" } else if a["applied"] != true { "not written yet" } else if a["live"] == true { "live" } else { "next start" };
            row(icon, name(a), format!("{what}  ·  {state}"), Kind::Switch(on, act(Do::Themed(key, !on)))).map(|r| r.on(c.apps))
        };
        let names = |all: &[Value]| all.iter().map(name).collect::<Vec<_>>().join(" · ");
        let along = list("terminal");
        let mut out = vec![
            group("Your apps follow the colours", "", [
                self.switch(("colors", "apps"), "palette", "Theme apps", &about),
                row("sync", "Apply now", "Write the current colours to every app that's on", Kind::Go(act(Do::ApplyTheme))).map(|r| r.on(c.apps)),
            ]),
            group("Apps", "Off takes najm's colours out of the app again", there.iter().map(one)),
        ];
        if !along.is_empty() {
            out.push(group("Follow the terminal by themselves", "They use Kitty's 16 colours, so they change with it", [row("terminal", names(&along), "Nothing to switch: keep Kitty on above and these come along", Kind::Plain)]));
        }
        if !missing.is_empty() {
            out.push(group("Not installed", "", [row("download", names(&missing), "najm themes these as soon as you install them", Kind::Plain)]));
        }
        out.push(group("Setup", "Run once in a terminal", [row("build", "najm setup terminal · nvim · telegram", "Put najm's configs in place. Telegram needs one Apply click, after that it follows by itself", Kind::Plain)]));
        out
    }

    fn apps(&self) -> Vec<Group> {
        let roles = &self.fact("apps")["roles"];
        let one = |(key, icon, title, about): &(&'static str, &'static str, &'static str, &'static str)| {
            let r = roles.as_array().into_iter().flatten().find(|r| r["key"] == *key);
            let current = if *key == "terminal" { self.s.settings.apps.terminal.as_str() } else { r.and_then(|r| r["current"].as_str()).unwrap_or_default() };
            let all: Vec<&Value> = r.and_then(|r| r["choices"].as_array()).into_iter().flatten().collect();
            let about = match r {
                None => "…",
                Some(_) if all.is_empty() => "No app for this is installed",
                _ => about,
            };
            let pick = |a: &&Value| {
                let word = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                let sign = if a["terminal"] == true { "terminal" } else { "" };
                Choice { app: word("icon"), ..choice(word("name"), sign, word("id") == current, act(Do::UseApp(key.to_string(), word("id")))) }
            };
            row(icon, *title, about, if all.is_empty() { Kind::Plain } else { Kind::Chips(all.iter().map(pick).collect()) })
        };
        let day = [
            ("browser", "public", "Web browser", "Links, web pages · Super + B"), ("terminal", "terminal", "Terminal", "Super + Enter, and apps that run in one"),
            ("files", "folder", "Files", "Folders · Super + E"), ("editor", "edit_note", "Text editor", "Text, code, config files · Super + C"),
        ];
        let open = [
            ("images", "image", "Pictures", "PNG, JPEG, WebP, GIF, SVG"), ("video", "movie", "Videos", "MP4, MKV, WebM"), ("music", "music_note", "Music", "MP3, FLAC, OGG"),
            ("pdf", "picture_as_pdf", "PDF", "Documents"), ("mail", "mail", "Mail", "mailto: links"),
        ];
        vec![
            group("Every day", "Your choice opens everywhere: links from any app, files from the file manager", day.iter().map(one)),
            group("Files you open", "", open.iter().map(one)),
        ]
    }

    fn tablet(&self) -> Vec<Group> {
        let (s, t, f) = (self.s, &self.s.settings.tablet, self.fact("tablet"));
        let on = s.desk.output(crate::services::tablet::OUTPUT).is_some();
        let gone = f["installed"] == false;
        let about = if gone {
            "Sunshine isn't installed: NixOS services.sunshine.enable = true, then rebuild"
        } else if s.tablet_busy {
            if on { "Turning off…" } else { "Turning on…" }
        } else if !s.tablet_error.is_empty() {
            &s.tablet_error
        } else if on && f["running"] == true {
            "Ready: open Moonlight on the tablet and tap this PC › Desktop"
        } else if on {
            "The screen is there; Sunshine is starting…"
        } else {
            "Off"
        };
        let addresses = f["addresses"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join("  ·  ");
        let sizes = [(1920, 1200), (1680, 1050), (1440, 900), (1280, 800)].iter().map(|(w, h)| {
            let both = serde_json::Map::from_iter([("width".to_string(), json!(w)), ("height".to_string(), json!(h))]);
            choice(format!("{w} × {h}"), "", (t.width, t.height) == (*w, *h), Act::Set("tablet", both.into()))
        }).collect();
        let scales = [1.0, 1.25, 1.5, 1.75, 2.0].iter().map(|k| choice(format!("{:.0}%", k * 100.0), "", (t.scale - k).abs() < 0.01, act(Do::Set("tablet", "scale", json!(k))))).collect();
        let moon = format!("Resolution: {} × {} (or Native) · Frame rate: {} FPS · Touch: turn off “Use touchscreen as a virtual trackpad” so a tap clicks where you touch", t.width, t.height, t.refresh);
        vec![
            group("Tablet as a second screen", "Sunshine streams a virtual screen to Moonlight on the tablet", [
                row("tablet_android", "Second screen", about, Kind::Switch(on, Act::ToggleTablet)).map(|r| r.on(!gone && !s.tablet_busy)),
                row("link", "Pair the tablet (once)", "Opens Sunshine in your browser: make a login the first time, then type the PIN Moonlight shows", Kind::Go(act(Do::Run(&["xdg-open", "https://localhost:47990/pin"])))),
                row("lan", "If Moonlight doesn't see this PC", format!("Add it by address: {addresses}"), Kind::Plain).filter(|_| !addresses.is_empty()),
            ]),
            group("The screen", "Changes apply right away while it's on", [
                self.choose(("tablet", "side"), "view_quilt", "Where it sits", "Move the mouse off that edge of your screen to reach it", &[("left", "Left", ""), ("right", "Right", ""), ("above", "Above", ""), ("below", "Below", "")]),
                row("aspect_ratio", "Resolution", "The Tab A9+ is 1920 × 1200; lower is lighter over Wi-Fi", Kind::Chips(sizes)),
                self.numbers(("tablet", "refresh"), "speed", "Frame rate", "Set the same in Moonlight. 90 is smoother, and needs a good 5 GHz Wi-Fi or the cable", "", &[30, 60, 90]),
                row("zoom_in", "Scale", "How big things look on the tablet", Kind::Chips(scales)),
            ]),
            group("In Moonlight, on the tablet", "", [
                row("settings", "Moonlight's settings (gear icon)", moon, Kind::Plain),
                row("usb", "Over a USB cable", "Plug the tablet in, turn on Settings › Connections › Mobile hotspot and tethering › USB tethering, then add this PC in Moonlight by the address marked USB above", Kind::Plain),
            ]),
        ]
    }

    fn rgb(&self) -> Vec<Group> {
        let (r, f) = (&self.s.settings.rgb, self.fact("rgb"));
        let (devices, look) = (f["devices"].as_array(), &f["look"]);
        let mut all: Vec<(&Value, &Value)> = vec![];
        for d in devices.into_iter().flatten() {
            all.extend(d["zones"].as_array().into_iter().flatten().map(|z| (d, z)));
        }
        let lit = |z: &Value| z["leds"].as_u64().unwrap_or(0);
        let keys: Vec<String> = all.iter().filter(|z| lit(z.1) > 0).filter_map(|z| Some(z.1["key"].as_str()?.to_string())).collect();
        let about = if devices.is_some() { format!("Through OpenRGB · {} zones found", keys.len()) } else { "OpenRGB's server isn't answering: start OpenRGB with its SDK server on".into() };
        let from = match r.source.as_str() {
            "wallpaper" => "The colours the wallpaper is made of, at full LED brightness",
            "scheme" => "Your scheme's primary, tertiary and secondary",
            "accent" => "Just the accent colour",
            _ => "Colours you pick",
        };
        let style = match r.style.as_str() {
            "gradient" => "One smooth blend from end to end",
            "mirror" => "Blends to the middle and back, symmetric",
            "stripes" => "Blocks of each colour, no blending",
            _ => "Every LED the same colour",
        };
        let custom = |all: Vec<String>| act(Do::Set("rgb", "custom", all.into()));
        let mut mine: Vec<Option<Row>> = vec![];
        if r.source == "custom" {
            for (i, (c, name)) in r.custom.iter().zip(super::COLOURS).enumerate() {
                let shown = self.p.typed(name).unwrap_or(c).to_string();
                mine.push(row("colorize", format!("Colour {}", i + 1), "", Kind::Text(name, shown, "#rrggbb".into())).map(|r| r.dots(&json!([c]))));
            }
            let mut buttons = vec![];
            if r.custom.len() > 1 {
                buttons.push(("remove", false, custom(r.custom[..r.custom.len() - 1].to_vec())));
            }
            if r.custom.len() < 8 {
                buttons.push(("add", true, custom([r.custom.clone(), vec!["#ffffff".into()]].concat())));
            }
            mine.push(row("format_color_fill", "One more, or one less", "Up to 8, in order along the LEDs", Kind::Buttons(buttons)));
        }
        let mut colours = vec![self.choose(("rgb", "source"), "palette", "From", from, &[("wallpaper", "Wallpaper", "wallpaper"), ("scheme", "Scheme", "palette"), ("accent", "Accent", "circle"), ("custom", "Mine", "colorize")]).map(|r| r.dots(&look["stops"]))];
        colours.extend(mine);
        colours.push(self.switch(("rgb", "sortHue"), "gradient", "Flow around the colour wheel", "Sorts the wallpaper's colours by hue so the LEDs sweep through the spectrum between them").filter(|_| r.source == "wallpaper"));
        let zone = |(d, z): &(&Value, &Value)| {
            let key = z["key"].as_str().unwrap_or_default().to_string();
            let n = lit(z);
            let on = n > 0 && (r.targets.is_empty() || r.targets.contains(&key));
            let about = format!("{} · {}", d["name"].as_str().unwrap_or_default(), if n > 0 { format!("{n} LEDs") } else { "no LEDs: set its size in OpenRGB first".into() });
            let mut to = if r.targets.is_empty() { keys.clone() } else { r.targets.clone() };
            if on { to.retain(|k| *k != key) } else { to.push(key.clone()) }
            let shown = look["zones"].as_array().into_iter().flatten().find(|s| s["key"] == key.as_str()).map_or(Value::Null, |s| s["colors"].clone());
            row(if n > 1 { "linear_scale" } else { "lightbulb" }, z["name"].as_str().unwrap_or_default(), about, Kind::Switch(on, act(Do::Set("rgb", "targets", to.into())))).map(|w| w.on(n > 0).dots(&shown))
        };
        let mut zones: Vec<Option<Row>> = all.iter().map(zone).collect();
        if zones.is_empty() {
            zones.push(row("info", if devices.is_some() { "No RGB devices" } else { "Can't reach OpenRGB" }, "NixOS: services.hardware.openrgb.enable = true · elsewhere: run openrgb --server", Kind::Plain));
        }
        vec![
            group("RGB lighting", "", [
                self.switch(("rgb", "enabled"), "lightbulb", "Lights follow the wallpaper", &about).map(|w| w.dots(&look["sample"])),
                row("refresh", "Look again", "Look for devices, and what they would show", Kind::Go(act(Do::Fetch("rgb")))),
            ]),
            group("Colours", "", colours),
            group("Look", "", [
                self.choose(("rgb", "style"), "linear_scale", "Style", style, &[("gradient", "Gradient", ""), ("mirror", "Mirror", ""), ("stripes", "Stripes", ""), ("solid", "Solid", "")]),
                self.switch(("rgb", "reverse"), "swap_horiz", "Reverse", "Start the gradient from the other end of the strip"),
                self.slide(("rgb", "brightness"), "brightness_6", "Brightness", "How bright the LEDs shine", (0.05, 1.0), 0.05, "%").map(|r| r.reset(1.0)),
                self.slide(("rgb", "vivid"), "water_drop", "Vividness", "Least saturation for each colour, so pale wallpapers still glow (grey stays white)", (0.0, 1.0), 0.05, "%").map(|r| r.reset(0.75)),
                self.slide(("rgb", "hue"), "rotate_right", "Hue", "Turn every colour around the colour wheel", (-180.0, 180.0), 5.0, "°").map(|r| r.reset(0.0)),
            ]),
            group("Zones", "Each zone gets the whole gradient over its own LEDs", zones),
            group("Connection", "", [self.write(("rgb", "address"), "lan", "OpenRGB server", "Address of its SDK server; empty means this computer", "127.0.0.1:6742")]),
        ]
    }

    pub fn online(&self) -> (&'static str, &'static str, String) {
        let l = &self.s.links;
        match (&l.wired, &l.wifi.network) {
            (Some(e), _) if e.connected => ("lan", "You're online", format!("Through the cable  ·  {}", if e.address.is_empty() { &e.interface } else { &e.address })),
            (_, Some(n)) => (n.icon(), "You're online", format!("Through Wi-Fi  ·  {}", n.name)),
            _ => ("cloud_off", "Offline", "No network connection".into()),
        }
    }
    fn wired_words(&self) -> String {
        match &self.s.links.wired {
            None => "No wired adapter".into(),
            Some(e) if e.connected => format!("Connected{}", if e.address.is_empty() { String::new() } else { format!("  ·  {}", e.address) }),
            Some(e) if e.busy => "Connecting…".into(),
            Some(e) => if e.cable { "Cable plugged in" } else { "Cable unplugged" }.into(),
        }
    }
    pub fn connections(&self) -> Group {
        use crate::services::links::Do as Link;
        let l = &self.s.links;
        let (w, b) = (&l.wifi, &l.bluetooth);
        let to = |page| act(Do::Page(page));
        group("Networks", "", [
            row(w.network.as_ref().map_or(if w.on { "wifi" } else { "wifi_off" }, |n| n.icon()), "Wi-Fi", self.s.wifi_words(), Kind::Open(to("wifi"), vec![], w.there.then(|| (self.s.wifi_on(), Act::Link(Link::WifiOn(!self.s.wifi_on())))))),
            row(self.blue_icon(), "Bluetooth", self.s.blue_words(), Kind::Open(to("bluetooth"), vec![], b.there.then(|| (self.s.blue_on(), Act::Link(Link::BluetoothOn(!self.s.blue_on())))))),
            row("lan", "Ethernet", self.wired_words(), Kind::Open(to("ethernet"), vec![], None)),
        ])
    }

    fn wifi(&self) -> Vec<Group> {
        use crate::services::links::Do as Link;
        let (w, p) = (&self.s.links.wifi, self.p);
        let run = |c: &[&str]| act(Do::Program(c.iter().map(|s| s.to_string()).collect(), ""));
        let main = group("", "", [row(w.network.as_ref().map_or("wifi", |n| n.icon()), "Wi-Fi", self.s.wifi_words(), Kind::Switch(self.s.wifi_on(), Act::Link(Link::WifiOn(!self.s.wifi_on())))).map(|r| r.on(w.there))]);
        if !w.on || !w.there {
            return vec![main];
        }
        let (mut now, mut saved, mut others) = (vec![], vec![], vec![]);
        for n in &w.around {
            let asked = p.joining == n.name;
            let about = match (n.connected, n.known, n.secured) {
                (true, _, true) => format!("Connected  ·  signal {}%  ·  secured", n.strength),
                (true, _, false) => format!("Connected  ·  signal {}%  ·  open: others can listen in", n.strength),
                (_, true, _) => format!("Saved  ·  signal {}%", n.strength),
                (_, _, true) => format!("Needs a password  ·  signal {}%", n.strength),
                _ => format!("Open, no password  ·  signal {}%", n.strength),
            };
            let mut buttons = vec![];
            if n.known {
                buttons.push(("delete", false, run(&["nmcli", "connection", "delete", "id", &n.name])));
            }
            let how = if n.connected { Act::Link(Link::LeaveWifi) } else if n.known || !n.secured { Act::Link(Link::Join(n.clone())) } else { act(Do::Joining(n.name.clone())) };
            buttons.push((if n.connected { "link_off" } else if asked { "close" } else { "arrow_forward" }, !n.connected && !asked, how));
            let to = if n.connected { &mut now } else if n.known { &mut saved } else { &mut others };
            to.push(row(n.icon(), n.name.clone(), about, Kind::Buttons(buttons)));
            if asked {
                let about = if p.trouble.is_empty() { "Enter joins".into() } else { p.trouble.clone() };
                to.push(row("key", format!("Password for {}", n.name), about, Kind::Wide("find.wifi", p.typed("find.wifi").unwrap_or_default().into(), "Password".into())));
            }
        }
        others.push(row("refresh", "Look again", "Networks come and go; this asks for a new list", Kind::Go(run(&["nmcli", "device", "wifi", "rescan"]))));
        let some = |title, rows: Vec<Option<Row>>| (!rows.is_empty()).then(|| group(title, "", rows));
        [Some(main), some("Connected", now), some("Saved", saved), some("Nearby", others)].into_iter().flatten().collect()
    }

    fn ethernet(&self) -> Vec<Group> {
        use crate::services::links::Do as Link;
        let Some(e) = &self.s.links.wired else {
            return vec![group("", "", [row("lan", "Ethernet", "No wired adapter", Kind::Plain)])];
        };
        let fact = |icon, title: &str, value: String| row(icon, title, value.clone(), Kind::Buttons(vec![("content_copy", false, act(Do::Copy(value.clone())))])).filter(|_| !value.is_empty());
        // NOTE: One wrong press here takes the internet away.
        let sure = self.p.sure || !e.connected;
        let press = if sure { Act::Link(Link::Wired(!e.connected)) } else { act(Do::Sure(true)) };
        let about = match (e.connected && self.p.sure, self.s.links.wifi.on && self.s.links.wifi.network.is_some()) {
            (true, false) => "This is your only connection. Press again to cut it".into(),
            (true, true) => "Press again to turn it off; Wi-Fi takes over".into(),
            _ => self.wired_words(),
        };
        let mut rows = vec![row("lan", "Ethernet", about, Kind::Switch(e.connected, press)).map(|r| r.on(e.cable && !e.busy))];
        let mut facts = vec![];
        if e.connected {
            let speed = if e.speed >= 1000 { format!("{} Gbit/s", e.speed as f32 / 1000.0) } else { format!("{} Mbit/s", e.speed) };
            facts = vec![
                fact("tag", "Address", e.address.clone()),
                fact("router", "Router", e.gateway.clone()),
                fact("dns", "Name servers", e.names.join(", ")),
                row("speed", "Speed of the cable", speed, Kind::Plain).filter(|_| e.speed > 0),
                row("settings_ethernet", "Adapter", e.interface.clone(), Kind::Plain),
            ];
        } else if !e.cable {
            rows.push(row("info", "Nothing at the other end", "Plug the cable in on both sides, and see that the router is on", Kind::Plain));
        }
        let mut all = vec![group("", "", rows)];
        if !facts.is_empty() {
            all.push(group("Details", "", facts));
        }
        all
    }

    fn blue_icon(&self) -> &'static str {
        let b = &self.s.links.bluetooth;
        if !b.on { "bluetooth_disabled" } else if b.used().next().is_some() { "bluetooth_connected" } else { "bluetooth" }
    }
    pub fn blue_device(&self) -> Option<&crate::services::links::Paired> {
        let b = &self.s.links.bluetooth;
        b.devices.iter().find(|d| d.path == self.p.device && !d.path.is_empty() && b.on)
    }
    pub fn blue_state(&self, d: &crate::services::links::Paired) -> String {
        let trouble = self.s.blue_trouble.as_ref().filter(|t| t.0 == d.path);
        match (self.s.pairing.get(&d.path), trouble) {
            (Some(true), _) => "Connecting…".into(),
            (Some(false), _) => "Disconnecting…".into(),
            (None, Some(t)) => t.1.clone(),
            _ if d.blocked => "Blocked".into(),
            _ if d.connected => {
                let way = self.s.audio.headsets.iter().find(|h| h.address == d.address).and_then(|h| h.ways.iter().find(|w| w.0 == h.way)).map(|w| w.1.clone());
                let all = [Some("Connected".to_string()), d.battery.map(|n| format!("battery {n}%")), way];
                all.into_iter().flatten().collect::<Vec<_>>().join("  ·  ")
            }
            _ => "Not connected".into(),
        }
    }
    fn bluetooth(&self) -> Vec<Group> {
        use crate::services::links::Do as Link;
        let b = &self.s.links.bluetooth;
        if let Some(d) = self.blue_device() {
            return self.device(d);
        }
        let main = group("", "", [row(self.blue_icon(), "Bluetooth", self.s.blue_words(), Kind::Switch(self.s.blue_on(), Act::Link(Link::BluetoothOn(!self.s.blue_on())))).map(|r| r.on(b.there))]);
        if !b.on || !b.there {
            return vec![main];
        }
        let busy = |path: &str| self.s.pairing.contains_key(path);
        let mine = b.devices.iter().map(|d| {
            let link = (if d.connected { "link_off" } else { "link" }, !d.connected, Act::Link(Link::Pair(d.path.clone(), !d.connected)));
            row(d.icon, d.name.clone(), self.blue_state(d), Kind::Open(act(Do::Device(d.path.clone())), if busy(&d.path) || d.blocked { vec![] } else { vec![link] }, None))
        });
        let mine = group("Your devices", "Press one for its sound, name and more", mine);

        let looking = if b.looking { "Looking… put your device in pairing mode: often a long press on its Bluetooth button" } else { "Headphones, controllers, phones, keyboards…" };
        let mut new = vec![row("bluetooth_searching", "Search for devices", looking, Kind::Switch(b.looking, Act::Link(Link::Look(!b.looking))))];
        for d in &b.nearby {
            let near = ["", "Far away", "In reach", "Close", "Very close"][d.strength.min(4) as usize];
            let trouble = self.s.blue_trouble.as_ref().filter(|t| t.0 == d.path).map(|t| t.1.clone());
            let about = if busy(&d.path) { "Pairing…".into() } else { trouble.unwrap_or(near.into()) };
            let pair = if busy(&d.path) { vec![] } else { vec![("add_link", true, Act::Link(Link::PairNew(d.path.clone())))] };
            new.push(row(d.icon, d.name.clone(), about, Kind::Buttons(pair)));
        }
        let visible = if b.visible { "Others can find it now; this ends by itself after 3 minutes" } else { "To pair from the other side, for example from your phone" };
        let own = self.p.typed("find.btname").unwrap_or(&b.name).to_string();
        let this = group("This computer", "", [
            self.switch_row("visibility", "Let others find it", visible, b.visible, Act::Link(Link::Visible(!b.visible))),
            row("badge", "Its name", "What others see; Enter keeps it", Kind::Text("find.btname", own, "Name".into())),
        ]);
        let mut all = vec![main];
        if !b.devices.is_empty() {
            all.push(mine);
        }
        all.extend([group("Add a device", "", new), this]);
        all
    }
    fn switch_row(&self, icon: &'static str, title: &'static str, about: &str, on: bool, a: Act) -> Option<Row> {
        row(icon, title, about, Kind::Switch(on, a))
    }
    fn device(&self, d: &crate::services::links::Paired) -> Vec<Group> {
        use crate::services::links::Do as Link;
        let busy = self.s.pairing.contains_key(&d.path);
        let link = self.switch_row(if d.connected { "link" } else { "link_off" }, "Connected", if d.blocked { "Unblock it first" } else { "" }, d.connected, Act::Link(Link::Pair(d.path.clone(), !d.connected)));
        let connection = group("Connection", "", [
            link.map(|r| r.on(!busy && !d.blocked)),
            self.switch_row("autorenew", "Connect by itself", "Whenever it is on and close by", d.trusted, Act::Link(Link::Trust(d.path.clone(), !d.trusted))),
            self.switch_row("block", "Block", "It can't connect until you unblock it", d.blocked, Act::Link(Link::Block(d.path.clone(), !d.blocked))),
        ]);
        let sound = self.s.audio.headsets.iter().find(|h| h.address == d.address && h.ways.len() > 1).map(|h| {
            let ways = h.ways.iter().map(|(key, name)| choice(name.clone(), if name.starts_with("Calls") { "mic" } else { "music_note" }, h.way == *key, Act::UseHeadset(h.key.clone(), key.clone()))).collect();
            let calls = h.ways.iter().any(|w| w.0 == h.way && w.1.starts_with("Calls"));
            let about = if calls { "Its microphone works, but music sounds like a phone call" } else { "Best sound; its microphone is off. Choose Calls to use it" };
            group("Sound", "", [row("headphones", "How it is used", about, Kind::Chips(ways))])
        });
        let name = self.p.typed("find.btdevice").unwrap_or(&d.name).to_string();
        let sure = self.p.sure;
        let forget = if sure { act(Do::ForgetDevice(d.path.clone())) } else { act(Do::Sure(true)) };
        let this = group("This device", "", [
            row("edit", "Name", "Only on this computer; Enter keeps it", Kind::Text("find.btdevice", name, d.address.clone())),
            row("tag", "Address", d.address.clone(), Kind::Buttons(vec![("content_copy", false, act(Do::Copy(d.address.clone())))])),
            row(if sure { "delete_forever" } else { "delete" }, if sure { "Sure? Press again" } else { "Forget this device" }, "It will need pairing again", Kind::Go(forget)),
        ]);
        [Some(connection), sound, Some(this)].into_iter().flatten().collect()
    }

    fn shortcuts(&self) -> Vec<Group> {
        let f = self.fact("binds");
        let q = self.p.typed("find.keys").unwrap_or_default().trim().to_lowercase();
        let all = |k: &str| f[k].as_array().cloned().unwrap_or_default();
        let (binds, clash) = (all("binds"), all("conflicts"));
        let note = if clash.is_empty() { format!("{} shortcuts · Hyprland config: najm hypr", binds.len()) } else { format!("{} clash: fix them below", clash.len()) };
        let checked = self.fact("check").as_str().unwrap_or("Errors, clashing shortcuts, missing apps (najm hypr check)");
        let mut out = vec![group("Shortcuts", note, [
            row("search", "Find a shortcut", "By what it does, or its keys", Kind::Wide("find.keys", self.p.typed("find.keys").unwrap_or_default().into(), "terminal, screenshot, super + q…".into())),
            row("health_and_safety", "Check the config", checked, Kind::Buttons(vec![("refresh", false, act(Do::Cli(vec!["hypr".into(), "reload".into()], "binds"))), ("troubleshoot", true, act(Do::Fetch("check")))])),
        ])];
        for g in all("groups") {
            let name = g.as_str().unwrap_or_default();
            let icon = match name {
                "Shell" => "dashboard",
                "Apps" => "apps",
                "Windows" => "select_window",
                "Focus & move" => "open_with",
                "Workspaces" => "view_column",
                "Capture" => "screenshot_region",
                "Media" => "music_note",
                "Fn keys" => "keyboard_alt",
                "System" => "settings_power",
                _ => "keyboard",
            };
            let rows: Vec<Option<Row>> = binds.iter().filter(|b| b["group"] == g).filter_map(|b| {
                let (id, about) = (b["id"].as_str()?, b["desc"].as_str()?);
                let keys: Vec<String> = b["keys"].as_array().into_iter().flatten().filter_map(|k| Some(k.as_str()?.to_string())).collect();
                if !q.is_empty() && !about.to_lowercase().contains(&q) && !keys.join(" ").to_lowercase().contains(&q) && !id.contains(&q) {
                    return None;
                }
                let rec = self.p.recording.as_ref().is_some_and(|r| r.0 == id);
                let changed = b["changed"] == true;
                let clashes = keys.iter().any(|k| clash.iter().any(|c| c["keys"].as_str().is_some_and(|c| super::same_keys(c, k))));
                let say = if rec { "Press the new shortcut · Esc cancels · Backspace removes it" } else if clashes { "Clashes with another one" } else if keys.is_empty() { "Off" } else if changed { "Changed by you" } else { "" };
                let fixed = keys.iter().any(|k| k.contains("{ws}"));
                Some(row(icon, about, say, Kind::Keys(id.into(), keys, changed, !fixed)))
            }).collect();
            if !rows.is_empty() {
                out.push(group(crate::prefs::GROUPS.iter().find(|g| **g == name).copied().unwrap_or("Others"), "", rows));
            }
        }
        out
    }

    fn plugin(&self) -> Vec<Group> {
        let Some(v) = self.p.plugin.as_ref().and_then(|id| self.p.plugin_info(id)) else { return vec![] };
        let word = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let list = |k: &str| v[k].as_array().cloned().unwrap_or_default();
        let (id, on, builtin, there) = (word("id"), v["enabled"] == true, v["builtin"] == true, v["installed"] == true);
        let on = if builtin { self.all["plugins"][&id] == true } else { on };
        let mut out = vec![];
        let own = word("page");
        if there && !own.is_empty() {
            let page = super::PAGES.iter().find(|p| p.key == own);
            out.push(group("Settings", "", [page.and_then(|p| row("tune", p.title, if on { p.about } else { "Turn it on to change its settings" }, Kind::Go(act(Do::Page(p.key))))).map(|r| r.on(on))]));
        } else if there && !list("settings").is_empty() {
            let chosen = &self.p.facts.get("plugins").map_or(Value::Null, |f| f["settings"][&id].clone());
            let one = |s: &Value| {
                let text = |k: &str| s[k].as_str().unwrap_or_default().to_string();
                let key = text("key");
                let now = chosen.get(&key).unwrap_or(&s["default"]).clone();
                let set = |v: Value| act(Do::PluginSet(id.clone(), key.clone(), v));
                let icon = crate::plugins::sign(&text("icon"), "tune");
                let kind = match s["type"].as_str()? {
                    "toggle" => Kind::Switch(now == true, set((now != true).into())),
                    "slider" => {
                        let n = |k: &str, or: f64| s[k].as_f64().unwrap_or(or);
                        let (id, key) = (id.clone(), key.clone());
                        let set: Rc<dyn Fn(f64) -> Act> = Rc::new(move |v| act(Do::PluginSet(id.clone(), key.clone(), if v.fract() == 0.0 { json!(v as i64) } else { json!(v) })));
                        Kind::Slide(Slide { value: now.as_f64().unwrap_or(0.0), from: n("from", 0.0), to: n("to", 100.0), step: n("step", 1.0), scale: 1.0, unit: text("unit"), reset: s["default"].as_f64(), set })
                    }
                    "choice" => Kind::Chips(s["options"].as_array()?.iter().map(|o| choice(o.as_str().unwrap_or_default(), "", *o == now, set(o.clone()))).collect()),
                    _ => return None,
                };
                row(icon, text("title"), text("subtitle"), kind).map(|r| r.on(on))
            };
            out.push(group("Settings", if on { "" } else { "Turn it on to change them" }, list("settings").iter().map(one)));
        }
        out.push(group("What it adds", "", list("adds").iter().filter_map(|a| a.as_str().map(|a| {
            let l = a.to_lowercase();
            let icon = if l.contains("tile") { "grid_view" } else if l.contains("super") { "keyboard" } else if l.contains("settings") { "tune" } else if l.contains('>') || l.contains(':') || l.contains("launcher") { "search" } else { "add_circle" };
            row(icon, a, "", Kind::Plain)
        }))));
        let mut needs: Vec<Option<Row>> = list("needs").iter().map(|n| {
            let have = n["have"] == true;
            row(if have { "check_circle" } else { "cancel" }, n["bin"].as_str().unwrap_or_default(), if have { "Installed" } else { "Not installed: it can't work without it" }, Kind::Plain)
        }).collect();
        needs.extend(list("optional").iter().map(|n| {
            let have = n["have"] == true;
            row(if have { "check_circle" } else { "radio_button_unchecked" }, n["bin"].as_str().unwrap_or_default(), format!("{}{}", if have { "Installed · " } else { "Optional · " }, n["why"].as_str().unwrap_or_default()), Kind::Plain)
        }));
        let install = word("install");
        if !install.is_empty() && !list("missing").is_empty() {
            needs.push(row("terminal", "Install what's missing", install.clone(), Kind::Buttons(vec![("content_copy", true, act(Do::Copy(install)))])));
        }
        out.push(group("Needs", if list("missing").is_empty() { "All here" } else { "Something is missing" }, needs));
        let data = v["dataBytes"].as_f64().unwrap_or(0.0);
        let dir = word("dir");
        let own_data = if data > 0.0 { format!("{} of its own data", crate::services::system::bytes(data)) } else { "No data of its own".into() };
        let open = |to: String| act(Do::Program(vec!["xdg-open".into(), to], ""));
        out.push(group("About", "", [
            row("person", word("author"), format!("{} · {}", if builtin { "Comes with najm" } else { "Community plugin" }, word("category")), Kind::Plain),
            row("public", "Uses the internet", word("network"), Kind::Plain).filter(|_| !word("network").is_empty()),
            row("folder", own_data, if builtin { "Part of najm".into() } else { dir.clone() }, if dir.is_empty() { Kind::Plain } else { Kind::Go(open(dir)) }),
            row("cloud_download", "Updates from", word("from"), Kind::Plain).filter(|_| !word("from").is_empty()),
            row("open_in_new", "Homepage", word("homepage"), Kind::Go(open(word("homepage")))).filter(|_| word("homepage").starts_with("https://")),
        ]));
        if there {
            let sure = self.p.sure;
            let (icon, title, about) = if builtin { ("mop", "Turn it off and clean up", "Removes what it saved. Turn it on again any time") } else { ("delete", "Uninstall", if self.p.keep_data { "Removes its folder and keeps what it saved" } else { "Removes its folder, its settings and what it saved" }) };
            let mut buttons = vec![];
            if sure {
                buttons.push(("close", false, act(Do::Sure(false))));
            }
            buttons.push((if sure { "check" } else { icon }, true, if sure { act(Do::Uninstall(id)) } else { act(Do::Sure(true)) }));
            out.push(group(if builtin { "Clean up" } else { "Remove" }, "", [
                row("inventory_2", "Keep its data", "So it's all there if you install it again", Kind::Switch(self.p.keep_data, act(Do::KeepData))).filter(|_| !builtin && data > 0.0),
                row(icon, title, if sure { "Sure? Press the tick" } else { about }, Kind::Buttons(buttons)),
            ]));
        }
        out
    }

    fn screens(&self) -> Vec<Group> {
        let (s, p) = (self.s, self.p);
        let all: Vec<&Value> = p.monitors();
        let Some(m) = p.monitor(&s.focused_output()) else { return vec![group("Screens", "", [row("desktop_windows", "Looking for your screens…", "", Kind::Plain)])] };
        let word = |k: &str| m[k].as_str().unwrap_or_default();
        let n = |k: &str| m[k].as_f64().unwrap_or(0.0);
        let out = word("name").to_string();
        let mut groups = vec![];
        if let Some((_, _, _, left)) = &p.pending {
            groups.push(group("Keep it?", "", [row("timer", "Keep these settings?", format!("Going back in {left} s"), Kind::Buttons(vec![("undo", false, act(Do::RevertMonitor)), ("check", true, act(Do::KeepMonitor))]))]));
        }
        if all.len() > 1 {
            let names = all.iter().filter_map(|o| o["name"].as_str()).map(|o| choice(o, "", o == out, act(Do::Monitor(o.into())))).collect();
            groups.push(group("Screen", "", [row("desktop_windows", out.clone(), format!("{} {}", word("make"), word("model")), Kind::Chips(names))]));
        }

        let d = &s.settings.display;
        let method = s.lamps.method(d, &out);
        let how = match method.name() {
            n if n.contains("DDC") => "Sets the monitor's own brightness, like its buttons do",
            n if n.contains("acklight") => "The screen's backlight",
            _ => "Dims the picture in software: the backlight stays the same",
        };
        let on = out.clone();
        let set: Rc<dyn Fn(f64) -> Act> = Rc::new(move |v| Act::BrightnessOf(on.clone(), v as f32));
        let level = Slide { value: s.lamps.level(d, &out) as f64, from: method.least() as f64, to: 1.0, step: 0.01, scale: 100.0, unit: "%".into(), reset: Some(1.0), set };
        let inside = ["eDP", "LVDS", "DSI"].iter().any(|k| out.starts_with(k));
        let hard = if inside { "backlight" } else { "ddc" };
        let ways = [("auto", "Auto", d.brightness_mode == "auto"), ("gamma", "Software", d.brightness_mode == "gamma"), (hard, "Hardware", !["auto", "gamma"].contains(&d.brightness_mode.as_str()))];
        let ways = ways.into_iter().map(|(k, name, on)| choice(name, "", on, act(Do::Set("display", "brightnessMode", k.into())))).collect();
        let about = match d.brightness_mode.as_str() {
            "auto" => "The best this screen has: backlight, then the monitor itself, then software",
            "gamma" => "Always dim in software",
            _ => "Only the hardware way",
        };
        groups.push(group("Brightness", format!("{out} · {}", method.name()), [
            row("brightness_6", "Brightness", how, Kind::Slide(level)),
            row("settings_brightness", "How", about, Kind::Choose(ways)),
            row("info", "This monitor didn't answer over DDC/CI", "Turn DDC/CI on in the monitor's own menu. NixOS: hardware.i2c.enable = true, ddcutil, and your user in the i2c group. Until then it dims in software", Kind::Buttons(vec![("refresh", false, act(Do::Probe))])).filter(|_| !inside && !s.lamps.ddc.contains_key(&out)),
            self.slide(("display", "step"), "keyboard", "Brightness keys step", "", (1.0, 20.0), 1.0, " ").map(percent).map(|r| r.reset(5.0)),
        ]));

        let mut modes: Vec<(u32, u32, String)> = m["availableModes"].as_array().into_iter().flatten().filter_map(|a| {
            let (size, hz) = a.as_str()?.trim_end_matches("Hz").split_once('@')?;
            let (w, h) = size.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?, hz.to_string()))
        }).collect();
        let hz = |m: &(u32, u32, String)| m.2.parse::<f64>().unwrap_or(0.0);
        modes.sort_by(|a, b| (b.0 * b.1).cmp(&(a.0 * a.1)).then(hz(b).total_cmp(&hz(a))));
        modes.dedup();
        let (w, h, rate) = (n("width") as u32, n("height") as u32, n("refreshRate"));
        let change = |k: &str, v: Value| act(Do::ChangeMonitor(k.into(), v));
        let mut sizes: Vec<&(u32, u32, String)> = vec![];
        for m in &modes {
            if !sizes.iter().any(|s| (s.0, s.1) == (m.0, m.1)) {
                sizes.push(m);
            }
        }
        let sizes = sizes.iter().map(|m| choice(format!("{} × {}", m.0, m.1), "", (m.0, m.1) == (w, h), change("mode", format!("{}x{}@{}", m.0, m.1, m.2).into()))).collect();
        let rates = modes.iter().filter(|m| (m.0, m.1) == (w, h)).map(|m| choice(format!("{} Hz", m.2.trim_end_matches(".00")), "", (hz(m) - rate).abs() < 0.02, change("mode", format!("{w}x{h}@{}", m.2).into()))).collect();
        let scales = [1.0, 1.25, 1.5, 1.75, 2.0].iter().map(|k| choice(format!("{:.0}%", k * 100.0), "", (n("scale") - k).abs() < 0.01, change("scale", json!(k)))).collect();
        let turned = n("transform") as i64 % 4;
        let turns = [(0, "Normal"), (1, "90°"), (2, "180°"), (3, "270°")].iter().map(|(k, name)| choice(*name, "", turned == *k, change("transform", json!(k)))).collect();
        let vrr = m["vrr"] == true;
        let other = all.iter().find(|o| o["name"] != out.as_str() && o["disabled"] != true);
        let place = other.map(|o| {
            let size = |m: &Value| {
                let n = |k: &str| m[k].as_f64().unwrap_or(1.0);
                let (w, h) = (n("width") / n("scale").max(0.1), n("height") / n("scale").max(0.1));
                if n("transform") as i64 % 2 == 1 { (h, w) } else { (w, h) }
            };
            let ((ow, oh), (mw, mh)) = (size(o), size(m));
            let (x, y) = (o["x"].as_f64().unwrap_or(0.0), o["y"].as_f64().unwrap_or(0.0));
            let sides = [("Left", x - mw, y), ("Right", x + ow, y), ("Above", x, y - mh), ("Below", x, y + oh)];
            let sides = sides.iter().map(|(name, x, y)| choice(*name, "", (n("x") - x).abs() < 2.0 && (n("y") - y).abs() < 2.0, change("position", format!("{x:.0}x{y:.0}").into()))).collect();
            row("view_quilt", "Place it", format!("Next to {}", o["name"].as_str().unwrap_or_default()), Kind::Choose(sides))
        });
        groups.push(group("Mode", "Changes wait 15 s for a yes, then go back by themselves", [
            row("aspect_ratio", "Resolution", format!("{w} × {h}"), Kind::Chips(sizes)),
            row("speed", "Refresh rate", format!("{rate:.2} Hz"), Kind::Chips(rates)),
            row("zoom_in", "Scale", "Bigger text and controls on high-density screens", Kind::Chips(scales)),
            row("screen_rotation", "Rotation", "", Kind::Choose(turns)),
            row("motion_blur", "Variable refresh rate", "FreeSync / G-Sync: smoother games, no tearing", Kind::Switch(vrr, change("vrr", json!(!vrr as u8)))).filter(|_| m["hardwareDetails"]["vrrCapable"] == true),
            place.flatten(),
        ]));

        let c = &s.settings.look.cursor;
        let cursors = [
            ("auto", "Follow dark / light", "contrast"), ("Bibata-Modern-Ice", "Ice (white)", "light_mode"), ("Bibata-Modern-Classic", "Classic (black)", "dark_mode"), ("Bibata-Modern-Amber", "Amber", "wb_sunny"),
            ("Bibata-Original-Ice", "Sharp white", "change_history"), ("Bibata-Original-Classic", "Sharp black", "change_history"),
        ];
        let about = if c == "auto" { "White on dark themes, black on light ones".into() } else { c.replace("Bibata-", "").replace('-', " ") };
        let cursors = cursors.iter().map(|(k, name, icon)| choice(*name, icon, c == k, act(Do::Set("look", "cursor", (*k).into())))).collect();
        groups.push(group("Cursor", "Bibata Modern · switches with dark and light", [
            row("arrow_selector_tool", "Style", about, Kind::Chips(cursors)),
            self.slide(("look", "cursorSize"), "format_size", "Cursor size", "", (16.0, 48.0), 4.0, " px"),
        ]));
        groups
    }

    fn wallpaper(&self) -> Vec<Group> {
        use crate::wallpaper::Do as Wall;
        let (s, w) = (self.s, &self.s.settings.wallpaper);
        let name = w.path.rsplit('/').next().unwrap_or_default();
        let about = if name.is_empty() { "None yet: pick one below, or >wall in the launcher".into() } else { name.to_string() };
        let mut folders: Vec<Option<Row>> = w.folders.iter().enumerate().map(|(i, f)| {
            let mut less = w.folders.clone();
            less.remove(i);
            row("folder", f.clone(), "", Kind::Buttons(vec![("close", false, act(Do::Folders(less)))]))
        }).collect();
        folders.push(row("create_new_folder", "Add a folder", "And two levels of folders inside. Enter adds it", Kind::Wide("find.folder", self.p.typed("find.folder").unwrap_or_default().into(), "~/Videos/Wallpapers".into())));

        let pretty = |k: &str| k.split('-').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>().join(" ");
        let family = |names: &[&'static str]| -> Vec<Choice> {
            let star = |k: &str| if crate::wallpaper::OWN.contains(&k) { "star" } else { "" };
            names.iter().map(|k| choice(pretty(k), star(k), w.transition == *k, act(Do::Set("wallpaper", "transition", (*k).into())))).collect()
        };
        let random = !crate::wallpaper::is_transition(&w.transition);
        let now = if random { "A different one every time".into() } else { format!("Now: {}", pretty(&w.transition)) };
        let every = match w.rotate {
            0 => "Off: the wallpaper stays".to_string(),
            _ => format!("From your folders, in {}{}", if w.shuffle { "random order" } else { "order" }, if s.game_mode { " (paused in game mode)" } else { "" }),
        };
        let times = [(0, "Off"), (15, "15 min"), (30, "30 min"), (60, "1 h"), (180, "3 h")].iter().map(|(k, name)| choice(*name, "", w.rotate == *k, act(Do::Set("wallpaper", "rotate", (*k).into())))).collect();
        let length = self.slide(("wallpaper", "transitionMs"), "timer", "Length", "How long the change takes", (400.0, 3000.0), 100.0, " s").map(|mut r| {
            if let Kind::Slide(s) = &mut r.kind {
                (s.scale, s.reset) = (0.001, Some(1600.0));
            }
            r
        });
        let look = if s.settings.colors.per_wall { "Each wallpaper keeps its own colours" } else { "One set of colours for every wallpaper" };
        vec![
            group("Wallpaper", "", [row("wallpaper", "Current wallpaper", about, Kind::Buttons(vec![("refresh", false, Act::Wall(Wall::Again)), ("shuffle", true, Act::Wall(Wall::Random))]))]),
            group("Folders", "Where wallpapers come from", folders),
            group("Animated wallpapers", "", [
                self.switch(("wallpaper", "animated"), "movie", "Play animated wallpapers", "Off: a video wallpaper stays still on its frame"),
                self.switch(("wallpaper", "pauseOnBattery"), "battery_saver", "Pause on battery", if s.links.on_battery { "On battery now: paused" } else { "Saves power: it plays again when you plug in" }).map(|r| r.on(w.animated)),
                self.choose(("wallpaper", "fit"), "fit_screen", "Fit", "Fill crops to the screen; fit shows it whole", &[("fill", "Fill", ""), ("fit", "Fit", ""), ("center", "Center", "")]),
            ]),
            group("When the wallpaper changes", "★ najm's own; the rest are ported from skwd (MIT)", [
                row("shuffle", "Random", now, Kind::Switch(random, act(Do::Set("wallpaper", "transition", if random { "first-light" } else { "random" }.into())))),
                row("visibility", "Knows your wallpaper", "They look at the picture first: its light, its tones, what it is about", Kind::Chips(family(&["first-light", "diorama", "papercut", "fluted-glass"]))),
                row("auto_awesome", "Studio", "", Kind::Chips(family(&["photo-cutout", "slat-turn", "crop-relay", "paper-heart"]))),
                row("gradient", "Calm", "", Kind::Chips(family(&["fade", "colour-distance", "heat-melt", "crosshatch"]))),
                row("dashboard", "Pieces", "", Kind::Chips(family(&["blinds", "directional-scaled", "flyeye", "pixelate", "mosaic-tumble"]))),
                length.filter(|_| w.transition != "fade"),
                self.choose(("wallpaper", "pickerLayout"), "dashboard", "Picker layout", "How Super+W lays out your wallpapers", &[("slices", "Slices", ""), ("skewed", "Skewed", ""), ("grid", "Grid", "")]),
            ]),
            group("Change by itself", "", [
                row("autorenew", "New wallpaper every", every, Kind::Choose(times)),
                self.switch(("wallpaper", "shuffle"), "shuffle", "Random order", "Off: one after another, by name").filter(|_| w.rotate > 0),
                row("palette", "Colours", look, Kind::Go(act(Do::Page("colours")))),
            ]),
        ]
    }

    fn colours(&self) -> Vec<Group> {
        use crate::wallpaper::Do as Wall;
        let (s, c, f) = (self.s, &self.s.settings.colors, self.fact("scheme"));
        let from = if !c.preset.is_empty() { "preset" } else if !c.source.is_empty() { "custom" } else { "wall" };
        let presets = self.fact("presets").as_array().cloned().unwrap_or_default();
        let dark = f["dark"] == true;
        let hexes = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|c| Some(c.as_str()?.to_string())).collect() };

        let about = match from {
            "wall" => "Built from a colour in the wallpaper",
            "custom" => "Built from one colour you choose",
            _ => "A hand-made scheme; the wallpaper is not used",
        };
        let sources = [("wall", "Wallpaper", "wallpaper"), ("custom", "Colour", "colorize"), ("preset", "Ready-made", "style")].iter().map(|(k, name, icon)| choice(*name, icon, from == *k, act(Do::Source(k)))).collect();
        let mut first = vec![row("palette", "Source", about, Kind::Choose(sources))];
        let found = f["candidates"].as_array().cloned().unwrap_or_default();
        if from == "wall" {
            let one = |(i, k): (usize, &Value)| Choice { dots: hexes(&json!([k["color"]])), ..choice(format!("{:.0}%", k["share"].as_f64().unwrap_or(0.0)), "", c.pick as usize == i, act(Do::Set("colors", "pick", i.into()))) };
            let about = if f["grey"] == true { "This wallpaper is grey, so the scheme is monochrome" } else { "What the picture is made of, best fitting first, with how much of it each covers" };
            first.push(row("colorize", "Wallpaper colour", about, Kind::Chips(found.iter().enumerate().map(one).collect())).map(|r| r.on(!found.is_empty())));
            let about = match c.strategy.as_str() {
                "vivid" => "The most colourful part",
                "dominant" => "What covers the most of the picture",
                _ => "Smart: a black & white picture keeps grey backgrounds and uses its colour only as accent",
            };
            first.push(self.choose(("colors", "strategy"), "auto_awesome", "Which colour comes first", about, &[("auto", "Smart", ""), ("vivid", "Vivid", ""), ("dominant", "Dominant", "")]));
        }
        if from == "custom" {
            first.push(self.write(("colors", "source"), "colorize", "Your colour", "Pick one, or type any #rrggbb. The whole scheme grows from it", "#rrggbb").map(|r| r.dots(&json!([c.source]))));
            const HUES: [&str; 16] = ["#e53935", "#f4511e", "#fb8c00", "#fdd835", "#7cb342", "#43a047", "#00897b", "#00acc1", "#039be5", "#1e88e5", "#3949ab", "#5e35b1", "#8e24aa", "#d81b60", "#6d4c41", "#546e7a"];
            let hues = HUES.iter().map(|h| Choice { dots: vec![h.to_string()], ..choice("", "", c.source == *h, act(Do::Set("colors", "source", (*h).into()))) }).collect();
            first.push(row("palette", "Or one of these", "", Kind::Chips(hues)));
        }
        if from == "preset" {
            let set = |key: &str, accent: &str| Act::Set("colors", Arc::new(Map::from_iter([("preset".to_string(), json!(key)), ("accent".to_string(), json!(accent))])));
            let one = |p: &Value| {
                let key = p["key"].as_str().unwrap_or_default();
                Choice { dots: hexes(&p["preview"]), ..choice(p["name"].as_str().unwrap_or(key), "", c.preset == key, set(key, "")) }
            };
            first.push(row("style", "Ready-made scheme", "Also >scheme in the launcher", Kind::Chips(presets.iter().map(one).collect())));
            let accents = presets.iter().find(|p| p["key"] == c.preset.as_str()).and_then(|p| p["accents"].as_array()).cloned().unwrap_or_default();
            if accents.len() > 1 {
                let one = |(i, a): (usize, &Value)| {
                    let name = a["name"].as_str().unwrap_or_default();
                    Choice { dots: hexes(&json!([a["color"]])), ..choice(name, "", c.accent == name || c.accent.is_empty() && i == 0, set(&c.preset, name)) }
                };
                first.push(row("colorize", "Accent", "", Kind::Chips(accents.iter().enumerate().map(one).collect())));
            }
        }

        let made = from != "preset";
        let now = if dark { "dark" } else { "light" };
        let mode = match c.mode.as_str() {
            "auto" => format!("From how bright the wallpaper is (now {now})"),
            "time" => format!("Dark from {} to {} (now {now})", c.night_from, c.night_to),
            m => format!("Always {m}"),
        };
        let time = c.mode == "time";
        let previews = found.get(c.pick as usize).or(found.first()).map_or(Value::Null, |k| k["previews"].clone());
        let variants = [
            ("tonal-spot", "Tonal spot"), ("vibrant", "Vibrant"), ("expressive", "Expressive"), ("content", "Content"), ("fidelity", "Fidelity"), ("neutral", "Neutral"), ("monochrome", "Monochrome"), ("rainbow", "Rainbow"), ("fruit-salad", "Fruit salad"),
        ];
        let about = match c.variant.as_str() {
            "tonal-spot" => "Calm, balanced",
            "vibrant" => "Punchy colour",
            "expressive" => "Playful hues",
            "content" => "Close to the picture",
            "fidelity" => "True to the colour",
            "neutral" => "Barely tinted",
            "monochrome" => "Black and white",
            "rainbow" => "Wide hue spread",
            _ => "Bold contrasts",
        };
        let variants = variants.iter().map(|(k, name)| Choice { dots: if from == "wall" { hexes(&previews[*k]) } else { vec![] }, ..choice(*name, "", c.variant == *k, act(Do::Set("colors", "variant", (*k).into()))) }).collect();

        let path = &s.settings.wallpaper.path;
        let (own, count) = s.walls.own_colours(path);
        let own_buttons = if own { vec![("push_pin", false, Act::Wall(Wall::MakeDefault)), ("undo", true, Act::Wall(Wall::ForgetThis))] } else { vec![] };
        let mut saved: Vec<Option<Row>> = c.saved.iter().enumerate().map(|(i, v)| {
            let mut less = c.saved.clone();
            less.remove(i);
            row("bookmark", v["name"].as_str().unwrap_or("Scheme"), "", Kind::Buttons(vec![("close", false, act(Do::Set("colors", "saved", less.into()))), ("check", true, act(Do::UseScheme(i)))])).map(|r| r.dots(&v["swatch"]))
        }).collect();
        saved.push(row("bookmark_add", "Save the current colours", "Colour, variant, mode and tuning, for any wallpaper. Enter saves", Kind::Wide("find.scheme", self.p.typed("find.scheme").unwrap_or_default().into(), "Name it, e.g. Night sakura".into())));
        vec![
            group("Where the colours come from", "", first),
            group("Light and dark", "", [
                self.choose(("colors", "mode"), "contrast", "Mode", &mode, &[("auto", "Auto", "brightness_auto"), ("time", "By time", "schedule"), ("dark", "Dark", "dark_mode"), ("light", "Light", "light_mode")]).filter(|_| made),
                self.write(("colors", "nightFrom"), "bedtime", "Dark from", "24-hour time, e.g. 19:00", "19:00").filter(|_| made && time),
                self.write(("colors", "nightTo"), "wb_sunny", "Light from", "24-hour time, e.g. 07:00", "07:00").filter(|_| made && time),
            ]),
            group("Style", "How the colour is spread over the shell and your apps", [row("style", "Variant", about, Kind::Chips(variants)).filter(|_| made)]),
            group("Fine tuning", if c.per_wall { "Kept for this wallpaper" } else { "" }, [
                self.slide(("colors", "contrast"), "tonality", "Contrast", "How far apart colours are; text always stays readable", (-1.0, 1.0), 0.05, "%").map(|r| r.reset(0.0)).filter(|_| made),
                self.slide(("colors", "hue"), "rotate_right", "Hue", "Turn the colour around the colour wheel", (-180.0, 180.0), 5.0, "°").map(|r| r.reset(0.0)).filter(|_| made),
                self.slide(("colors", "chroma"), "water_drop", "Colourfulness", "Accents from grey (0%) to twice as vivid (200%)", (0.0, 2.0), 0.05, "%").map(|r| r.reset(1.0)),
                self.slide(("colors", "tint"), "format_color_fill", "Background tint", "How much colour backgrounds and text carry: 0% is pure grey", (0.0, 3.0), 0.05, "%").map(|r| r.reset(1.0)),
                self.slide(("colors", "depth"), "dark_mode", "Background depth", "Deeper (down to black, great on OLED) or lighter backgrounds", (-1.0, 1.0), 0.05, "%").map(|r| r.reset(0.0)),
            ]),
            group("Per wallpaper", if count > 0 { format!("{count} with colours of their own") } else { String::new() }, [
                self.switch(("colors", "perWall"), "bookmark", "Remember colours for each wallpaper", "Every choice on this page is kept with the wallpaper you made it on, and comes back with it"),
                row(if own { "bookmark_added" } else { "bookmark_border" }, if own { "This wallpaper has its own colours" } else { "This wallpaper uses your default colours" }, if own { "The pin makes them the default for all others; the arrow goes back to the default" } else { "Change anything above to give it its own" }, Kind::Buttons(own_buttons)).filter(|_| c.per_wall && !path.is_empty()),
                row("delete_sweep", "Forget every wallpaper's colours", "All of them go back to your default colours", Kind::Go(Act::Wall(Wall::ForgetAll))).filter(|_| c.per_wall && count > 0),
            ]),
            group("My schemes", "Save what you see, use it anywhere", saved),
        ]
    }
}
fn percent(mut r: Row) -> Row {
    if let Kind::Slide(s) = &mut r.kind {
        s.unit = " %".into();
    }
    r
}
