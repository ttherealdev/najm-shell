use crate::paths::{state, write_atomic};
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
    write_atomic(&p, t.as_bytes())?;

    let _ = Command::new("pkill").args(["-USR1", "-x", "kitty"]).status();
    let _ = Command::new("pkill").args(["-USR1", "-f", "kitty-wrapped"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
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
    write_atomic(&config().join("zed/themes/najm.json"), serde_json::to_string_pretty(&theme)?.as_bytes())?;

    let sp = config().join("zed/settings.json");
    if let Ok(text) = std::fs::read_to_string(&sp) {
        let want = if s.dark { "\"mode\": \"dark\"" } else { "\"mode\": \"light\"" };
        let other = if s.dark { "\"mode\": \"light\"" } else { "\"mode\": \"dark\"" };
        if text.contains(other) {
            write_atomic(&sp, text.replacen(other, want, 1).as_bytes())?;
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
    write_atomic(&config().join("nvim/lua/najm/palette.lua"), t.as_bytes())?;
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
        write_atomic(&dir.join("najm-colors.css"), css.as_bytes())?;
        let main = dir.join("gtk.css");
        let text = std::fs::read_to_string(&main).unwrap_or_default();
        if !text.contains("najm-colors.css") {
            write_atomic(&main, format!("/* najm: colours follow the wallpaper (najm-colors.css is rewritten on every change) */\n@import url(\"najm-colors.css\");\n{text}").as_bytes())?;
        }
    }

    let scheme = if s.dark { "'prefer-dark'" } else { "'prefer-light'" };
    let _ = Command::new("dconf").args(["write", "/org/gnome/desktop/interface/color-scheme", scheme]).status();
    cursor(s);
    Ok(())
}

fn cursor(s: &Scheme) {
    let cfg: Value =
        std::fs::read_to_string(config().join("najm/config.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let pick = cfg["look"]["cursor"].as_str().unwrap_or("auto");
    let size = cfg["look"]["cursorSize"].as_u64().unwrap_or(24);
    let theme = if pick == "auto" || pick.is_empty() { if s.dark { "Bibata-Modern-Ice" } else { "Bibata-Modern-Classic" } } else { pick };
    let _ = Command::new("hyprctl").args(["setcursor", theme, &size.to_string()]).stdout(Stdio::null()).status();
    let _ = Command::new("dconf").args(["write", "/org/gnome/desktop/interface/cursor-theme", &format!("'{theme}'")]).status();
    let _ = Command::new("dconf").args(["write", "/org/gnome/desktop/interface/cursor-size", &size.to_string()]).status();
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
        write_atomic(&chrome.join("najm-colors.css"), css.as_bytes())?;
        let main = chrome.join("userChrome.css");
        let text = std::fs::read_to_string(&main).unwrap_or_default();
        if !text.contains("najm-colors.css") {
            write_atomic(&main, format!("@import url(\"najm-colors.css\");\n{text}").as_bytes())?;
        }

        let user = p.join("user.js");
        let ujs = std::fs::read_to_string(&user).unwrap_or_default();
        if !ujs.contains("toolkit.legacyUserProfileCustomizations.stylesheets") {
            write_atomic(&user, format!("{ujs}user_pref(\"toolkit.legacyUserProfileCustomizations.stylesheets\", true);\n").as_bytes())?;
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
    write_atomic(&dir.join("themes/najm.toml"), t.as_bytes())?;

    let sp = dir.join("settings.toml");
    if let Ok(text) = std::fs::read_to_string(&sp) {
        let fixed: Vec<String> =
            text.lines().map(|l| if l.starts_with("theme = ") { "theme = \"najm\"".to_string() } else { l.to_string() }).collect();
        let mut out = fixed.join("\n");
        if !out.contains("theme = ") {
            out = format!("theme = \"najm\"\n{out}");
        }
        if out != text.trim_end() {
            write_atomic(&sp, (out + "\n").as_bytes())?;
        }
    }
    Ok(())
}

pub fn apply(only: Option<String>) -> Result<()> {
    let s = Scheme::load()?;
    let want = |k: &str| only.as_deref().map(|o| o.split(',').any(|x| x.trim() == k)).unwrap_or(true);
    let mut done = vec![];
    let mut run = |k: &str, f: &dyn Fn(&Scheme) -> Result<()>| {
        if want(k) {
            match f(&s) {
                Ok(()) => done.push(k.to_string()),
                Err(e) => eprintln!("{k}: {e:#}"),
            }
        }
    };
    run("kitty", &kitty);
    run("zed", &zed);
    run("nvim", &nvim);
    run("gtk", &gtk);
    run("zen", &zen);
    run("strata", &strata);
    println!("{}", json!({ "applied": done, "dark": s.dark }));
    Ok(())
}

pub fn status() -> Result<()> {
    let c = config();
    let has = |p: &Path, needle: &str| std::fs::read_to_string(p).map(|t| t.contains(needle)).unwrap_or(false);
    println!(
        "{}",
        json!({
            "kitty": has(&c.join("kitty/kitty.conf"), "najm-colors.conf"),
            "zed": c.join("zed/themes/najm.json").exists(),
            "nvim": c.join("nvim/lua/najm/palette.lua").exists(),
            "gtk": has(&c.join("gtk-4.0/gtk.css"), "najm-colors.css"),
            "zen": browser_profiles().iter().any(|p| p.join("chrome/najm-colors.css").exists()),
        })
    );
    Ok(())
}
