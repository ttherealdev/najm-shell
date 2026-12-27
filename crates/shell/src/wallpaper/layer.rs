//! What is behind everything: one picture or video, or two on their way from one to the other

use super::{Change, Do, OWN, Walls};
use crate::act::Act;
use crate::app::Look;
use najm_core::paths;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::effect::{Effect, Input, Value};
use najm_ui::el::{El, Ui, effect, image, stack};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::Color;
use std::path::{Path, PathBuf};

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

    let e = change(look, ui, c, fit);
    if !c.started {
        // Until everything is there, the old one stays. A picture that can't be read isn't waited for.
        let missing = e.inputs.iter().filter(|i| !ui.ready(&i.source, i.size, i.fit) && !ui.images_bad(&i.source)).count();
        // compiled while nothing moves yet
        ui.prepare(&e.shader);
        if missing == 0 {
            ui.emit(act(Do::Started(c.turn)));
        }
        return back.kids(c.from.as_deref().map(picture));
    }
    let broken = e.inputs.iter().any(|i| ui.images_bad(&i.source)) || !ui.prepare(&e.shader);
    // It is still there for the first moment, so there is no gap if the new one is late
    let gone = ui.now_at(Id::new(("wall", c.turn))).is_some_and(|t| t >= 1.0);
    if broken || gone { back.kid(picture(&c.to)) } else { back.kid(effect(e).fill_w().fill_h()) }
}

fn change(look: &Look, ui: &mut Ui<Act>, c: &Change, fit: Fit) -> Effect {
    let shaders = paths::shell_dir().join("shaders");
    let own = OWN.iter().position(|k| *k == c.kind);
    let curve = match own {
        Some(0) => Curve::InOutQuad,
        Some(_) => Curve::Linear,
        None => Curve::InOutSine,
    };
    let t = if c.started { ui.glide_in(Id::new(("wall", c.turn)), 0.0, 1.0, Tween::new(c.ms, curve)) } else { 0.0 };
    let from = c.from.clone().unwrap_or_else(|| c.to.clone());
    let input = |name: &str, file: PathBuf| Input { name: name.into(), source: Source::File(file), fit, size: None };
    let (w, h) = ui.size;

    if let Some(kind) = own {
        return Effect {
            shader: shaders.join("transition.frag"),
            inputs: vec![input("from", from), input("to", c.to.clone())],
            values: vec![
                ("progress", Value::Number(t)),
                ("kind", Value::Number(kind as f32)),
                ("aspect", Value::Number(w / h.max(1.0))),
                ("origin", Value::Two([c.origin.0, c.origin.1])),
                ("accent", Value::Four(look.c.primary.0)),
            ],
        };
    }
    let mut inputs = vec![input("u_tex_old", from.clone()), input("u_tex_new", c.to.clone())];
    let mut values = vec![("u_progress", Value::Number(t)), ("u_res", Value::Two([w, h]))];
    match c.kind {
        "slat-turn" | "sunlit-arcade" => {
            // Not a picture but numbers for the light: every pixel has to arrive as it is
            let light = shaders.join("transitions/studio-environment.png");
            inputs.push(Input { size: Some((1536, 1024)), ..input("u_studio_environment", light) });
            let three = |c: Color| Value::Three([c.0[0], c.0[1], c.0[2]]);
            values.extend([
                ("u_studio_surface", three(look.c.surface)),
                ("u_studio_surface_variant", three(look.c.surface_container_high)),
                ("u_studio_primary_container", three(look.c.primary_container)),
                ("u_studio_secondary_container", three(look.c.secondary_container)),
            ]);
        }
        "mosaic-tumble" => {
            // Every place wants something, even if there are fewer than twenty
            for i in 0..20 {
                let name = format!("u_tex_thumb_{i}");
                inputs.push(match c.thumbs.get(i) {
                    Some(t) => Input { size: Some((256, 144)), fit: Fit::Cover, ..input(&name, t.clone()) },
                    None => input(&name, from.clone()),
                });
            }
            values.push(("u_thumb_count", Value::Whole(c.thumbs.len() as i32)));
        }
        _ => {}
    }
    Effect { shader: shaders.join(format!("transitions/{}.frag", c.kind)), inputs, values }
}
