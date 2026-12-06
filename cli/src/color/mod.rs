pub mod analyze;
pub mod presets;
mod roles;
mod scheme;

use crate::cli::{Mode, SchemeArgs, Strategy, Variant};
use crate::paths::{from_url, write_atomic};
use analyze::Analysis;
use anyhow::{Context, Result, bail};
use material_colors::color::Rgb;
use serde_json::{Map, Value, json};

pub const ENGINE: u32 = 1;

pub fn run(args: SchemeArgs) -> Result<()> {
    if args.list_presets {
        println!("{}", presets::list());
        return Ok(());
    }
    if let Some(key) = &args.preset {
        return run_preset(&args, key);
    }
    let analysis = match args.image.as_deref() {
        Some(src) => Some(analyze::analyze(&from_url(src), args.candidates.max(1))?),
        None => None,
    };

    let source = match (&args.source, args.pick, &analysis) {
        (Some(hex), _, _) => parse_hex(hex)?,
        (None, Some(i), Some(a)) => a.candidates.get(i).or(a.candidates.first()).context("no colours found")?.color,
        (None, None, Some(a)) if args.strategy == Strategy::Dominant => a.dominant,
        (None, None, Some(a)) => a.candidates.first().context("no colours found")?.color,
        _ => bail!("give a wallpaper or --source #rrggbb"),
    };

    let dark = match args.mode {
        Mode::Dark => true,
        Mode::Light => false,
        Mode::Auto => analysis.as_ref().map(Analysis::prefers_dark).unwrap_or(true),
    };
    let own = args.source.is_none() && args.pick.is_none();
    let dominant_grey = args.strategy == Strategy::Dominant && material_colors::hct::Hct::new(source).get_chroma() < 8.0;
    let grey = analysis.as_ref().is_some_and(|a| a.grey) || dominant_grey;

    let variant = if grey && own { Variant::Monochrome } else { args.variant };

    let neutral_base =
        args.source.is_none() && !grey && args.strategy == Strategy::Auto && analysis.as_ref().is_some_and(|a| a.mostly_grey);

    let colors = final_roles(variant, source, dark, args.contrast, neutral_base);
    let candidates: Vec<Value> = analysis
        .as_ref()
        .map(|a| a.candidates.iter().map(|c| candidate_json(c, dark, args.contrast, neutral_base)).collect())
        .unwrap_or_default();

    let doc = json!({
        "engine": ENGINE,
        "tag": args.tag,
        "dark": dark,
        "mode": mode_key(args.mode),
        "variant": variant.key(),
        "contrast": args.contrast,
        "source": hex(source),
        "grey": grey,
        "neutralBase": neutral_base,
        "strategy": match args.strategy { Strategy::Auto => "auto", Strategy::Vivid => "vivid", Strategy::Dominant => "dominant" },
        "preset": Value::Null,
        "lstar": analysis.as_ref().map(|a| round1(a.lightness)),
        "lstarTop": analysis.as_ref().map(|a| round1(a.lightness_top)),
        "lightShare": analysis.as_ref().map(|a| round1(a.light_share * 100.0)),
        "darkShare": analysis.as_ref().map(|a| round1(a.dark_share * 100.0)),
        "candidates": candidates,
        "colors": colors,
    });
    let text = serde_json::to_string_pretty(&doc)?;
    match &args.out {
        Some(path) => write_atomic(path, text.as_bytes())?,
        None => println!("{text}"),
    }
    Ok(())
}

fn candidate_json(c: &analyze::Candidate, dark: bool, contrast: f64, neutral_base: bool) -> Value {
    let mut previews = Map::new();
    for v in Variant::ALL {
        let r = final_roles(v, c.color, dark, contrast, neutral_base);
        let g = |k: &str| r.get(k).cloned().unwrap_or(Value::Null);
        previews.insert(v.key().into(), json!([g("primary"), g("secondaryContainer"), g("tertiary"), g("surfaceContainerHigh")]));
    }
    json!({ "color": hex(c.color), "share": round1(c.share * 100.0), "previews": previews })
}

fn mode_key(m: Mode) -> &'static str {
    match m {
        Mode::Auto => "auto",
        Mode::Dark => "dark",
        Mode::Light => "light",
    }
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

pub fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.red, c.green, c.blue)
}

fn parse_hex(s: &str) -> Result<Rgb> {
    let h = s.trim_start_matches('#');
    if h.len() != 6 {
        bail!("colour must be #rrggbb, got {s}");
    }
    let v = u32::from_str_radix(h, 16)?;
    Ok(Rgb::new((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

fn run_preset(args: &SchemeArgs, key: &str) -> Result<()> {
    let p = presets::find(key).with_context(|| format!("no preset {key} (bar scheme --list-presets)"))?;
    let (primary, colors) = p.roles(args.accent.as_deref());
    let doc = json!({
        "engine": ENGINE, "tag": args.tag, "dark": p.dark, "mode": if p.dark { "dark" } else { "light" },
        "variant": "preset", "contrast": 0.0, "source": hex(primary), "grey": false, "neutralBase": false,
        "strategy": "preset", "preset": p.key, "accent": args.accent.clone().unwrap_or_else(|| p.accents[0].0.into()),
        "lstar": null, "lstarTop": null, "candidates": [], "colors": colors,
    });
    let text = serde_json::to_string_pretty(&doc)?;
    match &args.out {
        Some(path) => write_atomic(path, text.as_bytes())?,
        None => println!("{text}"),
    }
    Ok(())
}

fn final_roles(variant: Variant, source: Rgb, dark: bool, contrast: f64, neutral_base: bool) -> Value {
    let mut colors = roles::to_json(&scheme::build(variant, source, dark, contrast));
    let mono = roles::to_json(&scheme::build(Variant::Monochrome, source, dark, contrast));
    let Value::Object(c) = &mut colors else { return colors };
    let Value::Object(m) = mono else { return colors };
    if variant == Variant::Monochrome {
        let pairs = [
            ("error", "textOnSurface"),
            ("textOnError", "surface"),
            ("errorContainer", "surfaceContainerHighest"),
            ("textOnErrorContainer", "textOnSurface"),
        ];
        for (k, from) in pairs {
            if let Some(v) = m.get(from) {
                c.insert(k.into(), v.clone());
            }
        }
    } else if neutral_base {
        let accent = |k: &str| {
            ["primary", "secondary", "tertiary", "error", "inverseprimary", "surfacetint"].iter().any(|a| k.to_lowercase().contains(a))
        };
        for (k, v) in &m {
            if !accent(k) {
                c.insert(k.clone(), v.clone());
            }
        }
        let n = roles::to_json(&scheme::build(Variant::Neutral, source, dark, contrast));
        for k in ["secondaryContainer", "textOnSecondaryContainer"] {
            if let Some(v) = n.get(k) {
                c.insert(k.into(), v.clone());
            }
        }
    }
    colors
}
