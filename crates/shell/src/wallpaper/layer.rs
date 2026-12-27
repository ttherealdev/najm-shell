use super::{Change, Do, SEEING, Walls};
use crate::act::Act;
use crate::app::Look;
use najm_core::paths;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::effect::{Effect, Input, Value};
use najm_ui::el::{El, Ui, effect, image, stack};
use najm_ui::images::{Fit, Source};
use najm_ui::sight::Sight;
use najm_ui::video::is_video;
use std::path::{Path, PathBuf};

const SOFT: (u32, u32) = (1280, 720);

fn act(d: Do) -> Act {
    Act::Wall(d)
}

pub fn view(look: &Look, ui: &mut Ui<Act>, w: &Walls) -> El<Act> {
    let fit = match look.s.settings.wallpaper.fit.as_str() {
        "fit" => Fit::Contain,
        "center" => Fit::Center,
        _ => Fit::Cover,
    };
    let picture = |p: &Path| image(Source::File(p.into()), fit).fill_w().fill_h();
    let back = stack().fill_w().fill_h().bg(look.c.surface);
    let Some(c) = &w.change else { return back.kids(w.shown.as_deref().map(picture)) };

    let e = change(ui, c, fit);
    if !c.started {
        let missing = e.inputs.iter().filter(|i| !ui.ready(&i.source, i.size, i.fit) && !ui.images_bad(&i.source)).count();
        ui.prepare(&e.shader);
        if missing == 0 && (c.sight.is_some() || !SEEING.contains(&c.kind)) {
            ui.emit(act(Do::Started(c.turn)));
        }
        return back.kids(c.from.as_deref().map(picture));
    }
    let broken = e.inputs.iter().any(|i| ui.images_bad(&i.source)) || !ui.prepare(&e.shader);
    let gone = ui.now_at(Id::new(("wall", c.turn))).is_some_and(|t| t >= 1.0);
    if broken || gone { back.kid(picture(&c.to)) } else { back.kid(effect(e).fill_w().fill_h()) }
}

fn change(ui: &mut Ui<Act>, c: &Change, fit: Fit) -> Effect {
    let shaders = paths::shell_dir().join("shaders");
    let plain = ["fade", "blinds"].iter().position(|k| *k == c.kind);
    let curve = match plain {
        Some(0) => Curve::InOutQuad,
        Some(_) => Curve::Linear,
        None if SEEING.contains(&c.kind) => Curve::Linear,
        None => Curve::InOutSine,
    };
    let t = if c.started { ui.glide_in(Id::new(("wall", c.turn)), 0.0, 1.0, Tween::new(c.ms, curve)) } else { 0.0 };
    let from = c.from.clone().unwrap_or_else(|| c.to.clone());
    let input = |name: &str, file: PathBuf| Input { name: name.into(), source: Source::File(file), fit, size: None };
    let (w, h) = ui.size;

    if let Some(kind) = plain {
        return Effect {
            shader: shaders.join("transition.frag"),
            inputs: vec![input("from", from), input("to", c.to.clone())],
            values: vec![("progress", Value::Number(t)), ("kind", Value::Number(kind as f32))],
        };
    }
    let mut inputs = vec![input("u_tex_old", from.clone()), input("u_tex_new", c.to.clone())];
    let mut values = vec![("u_progress", Value::Number(t)), ("u_res", Value::Two([w, h]))];
    match c.kind {
        "slat-turn" => {
            // NOTE: Not a picture but numbers for the light: every pixel has to arrive as it is.
            let light = shaders.join("transitions/studio-environment.png");
            inputs.push(Input { size: Some((1536, 1024)), ..input("u_studio_environment", light) });
        }
        "mosaic-tumble" => {
            for i in 0..20 {
                let name = format!("u_tex_thumb_{i}");
                inputs.push(match c.thumbs.get(i) {
                    Some(t) => Input { size: Some((256, 144)), fit: Fit::Cover, ..input(&name, t.clone()) },
                    None => input(&name, from.clone()),
                });
            }
            values.push(("u_thumb_count", Value::Whole(c.thumbs.len() as i32)));
        }
        k if SEEING.contains(&k) => {
            let blind = Default::default();
            let [old, new]: &[Sight; 2] = c.sight.as_deref().unwrap_or(&blind);
            let place = |s: &Sight, at| Value::Two(s.on_screen(at, w / h.max(1.0), fit == Fit::Cover));
            let mut soft = |name: &str, p: &PathBuf| {
                let source = if is_video(p) { Source::File(p.clone()) } else { Source::Blurred(p.clone()) };
                inputs.push(Input { name: name.into(), source, fit, size: Some(SOFT) });
            };
            match k {
                "first-light" => {
                    soft("u_soft_old", &c.small[0]);
                    soft("u_soft_new", &c.small[1]);
                    values.extend([("u_light", place(new, new.light)), ("u_glow", Value::Three(new.glow))]);
                }
                "papercut" => {
                    soft("u_soft_new", &c.small[1]);
                    let names = ["u_tone_0", "u_tone_1", "u_tone_2", "u_tone_3", "u_tone_4"];
                    values.push(("u_light", place(new, new.light)));
                    values.extend(names.into_iter().zip(&new.tones).map(|(n, t)| (n, Value::Four([t.color[0], t.color[1], t.color[2], t.from]))));
                }
                _ => values.extend([("u_focus_old", place(old, old.focus)), ("u_focus_new", place(new, new.focus))]),
            }
        }
        _ => {}
    }
    Effect { shader: shaders.join(format!("transitions/{}.frag", c.kind)), inputs, values }
}
