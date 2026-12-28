use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

macro_rules! settings {
    ($($section:ident: $name:ident { $($key:ident: $ty:ty = $default:expr),* $(,)? })*) => {
        $(
            #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
            #[serde(rename_all = "camelCase", default)]
            pub struct $name { $(pub $key: $ty),* }
            impl Default for $name {
                fn default() -> Self { Self { $($key: $default),* } }
            }
            impl $name {
                fn read(v: &Value) -> Self {
                    Self { $($key: field(v, stringify!($key)).unwrap_or_else(|| $default)),* }
                }
            }
        )*

        #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase", default)]
        pub struct Config { $(pub $section: $name),* }

        impl Config {
            // NOTE: One bad value never costs another: what fits is used, the rest is default.
            pub fn from_value(v: &Value) -> Self {
                Self { $($section: $name::read(&v[stringify!($section)])),* }
            }
        }
    };
}

fn field<T: DeserializeOwned>(section: &Value, rust_name: &str) -> Option<T> {
    let v = section.get(camel(rust_name))?;
    let whole = || v.as_f64().map(|f| Value::from(f.round() as i64));
    T::deserialize(v)
        .ok()
        .or_else(|| T::deserialize(whole()?).ok())
}

fn camel(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut up = false;
    for c in name.chars() {
        match c {
            '_' => up = true,
            _ if std::mem::take(&mut up) => out.push(c.to_ascii_uppercase()),
            _ => out.push(c),
        }
    }
    out
}

fn s(v: &str) -> String {
    v.to_string()
}

settings! {
    frame: Frame { enabled: bool = true, size: i32 = 10, radius: i32 = 25, opacity: f32 = 1.0 }
    bar: Bar {
        style: String = s("islands"), gap: i32 = 6, height: i32 = 42, radius: i32 = 18, flare: i32 = 20,
        popouts: String = s("hover"), popout_delay: u32 = 180, show_logo: bool = true, show_title: bool = true,
        title_width: i32 = 190, workspaces: i32 = 5, ws_jelly: bool = true, ws_scroll: bool = true,
        show_labels: bool = true, indicators: bool = true, right_gap: i32 = 2, layout: String = s("spread"),
        inset: i32 = 120, island_gap: i32 = 10, mirror: bool = false, shadow: bool = true, panels: String = s("morph"),
        tray: bool = true, tray_max: usize = 5, tray_passive: bool = false,
    }
    player: Player { in_bar: bool = true, hover_open: bool = true, hover_delay: u32 = 140, drift: bool = true }
    eq: Eq { enabled: bool = false, preset: String = s("flat"), custom: Vec<f32> = vec![], saved: Vec<Value> = vec![], sound: bool = true }
    launcher: Launcher {
        hover_open: bool = true, hover_delay: u32 = 120, categories: bool = true, pop_in: bool = true,
        wall_style: String = s("gallery"), wall_preview: bool = true, calc: bool = true, emoji: bool = true, files: bool = true, device: String = s("right"),
    }
    wallpaper: Wallpaper {
        path: String = s(""), folders: Vec<String> = vec![s("~/Pictures/Wallpapers")], animated: bool = true,
        pause_on_battery: bool = true, fit: String = s("fill"), rotate: u32 = 0, shuffle: bool = true,
        transition: String = s("random"), transition_ms: u32 = 1600, picker_layout: String = s("slices"),
    }
    colors: Colors {
        apps: bool = true, from_wallpaper: bool = true, mode: String = s("auto"), variant: String = s("tonal-spot"),
        contrast: f64 = 0.0, pick: u32 = 0, source: String = s(""), strategy: String = s("auto"), preset: String = s(""),
        accent: String = s(""), hue: f64 = 0.0, chroma: f64 = 1.0, tint: f64 = 1.0, depth: f64 = 0.0, per_wall: bool = true,
        night_from: String = s("19:00"), night_to: String = s("07:00"), apps_off: Vec<String> = vec![], saved: Vec<Value> = vec![],
    }
    rgb: Rgb {
        enabled: bool = false, style: String = s("gradient"), source: String = s("wallpaper"),
        custom: Vec<String> = vec![s("#ff5f6d"), s("#ffc371"), s("#47e5bc")], brightness: f64 = 1.0, vivid: f64 = 0.75,
        hue: f64 = 0.0, reverse: bool = false, sort_hue: bool = true, targets: Vec<String> = vec![], address: String = s(""),
    }
    idle: Idle {
        caffeine: bool = false, lock_after: u32 = 10, screen_off_after: u32 = 15, sleep_after: u32 = 0,
        lock_before_sleep: bool = true, warn: bool = true,
    }
    lock: Lock {
        blur: bool = true, dim: f32 = 0.42, shapes: bool = true,
        show_media: bool = true, show_power: bool = true, show_battery: bool = true, greeting: String = s(""),
    }
    shot: Shot {
        mode: String = s("region"), copy: bool = true, save: bool = true, edit: bool = false, cursor: bool = false,
        freeze: bool = true, delay: u32 = 0, format: String = s("png"), quality: u32 = 92, dir: String = s(""),
        loupe: bool = true, ratio: String = s("free"),
    }
    record: Record {
        fps: u32 = 60, quality: String = s("very_high"), codec: String = s("h264"), container: String = s("mp4"),
        desktop: bool = true, mic: bool = false, cursor: bool = true, copy: bool = false, countdown: u32 = 3,
        dir: String = s(""), replay: bool = false, replay_secs: u32 = 30,
    }
    sound: Sound { max_volume: u32 = 100, step: u32 = 5, scroll_step: u32 = 5 }
    notifs: Notifs {
        dnd: bool = false, dnd_until: f64 = 0.0, popup_at: String = s("clock"), timeout: u32 = 6, critical_stays: bool = true,
        history: bool = true, max_popups: usize = 3, muted: Vec<String> = vec![], privacy: bool = false, show_images: bool = true,
    }
    devices: Devices { usb: bool = true, usb_removed: bool = true, usb_inputs: bool = true, window: bool = true }
    battery: Battery { warn: bool = true, low: u32 = 20, empty: u32 = 10, saver: bool = true, devices: bool = true }
    monitor: Monitor { history: bool = true }
    clip: Clip { enabled: bool = true, max: u32 = 300 }
    keyboard: Keyboard {
        layouts: Vec<Value> = vec![json!({ "layout": "us", "variant": "" }), json!({ "layout": "ara", "variant": "" })],
        switch_key: String = s("grp:caps_toggle"), extra_options: String = s(""), repeat_delay: u32 = 250, repeat_rate: u32 = 35,
        numlock: bool = false, show_layout: bool = true,
    }
    look: Look {
        managed: bool = false, rounding: i32 = 13, rounding_power: f64 = 2.0, border: i32 = 1, gaps_in: i32 = 5, gaps_out: i32 = 10,
        single_gaps: i32 = 20, active_opacity: f64 = 0.8, inactive_opacity: f64 = 0.8, dim_inactive: bool = false,
        dim_strength: f64 = 0.2, blur: bool = true, blur_size: i32 = 8, blur_passes: i32 = 2, blur_vibrancy: f64 = 0.17,
        blur_brightness: f64 = 1.0, blur_contrast: f64 = 0.89, blur_noise: f64 = 0.01, blur_xray: bool = false,
        blur_popups: bool = true, shadow: bool = true, shadow_range: i32 = 15, shadow_power: i32 = 4, shell_blur: bool = true,
        shell_xray: bool = false, shell_ignore_alpha: f64 = 0.2, settings_glass: bool = false, settings_opacity: f64 = 0.55, cursor: String = s("auto"), cursor_size: u32 = 24,
    }
    apps: Apps {
        terminal: String = s("kitty.desktop"), terminal_cmd: String = s("kitty"), browser: String = s(""), browser_cmd: String = s(""),
        files: String = s(""), files_cmd: String = s(""), editor: String = s(""), editor_cmd: String = s(""),
    }
    region: Region { clock24: bool = false, seconds: bool = false, show_date: bool = true, date_format: String = s("ddd d MMM"), clocks: Vec<String> = vec![], clocks_in_bar: bool = true }
    weather: Weather { enabled: bool = false, city: String = s(""), units: String = s("metric"), in_bar: bool = true }
    motion: Motion { speed: f32 = 1.0, deform: f32 = 1.0 }
    display: Display { brightness: Map<String, Value> = Map::new(), brightness_mode: String = s("auto"), step: u32 = 5 }
    night: Night {
        enabled: bool = false, schedule: String = s("sun"), from: String = s("20:00"), to: String = s("07:00"),
        temperature: u32 = 4000, fade: u32 = 30,
    }
    osd: Osd {
        enabled: bool = true, volume: bool = true, brightness: bool = true, keyboard: bool = false,
        position: String = s("bottom"), timeout: u32 = 1400,
    }
    emoji: Emoji {
        font: String = s(""), skin: u32 = 0, recent: Vec<Value> = vec![], gif_provider: String = s("klipy"), klipy_key: String = s(""),
        giphy_key: String = s(""), gif_copy: String = s("gif"), rating: String = s("pg-13"), paste: bool = false,
    }
    tablet: Tablet { width: u32 = 1920, height: u32 = 1200, refresh: u32 = 60, scale: f64 = 1.25, side: String = s("right") }
    plugins: Plugins { emoji: bool = true, eq: bool = true, night: bool = true, tablet: bool = false, rgb: bool = false }
}

pub fn defaults() -> Value {
    serde_json::to_value(Config::default()).expect("settings are plain data")
}

pub fn diff(a: &Value, b: &Value) -> Vec<String> {
    let clean = |v| serde_json::to_value(Config::from_value(v)).expect("settings are plain data");
    let (a, b) = (clean(a), clean(b));
    let sections = a.as_object().into_iter().flatten();
    sections
        .flat_map(|(name, keys)| {
            keys.as_object()
                .into_iter()
                .flatten()
                .map(move |(key, v)| (name, key, v))
        })
        .filter(|(name, key, v)| b[name.as_str()][key.as_str()] != **v)
        .map(|(name, key, _)| format!("{name}.{key}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_bad_value_does_not_cost_the_others() {
        let c = Config::from_value(&json!({
            "bar": { "height": "tall", "gap": 5.0, "style": "pills" },
            "look": { "singleGaps": -1, "roundingPower": 3 },
            "notifs": 7,
            "not-a-section": {},
        }));
        assert_eq!(
            (c.bar.height, c.bar.gap, c.bar.style.as_str()),
            (42, 5, "pills")
        );
        assert_eq!((c.look.single_gaps, c.look.rounding_power), (-1, 3.0));
        assert_eq!(c.notifs, Notifs::default());
    }

    #[test]
    fn json_names_match_what_serde_writes() {
        let c = Config {
            sound: Sound {
                scroll_step: 9,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(Config::from_value(&serde_json::to_value(&c).unwrap()), c);
        assert_eq!(
            (camel("clock24"), camel("dnd_until")),
            (s("clock24"), s("dndUntil"))
        );
    }

    #[test]
    fn negative_never_reaches_an_unsigned_setting() {
        let c = Config::from_value(&json!({ "sound": { "step": -5, "scrollStep": 9 } }));
        assert_eq!((c.sound.step, c.sound.scroll_step), (5, 9));
    }

    #[test]
    fn diff_ignores_number_spelling() {
        assert!(
            diff(
                &json!({ "frame": { "opacity": 1 } }),
                &json!({ "frame": { "opacity": 1.0 } })
            )
            .is_empty()
        );
        assert_eq!(
            diff(&json!({ "bar": { "gap": 5 } }), &json!({})),
            ["bar.gap"]
        );
    }
}
