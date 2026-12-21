//! The color card: the color with where it came from, its name, values and story.

use rune::{Color, Cx, El, PopupItem, PopupMenu, Tx, col, el, row, text, text_input};

use super::style::*;
use super::{Swatch, day_label, kept_at};
use crate::color;
use crate::store::Kept;

const CARD_W: f32 = 880.0;
const CARD_H: f32 = 560.0;
const LEFT_W: f32 = 380.0;

/// Moves the open card to the next or previous color in Days order.
pub fn step(s: &mut Swatch, by: i32) {
    let ids: Vec<String> = s.visible().iter().map(|c| c.id.clone()).collect();
    let Some(open) = &s.open else { return };
    let Some(i) = ids.iter().position(|id| id == open) else { return };
    let next = (i as i32 + by).clamp(0, ids.len() as i32 - 1) as usize;
    let id = ids[next].clone();
    s.open_color(&id);
}

fn field(label: &str, value: El) -> El {
    row()
        .w_full()
        .py(7.0)
        .gap(12.0)
        .items_start()
        .border_sides([0.0, 0.0, 1.0, 0.0], line())
        .child(text(label.to_string()).font(TINY).color(muted()).w(92.0))
        .child(value.grow(1.0).min_w(0.0))
}

fn small(value: impl Into<String>) -> El {
    text(value.into()).font(TINY).color(soft()).wrap()
}

fn copyable(key: String, value: String, shown: String) -> El {
    row()
        .key(key)
        .role("button")
        .label(format!("Copy {value}"))
        .help("Click to copy")
        .px(3.0)
        .radius(3.0)
        .hover(button())
        .on_press(move |s: &mut Swatch, tx: &mut Tx| s.copy(value.clone(), tx))
        .child(text(shown).font(TINY).color(soft()))
}

/// A strip of colors, each one opening its own card.
fn strip(key: &str, colors: &[&Kept], current: &str, h: f32) -> El {
    let mut strip = row().key(key.to_string()).w_full().h(h).radius(2.0).clip_rounded(2.0);
    for c in colors {
        let id = c.id.clone();
        let mut seg = el()
            .key(format!("{key}/{}", c.id))
            .grow(1.0)
            .h_full()
            .fill(color::ui(c.rgb))
            .help(c.title())
            .on_press(move |s: &mut Swatch, _: &mut Tx| s.open_color(&id));
        if c.id == current {
            seg = seg.child(el().size(4.0, 4.0).radius(2.0).fill(Color::srgb(0xffffff)).self_center().mx(4.0));
        }
        strip = strip.child(seg);
    }
    strip
}

fn left_panel(s: &Swatch, c: &Kept, image: Option<rune::Pixels>) -> El {
    let ink = color::ink(c.rgb);
    let mut panel = el().key("spec-left").w(LEFT_W).h_full().fill(color::ui(c.rgb)).clip_rounded(0.0);
    match (s.show_source, image) {
        (true, Some(img)) => {
            // Cover the panel with the screenshot, zoomed around the picked point.
            let (iw, ih) = img.size();
            let (iw, ih) = (iw as f32, ih as f32);
            let zoom = if s.source_close { 3.5 } else { 1.0 };
            let k = (LEFT_W / iw).max(CARD_H / ih) * zoom;
            let (dw, dh) = (iw * k, ih * k);
            let (px, py) = (c.point[0] * dw, c.point[1] * dh);
            let ox = (LEFT_W / 2.0 - px).clamp(LEFT_W - dw, 0.0);
            let oy = (CARD_H / 2.0 - py).clamp(CARD_H - dh, 0.0);
            panel = panel
                .child(el().key("source-img").size(dw, dh).pixels(&img).absolute(ox, oy))
                .child(
                    el().key("source-mark")
                        .size(22.0, 22.0)
                        .radius(11.0)
                        .border(2.0, Color::srgb(0xffffff))
                        .shadow(0.0, 4.0, Color::srgba_u8(0, 0, 0, 120))
                        .fill(color::ui(c.rgb))
                        .absolute(ox + px - 11.0, oy + py - 11.0),
                )
                .on_press(|s: &mut Swatch, _: &mut Tx| s.source_close = !s.source_close);
        }
        (true, None) => {
            panel = panel.child(
                col().w_full().h_full().center().child(text("The screenshot isn't saved.").font(SMALL).color(ink)),
            );
        }
        (false, _) => {
            // A specimen card, like a paint chip.
            panel = panel.child(
                col().w_full().h_full().center().child(
                    col()
                        .key("chip-card")
                        .w(176.0)
                        .padding(10.0)
                        .gap(9.0)
                        .fill(Color::srgb(0xffffff))
                        .shadow(2.0, 14.0, Color::srgba_u8(0, 0, 0, 40))
                        .child(el().w_full().h(156.0).fill(color::ui(c.rgb)))
                        .child(
                            row()
                                .w_full()
                                .justify_between()
                                .child(text(format!("{:03}", c.number)).font(TINY).color(muted()))
                                .child(text(c.hex()).font(TINY).color(muted())),
                        ),
                ),
            );
        }
    }
    let toggle = |label: &'static str, on: bool, source: bool| {
        row()
            .key(format!("mode-{label}"))
            .role("button")
            .label(label)
            .h(22.0)
            .px(9.0)
            .center()
            .radius(11.0)
            .fill(if on { Color::srgba_u8(255, 255, 255, 230) } else { Color::srgba_u8(255, 255, 255, 60) })
            .on_press(move |s: &mut Swatch, _: &mut Tx| s.show_source = source)
            .child(text(label).font(TINY).color(if on { ink_dark() } else { Color::srgb(0xffffff) }))
    };
    panel.child(
        row()
            .key("modes")
            .gap(4.0)
            .pin(Some(14.0), None, None, Some(14.0))
            .child(toggle("Color", !s.show_source, false))
            .child(toggle("Source", s.show_source, true)),
    )
}

fn ink_dark() -> Color {
    Color::srgb(0x1b1b1b)
}

fn right_panel(s: &Swatch, c: &Kept) -> El {
    let everything = &s.store.data.colors;
    let mut similar: Vec<(&Kept, f32)> = everything
        .iter()
        .filter(|o| o.id != c.id)
        .map(|o| (o, color::distance(o.rgb, c.rgb)))
        .filter(|(_, d)| *d < 0.06)
        .collect();
    similar.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut same: Vec<&Kept> = everything.iter().filter(|o| o.capture_id == c.capture_id).collect();
    same.sort_by_key(|o| o.created_at);
    let palettes: Vec<_> = s.store.data.palettes.iter().filter(|p| p.color_ids.contains(&c.id)).collect();

    let found = if c.source.title.is_empty() { c.source.app.clone() } else { format!("{}, {}", c.source.app, c.source.title) };
    let similar_el = if similar.is_empty() {
        small("Nothing close yet. This one is new to your collection.")
    } else {
        let mut r = row().gap(4.0);
        for (o, _) in similar.iter().take(8) {
            let id = o.id.clone();
            r = r.child(
                el().key(format!("similar/{}", o.id))
                    .size(18.0, 18.0)
                    .radius(2.0)
                    .fill(color::ui(o.rgb))
                    .help(o.title())
                    .hover_scale(1.15)
                    .on_press(move |s: &mut Swatch, _: &mut Tx| s.open_color(&id)),
            );
        }
        r
    };
    let palette_el = if palettes.is_empty() {
        small("In no palette yet.")
    } else {
        let mut list = col().gap(6.0).w_full();
        for p in palettes.iter().take(3) {
            let cs: Vec<&Kept> = p.color_ids.iter().filter_map(|id| s.store.color(id)).collect();
            list = list.child(
                row()
                    .w_full()
                    .gap(10.0)
                    .items_center()
                    .child(text(p.name.clone()).font(TINY).color(soft()).w(130.0).truncate())
                    .child(el().grow(1.0).child(strip(&format!("pal-{}", p.id), &cs, &c.id, 10.0))),
            );
        }
        list
    };

    let id_pin = c.id.clone();
    let id_add = c.id.clone();
    let id_del = c.id.clone();
    let hex = c.hex();

    col()
        .key("spec-right")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .px(30.0)
        .pt(22.0)
        .pb(20.0)
        .gap(2.0)
        .scroll(rune::ScrollSpec { stick_bottom: false })
        .child(
            row()
                .w_full()
                .items_center()
                .gap(6.0)
                .child(
                    text(format!("{}  ›  {}  ›  {:03}", day_label(c.created_at), c.source.label, c.number))
                        .font(TINY)
                        .color(muted())
                        .grow(1.0)
                        .truncate(),
                )
                .child(
                    row()
                        .key("close")
                        .role("button")
                        .label("Close")
                        .size(22.0, 22.0)
                        .center()
                        .radius(4.0)
                        .hover(button())
                        .on_press(|s: &mut Swatch, _: &mut Tx| s.close_card())
                        .child(text("×").font(rune::TextStyle::new(15.0, 300.0)).color(soft())),
                ),
        )
        .child(
            text_input(&s.name_edit, TITLE)
                .key("name")
                .label("Name")
                .color(ink())
                .w_full()
                .mt(10.0)
                .on_edit(|s: &mut Swatch| &mut s.name_edit)
                .on_submit(|s: &mut Swatch, tx: &mut Tx| {
                    s.commit_card();
                    tx.blur();
                }),
        )
        .child(text("Click the name to give it yours.").font(TINY).color(faint()).mb(14.0))
        .child(field("Found", small(found)))
        .child(field("Kept", small(kept_at(c.created_at))))
        .child(field(
            "Values",
            row()
                .gap(6.0)
                .child(copyable("v-hex".into(), hex.to_uppercase(), hex.clone()))
                .child(copyable(
                    "v-rgb".into(),
                    format!("rgb({})", c.rgb.map(|v| v.to_string()).join(", ")),
                    color::rgb_text(c.rgb),
                ))
                .child(copyable("v-oklch".into(), format!("oklch({})", color::oklch_text(c.rgb)), color::oklch_text(c.rgb))),
        ))
        .child(field("Reads as", small(color::reads_as(c.rgb))))
        .child(field("Similar", similar_el))
        .child(field("Also from here", strip("same", &same, &c.id, 10.0)))
        .child(field("Palette", palette_el))
        .child(
            row()
                .key("actions")
                .gap(6.0)
                .mt(14.0)
                .child(btn("pin", if c.pinned { "Unpin" } else { "Pin" }, move |s: &mut Swatch, _: &mut Tx| {
                    s.toggle_pin(&id_pin)
                }))
                .child(btn("add-to", "Add to palette", move |s: &mut Swatch, tx: &mut Tx| {
                    let mut menu = PopupMenu::new();
                    for p in s.store.data.palettes.iter().take(20) {
                        menu = menu.item(PopupItem::new(p.id.clone(), p.name.clone()));
                    }
                    if !s.store.data.palettes.is_empty() {
                        menu = menu.separator();
                    }
                    menu = menu.item(PopupItem::new("new", "New palette"));
                    let id = id_add.clone();
                    tx.popup_menu(menu, "add-to", move |s: &mut Swatch, picked, tx| match picked {
                        Some("new") => s.new_palette(vec![id], tx),
                        Some(pid) => {
                            let pid = pid.to_string();
                            if let Some(p) = s.store.palette_mut(&pid)
                                && !p.color_ids.contains(&id)
                            {
                                p.color_ids.push(id);
                            }
                            s.store.save();
                            s.say("Added", tx);
                        }
                        None => {}
                    });
                }))
                .child(btn("copy", "Copy hex", move |s: &mut Swatch, tx: &mut Tx| s.copy(hex.to_uppercase(), tx)))
                .child(el().grow(1.0))
                .child(btn("delete", "Delete", move |s: &mut Swatch, _: &mut Tx| s.delete(&id_del))),
        )
        .child(text("Scratch pad").font(TINY).color(muted()).mt(22.0))
        .child(
            text_input(&s.notes_edit, BODY)
                .key("notes")
                .label("Scratch pad")
                .placeholder("Anything you want to remember about it", faint())
                .color(soft())
                .w_full()
                .min_h(54.0)
                .mt(6.0)
                .wrap()
                .return_inserts_newline(true)
                .border_sides([0.0, 0.0, 1.0, 0.0], line())
                .on_edit(|s: &mut Swatch| &mut s.notes_edit),
        )
}

pub fn view(s: &Swatch, _cx: &mut Cx<Swatch>) -> El {
    let Some(c) = s.open.as_deref().and_then(|id| s.store.color(id)) else { return el() };
    let image = s.images.get(&c.capture_id).cloned().flatten();
    col()
        .key("spec-layer")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .center()
        .child(
            el().key("spec-backdrop")
                .w_full()
                .h_full()
                .absolute(0.0, 0.0)
                .fill(Color::srgba_u8(255, 255, 255, 150))
                .backdrop_blur(14.0)
                .on_press(|s: &mut Swatch, _: &mut Tx| s.close_card()),
        )
        .child(
            row()
                .key("spec-card")
                .size(CARD_W, CARD_H)
                .fill(Color::srgb(0xffffff))
                .radius(3.0)
                .clip_rounded(3.0)
                .shadow(10.0, 40.0, Color::srgba_u8(0, 0, 0, 46))
                .modal(true, |s: &mut Swatch| s.close_card())
                .child(left_panel(s, c, image))
                .child(right_panel(s, c)),
        )
}
