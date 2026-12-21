//! Days: every color you kept, grouped by the day you found it.

use rune::{El, Tx, col, el, row, text};

use super::style::*;
use super::{Swatch, chip, day_label, scroller};
use crate::color;

const SIZES: [(f32, f32, bool); 3] = [(64.0, 44.0, false), (120.0, 104.0, true), (178.0, 128.0, true)];

pub fn view(s: &Swatch) -> El {
    let colors = s.visible();
    if colors.is_empty() {
        return empty(s);
    }
    let (w, h, labels) = SIZES[s.zoom.min(2)];
    let mut list = scroller("days").px(20.0).pb(40.0).gap(4.0);
    let mut day = String::new();
    let mut group: Option<El> = None;
    for c in colors {
        let label = day_label(c.created_at);
        if label != day {
            if let Some(g) = group.take() {
                list = list.child(g);
            }
            list = list.child(text(label.clone()).font(DAY).color(ink()).mt(10.0).mb(6.0));
            day = label;
            group = Some(row().key(format!("day-{day}")).w_full().flex_wrap().gap(2.0));
        }
        group = group.map(|g| g.child(chip(s, c, w, h, labels)));
    }
    if let Some(g) = group {
        list = list.child(g);
    }
    list
}

fn empty(s: &Swatch) -> El {
    let message = if s.store.data.colors.is_empty() {
        "Nothing kept yet."
    } else {
        "No colors match."
    };
    col()
        .key("empty")
        .w_full()
        .h_full()
        .center()
        .gap(8.0)
        .child(text(message).font(DAY).color(ink()))
        .child(text("Press Ctrl+Alt+C anywhere, then click a color.").font(BODY).color(muted()))
        .child(el().h(8.0))
        .child(btn_dark("pick-now", "Pick a color", |s: &mut Swatch, _: &mut Tx| crate::picker::start(s)))
}

/// "▮▮▮ 4 selected · Clear · Take to table · Add to palette"
pub fn selection_bar(s: &Swatch) -> El {
    let mut minis = row().key("minis").radius(2.0);
    for id in s.selected.iter().take(12) {
        if let Some(c) = s.store.color(id) {
            minis = minis.child(el().size(9.0, 12.0).fill(color::ui(c.rgb)));
        }
    }
    row()
        .key("selection")
        .gap(8.0)
        .items_center()
        .child(minis)
        .child(text(format!("{} selected", s.selected.len())).font(TINY).color(muted()))
        .child(btn("sel-clear", "Clear", |s: &mut Swatch, _: &mut Tx| s.selected.clear()))
        .child(btn("sel-table", "Take to table", |s: &mut Swatch, _: &mut Tx| {
            let ids = std::mem::take(&mut s.selected);
            s.add_to_table(&ids);
            s.view = super::View::Table;
        }))
        .child(btn_dark("sel-palette", "Add to palette", |s: &mut Swatch, tx: &mut Tx| {
            let ids = std::mem::take(&mut s.selected);
            s.new_palette(ids, tx);
        }))
}
