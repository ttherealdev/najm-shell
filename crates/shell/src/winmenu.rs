use crate::act::Act;
use crate::app::Look;
use crate::bar::Island;
use crate::panel::{Hang, Panel, Side};
use crate::services::apps::{self, App};
use crate::services::hypr::{self, Win};
use crate::theme::{BODY, SMALL, Style};
use crate::widgets::IconButton;
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, col, icon, image, row, stack, text};
use najm_ui::images::Fit;
use najm_ui::text::{BOLD, DEMI, Type};

#[derive(Default)]
pub struct WinMenu {
    pub shown: bool,
    win: Option<Win>,
    sure: bool,
}
#[derive(Clone, Debug)]
pub enum Do {
    Toggle,
    Close,
    Now(Option<Win>),
    Float,
    Maximise,
    Fullscreen,
    Pin,
    Centre,
    Hide,
    Move(i32, bool),
    Quit,
    Kill,
    Unhide(String),
}

impl WinMenu {
    pub fn act(&mut self, d: Do, hidden: usize, workspace: i32) -> bool {
        let address = self.win.as_ref().map(|w| w.address.clone());
        let tell = |lua: &str, old: &str| {
            if let Some(a) = &address {
                let w = format!("window = \"address:{a}\"");
                hypr::tell(
                    &lua.replace("$W", &w),
                    &old.replace("$W", &format!("address:{a}")),
                );
            }
        };
        match d {
            Do::Toggle if self.shown => return self.act(Do::Close, hidden, workspace),
            Do::Toggle => {
                self.sure = false;
                return true;
            }
            Do::Close => (self.shown, self.sure) = (false, false),
            Do::Now(w) => {
                self.shown |= w.is_some() || hidden > 0;
                self.win = w;
                return false;
            }
            Do::Float => tell(
                "hl.dsp.window.float({ action = \"toggle\", $W })",
                "togglefloating $W",
            ),
            Do::Maximise => tell(
                "hl.dsp.window.fullscreen({ mode = \"maximized\", action = \"toggle\", $W })",
                "fullscreenstate 1 -1",
            ),
            Do::Fullscreen => tell(
                "hl.dsp.window.fullscreen({ mode = \"fullscreen\", action = \"toggle\", $W })",
                "fullscreenstate 2 -1",
            ),
            Do::Pin => tell("hl.dsp.window.pin({ action = \"toggle\", $W })", "pin $W"),
            Do::Centre => tell("hl.dsp.window.center({ $W })", "centerwindow"),
            Do::Hide => {
                tell(
                    "hl.dsp.window.move({ workspace = \"special:minimized\", follow = false, $W })",
                    "movetoworkspacesilent special:minimized,$W",
                );
                self.shown = false;
                return false;
            }
            Do::Move(to, follow) => {
                let old = if follow {
                    "movetoworkspace"
                } else {
                    "movetoworkspacesilent"
                };
                tell(
                    &format!(
                        "hl.dsp.window.move({{ workspace = \"{to}\", follow = {follow}, $W }})"
                    ),
                    &format!("{old} {to},$W"),
                );
            }
            Do::Quit => {
                tell("hl.dsp.window.close({ $W })", "closewindow $W");
                self.shown = false;
                return false;
            }
            Do::Kill if !self.sure => {
                self.sure = true;
                return false;
            }
            Do::Kill => {
                tell("hl.dsp.window.kill({ $W })", "killwindow $W");
                (self.shown, self.sure) = (false, false);
                return false;
            }
            Do::Unhide(a) => {
                hypr::tell(
                    &format!(
                        "hl.dsp.window.move({{ workspace = \"{workspace}\", window = \"address:{a}\" }})"
                    ),
                    &format!("movetoworkspace {workspace},address:{a}"),
                );
            }
        }
        self.shown
    }
}

fn act(d: Do) -> Act {
    Act::WinMenu(d)
}
fn face(look: &Look, app: Option<&App>, size: f32) -> El<Act> {
    let own = app
        .and_then(|a| look.s.icons.find(&a.icon))
        .or_else(|| look.s.icons.find("application-x-executable"));
    own.map_or_else(
        || icon("widgets", size, 0.0, look.c.text),
        |s| image(s, Fit::Contain).sized(size, size),
    )
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> Option<(El<Act>, Hang)> {
    let w = &look.s.winmenu;
    let grows = look.s.settings.bar.panels == "morph" && look.m.style != Style::Band;
    let under = ui.place(Island::Left.id()).map_or(340.0, |r| r.w);
    let width = if grows {
        under.clamp(340.0, 520.0)
    } else {
        340.0
    };
    let id = Id::new("winmenu");
    let panel = Panel {
        id,
        island: Island::Left,
        side: Side::Start,
        width,
        inside: width,
        radius: 26.0,
        amount: 0.12,
        min_height: 60.0,
        open: w.shown,
    };
    panel.build(look, ui, |ui| content(look, ui, id, w, width - 32.0))
}

fn content(look: &Look, ui: &mut Ui<Act>, id: Id, m: &WinMenu, inner: f32) -> El<Act> {
    let (c, hidden, apps) = (&look.c, &look.s.desk.hidden, look.s.launcher.apps());
    let app = m.win.as_ref().and_then(|w| apps::of_class(apps, &w.class));
    let name = app
        .map(|a| a.name.as_str())
        .or(m.win.as_ref().map(|w| w.class.as_str()))
        .filter(|n| !n.is_empty())
        .unwrap_or("No window here");
    let title = m.win.as_ref().map_or("", |w| w.title.as_str());
    let words = col()
        .fill_w()
        .kid(
            text(
                name,
                Type {
                    weight: BOLD,
                    ..BODY
                },
                c.text,
            )
            .fill_w(),
        )
        .kid(text(title, SMALL, c.text_quiet).fill_w());
    let close = IconButton {
        size: 32.0,
        icon_size: 18.0,
        ..IconButton::new(id.with("close"), "close")
    }
    .build(look, ui)
    .click(act(Do::Close));
    let mut all = col().fill_w().pad_all(16.0).gap(10.0).kid(
        row()
            .fill_w()
            .gap(12.0)
            .middle()
            .kid(face(look, app, 36.0))
            .kid(words)
            .kid(close),
    );

    if let Some(w) = &m.win {
        let mut choice = |name: &'static str, label: &'static str, on: bool, fine: bool, d: Do| {
            let id = id.with(label);
            let bg = if on {
                c.primary
            } else if ui.hot(id) {
                c.surface_container_highest
            } else {
                c.surface_container_high
            };
            let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
            let r = ui.glide(
                id.with("r"),
                if ui.held(id) { 10.0 } else { 16.0 },
                look.m.fast(),
            );
            let ink = if on { c.on_primary } else { c.text };
            let e = col()
                .w((inner - 12.0) / 3.0)
                .h(62.0)
                .round(r)
                .bg(bg)
                .centered()
                .gap(4.0)
                .kid(icon(name, 20.0, 0.0, ink))
                .kid(text(
                    label,
                    Type {
                        weight: DEMI,
                        ..SMALL
                    },
                    ink,
                ));
            if fine {
                e.id(id).click(act(d))
            } else {
                e.opacity(0.4)
            }
        };
        let first = [
            choice("picture_in_picture", "Float", w.floating, true, Do::Float),
            choice(
                "crop_square",
                "Maximise",
                w.fullscreen == 1,
                true,
                Do::Maximise,
            ),
            choice(
                "fullscreen",
                "Fullscreen",
                w.fullscreen == 2,
                true,
                Do::Fullscreen,
            ),
        ];
        let second = [
            choice("push_pin", "Pin", w.pinned, w.floating, Do::Pin),
            choice(
                "filter_center_focus",
                "Centre",
                false,
                w.floating,
                Do::Centre,
            ),
            choice("visibility_off", "Hide", false, true, Do::Hide),
        ];
        all = all.kid(
            col()
                .gap(6.0)
                .kid(row().gap(6.0).kids(first))
                .kid(row().gap(6.0).kids(second)),
        );

        let many = look.s.settings.bar.workspaces.max(5);
        let mut line = row().gap(6.0);
        for n in 1..=many {
            let id = id.with(("workspace", n));
            let here = w.workspace == n;
            let bg = if here {
                c.primary
            } else if ui.hot(id) {
                c.surface_container_highest
            } else {
                c.surface_container_high
            };
            let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
            let r = ui.glide(
                id.with("r"),
                if ui.held(id) { 8.0 } else { 12.0 },
                look.m.fast(),
            );
            let name = text(
                n.to_string(),
                Type {
                    weight: BOLD,
                    ..BODY
                },
                if here { c.on_primary } else { c.text },
            );
            let wide = (inner - 6.0 * (many - 1) as f32) / many as f32;
            line = line.kid(
                stack()
                    .sized(wide, 34.0)
                    .round(r)
                    .bg(bg)
                    .centered()
                    .id(id)
                    .click(act(Do::Move(n, false)))
                    .middle_click(act(Do::Move(n, true)))
                    .kid(name),
            );
        }
        all = all
            .kid(text("Move to workspace", SMALL, c.text_quiet))
            .kid(line);
    }
    if !hidden.is_empty() {
        all = all.kid(text("Hidden windows", SMALL, c.text_quiet));
    }
    for h in hidden {
        let id = id.with(("hidden", &h.address));
        let bg = ui.tint(
            id.with("bg"),
            if ui.hot(id) {
                c.surface_container_highest
            } else {
                c.surface_container_high
            },
            look.m.fast_ms(),
        );
        let line = row()
            .fill_w()
            .h(40.0)
            .pad_xy(10.0, 0.0)
            .gap(10.0)
            .middle()
            .round(14.0)
            .bg(bg)
            .id(id)
            .click(act(Do::Unhide(h.address.clone())));
        let line = line
            .kid(face(look, apps::of_class(apps, &h.class), 22.0))
            .kid(text(&h.title, SMALL, c.text).fill_w());
        all = all.kid(line.kid(icon("open_in_browser", 18.0, 0.0, c.primary)));
    }
    if m.win.is_some() {
        let mut wide = |name: &'static str, label: &str, danger: bool, d: Do| {
            let id = id.with(("end", name));
            let bg = if danger && ui.hot(id) {
                c.error_container
            } else if ui.hot(id) {
                c.surface_container_highest
            } else {
                c.surface_container_high
            };
            let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
            let r = ui.glide(
                id.with("r"),
                if ui.held(id) { 10.0 } else { 16.0 },
                look.m.fast(),
            );
            let ink = if danger { c.error } else { c.text };
            let e = row()
                .fill_w()
                .h(42.0)
                .round(r)
                .bg(bg)
                .centered()
                .gap(8.0)
                .id(id)
                .click(act(d));
            e.kid(icon(name, 20.0, 0.0, ink)).kid(text(
                label,
                Type {
                    weight: DEMI,
                    ..SMALL
                },
                ink,
            ))
        };
        let quit = wide("close", "Close", false, Do::Quit);
        let kill = wide(
            "dangerous",
            if m.sure {
                "Sure? Kill it"
            } else {
                "Force quit"
            },
            true,
            Do::Kill,
        );
        all = all.kid(row().fill_w().gap(6.0).kid(quit).kid(kill));
    }
    all
}
