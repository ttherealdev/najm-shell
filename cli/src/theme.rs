use crate::paths::state;
use crate::put::{dconf, looking, poke, put, would_change};
use anyhow::{Context, Result};
use material_colors::blend::harmonize;
use material_colors::color::Rgb as Argb;
use material_colors::hct::Hct;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::str::FromStr;

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}
fn config() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"))
}

struct Scheme {
    dark: bool,
    c: BTreeMap<String, String>,
}
impl Scheme {
    fn load() -> Result<Self> {
        let p = state().join("scheme.json");
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&p).with_context(|| format!("reading {}", p.display()))?)?;
        let c = v["colors"]
            .as_object()
            .context("no colors in scheme.json")?
            .iter()
            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
            .collect();
        Ok(Scheme { dark: v["dark"].as_bool().unwrap_or(true), c })
    }
    fn get(&self, k: &str) -> String {
        self.c.get(k).cloned().unwrap_or_else(|| "#808080".into())
    }
}

fn argb(hex: &str) -> Argb {
    Argb::from_str(hex.trim_start_matches('#')).unwrap_or(Argb::new(128, 128, 128))
}
fn hex(a: Argb) -> String {
    format!("#{:02x}{:02x}{:02x}", a.red, a.green, a.blue)
}
fn tone(hex_: &str, t: f64) -> String {
    let mut h = Hct::new(argb(hex_));
    h.set_tone(t);
    hex(Argb::from(h))
}
fn alpha(hex_: &str, a: f64) -> String {
    format!("{}{:02x}", hex_, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn ansi(s: &Scheme) -> [String; 16] {
    let primary = argb(&s.get("primary"));

    let base = ["#e05561", "#7fc77a", "#e3c26b", "#6aa3e8", "#c678dd", "#5ec4c4"];
    let (n, b) = if s.dark { (72.0, 82.0) } else { (42.0, 32.0) };
    let mut out: Vec<String> = Vec::new();
    let col = |hex_: &str, t: f64| -> String {
        let h = harmonize(argb(hex_), primary);
        let mut hct = Hct::new(h);
        hct.set_chroma(hct.get_chroma().max(42.0));
        hct.set_tone(t);
        hex(Argb::from(hct))
    };
    let surface = s.get("surface");

    out.push(tone(&surface, if s.dark { 22.0 } else { 88.0 }));
    for c in base {
        out.push(col(c, n));
    }
    out.push(tone(&s.get("textOnSurface"), if s.dark { 82.0 } else { 30.0 }));
    out.push(tone(&surface, if s.dark { 45.0 } else { 70.0 }));
    for c in base {
        out.push(col(c, b));
    }
    out.push(tone(&s.get("textOnSurface"), if s.dark { 96.0 } else { 12.0 }));
    out.try_into().unwrap()
}

fn kitty(s: &Scheme) -> Result<()> {
    let a = ansi(s);
    let mut t = String::from("# najm: generated from the wallpaper on every change. Don't edit (kitty.conf includes it).\n");
    let mut kv = |k: &str, v: String| t.push_str(&format!("{k:<24}{v}\n"));
    kv("foreground", s.get("textOnSurface"));
    kv("background", s.get("surface"));
    kv("selection_foreground", s.get("textOnPrimaryContainer"));
    kv("selection_background", s.get("primaryContainer"));
    kv("cursor", s.get("primary"));
    kv("cursor_text_color", s.get("textOnPrimary"));
    kv("url_color", s.get("tertiary"));
    kv("active_border_color", s.get("primary"));
    kv("inactive_border_color", s.get("outlineVariant"));
    kv("active_tab_foreground", s.get("textOnPrimary"));
    kv("active_tab_background", s.get("primary"));
    kv("inactive_tab_foreground", s.get("textOnSurfaceVariant"));
    kv("inactive_tab_background", s.get("surfaceContainerHigh"));
    kv("tab_bar_background", s.get("surfaceContainerLow"));
    kv("mark1_background", s.get("primary"));
    kv("mark2_background", s.get("tertiary"));
    for (i, c) in a.iter().enumerate() {
        kv(&format!("color{i}"), c.clone());
    }
    let p = config().join("kitty/najm-colors.conf");
    put(&p, t.as_bytes())?;
    let main = config().join("kitty/kitty.conf");
    if main.exists() {
        have_last_word(&main, "najm-colors.conf", "include najm-colors.conf", Place::Bottom, |l| l.starts_with("include ") && sets_colours(l))?;
    }

    poke("pkill", &["-USR1", "-x", "kitty"]);
    poke("pkill", &["-USR1", "-f", "kitty-wrapped"]);
    Ok(())
}

fn zed(s: &Scheme) -> Result<()> {
    let a = ansi(s);
    let g = |k: &str| s.get(k);
    let text = g("textOnSurface");
    let muted = g("textOnSurfaceVariant");
    let bg = g("surface");
    let mut st = Map::new();
    let mut put = |k: &str, v: String| {
        st.insert(k.into(), json!(v));
    };
    put("border", g("outlineVariant"));
    put("border.variant", alpha(&g("outlineVariant"), 0.5));
    put("border.focused", g("primary"));
    put("border.selected", g("primary"));
    put("border.transparent", "#00000000".into());
    put("border.disabled", alpha(&g("outlineVariant"), 0.4));
    put("elevated_surface.background", g("surfaceContainerHigh"));
    put("surface.background", g("surfaceContainerLow"));
    put("background", g("surfaceContainer"));
    put("element.background", g("surfaceContainerHigh"));
    put("element.hover", alpha(&text, 0.08));
    put("element.active", alpha(&text, 0.14));
    put("element.selected", alpha(&g("primary"), 0.18));
    put("element.disabled", alpha(&text, 0.05));
    put("drop_target.background", alpha(&g("primary"), 0.15));
    put("ghost_element.background", "#00000000".into());
    put("ghost_element.hover", alpha(&text, 0.08));
    put("ghost_element.active", alpha(&text, 0.14));
    put("ghost_element.selected", alpha(&g("primary"), 0.18));
    put("text", text.clone());
    put("text.muted", muted.clone());
    put("text.placeholder", g("outline"));
    put("text.disabled", alpha(&text, 0.38));
    put("text.accent", g("primary"));
    put("icon", muted.clone());
    put("icon.muted", g("outline"));
    put("icon.accent", g("primary"));
    put("status_bar.background", g("surfaceContainer"));
    put("title_bar.background", g("surfaceContainer"));
    put("title_bar.inactive_background", g("surfaceContainerLow"));
    put("toolbar.background", bg.clone());
    put("tab_bar.background", g("surfaceContainer"));
    put("tab.inactive_background", g("surfaceContainer"));
    put("tab.active_background", bg.clone());
    put("search.match_background", alpha(&g("tertiary"), 0.3));
    put("panel.background", g("surfaceContainer"));
    put("panel.focused_border", g("primary"));
    put("pane.focus_ring", g("primary"));
    put("scrollbar.thumb.background", alpha(&text, 0.18));
    put("scrollbar.thumb.hover_background", alpha(&text, 0.3));
    put("scrollbar.track.background", "#00000000".into());
    put("editor.foreground", text.clone());
    put("editor.background", bg.clone());
    put("editor.gutter.background", bg.clone());
    put("editor.active_line.background", alpha(&g("surfaceContainerHigh"), 0.7));
    put("editor.line_number", g("outline"));
    put("editor.active_line_number", g("primary"));
    put("editor.wrap_guide", alpha(&g("outlineVariant"), 0.5));
    put("editor.indent_guide", alpha(&g("outlineVariant"), 0.4));
    put("editor.indent_guide_active", g("outlineVariant"));
    put("editor.document_highlight.read_background", alpha(&g("primary"), 0.12));
    put("terminal.background", bg.clone());
    put("terminal.foreground", text.clone());
    put("link_text.hover", g("primary"));
    put("error", g("error"));
    put("warning", a[3].clone());
    put("success", a[2].clone());
    put("info", g("primary"));
    put("hint", g("outline"));
    put("modified", a[3].clone());
    put("created", a[2].clone());
    put("deleted", g("error"));
    let names = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];
    for (i, n) in names.iter().enumerate() {
        put(&format!("terminal.ansi.{n}"), a[i].clone());
        put(&format!("terminal.ansi.bright_{n}"), a[i + 8].clone());
    }
    st.insert("players".into(), json!([{ "cursor": g("primary"), "selection": alpha(&g("primary"), 0.25), "background": g("primary") }]));
    let syn = |c: String, italic: bool| json!({ "color": c, "font_style": if italic { "italic" } else { "normal" } });
    st.insert(
        "syntax".into(),
        json!({
            "keyword": syn(g("primary"), false), "function": syn(a[12].clone(), false), "type": syn(g("tertiary"), false),
            "string": syn(a[10].clone(), false), "number": syn(a[11].clone(), false), "constant": syn(a[11].clone(), false),
            "boolean": syn(a[11].clone(), false), "comment": syn(g("outline"), true), "variable": syn(text.clone(), false),
            "property": syn(a[14].clone(), false), "attribute": syn(g("secondary"), false), "tag": syn(g("primary"), false),
            "operator": syn(muted.clone(), false), "punctuation": syn(muted.clone(), false), "constructor": syn(g("tertiary"), false),
            "title": syn(g("primary"), false), "emphasis": syn(g("tertiary"), true), "link_uri": syn(g("tertiary"), false),
        }),
    );
    let theme = json!({
        "$schema": "https://zed.dev/schema/themes/v0.2.0.json",
        "name": "Najm", "author": "najm (from your wallpaper)",
        "themes": [{ "name": "Najm", "appearance": if s.dark { "dark" } else { "light" }, "style": Value::Object(st) }]
    });
    crate::put::put(&config().join("zed/themes/najm.json"), serde_json::to_string_pretty(&theme)?.as_bytes())?;

    let sp = config().join("zed/settings.json");
    if let Ok(text) = std::fs::read_to_string(&sp) {
        let want = if s.dark { "\"mode\": \"dark\"" } else { "\"mode\": \"light\"" };
        let other = if s.dark { "\"mode\": \"light\"" } else { "\"mode\": \"dark\"" };
        if text.contains(other) {
            crate::put::put(&sp, text.replacen(other, want, 1).as_bytes())?;
        }
    }
    Ok(())
}

fn nvim(s: &Scheme) -> Result<()> {
    let a = ansi(s);
    let mut t = String::from(
        "-- najm: generated from the wallpaper on every change. Don't edit.\n-- base16 order (mini.base16), plus the roles najm's config uses.\nreturn {\n",
    );
    t.push_str(&format!("  dark = {},\n", s.dark));
    let bases = [
        ("base00", s.get("surface")),
        ("base01", s.get("surfaceContainer")),
        ("base02", s.get("surfaceContainerHighest")),
        ("base03", s.get("outline")),
        ("base04", s.get("textOnSurfaceVariant")),
        ("base05", s.get("textOnSurface")),
        ("base06", s.get("textOnSurface")),
        ("base07", s.get("textOnBackground")),
        ("base08", a[9].clone()),
        ("base09", a[11].clone()),
        ("base0A", s.get("tertiary")),
        ("base0B", a[10].clone()),
        ("base0C", a[14].clone()),
        ("base0D", s.get("primary")),
        ("base0E", a[13].clone()),
        ("base0F", s.get("error")),
    ];
    for (k, v) in bases {
        t.push_str(&format!("  {k} = \"{v}\",\n"));
    }
    for k in [
        "primary",
        "primaryContainer",
        "textOnPrimary",
        "secondary",
        "tertiary",
        "error",
        "surfaceContainerLow",
        "surfaceContainerHigh",
        "outlineVariant",
    ] {
        t.push_str(&format!("  {k} = \"{}\",\n", s.get(k)));
    }
    t.push_str("}\n");
    put(&config().join("nvim/lua/najm/palette.lua"), t.as_bytes())?;
    Ok(())
}

fn gtk(s: &Scheme) -> Result<()> {
    let g = |k: &str| s.get(k);
    let a = ansi(s);
    let defs = [
        ("accent_color", g("primary")),
        ("accent_bg_color", g("primary")),
        ("accent_fg_color", g("textOnPrimary")),
        ("destructive_color", g("error")),
        ("destructive_bg_color", g("errorContainer")),
        ("destructive_fg_color", g("textOnErrorContainer")),
        ("success_color", a[2].clone()),
        ("warning_color", a[3].clone()),
        ("error_color", g("error")),
        ("window_bg_color", g("surface")),
        ("window_fg_color", g("textOnSurface")),
        ("view_bg_color", g("surfaceContainerLow")),
        ("view_fg_color", g("textOnSurface")),
        ("headerbar_bg_color", g("surfaceContainer")),
        ("headerbar_fg_color", g("textOnSurface")),
        ("headerbar_backdrop_color", g("surface")),
        ("sidebar_bg_color", g("surfaceContainer")),
        ("sidebar_fg_color", g("textOnSurface")),
        ("card_bg_color", g("surfaceContainerHigh")),
        ("card_fg_color", g("textOnSurface")),
        ("dialog_bg_color", g("surfaceContainerHigh")),
        ("dialog_fg_color", g("textOnSurface")),
        ("popover_bg_color", g("surfaceContainerHigh")),
        ("popover_fg_color", g("textOnSurface")),
        ("theme_bg_color", g("surface")),
        ("theme_fg_color", g("textOnSurface")),
        ("theme_base_color", g("surfaceContainerLow")),
        ("theme_text_color", g("textOnSurface")),
        ("theme_selected_bg_color", g("primary")),
        ("theme_selected_fg_color", g("textOnPrimary")),
    ];
    let mut css = String::from("/* najm: generated from the wallpaper, do not edit */\n");
    for (k, v) in defs {
        css.push_str(&format!("@define-color {k} {v};\n"));
    }
    for d in ["gtk-3.0", "gtk-4.0"] {
        let dir = config().join(d);
        put(&dir.join("najm-colors.css"), css.as_bytes())?;
        have_last_word(&dir.join("gtk.css"), "najm-colors.css", "@import url(\"najm-colors.css\");", Place::Top, |l| l.starts_with("@import"))?;
    }

    let scheme = if s.dark { "'prefer-dark'" } else { "'prefer-light'" };
    dconf("/org/gnome/desktop/interface/color-scheme", scheme);
    cursor(s);
    Ok(())
}

fn cursor(s: &Scheme) {
    let cfg: Value =
        std::fs::read_to_string(config().join("najm/config.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let pick = cfg["look"]["cursor"].as_str().unwrap_or("auto");
    let size = cfg["look"]["cursorSize"].as_u64().unwrap_or(24);
    let theme = if pick == "auto" || pick.is_empty() { if s.dark { "Bibata-Modern-Ice" } else { "Bibata-Modern-Classic" } } else { pick };
    poke("hyprctl", &["setcursor", theme, &size.to_string()]);
    dconf("/org/gnome/desktop/interface/cursor-theme", &format!("'{theme}'"));
    dconf("/org/gnome/desktop/interface/cursor-size", &size.to_string());
}

fn browser_profiles() -> Vec<PathBuf> {
    let mut out = vec![];
    for root in [config().join("zen"), home().join(".zen"), home().join(".mozilla/firefox")] {
        let Ok(rd) = std::fs::read_dir(&root) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.join("prefs.js").exists() {
                out.push(p);
            }
        }
    }
    out
}

fn zen(s: &Scheme) -> Result<()> {
    let g = |k: &str| s.get(k);
    let css = format!(
        r#"/* najm: generated from the wallpaper on every change (read when Zen starts). Don't edit. */
:root {{
  --zen-primary-color: {primary} !important;
  --zen-colors-primary: {primaryContainer} !important;
  --zen-colors-secondary: {secondaryContainer} !important;
  --zen-colors-tertiary: {surfaceContainerHigh} !important;
  --zen-colors-border: {outlineVariant} !important;
  --zen-main-browser-background: {surfaceContainer} !important;
  --zen-main-browser-background-toolbar: {surfaceContainer} !important;
  --toolbar-bgcolor: {surfaceContainer} !important;
  --toolbar-color: {text} !important;
  --toolbarbutton-icon-fill: {muted} !important;
  --tab-selected-bgcolor: {surfaceContainerHighest} !important;
  --tab-selected-textcolor: {text} !important;
  --urlbar-box-bgcolor: {surfaceContainerHigh} !important;
  --toolbar-field-background-color: {surfaceContainerHigh} !important;
  --toolbar-field-focus-background-color: {surfaceContainerHighest} !important;
  --toolbar-field-color: {text} !important;
  --arrowpanel-background: {surfaceContainerHigh} !important;
  --arrowpanel-color: {text} !important;
  --focus-outline-color: {primary} !important;
  --color-accent-primary: {primary} !important;
  color-scheme: {mode} !important;
}}
"#,
        primary = g("primary"),
        primaryContainer = g("primaryContainer"),
        secondaryContainer = g("secondaryContainer"),
        surfaceContainerHigh = g("surfaceContainerHigh"),
        surfaceContainerHighest = g("surfaceContainerHighest"),
        surfaceContainer = g("surfaceContainer"),
        outlineVariant = g("outlineVariant"),
        text = g("textOnSurface"),
        muted = g("textOnSurfaceVariant"),
        mode = if s.dark { "dark" } else { "light" },
    );
    for p in browser_profiles() {
        let chrome = p.join("chrome");
        put(&chrome.join("najm-colors.css"), css.as_bytes())?;
        let main = chrome.join("userChrome.css");
        let text = std::fs::read_to_string(&main).unwrap_or_default();
        if !text.contains("najm-colors.css") {
            put(&main, format!("@import url(\"najm-colors.css\");\n{text}").as_bytes())?;
        }

        let user = p.join("user.js");
        let ujs = std::fs::read_to_string(&user).unwrap_or_default();
        if !ujs.contains("toolkit.legacyUserProfileCustomizations.stylesheets") {
            put(&user, format!("{ujs}user_pref(\"toolkit.legacyUserProfileCustomizations.stylesheets\", true);\n").as_bytes())?;
        }
    }
    Ok(())
}

fn strata(s: &Scheme) -> Result<()> {
    let a = ansi(s);
    let g = |k: &str| s.get(k);
    let t = format!(
        "# najm: generated from the wallpaper on every change. Don't edit (the file name is its id).\nname = \"Najm\"\n\
         background = \"{}\"\nsurface = \"{}\"\ntext = \"{}\"\naccent = \"{}\"\ndanger = \"{}\"\nmuted = \"{}\"\n\
         highlight = \"{}\"\nborder = \"{}\"\ndim_text = \"{}\"\nsyntax_keyword = \"{}\"\nsyntax_string = \"{}\"\n\
         syntax_constant = \"{}\"\nsyntax_type = \"{}\"\nsyntax_preprocessor = \"{}\"\n",
        g("surface"),
        g("surfaceContainer"),
        g("textOnSurface"),
        g("primary"),
        g("error"),
        g("surfaceContainerHigh"),
        g("surfaceContainerHighest"),
        g("outlineVariant"),
        g("textOnSurfaceVariant"),
        g("primary"),
        a[10],
        a[11],
        g("tertiary"),
        a[14],
    );
    let dir = config().join("strata");
    put(&dir.join("themes/najm.toml"), t.as_bytes())?;

    let sp = dir.join("settings.toml");
    if let Ok(text) = std::fs::read_to_string(&sp) {
        let fixed: Vec<String> =
            text.lines().map(|l| if l.starts_with("theme = ") { "theme = \"najm\"".to_string() } else { l.to_string() }).collect();
        let mut out = fixed.join("\n");
        if !out.contains("theme = ") {
            out = format!("theme = \"najm\"\n{out}");
        }
        if out != text.trim_end() {
            put(&sp, (out + "\n").as_bytes())?;
        }
    }
    Ok(())
}

fn tg_rgb(h: &str) -> (f64, f64, f64) {
    let h = h.trim_start_matches('#');
    let p = |i: usize| h.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).unwrap_or(128) as f64 / 255.0;
    (p(0), p(2), p(4))
}
fn tg_hex(c: (f64, f64, f64)) -> String {
    let b = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", b(c.0), b(c.1), b(c.2))
}
fn tg_mix(a: &str, b: &str, t: f64) -> String {
    let (a, b) = (tg_rgb(a), tg_rgb(b));
    tg_hex((a.0 * (1.0 - t) + b.0 * t, a.1 * (1.0 - t) + b.1 * t, a.2 * (1.0 - t) + b.2 * t))
}
fn tg_to_hls(c: (f64, f64, f64)) -> (f64, f64, f64) {
    let (r, g, b) = c;
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let l = (hi + lo) / 2.0;
    if hi == lo {
        return (0.0, l, 0.0);
    }
    let d = hi - lo;
    let s = if l <= 0.5 { d / (hi + lo) } else { d / (2.0 - hi - lo) };
    let (rc, gc, bc) = ((hi - r) / d, (hi - g) / d, (hi - b) / d);
    let h = if r == hi {
        bc - gc
    } else if g == hi {
        2.0 + rc - bc
    } else {
        4.0 + gc - rc
    };
    ((h / 6.0).rem_euclid(1.0), l, s)
}
fn tg_from_hls(h: f64, l: f64, s: f64) -> (f64, f64, f64) {
    if s == 0.0 {
        return (l, l, l);
    }
    let m2 = if l <= 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let m1 = 2.0 * l - m2;
    let v = |hue: f64| {
        let hue = hue.rem_euclid(1.0);
        if hue < 1.0 / 6.0 {
            m1 + (m2 - m1) * hue * 6.0
        } else if hue < 0.5 {
            m2
        } else if hue < 2.0 / 3.0 {
            m1 + (m2 - m1) * (2.0 / 3.0 - hue) * 6.0
        } else {
            m1
        }
    };
    (v(h + 1.0 / 3.0), v(h), v(h - 1.0 / 3.0))
}

fn telegram_base(dark: bool) -> Result<String> {
    let file =
        crate::paths::shell_dir().join("dotfiles/telegram").join(if dark { "night.tdesktop-palette" } else { "day.tdesktop-palette" });
    let mut text = std::fs::read_to_string(&file).with_context(|| format!("missing {}", file.display()))?;
    if let Ok(defaults) = std::fs::read_to_string(crate::paths::shell_dir().join("dotfiles/telegram/defaults.palette")) {
        text.push('\n');
        for line in defaults.lines() {
            let line = line.split("//").next().unwrap_or("").trim();
            let Some((name, value)) = line.split_once(':') else { continue };
            let value = value.trim().trim_end_matches(';');
            let value = value.rsplit('|').next().unwrap_or(value).trim();
            text.push_str(&format!("{}: {};\n", name.trim(), value));
        }
    }
    Ok(text)
}

fn tg_lum(h: &str) -> f64 {
    let (r, g, b) = tg_rgb(h);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn telegram_palette(s: &Scheme) -> Result<String> {
    let g = |k: &str| s.get(k);
    let text = telegram_base(s.dark)?;
    let split = |line: &str| -> Option<(String, String)> {
        let line = line.split("//").next()?.trim();
        let (name, value) = line.split_once(':')?;
        Some((name.trim().to_string(), value.trim().trim_end_matches(';').trim().to_string()))
    };
    let is_colour = |v: &str| v.starts_with('#') && (v.len() == 7 || v.len() == 9);

    let mut base: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        if let Some((name, value)) = split(line)
            && is_colour(&value) {
                base.entry(name).or_insert_with(|| value[1..7].to_lowercase());
            }
    }
    let bg = base.get("windowBg").cloned().unwrap_or_else(|| if s.dark { "17212b".into() } else { "ffffff".into() });
    let fg = base.get("windowFg").cloned().unwrap_or_else(|| if s.dark { "f5f5f5".into() } else { "000000".into() });
    let accent = base.get("windowBgActive").cloned().unwrap_or_else(|| "40a7e3".into());
    let (lb, lf) = (tg_lum(&bg), tg_lum(&fg));
    let accent_hls = tg_to_hls(tg_rgb(&accent));
    let primary_hls = tg_to_hls(tg_rgb(&g("primary")));

    let neutral = |v: &str| -> String {
        let t = (tg_lum(v) - lb) / (lf - lb);
        if t < 0.0 {
            tg_mix(&g("surface"), &g("surfaceContainerLowest"), (-t * 8.0).min(1.0))
        } else if t <= 0.12 {
            let ramp = ["surface", "surfaceContainerLow", "surfaceContainer", "surfaceContainerHigh", "surfaceContainerHighest"];
            let f = t / 0.12 * 4.0;
            let i = (f.floor() as usize).min(3);
            tg_mix(&g(ramp[i]), &g(ramp[i + 1]), f - i as f64)
        } else if t <= 0.45 {
            tg_mix(&g("surfaceContainerHighest"), &g("outline"), (t - 0.12) / 0.33)
        } else if t <= 0.75 {
            tg_mix(&g("outline"), &g("textOnSurfaceVariant"), (t - 0.45) / 0.3)
        } else {
            tg_mix(&g("textOnSurfaceVariant"), &g("textOnSurface"), ((t - 0.75) / 0.25).min(1.0))
        }
    };
    let accentish = |v: &str| -> String {
        let (_, l, sat) = tg_to_hls(tg_rgb(v));
        let dl = l - accent_hls.1;
        let ns = (primary_hls.2 * (sat / accent_hls.2.max(0.05))).clamp(0.0, 1.0);
        tg_hex(tg_from_hls(primary_hls.0, (primary_hls.1 + dl).clamp(0.04, 0.96), ns))
    };
    let recolour = |v: &str| -> String {
        let (h, _, _) = tg_to_hls(tg_rgb(v));
        let (r, gg, b) = tg_rgb(v);
        let chroma = r.max(gg).max(b) - r.min(gg).min(b);
        let d = (h - accent_hls.0).rem_euclid(1.0);
        if chroma < 0.16 {
            neutral(v)
        } else if d.min(1.0 - d) <= 0.1 {
            accentish(v)
        } else {
            format!("#{v}")
        }
    };

    let (act_bg, act_fg) = (g("primary"), g("textOnPrimary"));
    let direct: Vec<(&str, String)> = vec![
        ("windowBg", g("surface")),
        ("windowFg", g("textOnSurface")),
        ("windowBoldFg", g("textOnSurface")),
        ("windowSubTextFg", g("textOnSurfaceVariant")),
        ("windowBgOver", g("surfaceContainerHigh")),
        ("windowBgRipple", g("surfaceContainerHighest")),
        ("windowActiveTextFg", g("primary")),
        ("windowBgActive", g("primary")),
        ("windowFgActive", g("textOnPrimary")),
        ("activeButtonBg", g("primary")),
        ("activeButtonFg", g("textOnPrimary")),
        ("activeButtonBgOver", tg_mix(&g("primary"), &g("textOnPrimary"), 0.12)),
        ("activeButtonFgOver", g("textOnPrimary")),
        ("activeLineFg", g("primary")),
        ("lightButtonFg", g("primary")),
        ("lightButtonBgOver", g("surfaceContainerHigh")),
        ("sideBarBg", g("surfaceContainerLowest")),
        ("titleBg", g("surfaceContainer")),
        ("titleFg", g("textOnSurfaceVariant")),
        ("menuBg", g("surfaceContainer")),
        ("boxBg", g("surfaceContainer")),
        ("historyComposeAreaBg", g("surfaceContainer")),
        ("msgInBg", g("surfaceContainerHigh")),
        ("msgInBgSelected", g("surfaceContainerHighest")),
        ("historyTextInFg", g("textOnSurface")),
        ("msgInDateFg", g("textOnSurfaceVariant")),
        ("historyLinkInFg", g("primary")),
        ("msgOutBg", g("primaryContainer")),
        ("msgOutBgSelected", tg_mix(&g("primaryContainer"), &g("primary"), 0.25)),
        ("historyTextOutFg", g("textOnPrimaryContainer")),
        ("msgOutDateFg", tg_mix(&g("primaryContainer"), &g("textOnPrimaryContainer"), 0.7)),
        ("historyLinkOutFg", g("textOnPrimaryContainer")),
        ("msgOutReplyBarColor", g("textOnPrimaryContainer")),
        ("msgFileOutBg", g("primary")),
        ("historyOutIconFg", g("primary")),
        ("dialogsBg", g("surfaceContainerLow")),
        ("dialogsBgOver", g("surfaceContainer")),
        ("dialogsNameFg", g("textOnSurface")),
        ("dialogsTextFg", g("textOnSurfaceVariant")),
        ("dialogsDateFg", g("textOnSurfaceVariant")),
        ("dialogsBgActive", g("secondaryContainer")),
        ("dialogsNameFgActive", g("textOnSecondaryContainer")),
        ("dialogsTextFgActive", g("textOnSecondaryContainer")),
        ("dialogsDateFgActive", g("textOnSecondaryContainer")),
        ("dialogsUnreadBg", act_bg.clone()),
        ("dialogsUnreadFg", act_fg.clone()),
        ("dialogsUnreadBgActive", g("textOnSecondaryContainer")),
        ("dialogsUnreadFgActive", g("secondaryContainer")),
        ("dialogsUnreadBgMuted", g("outline")),
        ("dialogsSendingIconFgActive", g("textOnSecondaryContainer")),
        ("dialogsDraftFgActive", g("textOnSecondaryContainer")),
        ("filterInputActiveBg", g("surfaceContainerHigh")),
        ("filterInputInactiveBg", g("surfaceContainerHigh")),
        ("checkboxFg", g("outline")),
        ("sliderBgActive", g("primary")),
        ("sliderBgInactive", g("surfaceContainerHighest")),
        ("scrollBg", tg_mix(&g("surface"), &g("textOnSurface"), 0.12)),
        ("scrollBgOver", tg_mix(&g("surface"), &g("textOnSurface"), 0.22)),
        ("scrollBarBg", tg_mix(&g("surface"), &g("textOnSurface"), 0.35)),
        ("scrollBarBgOver", tg_mix(&g("surface"), &g("textOnSurface"), 0.5)),
        ("mediaPlayerActiveFg", g("primary")),
        ("sideBarBg", if s.dark { g("surfaceContainerLowest") } else { g("surfaceContainerHigh") }),
        ("sideBarBgActive", g("secondaryContainer")),
        ("sideBarBgRipple", g("surfaceContainerHighest")),
        ("sideBarTextFg", g("textOnSurfaceVariant")),
        ("sideBarTextFgActive", g("textOnSecondaryContainer")),
        ("sideBarIconFg", g("textOnSurfaceVariant")),
        ("sideBarIconFgActive", g("textOnSecondaryContainer")),
        ("sideBarBadgeBg", g("primary")),
        ("sideBarBadgeBgMuted", g("outline")),
        ("sideBarBadgeFg", g("textOnPrimary")),
        ("historyPeerUserpicFg", "#ffffff".into()),
        ("msgServiceFg", "#ffffff".into()),
        ("historySystemFg", "#ffffff".into()),
        ("toastFg", "#ffffff".into()),
        ("importantTooltipFg", "#ffffff".into()),
        ("importantTooltipFgLink", tone(&g("primary"), 80.0)),
        ("radialFg", "#ffffff".into()),
        ("historyForwardChooseFg", "#ffffff".into()),
        ("stickerPanDeleteFg", "#ffffff".into()),
        ("youtubePlayIconFg", "#ffffff".into()),
        ("titleButtonCloseFgOver", "#ffffff".into()),
        ("titleButtonCloseFgActiveOver", "#ffffff".into()),
        ("msgDateImgFg", "#ffffff".into()),
        ("overviewCheckFgActive", g("textOnPrimary")),
        ("profileVerifiedCheckFg", g("textOnPrimary")),
        ("activeButtonSecondaryFg", tg_mix(&g("textOnPrimary"), &g("primary"), 0.3)),
        ("activeButtonSecondaryFgOver", tg_mix(&g("textOnPrimary"), &g("primary"), 0.3)),
        ("mainMenuCoverBg", g("primaryContainer")),
        ("mainMenuCoverFg", g("textOnPrimaryContainer")),
        ("emojiPanHeaderBg", g("surfaceContainer")),
        ("menuFgDisabled", g("outline")),
        ("mainMenuCloudBg", g("primary")),
        ("mainMenuCloudFg", g("textOnPrimary")),
    ];
    let by_key: BTreeMap<&str, &String> = direct.iter().map(|(k, v)| (*k, v)).collect();
    let mut seen: BTreeMap<String, ()> = BTreeMap::new();
    let mut out = String::from("// najm: generated from the wallpaper on every change. Telegram re-applies it when it changes.\n");
    for line in text.lines() {
        let Some((name, value)) = split(line) else { continue };
        if seen.contains_key(&name) {
            continue;
        }
        let alpha = if is_colour(&value) { value[7..].to_string() } else { String::new() };
        if let Some(c) = by_key.get(name.as_str()) {
            out.push_str(&format!("{name}: {c}{alpha};\n"));
        } else if is_colour(&value) {
            out.push_str(&format!("{name}: {}{alpha};\n", recolour(&value[1..7].to_lowercase())));
        } else if !value.is_empty() && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            out.push_str(&format!("{name}: {value};\n"));
        } else {
            continue;
        }
        seen.insert(name, ());
    }
    for (key, c) in &direct {
        if !seen.contains_key(*key) {
            out.push_str(&format!("{key}: {c};\n"));
        }
    }
    Ok(out)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn telegram_background(s: &Scheme) -> Result<Vec<u8>> {
    const W: usize = 1920;
    const H: usize = 1920;
    let c = |k: &str| {
        let (r, g, b) = tg_rgb(&s.get(k));
        [r, g, b]
    };
    let seed = s
        .get("primary")
        .bytes()
        .chain(s.get("tertiary").bytes())
        .fold(0x9e37_79b9_7f4a_7c15u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let mut rng = Rng(seed | 1);

    let (top, bottom) =
        if s.dark { (c("surfaceContainerLow"), c("surfaceContainerLowest")) } else { (c("surfaceContainer"), c("surfaceContainerLow")) };
    let glow_a = if s.dark { 0.22 } else { 0.26 };
    let glows = [
        (0.12, 0.10, 0.62, c("primary"), glow_a),
        (0.92, 0.38, 0.55, c("tertiary"), glow_a * 0.9),
        (0.30, 0.95, 0.70, c("secondary"), glow_a * 0.8),
    ];
    let mut px = vec![[0f64; 3]; W * H];
    for y in 0..H {
        let fy = y as f64 / H as f64;
        for x in 0..W {
            let fx = x as f64 / W as f64;
            let mut p = [0.0; 3];
            for i in 0..3 {
                p[i] = top[i] + (bottom[i] - top[i]) * fy;
            }
            for (gx, gy, r, col, a) in &glows {
                let d = ((fx - gx).powi(2) + (fy - gy).powi(2)).sqrt() / r;
                let k = a * (1.0 - d.min(1.0)).powi(2) * (3.0 - 2.0 * (1.0 - d.min(1.0)));
                for i in 0..3 {
                    p[i] += (col[i] - p[i]) * k;
                }
            }
            px[y * W + x] = p;
        }
    }

    let ink = if s.dark { c("textOnSurface") } else { c("primary") };
    let line = if s.dark { c("primary") } else { c("textOnPrimaryContainer") };
    let blend = |px: &mut Vec<[f64; 3]>, x: usize, y: usize, col: [f64; 3], a: f64| {
        let p = &mut px[y * W + x];
        for i in 0..3 {
            p[i] += (col[i] - p[i]) * a.clamp(0.0, 1.0);
        }
    };
    let dot = |px: &mut Vec<[f64; 3]>, cx: f64, cy: f64, r: f64, col: [f64; 3], a: f64, sparkle: bool| {
        let reach = if sparkle { r * 7.0 } else { r + 1.5 };
        let (x0, x1) = ((cx - reach).floor().max(0.0) as usize, ((cx + reach).ceil() as usize).min(W - 1));
        let (y0, y1) = ((cy - reach).floor().max(0.0) as usize, ((cy + reach).ceil() as usize).min(H - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                let d = (dx * dx + dy * dy).sqrt();
                let mut k = (r + 0.5 - d).clamp(0.0, 1.0);
                k = k.max((1.0 - d / (r * 3.0)).max(0.0).powi(2) * 0.35);
                if sparkle {
                    let arm = |u: f64, v: f64| (1.0 - u.abs() / reach).max(0.0).powf(2.2) * (1.0 - v.abs() / 1.3).max(0.0);
                    k = k.max(arm(dx, dy)).max(arm(dy, dx));
                }
                blend(px, x, y, col, k * a);
            }
        }
    };
    let seg = |px: &mut Vec<[f64; 3]>, a: (f64, f64), b: (f64, f64), col: [f64; 3], alpha: f64| {
        let (x0, x1) = ((a.0.min(b.0) - 2.0).max(0.0) as usize, ((a.0.max(b.0) + 2.0) as usize).min(W - 1));
        let (y0, y1) = ((a.1.min(b.1) - 2.0).max(0.0) as usize, ((a.1.max(b.1) + 2.0) as usize).min(H - 1));
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (vx * vx + vy * vy).max(1e-6);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (wx, wy) = (x as f64 + 0.5 - a.0, y as f64 + 0.5 - a.1);
                let t = ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0);
                let d = ((wx - vx * t).powi(2) + (wy - vy * t).powi(2)).sqrt();
                let k = (1.1 - d).clamp(0.0, 1.0);
                blend(px, x, y, col, k * alpha);
            }
        }
    };

    for _ in 0..900 {
        let (x, y) = (rng.next() * W as f64, rng.next() * H as f64);
        let r = 0.5 + rng.next().powi(3) * 1.6;
        let a = 0.10 + rng.next() * if s.dark { 0.30 } else { 0.22 };
        dot(&mut px, x, y, r, ink, a, false);
    }
    for _ in 0..7 {
        let (ox, oy) = (0.08 + rng.next() * 0.84, 0.08 + rng.next() * 0.84);
        let n = 4 + (rng.next() * 3.0) as usize;
        let mut pts = vec![];
        let (mut x, mut y) = (ox * W as f64, oy * H as f64);
        for _ in 0..n {
            pts.push((x, y));
            let ang = rng.next() * std::f64::consts::TAU;
            let step = 70.0 + rng.next() * 110.0;
            x = (x + ang.cos() * step).clamp(20.0, W as f64 - 20.0);
            y = (y + ang.sin() * step).clamp(20.0, H as f64 - 20.0);
        }
        for w in pts.windows(2) {
            seg(&mut px, w[0], w[1], line, if s.dark { 0.16 } else { 0.14 });
        }
        for (i, p) in pts.iter().enumerate() {
            dot(&mut px, p.0, p.1, if i == 0 { 2.4 } else { 1.7 }, ink, if s.dark { 0.55 } else { 0.40 }, i == 0);
        }
    }
    for _ in 0..14 {
        let (x, y) = (rng.next() * W as f64, rng.next() * H as f64);
        dot(&mut px, x, y, 1.6 + rng.next() * 1.2, ink, if s.dark { 0.50 } else { 0.35 }, true);
    }

    let mut img = image::RgbImage::new(W as u32, H as u32);
    for (i, p) in px.iter().enumerate() {
        let n = (rng.next() - 0.5) * 0.018;
        let b = |v: f64| ((v + n).clamp(0.0, 1.0) * 255.0).round() as u8;
        img.put_pixel((i % W) as u32, (i / W) as u32, image::Rgb([b(p[0]), b(p[1]), b(p[2])]));
    }
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92).encode_image(&img)?;
    Ok(out)
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn zip_stored(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for (name, data) in files {
        let (crc, len, off) = (crc32(data), data.len() as u32, out.len() as u32);
        le32(&mut out, 0x0403_4b50);
        for x in [20u16, 0, 0, 0, 0x21] {
            le16(&mut out, x);
        }
        le32(&mut out, crc);
        le32(&mut out, len);
        le32(&mut out, len);
        le16(&mut out, name.len() as u16);
        le16(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        le32(&mut central, 0x0201_4b50);
        for x in [20u16, 20, 0, 0, 0, 0x21] {
            le16(&mut central, x);
        }
        le32(&mut central, crc);
        le32(&mut central, len);
        le32(&mut central, len);
        le16(&mut central, name.len() as u16);
        for x in [0u16, 0, 0, 0] {
            le16(&mut central, x);
        }
        le32(&mut central, 0);
        le32(&mut central, off);
        central.extend_from_slice(name.as_bytes());
    }
    let (cd_off, cd_len) = (out.len() as u32, central.len() as u32);
    out.extend_from_slice(&central);
    le32(&mut out, 0x0605_4b50);
    for x in [0u16, 0, files.len() as u16, files.len() as u16] {
        le16(&mut out, x);
    }
    le32(&mut out, cd_len);
    le32(&mut out, cd_off);
    le16(&mut out, 0);
    out
}

fn telegram_path() -> PathBuf {
    config().join("najm/telegram.tdesktop-theme")
}

fn telegram(s: &Scheme) -> Result<()> {
    if looking(|| !telegram_path().exists()) {
        return Ok(());
    }
    let palette = telegram_palette(s)?;
    let background = telegram_background(s)?;
    let out = zip_stored(&[("colors.tdesktop-theme", palette.as_bytes()), ("background.jpg", &background)]);
    let path = telegram_path();
    if std::fs::read(&path).map(|old| old == out).unwrap_or(false) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    write_in_place(&path, out)?;
    Ok(())
}

fn write_in_place(path: &Path, mut out: Vec<u8>) -> Result<()> {
    use std::io::{Seek, Write};
    let old = std::fs::metadata(path).map(|m| m.len() as usize).unwrap_or(0);
    if old > out.len() && old - out.len() <= u16::MAX as usize {
        let pad = old - out.len();
        let n = out.len();
        out[n - 2..].copy_from_slice(&(pad as u16).to_le_bytes());
        out.resize(old, b' ');
    }
    let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(path)?;
    f.seek(std::io::SeekFrom::Start(0))?;
    f.write_all(&out)?;
    if (old as u64) > out.len() as u64 {
        f.set_len(out.len() as u64)?;
    }
    Ok(())
}

pub fn telegram_file() -> Result<PathBuf> {
    telegram(&Scheme::load()?)?;
    Ok(telegram_path())
}

pub fn telegram_open() -> Result<bool> {
    let path = telegram_file()?;
    let bin = ["Telegram", "telegram-desktop"]
        .into_iter()
        .find(|b| std::env::var_os("PATH").map(|p| std::env::split_paths(&p).any(|d| d.join(b).is_file())).unwrap_or(false));
    let Some(bin) = bin else { return Ok(false) };
    let running = || {
        Command::new("pgrep")
            .args(["-x", "-u", &std::env::var("USER").unwrap_or_default(), ".Telegram-wrapp|Telegram|telegram-deskto"])
            .stdout(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    };
    if running() {
        let _ = Command::new(bin).arg("-quit").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        for _ in 0..50 {
            if !running() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    Command::new("setsid")
        .arg(bin)
        .arg("--")
        .arg(&path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("couldn't start Telegram")?;
    Ok(true)
}

fn argb_hex(hex_: &str, a: u8) -> String {
    format!("0x{:02x}{}", a, hex_.trim_start_matches('#'))
}

fn strip_lines(path: &Path, needle: &str) -> Result<()> {
    let Ok(text) = std::fs::read_to_string(path) else { return Ok(()) };
    if !text.contains(needle) {
        return Ok(());
    }
    let out: Vec<&str> = text.lines().filter(|l| !l.contains(needle)).collect();
    put(path, (out.join("\n") + "\n").as_bytes())
}

#[derive(Clone, Copy)]
enum Place {
    Top,
    Bottom,
}

fn have_last_word(path: &Path, needle: &str, line: &str, place: Place, other: impl Fn(&str) -> bool) -> Result<()> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let ours = lines.iter().position(|l| l.trim() == line);
    let last_other = lines.iter().rposition(|l| !l.contains(needle) && other(l.trim()));
    let at = match (ours, last_other) {
        (Some(ours), Some(other)) if ours < other => other + 1,
        (Some(_), _) => return Ok(()),
        (None, Some(other)) => other + 1,
        (None, None) => if matches!(place, Place::Top) { 0 } else { lines.len() },
    };
    let (before, after) = lines.split_at(at);
    let not_ours = |l: &&&str| l.trim() != line;
    let out: Vec<&str> = before.iter().filter(not_ours).chain([&line]).chain(after.iter().filter(not_ours)).copied().collect();
    put(path, (out.join("\n") + "\n").as_bytes())
}
fn sets_colours(line: &str) -> bool {
    let l = line.to_lowercase();
    ["color", "colour", "theme", "palette", "matugen", "caelestia", "noctalia", "dank", "najm/apps"].iter().any(|w| l.contains(w))
}

fn ensure_line(path: &Path, needle: &str, line: &str, top: bool) -> Result<()> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    if text.contains(needle) {
        return Ok(());
    }
    let out = if top {
        format!("{line}\n{text}")
    } else {
        format!("{}{}{line}\n", text, if text.is_empty() || text.ends_with('\n') { "" } else { "\n" })
    };
    put(path, out.as_bytes())
}

fn vesktop_dirs() -> Vec<PathBuf> {
    ["vesktop", "Vencord", "equibop"].iter().map(|d| config().join(d)).filter(|d| d.exists()).collect()
}

fn vesktop(s: &Scheme) -> Result<()> {
    let g = |k: &str| s.get(k);
    let vars = [
        ("--background-primary", g("surface")),
        ("--background-secondary", g("surfaceContainerLow")),
        ("--background-secondary-alt", g("surfaceContainer")),
        ("--background-tertiary", g("surfaceContainerLowest")),
        ("--background-floating", g("surfaceContainerHigh")),
        ("--background-nested-floating", g("surfaceContainerHighest")),
        ("--background-base-lowest", g("surfaceContainerLowest")),
        ("--background-base-lower", g("surfaceContainerLow")),
        ("--background-base-low", g("surface")),
        ("--background-surface-high", g("surfaceContainer")),
        ("--background-surface-higher", g("surfaceContainerHigh")),
        ("--background-surface-highest", g("surfaceContainerHighest")),
        ("--chat-background-default", g("surface")),
        ("--channeltextarea-background", g("surfaceContainerHigh")),
        ("--input-background", g("surfaceContainerHigh")),
        ("--modal-background", g("surfaceContainer")),
        ("--modal-footer-background", g("surfaceContainerLow")),
        ("--bg-overlay-chat", g("surface")),
        ("--bg-base-primary", g("surface")),
        ("--bg-base-secondary", g("surfaceContainerLow")),
        ("--bg-base-tertiary", g("surfaceContainerLowest")),
        ("--text-normal", g("textOnSurface")),
        ("--text-default", g("textOnSurface")),
        ("--text-strong", g("textOnSurface")),
        ("--text-muted", g("textOnSurfaceVariant")),
        ("--text-subtle", g("textOnSurfaceVariant")),
        ("--header-primary", g("textOnSurface")),
        ("--header-secondary", g("textOnSurfaceVariant")),
        ("--channels-default", g("textOnSurfaceVariant")),
        ("--interactive-normal", g("textOnSurfaceVariant")),
        ("--interactive-hover", g("textOnSurface")),
        ("--interactive-active", g("textOnSurface")),
        ("--interactive-muted", g("outline")),
        ("--text-link", g("primary")),
        ("--brand-experiment", g("primary")),
        ("--brand-500", g("primary")),
        ("--brand-560", g("primary")),
        ("--control-brand-foreground", g("primary")),
        ("--button-filled-brand-background", g("primary")),
        ("--button-filled-brand-text", g("textOnPrimary")),
        ("--border-subtle", g("outlineVariant")),
        ("--border-faint", g("outlineVariant")),
        ("--background-modifier-hover", alpha(&g("textOnSurface"), 0.06)),
        ("--background-modifier-active", alpha(&g("textOnSurface"), 0.10)),
        ("--background-modifier-selected", alpha(&g("primary"), 0.16)),
        ("--background-mod-subtle", alpha(&g("textOnSurface"), 0.06)),
        ("--background-mod-normal", alpha(&g("textOnSurface"), 0.10)),
        ("--background-mod-strong", alpha(&g("textOnSurface"), 0.14)),
        ("--scrollbar-auto-thumb", g("outlineVariant")),
        ("--scrollbar-thin-thumb", g("outlineVariant")),
        ("--mention-background", alpha(&g("primary"), 0.14)),
        ("--mention-foreground", g("primary")),
    ];
    let mut css = String::from(
        "/**\n * @name najm\n * @author najm\n * @description Follows your wallpaper. Generated by najm on every change, don't edit.\n * @version 1.0.0\n */\n",
    );
    css.push_str(":root, .theme-dark, .theme-light, .theme-darker, .theme-midnight, .visual-refresh {\n");
    for (k, v) in vars {
        css.push_str(&format!("  {k}: {v} !important;\n"));
    }
    css.push_str("}\n");
    for d in vesktop_dirs() {
        put(&d.join("themes/najm.css"), css.as_bytes())?;
        let sp = d.join("settings/settings.json");
        let mut v: Value = std::fs::read_to_string(&sp).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
        let list = v["enabledThemes"].as_array().cloned().unwrap_or_default();
        if !list.iter().any(|x| x.as_str() == Some("najm.css")) {
            let mut list = list;
            list.push(json!("najm.css"));
            v["enabledThemes"] = Value::Array(list);
            put(&sp, serde_json::to_string_pretty(&v)?.as_bytes())?;
        }
    }
    Ok(())
}

fn swayimg(s: &Scheme) -> Result<()> {
    let g = |k: &str| s.get(k);
    let t = format!(
        "-- najm: generated from the wallpaper on every change. Don't edit (init.lua loads it).\n\
         local function set(f) pcall(f) end\n\
         set(function() swayimg.viewer.set_window_background({bg}) end)\n\
         set(function() swayimg.slideshow.set_window_background({bg}) end)\n\
         set(function() swayimg.gallery.window_color = {bg} end)\n\
         set(function() swayimg.gallery.unselected_color = {card} end)\n\
         set(function() swayimg.gallery.selected_color = {sel} end)\n\
         set(function() swayimg.gallery.border_color = {accent} end)\n\
         set(function() swayimg.text.color = {text} end)\n\
         set(function() swayimg.text.background = {textbg} end)\n\
         set(function() swayimg.text.shadow = 0x00000000 end)\n\
         set(function() swayimg.text.mark_color = {accent} end)\n",
        bg = argb_hex(&g("surface"), 0xff),
        card = argb_hex(&g("surfaceContainer"), 0xff),
        sel = argb_hex(&g("surfaceContainerHighest"), 0xff),
        accent = argb_hex(&g("primary"), 0xff),
        text = argb_hex(&g("textOnSurface"), 0xff),
        textbg = argb_hex(&g("surfaceContainerHigh"), 0xc8),
    );
    let dir = config().join("swayimg");
    put(&dir.join("najm.lua"), t.as_bytes())?;
    ensure_line(
        &dir.join("init.lua"),
        "najm.lua",
        "pcall(dofile, (os.getenv(\"XDG_CONFIG_HOME\") or (os.getenv(\"HOME\") .. \"/.config\")) .. \"/swayimg/najm.lua\") -- najm colours",
        true,
    )
}

fn cava(s: &Scheme) -> Result<()> {
    let g = |k: &str| s.get(k);
    let stops = [g("primaryContainer"), g("primary"), g("tertiary"), tone(&g("tertiary"), if s.dark { 90.0 } else { 40.0 })];
    let mut t = String::from("# najm: generated from the wallpaper on every change. Don't edit.\n[color]\ngradient = 1\n");
    t.push_str(&format!("gradient_count = {}\n", stops.len()));
    for (i, c) in stops.iter().enumerate() {
        t.push_str(&format!("gradient_color_{} = '{}'\n", i + 1, c));
    }
    let dir = config().join("cava");
    put(&dir.join("themes/najm"), t.as_bytes())?;
    let cfg = dir.join("config");
    let text = std::fs::read_to_string(&cfg).unwrap_or_default();
    if !text.lines().any(|l| l.trim_start().starts_with("theme") && l.contains("najm")) {
        let mut out = String::new();
        let mut done = false;
        for l in text.lines() {
            if l.trim_start().starts_with("theme") && l.contains('=') && !l.trim_start().starts_with(';') {
                continue;
            }
            out.push_str(l);
            out.push('\n');
            if !done && l.trim() == "[color]" {
                out.push_str("theme = 'najm'\n");
                done = true;
            }
        }
        if !done {
            out.push_str("\n[color]\ntheme = 'najm'\n");
        }
        put(&cfg, out.as_bytes())?;
    }
    poke("pkill", &["-USR1", "-x", "cava"]);
    Ok(())
}

const YAZI_FLAVOR: &str = "[flavor]\ndark = \"najm\"\nlight = \"najm\"\n";

// NOTE: What you wrote in theme.toml stays: only the flavour it uses becomes ours.
fn yazi_choice(text: &str) -> String {
    let Some(at) = text.lines().position(|l| l.trim() == "[flavor]") else {
        return if text.trim().is_empty() { YAZI_FLAVOR.into() } else { format!("{YAZI_FLAVOR}\n{text}") };
    };
    let mut out: Vec<&str> = Vec::new();
    let mut inside = false;
    for (i, l) in text.lines().enumerate() {
        let l_ = l.trim_start();
        if l_.starts_with('[') {
            inside = i == at;
        }
        if i == at {
            out.extend(YAZI_FLAVOR.lines());
        } else if !(inside && ["dark", "light"].iter().any(|k| l_.strip_prefix(k).is_some_and(|r| r.trim_start().starts_with('=')))) {
            out.push(l);
        }
    }
    out.join("\n") + "\n"
}

fn yazi(s: &Scheme) -> Result<()> {
    let g = |k: &str| s.get(k);
    let a = ansi(s);
    let (accent, on_accent, text, dim) = (g("primary"), g("textOnPrimary"), g("textOnSurface"), g("textOnSurfaceVariant"));
    let (card, chip, on_chip, faint) = (g("surfaceContainer"), g("secondaryContainer"), g("textOnSecondaryContainer"), g("outline"));
    let error = g("error");
    let mut t = format!(
        r##"# najm: generated from the wallpaper on every change. Don't edit (theme.toml uses it).
[mgr]
cwd = {{ fg = "{accent}", bold = true }}
find_keyword = {{ fg = "{accent}", bold = true, underline = true }}
find_position = {{ fg = "{faint}" }}
symlink_target = {{ fg = "{faint}" }}
marker_copied = {{ fg = "{green}", bg = "{green}" }}
marker_cut = {{ fg = "{error}", bg = "{error}" }}
marker_marked = {{ fg = "{accent}", bg = "{accent}" }}
marker_selected = {{ fg = "{accent}", bg = "{accent}" }}
count_copied = {{ fg = "{surface}", bg = "{green}" }}
count_cut = {{ fg = "{surface}", bg = "{error}" }}
count_selected = {{ fg = "{on_accent}", bg = "{accent}" }}
border_symbol = " "
border_style = {{ fg = "{faint}" }}

[tabs]
active = {{ fg = "{on_accent}", bg = "{accent}", bold = true }}
inactive = {{ fg = "{dim}", bg = "{card}" }}
sep_inner = {{ open = "\ue0b6", close = "\ue0b4" }}
sep_outer = {{ open = "\ue0b6", close = "\ue0b4" }}

[mode]
normal_main = {{ fg = "{on_accent}", bg = "{accent}", bold = true }}
normal_alt = {{ fg = "{on_chip}", bg = "{chip}" }}
select_main = {{ fg = "{surface}", bg = "{tertiary}", bold = true }}
select_alt = {{ fg = "{on_chip}", bg = "{chip}" }}
unset_main = {{ fg = "{surface}", bg = "{error}", bold = true }}
unset_alt = {{ fg = "{on_chip}", bg = "{chip}" }}

[indicator]
parent = {{ fg = "{accent}", bg = "{high}", bold = true }}
current = {{ fg = "{on_chip}", bg = "{chip}", bold = true }}
preview = {{ fg = "{text}", bold = true }}
padding = {{ open = "\ue0b6", close = "\ue0b4" }}

[status]
overall = {{ fg = "{dim}", bg = "{card}" }}
sep_left = {{ open = "\ue0b6", close = "\ue0b4" }}
sep_right = {{ open = "\ue0b6", close = "\ue0b4" }}
perm_sep = {{ fg = "{faint}" }}
perm_type = {{ fg = "{accent}" }}
perm_read = {{ fg = "{dim}" }}
perm_write = {{ fg = "{dim}" }}
perm_exec = {{ fg = "{green}" }}
progress_label = {{ fg = "{text}", bold = true }}
progress_normal = {{ fg = "{accent}", bg = "{chip}" }}
progress_error = {{ fg = "{error}", bg = "{chip}" }}

[which]
border = {{ fg = "{faint}" }}
mask = {{ bg = "{card}" }}
cand = {{ fg = "{accent}", bold = true }}
rest = {{ fg = "{faint}" }}
desc = {{ fg = "{text}" }}
separator = "  "
separator_style = {{ fg = "{faint}" }}

[confirm]
border = {{ fg = "{faint}" }}
title = {{ fg = "{accent}", bold = true }}
btn_yes = {{ fg = "{on_accent}", bg = "{accent}", bold = true }}
btn_no = {{ fg = "{dim}" }}

[spot]
border = {{ fg = "{faint}" }}
title = {{ fg = "{accent}", bold = true }}
tbl_col = {{ fg = "{accent}" }}
tbl_cell = {{ fg = "{on_chip}", bg = "{chip}" }}

[notify]
title_info = {{ fg = "{accent}" }}
title_warn = {{ fg = "{yellow}" }}
title_error = {{ fg = "{error}" }}

[pick]
border = {{ fg = "{faint}" }}
active = {{ fg = "{accent}", bold = true }}
inactive = {{ fg = "{dim}" }}

[input]
border = {{ fg = "{accent}" }}
title = {{ fg = "{accent}", bold = true }}
value = {{ fg = "{text}" }}
selected = {{ fg = "{on_chip}", bg = "{chip}" }}

[cmp]
border = {{ fg = "{faint}" }}
active = {{ fg = "{on_chip}", bg = "{chip}" }}
inactive = {{ fg = "{dim}" }}

[tasks]
border = {{ fg = "{faint}" }}
title = {{ fg = "{accent}", bold = true }}
hovered = {{ fg = "{accent}", bold = true }}

[help]
border = {{ fg = "{faint}" }}
chord = {{ fg = "{accent}" }}
action = {{ fg = "{text}" }}
hovered = {{ fg = "{on_chip}", bg = "{chip}", bold = true }}

[filetype]
rules = [
  {{ url = "*", is = "orphan", fg = "{error}" }},
  {{ mime = "**/image/*", fg = "{image}" }},
  {{ mime = "**/{{audio,video}}/*", fg = "{media}" }},
  {{ mime = "**/application/{{zip,rar,7z*,tar,gzip,xz,zstd,bzip*,lzma,compress,archive,cpio,arj,xar,ms-cab*}}", fg = "{archive}" }},
  {{ mime = "**/application/{{pdf,doc,rtf}}", fg = "{document}" }},
  {{ url = "*", is = "exec", fg = "{green}" }},
  {{ url = "*/", fg = "{text}", bold = true }},
  {{ url = "*", fg = "{dim}" }},
]

[icon]
dirs = [
"##,
        surface = g("surface"),
        high = g("surfaceContainerHigh"),
        tertiary = g("tertiary"),
        green = a[10],
        yellow = a[11],
        image = a[11],
        media = a[13],
        archive = a[9],
        document = a[14],
    );
    for (name, icon) in [
        (".config", "e5fc"),
        (".git", "e5fb"),
        (".github", "e5fd"),
        ("Desktop", "f108"),
        ("Documents", "f401"),
        ("Downloads", "f498"),
        ("Music", "f025"),
        ("Pictures", "e244"),
        ("Public", "f42b"),
        ("Videos", "f447"),
    ] {
        t.push_str(&format!("  {{ name = \"{name}\", text = \"\\u{icon}\", fg = \"{accent}\" }},\n"));
    }
    t.push_str("]\nconds = [\n");
    for (when, icon, colour) in [
        ("orphan", "f127", &error),
        ("link", "f481", &faint),
        ("block", "f0c9", &faint),
        ("char", "f1c0", &faint),
        ("fifo", "f1d1", &faint),
        ("sock", "f1e4", &faint),
        ("sticky", "f08d", &faint),
        ("dummy", "f057", &error),
        ("dir & hovered", "e5fe", &accent),
        ("dir", "e5ff", &accent),
        ("exec", "f489", &a[10]),
        ("!dir", "f15b", &dim),
    ] {
        t.push_str(&format!("  {{ if = \"{when}\", text = \"\\u{icon}\", fg = \"{colour}\" }},\n"));
    }
    t.push_str("]\n");

    let dir = config().join("yazi");
    let ours = dir.join("flavors/najm.yazi");
    put(&ours.join("flavor.toml"), t.as_bytes())?;
    put(&ours.join("tmtheme.xml"), code_colours(s).as_bytes())?;
    let main = dir.join("theme.toml");
    let text = std::fs::read_to_string(&main).unwrap_or_default();
    if text.matches("\"najm\"").count() < 2 {
        put(&main, yazi_choice(&text).as_bytes())?;
    }
    Ok(())
}

fn code_colours(s: &Scheme) -> String {
    let a = ansi(s);
    let (text, faint, accent) = (s.get("textOnSurface"), s.get("outline"), s.get("primary"));
    let mut t = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\n<key>name</key><string>najm</string>\n<key>settings</key><array>\n\
         <dict><key>settings</key><dict><key>background</key><string>{}</string><key>foreground</key><string>{text}</string></dict></dict>\n",
        s.get("surfaceContainer")
    );
    for (scope, colour) in [
        ("comment, punctuation.definition.comment", &faint),
        ("punctuation, meta.brace", &s.get("textOnSurfaceVariant")),
        ("string, markup.raw", &a[10]),
        ("constant, constant.numeric, constant.language, support.constant", &a[11]),
        ("keyword, storage, storage.type, keyword.operator.word", &accent),
        ("entity.name.function, support.function, variable.function", &a[12]),
        ("entity.name.type, entity.name.class, support.type, support.class", &a[14]),
        ("entity.name.tag, markup.heading, entity.name.section", &accent),
        ("entity.other.attribute-name, variable.parameter, meta.preprocessor", &a[13]),
        ("invalid, markup.deleted", &a[9]),
        ("markup.inserted", &a[10]),
    ] {
        t.push_str(&format!(
            "<dict><key>scope</key><string>{scope}</string><key>settings</key><dict><key>foreground</key><string>{colour}</string></dict></dict>\n"
        ));
    }
    t + "</array></dict></plist>\n"
}

pub const MPV_INCLUDE: &str = "include=\"~~/najm.conf\"";

fn mpv(s: &Scheme) -> Result<()> {
    let g = |k: &str| s.get(k);
    let (accent, card, text, dim) = (g("primary"), g("surfaceContainer"), g("textOnSurface"), g("textOnSurfaceVariant"));
    let mut t = format!(
        "# najm: generated from the wallpaper on every change. Don't edit (mpv.conf includes it).\n\
         osd-color=\"{text}\"\nosd-border-color=\"{card}\"\nosd-selected-color=\"{accent}\"\n"
    );
    for (what, colour) in [
        ("background", &card),
        ("timecode", &accent),
        ("title", &dim),
        ("buttons", &text),
        ("top_buttons", &dim),
        ("held_element", &accent),
        ("time_pos", &text),
        ("time_pos_outline", &card),
    ] {
        t.push_str(&format!("script-opts-append=\"osc-{what}_color={colour}\"\n"));
    }
    let dir = config().join("mpv");
    put(&dir.join("najm.conf"), t.as_bytes())?;
    ensure_line(&dir.join("mpv.conf"), "najm.conf", MPV_INCLUDE, false)
}

fn fuzzel(s: &Scheme) -> Result<()> {
    let g = |k: &str| s.get(k);
    let c = |h: String, a: &str| format!("{}{a}", h.trim_start_matches('#'));
    let t = format!(
        "# najm: generated from the wallpaper on every change. Don't edit (fuzzel.ini includes it).\n[colors]\n\
         background={}\ntext={}\nprompt={}\nplaceholder={}\ninput={}\nmatch={}\nselection={}\nselection-text={}\nselection-match={}\nborder={}\n",
        c(g("surfaceContainer"), "f2"),
        c(g("textOnSurface"), "ff"),
        c(g("primary"), "ff"),
        c(g("outline"), "ff"),
        c(g("textOnSurface"), "ff"),
        c(g("primary"), "ff"),
        c(g("secondaryContainer"), "ff"),
        c(g("textOnSecondaryContainer"), "ff"),
        c(g("primary"), "ff"),
        c(g("primary"), "ff"),
    );
    let dir = config().join("fuzzel");
    put(&dir.join("najm-colors.ini"), t.as_bytes())?;
    let main = dir.join("fuzzel.ini");
    let text = std::fs::read_to_string(&main).unwrap_or_default();
    if !text.contains("najm-colors.ini") {
        let line = format!("include={}", dir.join("najm-colors.ini").display());
        let out = if let Some(i) = text.find("[main]") {
            let end = text[i..].find('\n').map(|n| i + n + 1).unwrap_or(text.len());
            format!("{}{line}\n{}", &text[..end], &text[end..])
        } else {
            format!("[main]\n{line}\n{text}")
        };
        put(&main, out.as_bytes())?;
    }
    Ok(())
}

struct App {
    key: &'static str,
    name: &'static str,
    bins: &'static [&'static str],
    live: bool,
    write: fn(&Scheme) -> Result<()>,
}

const APPS: &[App] = &[
    App { key: "kitty", name: "Kitty", bins: &["kitty"], live: true, write: kitty },
    App { key: "gtk", name: "GTK apps", bins: &[], live: false, write: gtk },
    App { key: "zen", name: "Zen / Firefox", bins: &["zen", "zen-beta", "zen-browser", "firefox"], live: false, write: zen },
    App { key: "nvim", name: "Neovim", bins: &["nvim"], live: true, write: nvim },
    App { key: "zed", name: "Zed", bins: &["zed", "zeditor"], live: true, write: zed },
    App { key: "strata", name: "Strata", bins: &["strata"], live: true, write: strata },
    App { key: "telegram", name: "Telegram", bins: &["Telegram", "telegram-desktop"], live: true, write: telegram },
    App { key: "vesktop", name: "Vesktop (Discord)", bins: &["vesktop", "equibop"], live: true, write: vesktop },
    App { key: "swayimg", name: "swayimg", bins: &["swayimg"], live: false, write: swayimg },
    App { key: "cava", name: "cava", bins: &["cava"], live: true, write: cava },
    App { key: "yazi", name: "Yazi", bins: &["yazi"], live: false, write: yazi },
    App { key: "mpv", name: "mpv", bins: &["mpv"], live: false, write: mpv },
    App { key: "fuzzel", name: "Fuzzel", bins: &["fuzzel"], live: false, write: fuzzel },
];

fn on_path(b: &str) -> bool {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).any(|d| d.join(b).is_file())).unwrap_or(false)
}

fn installed(a: &App) -> bool {
    a.bins.is_empty() || a.bins.iter().any(|b| on_path(b))
}

fn applied(key: &str) -> bool {
    let c = config();
    let has = |p: &Path, needle: &str| std::fs::read_to_string(p).map(|t| t.contains(needle)).unwrap_or(false);
    match key {
        "kitty" => has(&c.join("kitty/kitty.conf"), "najm-colors.conf"),
        "zed" => c.join("zed/themes/najm.json").exists(),
        "nvim" => c.join("nvim/lua/najm/palette.lua").exists(),
        "gtk" => has(&c.join("gtk-4.0/gtk.css"), "najm-colors.css"),
        "zen" => browser_profiles().iter().any(|p| p.join("chrome/najm-colors.css").exists()),
        "strata" => c.join("strata/themes/najm.toml").exists(),
        "telegram" => c.join("najm/telegram.tdesktop-theme").exists(),
        "vesktop" => vesktop_dirs().iter().any(|d| d.join("themes/najm.css").exists()),
        "swayimg" => has(&c.join("swayimg/init.lua"), "najm.lua"),
        "cava" => c.join("cava/themes/najm").exists() && has(&c.join("cava/config"), "'najm'"),
        "yazi" => c.join("yazi/flavors/najm.yazi/flavor.toml").exists() && has(&c.join("yazi/theme.toml"), "\"najm\""),
        "mpv" => c.join("mpv/najm.conf").exists() && has(&c.join("mpv/mpv.conf"), "najm.conf"),
        "fuzzel" => has(&c.join("fuzzel/fuzzel.ini"), "najm-colors.ini"),
        _ => false,
    }
}

// NOTE: Before the shell has run for the first time there are no colours yet: najm's own violet, then.
fn first_scheme() -> Result<()> {
    use clap::Parser;
    let file = state().join("scheme.json");
    if file.exists() {
        return Ok(());
    }
    let out = file.to_string_lossy().into_owned();
    let cli = crate::cli::Cli::try_parse_from(["najm", "scheme", "--source", "#cdc0ec", "--mode", "dark", "--out", &out])?;
    if let crate::cli::Cmd::Scheme(args) = cli.cmd {
        crate::color::run(args)?;
    }
    Ok(())
}

pub fn apply(only: Option<String>, skip: Option<String>) -> Result<()> {
    first_scheme()?;
    let s = Scheme::load()?;
    let list =
        |o: &Option<String>| o.as_deref().map(|v| v.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect::<Vec<_>>());
    let (only, skip) = (list(&only), list(&skip).unwrap_or_default());
    let mut done = vec![];
    for a in APPS {
        let wanted = only.as_ref().map(|o| o.iter().any(|x| x == a.key)).unwrap_or(true) && !skip.iter().any(|x| x == a.key);
        if !wanted || (only.is_none() && !installed(a)) {
            continue;
        }
        match (a.write)(&s) {
            Ok(()) => done.push(a.key),
            Err(e) => eprintln!("{}: {e:#}", a.key),
        }
    }
    println!("{}", json!({ "applied": done, "dark": s.dark }));
    Ok(())
}

pub fn reclaim(skip: &[String], dry_run: bool) -> Result<Vec<&'static str>> {
    let s = Scheme::load()?;
    let mut back = vec![];
    for a in APPS.iter().filter(|a| installed(a) && !skip.iter().any(|k| k == a.key)) {
        match would_change(|| (a.write)(&s)) {
            Ok(false) => {}
            Ok(true) if dry_run => back.push(a.name),
            Ok(true) => {
                let was_ours = applied(a.key);
                match (a.write)(&s) {
                    Ok(()) if was_ours => back.push(a.name),
                    Ok(()) => {}
                    Err(e) => eprintln!("{}: {e:#}", a.key),
                }
            }
            Err(e) => eprintln!("{}: {e:#}", a.key),
        }
    }
    Ok(back)
}

pub fn remove(key: &str) -> Result<()> {
    let c = config();
    let rm = |p: PathBuf| {
        let _ = std::fs::remove_file(p);
    };
    match key {
        "kitty" => {
            strip_lines(&c.join("kitty/kitty.conf"), "najm-colors.conf")?;
            rm(c.join("kitty/najm-colors.conf"));
            poke("pkill", &["-USR1", "-x", "kitty"]);
        }
        "zed" => rm(c.join("zed/themes/najm.json")),
        "nvim" => rm(c.join("nvim/lua/najm/palette.lua")),
        "gtk" => {
            for d in ["gtk-3.0", "gtk-4.0"] {
                strip_lines(&c.join(d).join("gtk.css"), "najm-colors.css")?;
                strip_lines(&c.join(d).join("gtk.css"), "/* najm: colours follow")?;
                rm(c.join(d).join("najm-colors.css"));
            }
        }
        "zen" => {
            for p in browser_profiles() {
                strip_lines(&p.join("chrome/userChrome.css"), "najm-colors.css")?;
                rm(p.join("chrome/najm-colors.css"));
            }
        }
        "strata" => rm(c.join("strata/themes/najm.toml")),
        "telegram" => rm(telegram_path()),
        "vesktop" => {
            for d in vesktop_dirs() {
                rm(d.join("themes/najm.css"));
                let sp = d.join("settings/settings.json");
                if let Some(mut v) = std::fs::read_to_string(&sp).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok())
                    && let Some(list) = v["enabledThemes"].as_array() {
                        let kept: Vec<Value> = list.iter().filter(|x| x.as_str() != Some("najm.css")).cloned().collect();
                        v["enabledThemes"] = Value::Array(kept);
                        put(&sp, serde_json::to_string_pretty(&v)?.as_bytes())?;
                    }
            }
        }
        "swayimg" => {
            strip_lines(&c.join("swayimg/init.lua"), "najm.lua")?;
            rm(c.join("swayimg/najm.lua"));
        }
        "cava" => {
            strip_lines(&c.join("cava/config"), "theme = 'najm'")?;
            rm(c.join("cava/themes/najm"));
            poke("pkill", &["-USR1", "-x", "cava"]);
        }
        "yazi" => {
            strip_lines(&c.join("yazi/theme.toml"), "= \"najm\"")?;
            let _ = std::fs::remove_dir_all(c.join("yazi/flavors/najm.yazi"));
        }
        "mpv" => {
            strip_lines(&c.join("mpv/mpv.conf"), "najm.conf\"")?;
            rm(c.join("mpv/najm.conf"));
        }
        "fuzzel" => {
            strip_lines(&c.join("fuzzel/fuzzel.ini"), "najm-colors.ini")?;
            rm(c.join("fuzzel/najm-colors.ini"));
        }
        _ => anyhow::bail!("no app {key}"),
    }
    println!("{}", json!({ "removed": key }));
    Ok(())
}

pub fn status() -> Result<()> {
    let apps: Vec<Value> = APPS
        .iter()
        .map(|a| json!({ "key": a.key, "name": a.name, "installed": installed(a), "applied": applied(a.key), "live": a.live }))
        .collect();
    let follow: Vec<Value> = [("fish", "fish"), ("fzf", "fzf"), ("bat", "bat"), ("starship", "Starship")]
        .iter()
        .filter(|(b, _)| on_path(b))
        .map(|(k, n)| json!({ "key": k, "name": n }))
        .collect();
    println!("{}", json!({ "apps": apps, "terminal": follow }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yazi_uses_our_flavour_and_keeps_the_rest() {
        assert_eq!(yazi_choice(""), YAZI_FLAVOR);
        assert_eq!(yazi_choice("[mgr]\ncwd = 1\n"), format!("{YAZI_FLAVOR}\n[mgr]\ncwd = 1\n"));
        let taken = "[flavor]\ndark = \"dracula\"\nlight= \"day\"\n\n[mgr]\ndark = 1\n";
        assert_eq!(yazi_choice(taken), format!("{YAZI_FLAVOR}\n[mgr]\ndark = 1\n"));
    }

    #[test]
    fn our_colours_come_after_everyone_elses() {
        let f = std::env::temp_dir().join(format!("najm-word-{}.conf", std::process::id()));
        let run = |text: &str| {
            std::fs::write(&f, text).unwrap();
            let rival = |l: &str| l.starts_with("include ") && sets_colours(l);
            have_last_word(&f, "najm-colors.conf", "include najm-colors.conf", Place::Bottom, rival).unwrap();
            std::fs::read_to_string(&f).unwrap()
        };
        let good = "font Inter\ninclude najm-colors.conf\ninclude my-keys.conf\n";
        assert_eq!(run(good), good);
        let taken = "include najm-colors.conf\nfont Inter\ninclude themes/noctalia.conf\nbell no\n";
        assert_eq!(run(taken), "font Inter\ninclude themes/noctalia.conf\ninclude najm-colors.conf\nbell no\n");
        assert_eq!(run("background #000\n"), "background #000\ninclude najm-colors.conf\n");
        std::fs::remove_file(&f).unwrap();
    }
}
