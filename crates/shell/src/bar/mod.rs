//! The three islands: workspaces and title, clock, status

mod center;
mod left;
pub use left::snowflake;
mod status;
pub mod tray;
pub mod workspaces;

use crate::act::Act;
use crate::app::Look;
use crate::quick;
use crate::services::hypr;
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, row};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Island {
    Left,
    Center,
    Right,
}
impl Island {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];
    pub fn id(self) -> Id {
        Id::new(("island", self))
    }
    fn build(self, look: &Look, gap: f32, kids: Vec<El<Act>>) -> El<Act> {
        const PAD: f32 = 16.0;
        row().h(look.m.height).pad_xy(PAD, 0.0).gap(gap).middle().clip().solid().id(self.id()).soft(self.id(), look.m.emphasized()).kids(kids)
    }
}

/// Placed where the settings want them
pub fn islands(look: &Look, ui: &mut Ui<Act>, output: Option<&hypr::Output>) -> [El<Act>; 3] {
    let b = &look.s.settings.bar;
    let edge = look.m.edge();
    let inset = if b.layout == "inset" { b.inset as f32 } else { 0.0 };
    let left = Island::Left.build(look, 2.0, left::kids(look, ui, output));
    let clock = Island::Center.build(look, 2.0, center::kids(look, ui));
    let over = |on| Act::Quick(quick::Do::Island(on));
    let status = Island::Right.build(look, b.right_gap as f32, status::kids(look, ui)).enter(over(true)).leave(over(false));
    let (first, last) = if b.mirror { (status, left) } else { (left, status) };
    match b.layout.as_str() {
        // The three as one group, against an edge or in the middle
        "left" | "center" | "right" => {
            let at = match b.layout.as_str() {
                "left" => 0.0,
                "center" => 0.5,
                _ => 1.0,
            };
            let group = row().gap(b.island_gap as f32).float((at, 0.0), (edge * (1.0 - at * 2.0), edge));
            [group.kid(first).kid(clock).kid(last), row(), row()]
        }
        _ => [
            first.float((0.0, 0.0), (edge + inset, edge)),
            clock.float((0.5, 0.0), (0.0, edge)),
            last.float((1.0, 0.0), (-edge - inset, edge)),
        ],
    }
}
