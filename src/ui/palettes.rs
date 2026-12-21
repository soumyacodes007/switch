//! Palettes: pinned colors on top, then the palettes you saved, as strips.

use rune::{Color, El, Tx, col, el, row, text, text_input};

use super::style::*;
use super::{Swatch, View, chip, scroller, short_day};
use crate::color;
use crate::store::Kept;

pub fn view(s: &Swatch) -> El {
    let hue_ok = |c: &Kept| s.hue.is_none_or(|h| color::family(c.rgb).0 == h);
    let pinned: Vec<&Kept> = s.store.recent().into_iter().filter(|c| c.pinned && hue_ok(c)).collect();
    let mut list = scroller("palettes").px(20.0).pb(40.0).gap(4.0);

    list = list.child(text("Pinned").font(TINY).color(muted()).mt(6.0).mb(6.0));
    if pinned.is_empty() {
        list = list.child(text("Right-click a color and pick Pin to keep it here.").font(SMALL).color(faint()).mb(10.0));
    } else {
        let mut grid = row().key("pinned").w_full().flex_wrap().gap(2.0);
        for c in pinned {
            grid = grid.child(chip(s, c, 107.0, 85.0, true));
        }
        list = list.child(grid);
    }

    list = list.child(text("Your palettes").font(TINY).color(muted()).mt(18.0).mb(4.0));
    let palettes: Vec<_> = s
        .store
        .data
        .palettes
        .iter()
        .filter(|p| s.hue.is_none() || p.color_ids.iter().filter_map(|id| s.store.color(id)).any(&hue_ok))
        .collect();
    if palettes.is_empty() {
        list = list.child(
            text("Shift-click colors in Days, then Add to palette.").font(SMALL).color(faint()),
        );
    }
    for p in palettes {
        let colors: Vec<&Kept> = p.color_ids.iter().filter_map(|id| s.store.color(id)).collect();
        let (pid_name, pid_table, pid_copy, pid_desk, pid_del) =
            (p.id.clone(), p.id.clone(), p.id.clone(), p.id.clone(), p.id.clone());
        let name: El = if s.renaming.as_deref() == Some(&p.id) {
            text_input(&s.rename_edit, BODY)
                .key("rename")
                .label("Palette name")
                .color(ink())
                .w_full()
                .on_edit(|s: &mut Swatch| &mut s.rename_edit)
                .on_submit(|s: &mut Swatch, tx: &mut Tx| {
                    finish_rename(s);
                    tx.blur();
                })
        } else {
            text(p.name.clone())
                .font(BODY)
                .color(ink())
                .wrap()
                .key(format!("pname/{}", p.id))
                .role("button")
                .help("Click to rename")
                .on_press(move |s: &mut Swatch, tx: &mut Tx| {
                    finish_rename(s);
                    let Some(p) = s.store.data.palettes.iter().find(|p| p.id == pid_name) else { return };
                    s.rename_edit = rune::TextEdit::new(p.name.clone());
                    s.renaming = Some(pid_name.clone());
                    tx.focus("rename", false);
                })
        };
        let mut strip = row().key(format!("pstrip/{}", p.id)).grow(1.0).min_w(0.0).h(42.0);
        for c in &colors {
            let id = c.id.clone();
            strip = strip.child(
                el().key(format!("pseg/{}/{}", p.id, c.id))
                    .grow(1.0)
                    .h_full()
                    .fill(color::ui(c.rgb))
                    .help(format!("{} · {}", c.title(), c.hex()))
                    .on_press(move |s: &mut Swatch, _: &mut Tx| s.open_color(&id)),
            );
        }
        let desk_label = if p.on_desktop { "On the desktop" } else { "Pin to the desktop" };
        let desk_btn = if p.on_desktop {
            btn_dark(format!("pdesk/{}", p.id), desk_label, move |s: &mut Swatch, _: &mut Tx| set_desk(s, &pid_desk, false))
        } else {
            btn(format!("pdesk/{}", p.id), desk_label, move |s: &mut Swatch, _: &mut Tx| set_desk(s, &pid_desk, true))
        };
        list = list.child(
            row()
                .key(format!("prow/{}", p.id))
                .w_full()
                .py(12.0)
                .gap(20.0)
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], line())
                .child(
                    col()
                        .w(170.0)
                        .gap(3.0)
                        .child(name)
                        .child(text(format!("{} colors, {}", colors.len(), short_day(p.created_at))).font(TINY).color(muted())),
                )
                .child(strip)
                .child(
                    row()
                        .gap(6.0)
                        .items_center()
                        .child(btn(format!("ptable/{}", p.id), "Take to table", move |s: &mut Swatch, _: &mut Tx| {
                            let ids = s.store.data.palettes.iter().find(|p| p.id == pid_table).map(|p| p.color_ids.clone());
                            if let Some(ids) = ids {
                                s.add_to_table(&ids);
                                s.view = View::Table;
                            }
                        }))
                        .child(btn(format!("pcopy/{}", p.id), "Copy", move |s: &mut Swatch, tx: &mut Tx| {
                            let hexes: Vec<String> = s
                                .store
                                .data
                                .palettes
                                .iter()
                                .find(|p| p.id == pid_copy)
                                .map(|p| p.color_ids.iter().filter_map(|id| s.store.color(id)).map(|c| c.hex().to_uppercase()).collect())
                                .unwrap_or_default();
                            tx.copy(hexes.join(", "));
                            s.say("Copied the palette's hex codes", tx);
                        }))
                        .child(desk_btn)
                        .child(
                            row()
                                .key(format!("pdel/{}", p.id))
                                .role("button")
                                .label("Delete palette")
                                .help("Delete palette")
                                .size(22.0, 22.0)
                                .center()
                                .radius(4.0)
                                .hover(button())
                                .on_press(move |s: &mut Swatch, _: &mut Tx| {
                                    s.store.data.palettes.retain(|p| p.id != pid_del);
                                    s.store.save();
                                    crate::desk::sync(s);
                                })
                                .child(text("×").font(rune::TextStyle::new(14.0, 300.0)).color(muted())),
                        ),
                ),
        );
    }
    list.child(el().h(1.0).fill(Color::srgba_u8(0, 0, 0, 0)))
}

fn finish_rename(s: &mut Swatch) {
    let Some(id) = s.renaming.take() else { return };
    let name = s.rename_edit.text.trim().to_string();
    if let Some(p) = s.store.palette_mut(&id)
        && !name.is_empty()
    {
        p.name = name;
    }
    s.store.save();
    crate::desk::sync(s);
}

fn set_desk(s: &mut Swatch, id: &str, on: bool) {
    for p in &mut s.store.data.palettes {
        p.on_desktop = on && p.id == id;
    }
    s.store.save();
    crate::desk::sync(s);
}
