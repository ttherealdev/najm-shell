//! What opens from the bar: quick settings, and a page each for the network, Bluetooth, sound, the keyboard and power
//! on the right; the calendar and the weather under the clock.

pub mod calendar;
mod home;
mod pages;
mod walls;
mod weather;

use crate::act::Act;
use crate::app::Look;
use crate::bar::Island;
use crate::machine::{Life, Machine, Next, Wait};
use crate::panel::{Hang, Panel, Side};
use crate::services::links;
use crate::theme::Style;
use najm_core::config::Bar as Settings;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Quick,
    Power,
    Net,
    Bluetooth,
    Sound,
    Keys,
    Calendar,
    Weather,
    Walls,
    /// What a plugin shows
    Plugin,
}
impl Page {
    pub fn under_clock(self) -> bool {
        matches!(self, Self::Calendar | Self::Weather | Self::Walls)
    }
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "quick" => Self::Quick,
            "power" => Self::Power,
            "net" => Self::Net,
            "bt" => Self::Bluetooth,
            "sound" => Self::Sound,
            "keys" => Self::Keys,
            "calendar" => Self::Calendar,
            "weather" => Self::Weather,
            "wall" => Self::Walls,
            _ => return None,
        })
    }
    /// At least this wide, and this wide when it doesn't grow out of an island
    fn widths(self) -> (f32, f32) {
        match self {
            Self::Quick => (380.0, 400.0),
            Self::Power | Self::Keys => (300.0, 320.0),
            Self::Net | Self::Bluetooth => (320.0, 360.0),
            Self::Sound => (340.0, 400.0),
            Self::Plugin => (340.0, 380.0),
            Self::Calendar => (380.0, 380.0),
            Self::Weather => (620.0, 620.0),
            // as much as the screen has
            Self::Walls => (980.0, 980.0),
        }
    }
    fn min_height(self) -> f32 {
        match self {
            Self::Power => 120.0,
            Self::Quick => 200.0,
            Self::Walls => 160.0,
            _ => 90.0,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Do {
    /// The pointer came onto the island, or left it
    Island(bool),
    /// It is on the tray, which is on the island but has nothing to do with this
    Tray(bool),
    /// It is on the button for this page
    Over(Page),
    Panel(bool),
    Press(Page),
    Close,
    Waited(Wait),
    // timers; a number tells whether it is still the last one
    Settled(u32, Page),
    /// The power page
    Power(&'static str),
    Disarm(u32),
    /// Which list of sound devices is open: the outputs or the inputs
    Devices(bool),
    Calendar(calendar::Do),
}
/// What has to happen outside this module
pub enum Effect {
    In(u64, Do),
    Act(Act),
}

#[derive(Default)]
pub struct Quick {
    machine: Machine,
    page: Option<Page>,
    /// New with every page, so each one fades in
    turn: u32,
    on_island: bool,
    on_tray: bool,
    on_panel: bool,
    /// It was closed with a click while the pointer is still there: hovering doesn't open it again
    spent: bool,
    settle: u32,
    armed: Option<&'static str>,
    disarm: u32,
    devices: Option<bool>,
    pub calendar: calendar::Calendar,
}

const LEAVE_MS: u64 = 300;

impl Quick {
    pub fn page(&self) -> Page {
        self.page.unwrap_or(Page::Quick)
    }
    /// The page on screen
    pub fn shown(&self) -> Option<Page> {
        self.machine.shown().then(|| self.page())
    }
    /// It stays until it is closed
    pub fn pinned(&self) -> bool {
        self.machine.pinned()
    }

    fn go(&mut self, to: Page, out: &mut Vec<Effect>) {
        if self.page == Some(to) {
            return;
        }
        self.page = Some(to);
        self.turn += 1;
        if self.machine.shown() {
            self.entered(out);
        }
    }
    fn live(&mut self, to: Life, out: &mut Vec<Effect>) {
        let was = self.machine.shown();
        self.machine.go(to);
        self.changed(was, out);
    }
    fn changed(&mut self, was_shown: bool, out: &mut Vec<Effect>) {
        match (was_shown, self.machine.shown()) {
            (false, true) => self.entered(out),
            (true, false) => {
                (self.armed, self.devices) = (None, None);
                out.push(Effect::Act(Act::Link(links::Do::Scan(false))));
            }
            _ => {}
        }
    }
    /// A page came on screen
    fn entered(&mut self, out: &mut Vec<Effect>) {
        out.push(Effect::Act(Act::Link(links::Do::Scan(self.page() == Page::Net))));
        match self.page() {
            Page::Calendar => {
                self.calendar.today();
                out.push(Effect::Act(Act::LoadNotes));
            }
            Page::Weather => out.push(Effect::Act(Act::AskWeather(false))),
            Page::Keys => out.push(Effect::Act(Act::LoadLayouts)),
            _ => {}
        }
    }
    /// The pointer is somewhere that matters, or not: wait a moment, then open or close
    fn pointer(&mut self, s: &Settings, out: &mut Vec<Effect>) {
        match self.machine.pointer(self.on_panel || self.on_island && !self.on_tray && !self.spent) {
            Some(Next::ToOpen(w)) if s.popouts != "press" => out.push(Effect::In(s.popout_delay as u64, Do::Waited(w))),
            Some(Next::ToClose(w)) => out.push(Effect::In(LEAVE_MS, Do::Waited(w))),
            _ => {}
        }
    }

    pub fn act(&mut self, what: Do, s: &Settings) -> Vec<Effect> {
        let mut out = vec![];
        let hovers = s.popouts != "press";
        match what {
            Do::Island(on) => {
                self.on_island = on;
                if !on {
                    self.spent = false;
                } else if !self.machine.shown() && hovers && !self.spent {
                    // unless a button says otherwise, which it does right after this
                    self.go(Page::Quick, &mut out);
                }
                // Under the clock is not this island's business
                if !(self.machine.shown() && self.page().under_clock()) {
                    self.pointer(s, &mut out);
                }
            }
            Do::Tray(on) => {
                self.on_tray = on;
                self.pointer(s, &mut out);
            }
            Do::Over(page) => {
                if !self.machine.shown() {
                    if hovers && !self.spent {
                        self.go(page, &mut out);
                    }
                } else if !self.page().under_clock() {
                    // Passing over a button on the way to another isn't choosing it
                    self.settle += 1;
                    out.push(Effect::In(110, Do::Settled(self.settle, page)));
                }
            }
            Do::Settled(n, page) if n == self.settle && self.on_island && self.machine.shown() => self.go(page, &mut out),
            Do::Settled(..) => {}
            Do::Panel(on) => {
                self.on_panel = on;
                self.pointer(s, &mut out);
            }
            Do::Press(page) => {
                if self.machine.shown() && page != self.page() {
                    self.go(page, &mut out);
                    self.live(Life::Open, &mut out);
                    return out;
                }
                self.go(page, &mut out);
                let to = match self.machine.life {
                    Life::Peek if hovers => Life::Open,
                    Life::Hidden => Life::Open,
                    _ => Life::Hidden,
                };
                self.live(to, &mut out);
                if to == Life::Hidden {
                    self.spent = !page.under_clock() && self.on_island;
                }
            }
            Do::Close => self.live(Life::Hidden, &mut out),
            Do::Waited(w) => {
                let was = self.machine.shown();
                self.machine.waited(w, false);
                self.changed(was, &mut out);
            }
            Do::Power(what) => {
                // What closes everything asks first
                if matches!(what, "logout" | "reboot" | "off") && self.armed != Some(what) {
                    self.armed = Some(what);
                    self.disarm += 1;
                    out.push(Effect::In(3000, Do::Disarm(self.disarm)));
                } else {
                    self.armed = None;
                    self.live(Life::Hidden, &mut out);
                    out.push(Effect::Act(Act::Power(what)));
                }
            }
            Do::Disarm(n) => {
                if n == self.disarm {
                    self.armed = None;
                }
            }
            Do::Devices(outputs) => self.devices = if self.devices == Some(outputs) { None } else { Some(outputs) },
            Do::Calendar(d) => out.extend(self.calendar.act(d).map(|notes| Effect::Act(Act::SaveNotes(notes)))),
        }
        out
    }
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> Option<(El<Act>, Hang)> {
    let q = &look.s.quick;
    let page = q.page();
    let id = Id::new("quick");
    let clock = page.under_clock();
    let island = if clock { Island::Center } else { Island::Right };
    let grows = look.s.settings.bar.panels == "morph" && look.m.style != Style::Band;

    let (least, usual) = page.widths();
    let under = ui.place(island.id()).map_or(0.0, |r| r.w.round());
    let least = least.min(ui.size.0 - 120.0);
    let want = if clock || grows { least.max(under) } else { usual };
    let open = q.machine.shown();
    let w = ui.glide(id.with("w"), want, if open { look.m.island() } else { Tween::new(0.0, Curve::Linear) });

    let panel = Panel { id, island, side: if clock { Side::Center } else { Side::End }, width: w, radius: 26.0, amount: 0.12, min_height: page.min_height(), open };
    let turn = q.turn;
    let (el, hang) = panel.build(look, ui, |ui| {
        let seen = ui.glide_in(id.with(("page", turn)), 0.0, 1.0, Tween::new(220.0 * look.m.pace, Curve::OutCubic));
        let id = id.with(page);
        let inside = match page {
            Page::Quick => home::view(look, ui, id),
            Page::Power => pages::power(look, ui, id),
            Page::Net => pages::network(look, ui, id),
            Page::Bluetooth => pages::bluetooth(look, ui, id),
            Page::Sound => pages::sound(look, ui, id),
            Page::Plugin => crate::plugins::page(look, ui, id),
            Page::Keys => pages::keyboard(look, ui, id),
            Page::Calendar => calendar::view(look, ui, id, w),
            Page::Weather => weather::view(look, ui, id, w),
            Page::Walls => walls::view(look, ui, id, w),
        };
        inside.opacity(seen).enter(act(Do::Panel(true))).leave(act(Do::Panel(false)))
    })?;
    Some((el, hang))
}

fn act(d: Do) -> Act {
    Act::Quick(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(q: &mut Quick, s: &Settings, all: Vec<Effect>) {
        for e in all {
            if let Effect::In(_, d) = e {
                let then = q.act(d, s);
                wait(q, s, then);
            }
        }
    }
    fn does(q: &mut Quick, d: Do) {
        let s = Settings::default();
        let out = q.act(d, &s);
        wait(q, &s, out);
    }

    #[test]
    fn hovering_peeks_and_leaving_closes() {
        let mut q = Quick::default();
        does(&mut q, Do::Island(true));
        assert_eq!((q.shown(), q.pinned()), (Some(Page::Quick), false));
        does(&mut q, Do::Over(Page::Sound));
        assert_eq!(q.shown(), Some(Page::Sound));
        // into the panel: the island's leaving doesn't close it
        let s = Settings::default();
        let leaving = q.act(Do::Island(false), &s);
        does(&mut q, Do::Panel(true));
        wait(&mut q, &s, leaving);
        assert_eq!(q.shown(), Some(Page::Sound));
        does(&mut q, Do::Panel(false));
        assert_eq!(q.shown(), None);
    }

    #[test]
    fn a_click_pins_and_a_second_one_closes_for_good() {
        let mut q = Quick::default();
        does(&mut q, Do::Island(true));
        does(&mut q, Do::Press(Page::Quick));
        assert!(q.pinned());
        does(&mut q, Do::Island(false));
        assert!(q.pinned(), "a pinned one stays");
        does(&mut q, Do::Island(true));
        does(&mut q, Do::Press(Page::Quick));
        does(&mut q, Do::Over(Page::Quick));
        assert_eq!(q.shown(), None, "the pointer is still there, but it was closed on purpose");
        does(&mut q, Do::Island(false));
        does(&mut q, Do::Island(true));
        assert!(q.shown().is_some());
    }

    #[test]
    fn shutting_down_asks_first() {
        let (mut q, s) = (Quick::default(), Settings::default());
        does(&mut q, Do::Press(Page::Power));
        let asked = q.act(Do::Power("off"), &s);
        assert!(!asked.iter().any(|e| matches!(e, Effect::Act(Act::Power(_)))));
        let done = q.act(Do::Power("off"), &s);
        assert!(done.iter().any(|e| matches!(e, Effect::Act(Act::Power("off")))));
    }
}
