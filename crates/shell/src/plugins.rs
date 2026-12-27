mod view;

pub use view::{bar, page};

use crate::act::Act;
use crate::controls::Tile;
use crate::launcher::{Face, Item, Run};
use crate::services::plugins::Line;
use najm_core::plugins::Program;
use najm_ui::anim::Id;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub enum Do {
    Refresh,
    List(Arc<[Program]>),
    Said(String, u32, Arc<Value>),
    Gone(String, u32),
    Again(String, u32),
    Press(String, String, Value),
    Page(String),
    Looked(bool),
    Coloured,
}
pub enum Effect {
    List,
    In(u64, Do),
    Start(Program, u32),
    Set(String, String, Value),
    Notify(String, String, String),
    OpenPage,
    Commands,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Order {
    pub name: String,
    pub subtitle: String,
    pub icon: String,
    #[serde(rename = "do")]
    pub what: String,
    pub keep: bool,
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Card {
    pub title: String,
    pub subtitle: String,
    pub icon: String,
    pub active: bool,
    #[serde(rename = "do")]
    pub what: String,
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Button {
    pub icon: String,
    pub label: String,
    pub tint: String,
    pub active: bool,
    #[serde(rename = "do")]
    pub what: String,
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Sheet {
    pub title: String,
    pub subtitle: String,
    pub rows: Vec<Piece>,
}
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Piece {
    Head {
        text: String,
    },
    Text {
        text: String,
        #[serde(default)]
        big: bool,
        #[serde(default)]
        quiet: bool,
    },
    Row {
        title: String,
        #[serde(default)]
        subtitle: String,
        #[serde(default)]
        icon: String,
        #[serde(default)]
        trailing: String,
        #[serde(default)]
        active: bool,
        #[serde(default, rename = "do")]
        what: String,
    },
    Buttons {
        buttons: Vec<Small>,
    },
    Toggle {
        title: String,
        #[serde(default)]
        subtitle: String,
        #[serde(default)]
        on: bool,
        #[serde(rename = "do")]
        what: String,
    },
    Slider {
        #[serde(default)]
        title: String,
        #[serde(default)]
        text: String,
        value: f32,
        #[serde(rename = "do")]
        what: String,
    },
    Progress {
        #[serde(default)]
        title: String,
        #[serde(default)]
        text: String,
        value: f32,
    },
    Image {
        path: String,
        #[serde(default = "image_height")]
        height: f32,
    },
}
fn image_height() -> f32 {
    160.0
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Small {
    pub title: String,
    pub icon: String,
    pub strong: bool,
    #[serde(rename = "do")]
    pub what: String,
}

const MOST: usize = 60;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub commands: Vec<Order>,
    pub tile: Option<Card>,
    pub bar: Option<Button>,
    pub page: Option<Sheet>,
}
impl Shown {
    fn take(&mut self, v: &Value) -> Result<(), String> {
        fn part<T: for<'a> Deserialize<'a> + Default>(
            v: &Value,
            name: &str,
            to: &mut T,
        ) -> Result<(), String> {
            match v.get(name) {
                None => {}
                Some(Value::Null) => *to = T::default(),
                Some(v) => {
                    *to = T::deserialize(v).map_err(|e| format!("its {name} can't be read: {e}"))?
                }
            }
            Ok(())
        }
        let mut new = self.clone();
        part(v, "commands", &mut new.commands)?;
        part(v, "tile", &mut new.tile)?;
        part(v, "bar", &mut new.bar)?;
        part(v, "page", &mut new.page)?;
        new.commands.truncate(MOST);
        if let Some(p) = &mut new.page {
            p.rows.truncate(MOST);
        }
        *self = new;
        Ok(())
    }
}

pub fn sign(name: &str, or: &'static str) -> &'static str {
    static KNOWN: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Default::default);
    let fine = !name.is_empty()
        && name.len() <= 40
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    let Ok(mut known) = KNOWN.lock() else {
        return or;
    };
    match known.get(name) {
        Some(k) => k,
        None if fine && known.len() < 400 => {
            let k: &'static str = Box::leak(name.to_string().into_boxed_str());
            known.insert(k);
            k
        }
        None => or,
    }
}

struct Plugin {
    program: Program,
    shown: Shown,
    line: Option<Line>,
    run: u32,
    starting: bool,
    waiting: Vec<Value>,
    falls: Vec<Instant>,
}
impl Plugin {
    fn new(program: Program) -> Self {
        let mut p = Self {
            program,
            shown: Shown::default(),
            line: None,
            run: 0,
            starting: false,
            waiting: vec![],
            falls: vec![],
        };
        p.rest();
        p
    }
    fn rest(&mut self) {
        self.shown = Shown::default();
        if let Err(e) = self.shown.take(&self.program.shown) {
            eprintln!("najm: {}: {e}", self.program.id);
        }
    }
    fn start(&mut self, out: &mut Vec<Effect>) {
        if self.line.is_none() && !self.starting {
            (self.starting, self.run) = (true, self.run + 1);
            out.push(Effect::Start(self.program.clone(), self.run));
        }
    }
    fn say(&mut self, v: Value) {
        match &mut self.line {
            Some(l) => l.say(&v),
            None => self.waiting.push(v),
        }
    }
}

#[derive(Default)]
pub struct Plugins {
    all: Vec<Plugin>,
    page: String,
    looked: bool,
}

const FALLS: usize = 3;
const WHILE: Duration = Duration::from_secs(300);

impl Plugins {
    fn find(&mut self, id: &str) -> Option<&mut Plugin> {
        self.all.iter_mut().find(|p| p.program.id == id)
    }
    pub fn started(&mut self, id: &str, line: Result<Line, String>, colours: Value) -> Vec<Effect> {
        let looked = self.looked && self.page == id;
        let Some(p) = self.find(id) else {
            return vec![];
        };
        p.starting = false;
        match line {
            Ok(mut l) => {
                l.say(&json!({ "type": "hello", "api": 1, "settings": p.program.settings, "colors": colours }));
                if looked {
                    l.say(&json!({ "type": "page", "open": true }));
                }
                p.waiting.drain(..).for_each(|v| l.say(&v));
                p.line = Some(l);
                vec![]
            }
            Err(why) => {
                p.waiting.clear();
                vec![Effect::Notify(
                    p.program.name.clone(),
                    "It can't start".into(),
                    why,
                )]
            }
        }
    }
    pub fn act(&mut self, d: Do) -> Vec<Effect> {
        let mut out = vec![];
        let before = self.orders();
        match d {
            Do::Refresh => out.push(Effect::List),
            Do::List(new) => {
                let mut old = std::mem::take(&mut self.all);
                for program in new.iter() {
                    let at = old.iter().position(|o| {
                        let o = &o.program;
                        *program
                            == Program {
                                settings: program.settings.clone(),
                                ..o.clone()
                            }
                    });
                    let mut p =
                        at.map_or_else(|| Plugin::new(program.clone()), |at| old.swap_remove(at));
                    if p.program.settings != program.settings {
                        p.program.settings = program.settings.clone();
                        if p.line.is_some() {
                            p.say(json!({ "type": "settings", "settings": program.settings }));
                        }
                    }
                    if program.background && p.falls.is_empty() && p.run == 0 {
                        p.start(&mut out);
                    }
                    self.all.push(p);
                }
            }
            Do::Said(id, run, v) => {
                let Some(p) = self.find(&id).filter(|p| p.run == run) else {
                    return out;
                };
                let text = |k: &str| {
                    v[k].as_str()
                        .unwrap_or_default()
                        .chars()
                        .take(400)
                        .collect::<String>()
                };
                match v["type"].as_str() {
                    Some("show") => {
                        if let Err(e) = p.shown.take(&v) {
                            eprintln!("najm: {id}: {e}");
                        }
                    }
                    Some("notify") => out.push(Effect::Notify(
                        p.program.name.clone(),
                        text("title"),
                        text("body"),
                    )),
                    Some("set") => out.push(Effect::Set(id, text("key"), v["value"].clone())),
                    Some("open") => out.extend(self.act(Do::Page(id))),
                    other => eprintln!("najm: {id} said {other:?}, which means nothing here"),
                }
            }
            Do::Gone(id, run) => {
                let Some(p) = self.find(&id).filter(|p| p.run == run) else {
                    return out;
                };
                let well = p.line.take().is_none_or(Line::ended_well);
                p.rest();
                if !well {
                    p.falls.retain(|f| f.elapsed() < WHILE);
                    p.falls.push(Instant::now());
                    let (n, run) = (p.falls.len(), p.run);
                    if p.program.background && n < FALLS {
                        out.push(Effect::In(1000 << n, Do::Again(id, run)));
                    } else {
                        let why = crate::services::plugins::last_words(&id);
                        out.push(Effect::Notify(
                            p.program.name.clone(),
                            "It stopped working".into(),
                            why,
                        ));
                    }
                }
            }
            Do::Again(id, run) => {
                if let Some(p) = self.find(&id).filter(|p| p.run == run) {
                    p.start(&mut out);
                }
            }
            Do::Press(id, what, value) => {
                let Some(p) = self.find(&id) else { return out };
                p.start(&mut out);
                let mut v = json!({ "type": "do", "id": what });
                if !value.is_null() {
                    v["value"] = value;
                }
                p.say(v);
            }
            Do::Page(id) => {
                if self
                    .all
                    .iter()
                    .any(|p| p.program.id == id && p.shown.page.is_some())
                {
                    if self.looked && self.page != id {
                        out.extend(self.act(Do::Looked(false)));
                    } else {
                        out.push(Effect::OpenPage);
                    }
                    self.page = id;
                }
            }
            Do::Looked(now) => {
                self.looked = now;
                let id = self.page.clone();
                let Some(p) = self.find(&id) else { return out };
                if now {
                    p.start(&mut out);
                }
                if p.line.is_some() {
                    p.say(json!({ "type": "page", "open": now }));
                }
            }
            Do::Coloured => {
                let colours = crate::services::plugins::colours();
                for p in self.all.iter_mut().filter(|p| p.line.is_some()) {
                    p.say(json!({ "type": "colors", "colors": colours }));
                }
            }
        }
        if self.orders() != before {
            out.push(Effect::Commands);
        }
        out
    }
    pub fn looked(&self) -> bool {
        self.looked
    }

    fn orders(&self) -> Vec<(String, Order)> {
        self.all
            .iter()
            .flat_map(|p| {
                p.shown
                    .commands
                    .iter()
                    .map(|o| (p.program.id.clone(), o.clone()))
            })
            .collect()
    }
    pub fn commands(&self) -> Vec<Item> {
        let one = |p: &Plugin, o: &Order| Item {
            id: format!("plugin-{}-{}", p.program.id, o.what),
            name: o.name.clone(),
            subtitle: if o.subtitle.is_empty() {
                p.program.name.clone()
            } else {
                format!("{}  ·  {}", o.subtitle, p.program.name)
            },
            face: Face::Icon(sign(&o.icon, sign(&p.program.icon, "extension"))),
            confirm: false,
            keep: o.keep,
            run: Run::Act(act(Do::Press(
                p.program.id.clone(),
                o.what.clone(),
                Value::Null,
            ))),
        };
        self.all
            .iter()
            .flat_map(|p| p.shown.commands.iter().map(|o| one(p, o)))
            .collect()
    }
    pub fn tiles(&self, id: Id) -> Vec<Tile> {
        let one = |p: &Plugin| {
            let (t, me) = (p.shown.tile.as_ref()?, &p.program.id);
            let open = p.shown.page.is_some().then(|| act(Do::Page(me.clone())));
            let toggle = if t.what.is_empty() {
                open.clone()?
            } else {
                act(Do::Press(me.clone(), t.what.clone(), Value::Null))
            };
            let title = if t.title.is_empty() {
                &p.program.name
            } else {
                &t.title
            };
            Some(Tile {
                id: id.with(("plugin", me)),
                icon: sign(&t.icon, sign(&p.program.icon, "extension")),
                title: title.clone(),
                subtitle: t.subtitle.clone(),
                active: t.active,
                toggle,
                more: open,
            })
        };
        self.all.iter().filter_map(one).collect()
    }
    pub fn state(&self) -> String {
        let one = |p: &Plugin| json!({ "id": p.program.id, "running": p.line.is_some(), "background": p.program.background });
        Value::from(self.all.iter().map(one).collect::<Vec<_>>()).to_string()
    }
}

fn act(d: Do) -> Act {
    Act::Plugin(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(background: bool) -> Program {
        let shown = json!({ "commands": [{ "name": "Focus", "icon": "timer", "do": "focus" }], "tile": { "title": "Timer", "do": "focus" }, "bar": null, "page": null });
        let settings = json!({ "focus": 25 }).as_object().unwrap().clone();
        Program {
            id: "timer".into(),
            name: "Timer".into(),
            icon: "timer".into(),
            dir: "/x".into(),
            data: "/y".into(),
            command: vec!["x".into()],
            background,
            settings,
            shown,
            stamp: Value::Null,
        }
    }
    fn say(p: &mut Plugins, run: u32, v: Value) -> Vec<Effect> {
        p.act(Do::Said("timer".into(), run, v.into()))
    }

    #[test]
    fn starts_only_when_it_is_wanted() {
        let mut p = Plugins::default();
        let out = p.act(Do::List([program(false)].into()));
        assert!(matches!(out[..], [Effect::Commands]) && p.commands()[0].name == "Focus");
        let out = p.act(Do::Press("timer".into(), "focus".into(), Value::Null));
        assert!(matches!(&out[..], [Effect::Start(_, 1)]));
        assert!(
            p.act(Do::Press("timer".into(), "focus".into(), Value::Null))
                .is_empty(),
            "it is on its way"
        );
        assert_eq!(p.all[0].waiting.len(), 2);
        let mut p = Plugins::default();
        assert!(matches!(
            p.act(Do::List([program(true)].into()))[0],
            Effect::Start(_, 1)
        ));
    }

    #[test]
    fn shows_what_it_says_and_rests_when_it_is_gone() {
        let mut p = Plugins::default();
        p.act(Do::List([program(false)].into()));
        p.act(Do::Press("timer".into(), "focus".into(), Value::Null));
        say(
            &mut p,
            1,
            json!({ "type": "show", "tile": { "title": "Timer", "subtitle": "24:59", "active": true, "do": "stop" }, "page": { "rows": [{ "kind": "progress", "value": 0.5 }] } }),
        );
        let t = p.tiles(Id::new(0));
        assert!(
            t[0].active
                && t[0].subtitle == "24:59"
                && t[0].more.is_some()
                && p.commands().len() == 1
        );
        say(
            &mut p,
            1,
            json!({ "type": "show", "tile": 5, "commands": [] }),
        );
        assert!(p.all[0].shown.tile.is_some() && p.commands().len() == 1);
        say(&mut p, 0, json!({ "type": "show", "tile": null }));
        assert!(p.all[0].shown.tile.is_some());
        p.act(Do::Gone("timer".into(), 1));
        assert!(!p.tiles(Id::new(0))[0].active);
    }

    #[test]
    fn new_settings_dont_start_it_anew() {
        let mut p = Plugins::default();
        p.act(Do::List([program(false)].into()));
        p.act(Do::Press("timer".into(), "focus".into(), Value::Null));
        let mut other = program(false);
        other.settings["focus"] = json!(50);
        p.act(Do::List([other].into()));
        assert_eq!(
            (p.all[0].run, &p.all[0].program.settings["focus"]),
            (1, &json!(50))
        );
        p.act(Do::List([].into()));
        assert!(p.all.is_empty());
    }

    #[test]
    fn icons_are_only_names() {
        assert_eq!(sign("timer", "x"), "timer");
        assert_eq!((sign("", "x"), sign("Not one!", "x")), ("x", "x"));
    }
}
