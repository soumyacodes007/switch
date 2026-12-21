//! Table: lay colors side by side, drag and resize them, try them on white, gray or black.

use rune::{Color, Drag, El, Phase, Tx, col, el, row, text, text_input};

use super::style::*;
use super::{Swatch, short_day};
use crate::color;
use crate::store::{Backdrop, Kept};

fn backdrop_color(b: Backdrop) -> Color {
    match b {
        Backdrop::White | Backdrop::All => Color::srgb(0xffffff),
        Backdrop::Gray => Color::srgb(0x8c8c8c),
        Backdrop::Black => Color::srgb(0x111111),
    }
}

pub fn controls(s: &Swatch) -> El {
    let names = s.store.data.table.show_names;
    row()
        .key("table-controls")
        .gap(6.0)
        .items_center()
        .child(btn("show-names", if names { "Hide names" } else { "Show names" }, |s: &mut Swatch, _: &mut Tx| {
            s.store.data.table.show_names = !s.store.data.table.show_names;
            s.store.save();
        }))
        .child(btn("clear-table", "Clear the table", |s: &mut Swatch, _: &mut Tx| {
            s.store.data.table.items.clear();
            s.store.save();
        }))
        .child(btn_dark("keep-table", "Keep as a palette", |s: &mut Swatch, tx: &mut Tx| {
            let mut items = s.store.data.table.items.clone();
            items.sort_by(|a, b| a.x.total_cmp(&b.x));
            let mut ids: Vec<String> = Vec::new();
            for i in items {
                if !ids.contains(&i.color_id) {
                    ids.push(i.color_id);
                }
            }
            s.new_palette(ids, tx);
        }))
}

fn backdrop_menu(s: &Swatch) -> El {
    let current = s.store.data.table.backdrop;
    let mut menu = col()
        .key("backdrops")
        .padding(6.0)
        .gap(1.0)
        .radius(5.0)
        .fill(Color::srgb(0xffffff))
        .shadow(2.0, 12.0, Color::srgba_u8(0, 0, 0, 36))
        .pin(None, Some(14.0), Some(14.0), None);
    for (b, label) in [(Backdrop::White, "White"), (Backdrop::Gray, "Mid gray"), (Backdrop::Black, "Black"), (Backdrop::All, "All three")] {
        let swatch = if b == Backdrop::All {
            row()
                .size(10.0, 10.0)
                .border(1.0, line())
                .child(el().grow(1.0).h_full().fill(backdrop_color(Backdrop::White)))
                .child(el().grow(1.0).h_full().fill(backdrop_color(Backdrop::Gray)))
                .child(el().grow(1.0).h_full().fill(backdrop_color(Backdrop::Black)))
        } else {
            el().size(10.0, 10.0).fill(backdrop_color(b)).border(1.0, line())
        };
        menu = menu.child(
            row()
                .key(format!("bd-{label}"))
                .role("radio")
                .label(label)
                .checked(b == current)
                .h(20.0)
                .px(6.0)
                .gap(7.0)
                .items_center()
                .radius(3.0)
                .fill(if b == current { button() } else { Color::srgba_u8(0, 0, 0, 0) })
                .hover(button())
                .on_press(move |s: &mut Swatch, _: &mut Tx| {
                    s.store.data.table.backdrop = b;
                    s.store.save();
                })
                .child(swatch)
                .child(text(label).font(TINY).color(if b == current { ink() } else { soft() })),
        );
    }
    menu
}

fn search(s: &Swatch) -> El {
    let q = s.table_query.text.trim().to_lowercase();
    let mut results: Vec<&Kept> = s
        .store
        .recent()
        .into_iter()
        .filter(|c| q.is_empty() || c.title().to_lowercase().contains(&q) || c.hex().contains(&q) || color::family(c.rgb).1.to_lowercase().contains(&q))
        .collect();
    results.truncate(6);
    let mut list = col().key("table-results").w_full().gap(1.0);
    if !q.is_empty() {
        for c in results {
            let id = c.id.clone();
            let palette = s.store.data.palettes.iter().find(|p| p.color_ids.contains(&c.id)).map(|p| p.name.clone());
            list = list.child(
                row()
                    .key(format!("result/{}", c.id))
                    .role("button")
                    .label(c.title())
                    .w_full()
                    .h(32.0)
                    .px(8.0)
                    .gap(9.0)
                    .items_center()
                    .radius(3.0)
                    .hover(button())
                    .on_press(move |s: &mut Swatch, _: &mut Tx| s.add_to_table(&[id.clone()]))
                    .child(el().size(14.0, 14.0).radius(2.0).fill(color::ui(c.rgb)))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .child(text(c.title()).font(TINY).color(soft()).truncate())
                            .child(
                                text(format!("{}, {}", palette.unwrap_or_else(|| c.source.label.clone()), short_day(c.created_at)))
                                    .font(TINY)
                                    .color(muted())
                                    .truncate(),
                            ),
                    ),
            );
        }
    }
    col()
        .key("table-search")
        .w(240.0)
        .padding(4.0)
        .gap(4.0)
        .radius(6.0)
        .fill(Color::srgb(0xffffff))
        .shadow(2.0, 14.0, Color::srgba_u8(0, 0, 0, 40))
        .child(list)
        .child(
            row()
                .h(28.0)
                .px(8.0)
                .gap(7.0)
                .items_center()
                .radius(4.0)
                .border(1.0, line())
                .child(el().size(9.0, 9.0).radius(4.5).border(1.2, muted()))
                .child(
                    text_input(&s.table_query, SMALL)
                        .key("table-query")
                        .label("Find a color")
                        .placeholder("Find a color to bring in", muted())
                        .color(ink())
                        .grow(1.0)
                        .on_edit(|s: &mut Swatch| &mut s.table_query),
                ),
        )
}

pub fn view(s: &Swatch) -> El {
    let table = &s.store.data.table;
    let mut stage = el().key("table").w_full().h_full().clip_rounded(0.0).fill(backdrop_color(table.backdrop));
    if table.backdrop == Backdrop::All {
        stage = stage.child(
            row()
                .w_full()
                .h_full()
                .absolute(0.0, 0.0)
                .child(el().grow(1.0).h_full().fill(backdrop_color(Backdrop::White)))
                .child(el().grow(1.0).h_full().fill(backdrop_color(Backdrop::Gray)))
                .child(el().grow(1.0).h_full().fill(backdrop_color(Backdrop::Black))),
        );
    }
    if table.items.is_empty() {
        let hint = if table.backdrop == Backdrop::Black { Color::srgb(0x777777) } else { muted() };
        stage = stage.child(
            col()
                .w_full()
                .h_full()
                .absolute(0.0, 0.0)
                .center()
                .child(text("Bring colors to the table to try them against each other.").font(BODY).color(hint)),
        );
    }
    for (i, item) in table.items.iter().enumerate() {
        let Some(c) = s.store.color(&item.color_id) else { continue };
        let ink = color::ink(c.rgb);
        let mut block = el()
            .key(format!("item-{i}"))
            .size(item.size, item.size)
            .fill(color::ui(c.rgb))
            .shadow(1.0, 6.0, Color::srgba_u8(0, 0, 0, 24))
            .absolute(item.x, item.y)
            .cursor(rune::Cursor::Grab)
            .on_drag(move |s: &mut Swatch, d: &mut Drag, _: &mut Tx| move_item(s, i, d))
            .child(
                el().key(format!("item-{i}-size"))
                    .size(14.0, 14.0)
                    .cursor(rune::Cursor::ResizeNwse)
                    .pin(None, None, Some(0.0), Some(0.0))
                    .on_drag(move |s: &mut Swatch, d: &mut Drag, _: &mut Tx| resize_item(s, i, d)),
            )
            .child(
                row()
                    .key(format!("item-{i}-x"))
                    .role("button")
                    .label("Take off the table")
                    .size(16.0, 16.0)
                    .center()
                    .pin(None, Some(3.0), Some(3.0), None)
                    .on_press(move |s: &mut Swatch, _: &mut Tx| {
                        if i < s.store.data.table.items.len() {
                            s.store.data.table.items.remove(i);
                            s.store.save();
                        }
                    })
                    .child(text("×").font(TINY).color(ink)),
            );
        if table.show_names {
            block = block.child(
                col()
                    .max_w(item.size - 14.0)
                    .pin(Some(7.0), None, None, Some(7.0))
                    .child(text(c.title()).font(TINY).color(ink).wrap())
                    .child(text(c.hex()).font(TINY).color(ink)),
            );
        }
        stage = stage.child(block);
    }
    stage
        .child(backdrop_menu(s))
        .child(row().w_full().justify_center().pin(Some(0.0), None, Some(0.0), Some(18.0)).child(search(s)))
}

fn move_item(s: &mut Swatch, i: usize, d: &Drag) {
    let Some(item) = s.store.data.table.items.get(i).cloned() else { return };
    match d.phase {
        Phase::Down => s.table_drag = Some(item),
        Phase::Move => {
            if let Some(start) = &s.table_drag {
                let (x, y) = (start.x + d.dx, start.y + d.dy);
                if let Some(it) = s.store.data.table.items.get_mut(i) {
                    it.x = x;
                    it.y = y;
                }
            }
        }
        Phase::Up => {
            s.table_drag = None;
            s.store.save();
        }
    }
}

fn resize_item(s: &mut Swatch, i: usize, d: &Drag) {
    let Some(item) = s.store.data.table.items.get(i).cloned() else { return };
    match d.phase {
        Phase::Down => s.table_drag = Some(item),
        Phase::Move => {
            if let Some(start) = &s.table_drag {
                let size = (start.size + d.dx.max(d.dy)).clamp(40.0, 520.0);
                if let Some(it) = s.store.data.table.items.get_mut(i) {
                    it.size = size;
                }
            }
        }
        Phase::Up => {
            s.table_drag = None;
            s.store.save();
        }
    }
}
