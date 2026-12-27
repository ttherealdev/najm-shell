//! What the settings say about things outside the shell: how Hyprland looks, the keyboard, and the lights

use crate::services::{Helper, hypr, lights};
use najm_core::config::{Config, Keyboard, Look, Rgb};
use serde_json::{Map, Value, json};
use std::process::ChildStdin;

pub const PRESETS: [&str; 5] = ["crisp", "soft", "glass", "minimal", "fast"];
/// A whole look by its name, as settings
pub fn preset(name: &str) -> Option<Map<String, Value>> {
    let v = match name {
        "crisp" => json!({ "rounding": 8, "roundingPower": 2, "gapsIn": 4, "gapsOut": 8, "activeOpacity": 1, "inactiveOpacity": 1, "dimInactive": false, "blur": false, "shadow": true, "shadowRange": 10, "shadowPower": 3 }),
        "soft" => json!({ "rounding": 16, "roundingPower": 3, "gapsIn": 6, "gapsOut": 12, "activeOpacity": 0.95, "inactiveOpacity": 0.88, "dimInactive": false, "blur": true, "blurSize": 8, "blurPasses": 2, "shadow": true, "shadowRange": 18, "shadowPower": 4 }),
        "glass" => json!({ "rounding": 18, "roundingPower": 3, "gapsIn": 6, "gapsOut": 14, "activeOpacity": 0.85, "inactiveOpacity": 0.75, "dimInactive": false, "blur": true, "blurSize": 10, "blurPasses": 3, "blurVibrancy": 0.3, "shadow": true, "shadowRange": 22, "shadowPower": 4 }),
        "minimal" => json!({ "rounding": 0, "roundingPower": 2, "gapsIn": 0, "gapsOut": 0, "activeOpacity": 1, "inactiveOpacity": 1, "dimInactive": true, "dimStrength": 0.15, "blur": false, "shadow": false }),
        "fast" => json!({ "rounding": 6, "roundingPower": 2, "gapsIn": 3, "gapsOut": 6, "activeOpacity": 1, "inactiveOpacity": 1, "dimInactive": false, "blur": false, "shadow": false }),
        _ => return None,
    };
    let mut all = v.as_object()?.clone();
    all.extend([("border".to_string(), json!(1)), ("managed".to_string(), json!(true))]);
    Some(all)
}

#[derive(Default)]
pub struct Outside {
    /// What Hyprland was told last
    look: String,
    layer: String,
    keys: Option<(String, String)>,
    lights: Option<(Helper, ChildStdin)>,
    /// What the lights were told last
    shown: String,
}

impl Outside {
    /// Tell everybody what changed for them. True if the lights go out: they are let go in a moment.
    pub fn follow(&mut self, s: &Config, game: bool) -> bool {
        // Game mode has a look of its own; when it ends Hyprland reads its config again, and we tell it anew
        if s.look.managed && !game {
            let l = look(&s.look);
            if l != self.look {
                hypr::configure(l.clone(), String::new());
                self.look = l;
            }
        }
        let l = layer(&s.look);
        if l != self.layer {
            hypr::configure(l.clone(), String::new());
            self.layer = l;
        }
        // Hyprland's own config has these already: only a change is told
        let k = keyboard(&s.keyboard);
        if self.keys.replace(k.clone()).is_some_and(|was| was != k) {
            hypr::configure(k.0, k.1);
        }
        self.light(&s.rgb, s.plugins.rgb)
    }

    fn light(&mut self, s: &Rgb, there: bool) -> bool {
        let on = there && s.enabled;
        if self.lights.as_mut().is_some_and(|l| !l.0.alive()) {
            self.lights = None;
        }
        if on && self.lights.is_none() {
            self.shown.clear();
            self.lights = lights::serve();
        }
        let Some((_, to)) = &mut self.lights else { return false };
        let say = scene(s, on);
        if say != self.shown {
            lights::say(to, &say);
            self.shown = say;
            return !on;
        }
        false
    }
    /// They faded out, unless they were switched on again meanwhile
    pub fn let_go(&mut self, s: &Config) {
        if !(s.plugins.rgb && s.rgb.enabled) {
            self.lights = None;
        }
    }
    /// Hyprland read its config again and forgot what it was told
    pub fn forgotten(&mut self) {
        self.look.clear();
        self.layer.clear();
    }
    /// The lights take their colours from the wallpaper's
    pub fn recoloured(&mut self) {
        self.shown.clear();
    }
}

fn scene(s: &Rgb, on: bool) -> String {
    let mut cfg = serde_json::to_value(s).unwrap_or(Value::Null);
    if let Some(c) = cfg.as_object_mut() {
        c.remove("enabled");
    }
    json!({ "cfg": cfg, "on": on, "fade": 260 }).to_string()
}

fn look(l: &Look) -> String {
    let single = if l.single_gaps < 0 { l.gaps_out } else { l.single_gaps };
    format!(
        "hl.config({{ decoration = {{ rounding = {}, rounding_power = {:.2}, active_opacity = {:.3}, inactive_opacity = {:.3}, dim_inactive = {}, dim_strength = {:.3}, \
         blur = {{ enabled = {}, size = {}, passes = {}, vibrancy = {:.3}, brightness = {:.3}, contrast = {:.3}, noise = {:.4}, xray = {}, popups = {} }}, \
         shadow = {{ enabled = {}, range = {}, render_power = {} }} }}, general = {{ gaps_in = {}, gaps_out = {}, border_size = {} }} }}) \
         hl.workspace_rule({{ workspace = \"w[tv1]s[false]\", gaps_out = {single} }}) hl.workspace_rule({{ workspace = \"f[1]s[false]\", gaps_out = {single} }})",
        l.rounding, l.rounding_power, l.active_opacity, l.inactive_opacity, l.dim_inactive, l.dim_strength,
        l.blur, l.blur_size, l.blur_passes, l.blur_vibrancy, l.blur_brightness, l.blur_contrast, l.blur_noise, l.blur_xray, l.blur_popups,
        l.shadow, l.shadow_range, l.shadow_power, l.gaps_in, l.gaps_out, l.border,
    )
}
/// The glass behind the shell itself
fn layer(l: &Look) -> String {
    let least = l.shell_ignore_alpha.clamp(0.0, 0.9);
    format!("hl.layer_rule({{ match = {{ namespace = \"^quickshell:shell$\" }}, blur = {}, xray = {}, ignore_alpha = {least:.2} }}) \
         hl.layer_rule({{ match = {{ namespace = \"^bar-capture$\" }}, no_anim = true }})", l.shell_blur, l.shell_xray)
}

/// As Lua, and as it was before
fn keyboard(k: &Keyboard) -> (String, String) {
    // these go into a command, so nothing but what a layout can be called
    let clean = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric() || "_-:,()".contains(*c)).collect::<String>();
    let all = |name: &str| k.layouts.iter().map(|l| clean(l[name].as_str().unwrap_or_default())).collect::<Vec<_>>().join(",");
    let (layout, variant) = (all("layout"), all("variant"));
    let options = [&k.switch_key, &k.extra_options].into_iter().filter(|o| !o.is_empty()).map(|o| clean(o)).collect::<Vec<_>>().join(",");
    let (delay, rate, numlock) = (k.repeat_delay, k.repeat_rate, k.numlock);
    (
        format!("hl.config({{ input = {{ kb_layout = \"{layout}\", kb_variant = \"{variant}\", kb_options = \"{options}\", repeat_delay = {delay}, repeat_rate = {rate}, numlock_by_default = {numlock} }} }})"),
        format!("keyword input:kb_layout {layout}; keyword input:kb_variant {variant}; keyword input:kb_options {options}; keyword input:repeat_delay {delay}; keyword input:repeat_rate {rate}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spells_it_for_hyprland() {
        let mut c = Config::default();
        c.keyboard.layouts.push(json!({ "layout": "us\"; exec rm", "variant": "intl" }));
        let (lua, old) = keyboard(&c.keyboard);
        assert!(lua.contains("kb_layout = \"us,ara,usexecrm\", kb_variant = \",,intl\", kb_options = \"grp:caps_toggle\""), "{lua}");
        assert!(old.starts_with("keyword input:kb_layout us,ara,usexecrm;"));
        c.look.single_gaps = -1;
        let l = look(&c.look);
        assert!(l.contains("active_opacity = 0.800") && l.contains("gaps_out = 10 })"), "{l}");
        assert_eq!(l.matches('{').count(), l.matches('}').count());
        assert!(layer(&c.look).contains("blur = true, xray = false, ignore_alpha = 0.20 })"));
    }

    #[test]
    fn looks_only_have_settings_there_are() {
        let known = serde_json::to_value(Look::default()).unwrap();
        for name in PRESETS {
            assert!(preset(name).unwrap().keys().all(|k| known.get(k).is_some()), "{name}");
        }
    }

    #[test]
    fn the_lights_get_only_what_they_know() {
        let v: Value = serde_json::from_str(&scene(&Config::default().rgb, true)).unwrap();
        assert!(v["cfg"].get("enabled").is_none() && v["cfg"]["sortHue"] == true && v["on"] == true);
    }
}
