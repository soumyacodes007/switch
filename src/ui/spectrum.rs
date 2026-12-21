//! Spectrum: every color as a card in a fan deck, ordered by hue instead of by date.

use rune::{Color, El, Tx, col, el, row, text};

use super::style::*;
use super::{Swatch, short_day};
use crate::color;
use crate::store::Kept;

const STAGE_W: f32 = 900.0;
const STAGE_H: f32 = 470.0;
const CARD_W: f32 = 118.0;
const CARD_H: f32 = 196.0;
const RADIUS: f32 = 250.0;
const STEP_DEG: f32 = 12.5;
const REACH: i32 = 8;

pub fn ordered(s: &Swatch) -> Vec<&Kept> {
    let mut list: Vec<&Kept> = s.store.data.colors.iter().collect();
    list.sort_by(|a, b| color::spectrum_key(a.rgb).total_cmp(&color::spectrum_key(b.rgb)));
    list
}

pub fn step(s: &mut Swatch, by: i32) {
    let n = ordered(s).len() as i32;
    if n == 0 {
        return;
    }
    s.focus = (s.focus as i32 + by).clamp(0, n - 1) as usize;
}

/// The R O Y G B I V letters jump the fan to that hue.
pub fn jump(s: &mut Swatch, family: char) {
    if let Some(i) = ordered(s).iter().position(|c| color::family(c.rgb).0 == family) {
        s.focus = i;
    }
}

pub fn view(s: &Swatch) -> El {
    let list = ordered(s);
    if list.is_empty() {
        return col()
            .w_full()
            .h_full()
            .center()
            .child(text("Your colors fan out here by hue.").font(DAY).color(ink()))
            .child(text("Keep a few first.").font(BODY).color(muted()).mt(6.0));
    }
    let focus = s.focus.min(list.len() - 1);
    let current = list[focus];

    // Cards sit on an arc around a pivot under the stage; the focused one stands up and lifts.
    let pivot = (STAGE_W / 2.0, STAGE_H + 40.0);
    let mut stage = el().key("fan").size(STAGE_W, STAGE_H).self_center();
    let lo = (focus as i32 - REACH).max(0) as usize;
    let hi = (focus as i32 + REACH).min(list.len() as i32 - 1) as usize;
    // Draw outermost first so cards nearer the focus overlap them.
    let mut order: Vec<usize> = (lo..=hi).collect();
    order.sort_by_key(|i| std::cmp::Reverse((*i as i32 - focus as i32).abs()));
    for i in order {
        let c = list[i];
        let offset = i as i32 - focus as i32;
        let angle = (offset as f32 * STEP_DEG).to_radians();
        let lift = if offset == 0 { 46.0 } else { 0.0 };
        let r = RADIUS + CARD_H / 2.0 + lift;
        let cx = pivot.0 + r * angle.sin();
        let cy = pivot.1 - r * angle.cos();
        let id = c.id.clone();
        let ink = color::ink(c.rgb);
        stage = stage.child(
            el().key(format!("card/{}", c.id))
                .role("button")
                .label(c.title())
                .size(CARD_W, CARD_H)
                .fill(color::ui(c.rgb))
                .border(1.0, Color::srgba_u8(255, 255, 255, 60))
                .shadow(2.0, 10.0, Color::srgba_u8(0, 0, 0, 30))
                .motion(rune::tok::motion::SNAPPY)
                .absolute(cx - CARD_W / 2.0, cy - CARD_H / 2.0)
                .rotate(angle)
                .on_press(move |s: &mut Swatch, _: &mut Tx| {
                    if s.focus == i {
                        s.open_color(&id);
                    } else {
                        s.focus = i;
                    }
                })
                .child(text(format!("{:03}", c.number)).font(TINY).color(ink).pin(Some(8.0), None, None, Some(8.0))),
        );
    }

    let arrow = |key: &'static str, glyph: &'static str, by: i32| {
        row()
            .key(key)
            .role("button")
            .label(if by < 0 { "Previous" } else { "Next" })
            .size(28.0, 28.0)
            .center()
            .radius(14.0)
            .hover(button())
            .on_press(move |s: &mut Swatch, _: &mut Tx| step(s, by))
            .child(text(glyph).font(rune::TextStyle::new(16.0, 300.0)).color(soft()))
    };

    col()
        .key("spectrum")
        .w_full()
        .h_full()
        .px(20.0)
        .clip_rounded(0.0)
        .child(
            row()
                .w_full()
                .items_end()
                .child(
                    col()
                        .grow(1.0)
                        .gap(4.0)
                        .child(text(current.title()).font(SPECTRUM_TITLE).color(ink()))
                        .child(
                            text(format!("{}, {}  ·  {}", current.source.label, short_day(current.created_at), current.hex()))
                                .font(TINY)
                                .color(muted()),
                        ),
                )
                .child(row().gap(4.0).child(arrow("prev", "‹", -1)).child(arrow("next", "›", 1))),
        )
        .child(el().grow(1.0).min_h(0.0).justify_end().child(stage))
}
