//! New notifications, melting out of an island

use super::card::{Kind, card};
use crate::act::Act;
use crate::app::Look;
use crate::bar::Island;
use crate::panel::{Hang, Panel, Side};
use crate::theme::Style;
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, col, row, stack};

pub fn view(look: &Look, ui: &mut Ui<Act>, blocked: bool) -> Option<(El<Act>, Hang)> {
    let n = &look.s.notifs;
    let from = look.s.settings.notifs.popup_at.as_str();
    let (island, side) = match from {
        "left" => (Island::Left, Side::Start),
        "right" => (Island::Right, Side::End),
        _ => (Island::Center, Side::Center),
    };
    let entries: Vec<_> = n.popups.iter().filter_map(|k| n.find(*k)).cloned().collect();
    let room = ui.size.0 - look.m.frame * 2.0;
    // The surface is as wide as the island it grows out of; so are the cards
    let grows = look.s.settings.bar.panels == "morph" && look.m.style != Style::Band;
    let w = if grows { ui.place(island.id()).map_or(400.0, |r| r.w).clamp(400.0, room) } else { 400.0 };
    let panel = Panel { id: Id::new("popups"), island, side, width: w, radius: 26.0, amount: 0.14, min_height: 60.0, open: !entries.is_empty() && !blocked };
    panel.build(look, ui, |ui| {
        let mut list = col().pad_all(6.0);
        for (i, e) in entries.iter().enumerate() {
            if i > 0 {
                list = list.kid(row().pad_xy(16.0, 0.0).kid(stack().w(w - 44.0).h(1.0).bg(look.c.outline_quiet.fade(0.5))));
            }
            list = list.kid(card(look, ui, e, Kind { popup: true, compact: false, selected: false, width: w - 12.0, sweep: None }));
        }
        list
    })
}
