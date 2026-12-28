mod art;
mod card;

pub use card::{WIDE, card};

use crate::act::Act;
use crate::services::links::Links;
use najm_core::devices::{Details, Kind};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum Do {
    Changed,
    Plugged(String),
    Show(String),
    Shown(bool),
    List(Arc<[Details]>),
    Again(u32),
    Pick(String),
    Pad(Pad),
    Run(&'static str),
    Done(&'static str, Result<(), String>),
}
#[derive(Debug, PartialEq)]
pub enum Effect {
    List,
    Run(&'static str, String),
    Again(u64, u32),
    // NOTE: The launcher comes up; by itself when true, so without taking the keyboard.
    Launcher(bool),
    Close,
}

// NOTE: The keys of any controller by where they are: south is ✕ on a PlayStation's and A on an Xbox's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    South,
    East,
    North,
    West,
    L1,
    R1,
    L2,
    R2,
    Select,
    Start,
    Home,
    L3,
    R3,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pad {
    down: u16,
    axes: [f32; 8],
}
impl Pad {
    // NOTE: struct js_event of the kernel: when (4 bytes), how much (2), what kind, which one.
    pub fn hear(&mut self, e: &[u8; 8], sony: bool) {
        use Button::*;
        const SONY: [Button; 13] = [South, East, North, West, L1, R1, L2, R2, Select, Start, Home, L3, R3];
        const XBOX: [Button; 11] = [South, East, West, North, L1, R1, Select, Start, Home, L3, R3];
        let (value, which) = (i16::from_le_bytes([e[4], e[5]]), e[7] as usize);
        match e[6] & 0x7f {
            1 => {
                let Some(b) = (if sony { SONY.get(which) } else { XBOX.get(which) }) else { return };
                let bit = 1 << *b as u16;
                self.down = if value != 0 { self.down | bit } else { self.down & !bit };
            }
            2 if which < 8 => self.axes[which] = value as f32 / 32767.0,
            _ => {}
        }
    }
    pub fn is(&self, b: Button) -> bool {
        self.down & (1 << b as u16) != 0
    }
    pub fn sticks(&self) -> [(f32, f32); 2] {
        [(self.axes[0], self.axes[1]), (self.axes[3], self.axes[4])]
    }
    pub fn triggers(&self) -> [f32; 2] {
        [self.axes[2], self.axes[5]].map(|v| (v + 1.0) / 2.0)
    }
    pub fn cross(&self) -> (f32, f32) {
        (self.axes[6], self.axes[7])
    }
    // NOTE: Until the first word from it, a trigger would look half pressed.
    fn quiet() -> Self {
        let mut p = Self::default();
        (p.axes[2], p.axes[5]) = (-1.0, -1.0);
        p
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub key: String,
    pub wireless: bool,
    pub d: Details,
}

pub struct Gadgets {
    shown: bool,
    usb: Arc<[Details]>,
    picked: Option<String>,
    pub pad: Pad,
    busy: Option<&'static str>,
    trouble: Option<String>,
    turn: u32,
}
impl Default for Gadgets {
    fn default() -> Self {
        Self { shown: false, usb: [].into(), picked: None, pad: Pad::quiet(), busy: None, trouble: None, turn: 0 }
    }
}

impl Gadgets {
    pub fn items(&self, l: &Links) -> Vec<Item> {
        // NOTE: A mouse and a keyboard are always there: they would only take room from the apps.
        let worth = |k: Kind| matches!(k, Kind::Phone | Kind::Gamepad | Kind::Drive | Kind::Audio | Kind::Camera | Kind::Printer);
        let mut all: Vec<Item> = self.usb.iter().filter(|d| worth(d.kind)).map(|d| Item { key: d.port.clone(), wireless: false, d: d.clone() }).collect();
        all.extend(l.bluetooth.devices.iter().filter(|d| d.connected).map(|d| {
            let kind = match d.icon {
                "headphones" | "speaker" => Kind::Audio,
                "keyboard" => Kind::Keyboard,
                "mouse" => Kind::Mouse,
                "sports_esports" => Kind::Gamepad,
                "smartphone" => Kind::Phone,
                _ => Kind::Other,
            };
            let pad = if kind == Kind::Gamepad { crate::services::gadgets::wireless_pad() } else { None };
            Item { key: d.path.clone(), wireless: true, d: Details { name: d.name.clone(), kind, battery: d.battery.map(u32::from), pad, ..Details::default() } }
        }).filter(|i| worth(i.d.kind)));
        // NOTE: A phone on the cable that is also paired is still one phone.
        let wired: Vec<String> = all.iter().filter(|i| !i.wireless).map(|i| i.d.name.to_lowercase()).collect();
        all.retain(|i| !i.wireless || !wired.iter().any(|n| n.contains(&i.d.name.to_lowercase())));
        let rank = |k: Kind| [Kind::Phone, Kind::Gamepad, Kind::Drive, Kind::Audio].iter().position(|r| *r == k).unwrap_or(9);
        all.sort_by_key(|i| rank(i.d.kind));
        all
    }
    pub fn chosen<'a>(&self, all: &'a [Item]) -> Option<&'a Item> {
        all.iter().find(|i| Some(&i.key) == self.picked.as_ref()).or(all.first())
    }
    // NOTE: The controller that is on show, and whether its keys are numbered as Sony does it.
    pub fn listens(&self, l: &Links) -> Option<(PathBuf, bool)> {
        if !self.shown {
            return None;
        }
        let all = self.items(l);
        let i = self.chosen(&all)?;
        let sony = i.d.id.starts_with("054c") || i.wireless && !i.d.name.to_lowercase().contains("xbox");
        Some((i.d.pad.clone()?, sony))
    }
    fn pick(&mut self, key: String) {
        (self.picked, self.trouble, self.pad) = (Some(key), None, Pad::quiet());
    }

    pub fn act(&mut self, d: Do, l: &Links) -> Vec<Effect> {
        match d {
            Do::Changed => return vec![Effect::List],
            Do::Plugged(port) => {
                self.pick(port);
                return vec![Effect::List, Effect::Launcher(true)];
            }
            Do::Show(port) => {
                self.pick(port);
                return vec![Effect::List, Effect::Launcher(false)];
            }
            Do::Shown(on) => {
                if on != self.shown {
                    (self.shown, self.trouble) = (on, None);
                    self.turn += 1;
                    if on {
                        self.pad = Pad::quiet();
                        return vec![Effect::Again(400, self.turn)];
                    }
                }
            }
            Do::List(all) => {
                self.usb = all;
                if self.shown {
                    self.turn += 1;
                    return vec![Effect::Again(2500, self.turn)];
                }
            }
            Do::Again(n) if n == self.turn && self.shown => return vec![Effect::List],
            Do::Again(_) => {}
            Do::Pick(key) => self.pick(key),
            Do::Pad(p) => self.pad = p,
            Do::Run(what) => {
                let all = self.items(l);
                let port = self.chosen(&all).filter(|i| !i.wireless && self.busy.is_none()).map(|i| i.key.clone());
                if let Some(port) = port {
                    (self.busy, self.trouble) = (Some(what), None);
                    return vec![Effect::Run(what, port)];
                }
            }
            Do::Done(what, answer) => {
                self.busy = None;
                match answer {
                    Ok(()) if what == "open" => return vec![Effect::Close],
                    Ok(()) => return vec![Effect::List],
                    Err(why) => self.trouble = Some(why),
                }
            }
        }
        vec![]
    }
}

fn act(d: Do) -> Act {
    Act::Gadgets(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::links::Paired;

    fn usb(port: &str, kind: Kind) -> Details {
        Details { port: port.into(), name: port.into(), kind, ..Details::default() }
    }
    fn does(g: &mut Gadgets, d: Do) -> Vec<Effect> {
        g.act(d, &Links::default())
    }
    fn some() -> Gadgets {
        let mut g = Gadgets::default();
        does(&mut g, Do::List([usb("mouse", Kind::Mouse), usb("stick", Kind::Drive), usb("lamp", Kind::Other), usb("phone", Kind::Phone)].into()));
        g
    }

    #[test]
    fn shows_what_is_worth_it_first() {
        let mut l = Links::default();
        let paired = |path: &str, icon| Paired { path: path.into(), name: "x".into(), icon, connected: true, battery: Some(40), ..Paired::default() };
        l.bluetooth.devices = vec![paired("/buds", "headphones"), paired("/keys", "keyboard")];
        let mut g = some();
        let all = g.items(&l);
        assert_eq!(all.iter().map(|i| i.key.as_str()).collect::<Vec<_>>(), ["phone", "stick", "/buds"]);
        assert_eq!(g.chosen(&all).unwrap().key, "phone");
        does(&mut g, Do::Pick("stick".into()));
        assert_eq!(does(&mut g, Do::Run("eject")), [Effect::Run("eject", "stick".into())]);
        assert!(does(&mut g, Do::Run("open")).is_empty(), "one thing at a time");
        does(&mut g, Do::Done("eject", Err("busy".into())));
        assert_eq!(g.trouble.as_deref(), Some("busy"));
        assert_eq!(does(&mut g, Do::Run("open")), [Effect::Run("open", "stick".into())]);
        assert_eq!(does(&mut g, Do::Done("open", Ok(()))), [Effect::Close]);
    }

    #[test]
    fn looks_again_only_while_it_is_seen() {
        let mut g = some();
        assert!(does(&mut g, Do::List([].into())).is_empty(), "nobody looks");
        let [Effect::Again(_, n)] = does(&mut g, Do::Shown(true))[..] else { panic!() };
        assert_eq!(does(&mut g, Do::Again(n)), [Effect::List]);
        let [Effect::Again(_, next)] = does(&mut g, Do::List([].into()))[..] else { panic!() };
        assert!(does(&mut g, Do::Again(n)).is_empty(), "an old timer");
        does(&mut g, Do::Shown(false));
        assert!(does(&mut g, Do::Again(next)).is_empty());
        assert_eq!(does(&mut g, Do::Plugged("phone".into())), [Effect::List, Effect::Launcher(true)]);
    }

    #[test]
    fn hears_a_controller() {
        let mut p = Pad::quiet();
        let event = |kind: u8, which: u8, v: i16| {
            let b = v.to_le_bytes();
            [0, 0, 0, 0, b[0], b[1], kind, which]
        };
        assert_eq!(p.triggers(), [0.0, 0.0]);
        p.hear(&event(0x81, 2, 1), true);
        p.hear(&event(2, 0, -32767), true);
        p.hear(&event(2, 5, 32767), true);
        assert!(p.is(Button::North) && !p.is(Button::West));
        assert_eq!((p.sticks()[0].0, p.triggers()[1]), (-1.0, 1.0));
        p.hear(&event(1, 2, 0), true);
        p.hear(&event(1, 2, 1), false);
        assert!(p.is(Button::West) && !p.is(Button::North), "an Xbox's third is X");
        p.hear(&event(1, 200, 1), true);
        p.hear(&event(2, 200, 1), true);
    }
}
