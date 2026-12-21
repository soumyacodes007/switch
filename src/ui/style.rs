//! A restrained specimen-card look: white, hairlines, small gray type, the colors do the talking.

use rune::{Color, El, TextStyle, Tx, row, text};

pub fn bg() -> Color { Color::srgb(0xffffff) }
pub fn ink() -> Color { Color::srgb(0x1b1b1b) }
pub fn soft() -> Color { Color::srgb(0x5f5f5f) }
pub fn muted() -> Color { Color::srgb(0x9d9d9d) }
pub fn faint() -> Color { Color::srgb(0xc9c9c9) }
pub fn line() -> Color { Color::srgb(0xececec) }
pub fn button() -> Color { Color::srgb(0xf1f1f0) }
pub fn button_hover() -> Color { Color::srgb(0xe6e6e4) }
pub fn dark() -> Color { Color::srgb(0x161616) }

pub const TINY: TextStyle = TextStyle::new(10.5, 400.0);
pub const SMALL: TextStyle = TextStyle::new(11.0, 400.0);
pub const BODY: TextStyle = TextStyle::new(12.0, 400.0);
pub const LETTER: TextStyle = TextStyle::new(10.5, 500.0).tracking(1.2);
pub const DAY: TextStyle = TextStyle::new(17.0, 400.0);
pub const TITLE: TextStyle = TextStyle::new(28.0, 300.0);
pub const SPECTRUM_TITLE: TextStyle = TextStyle::new(30.0, 300.0);

/// The small gray buttons ("Clear", "Pin", "Share").
pub fn btn<S: 'static>(key: impl Into<String>, label: &str, f: impl Fn(&mut S, &mut Tx) + 'static) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(label)
        .h(22.0)
        .px(8.0)
        .center()
        .radius(4.0)
        .fill(button())
        .hover(button_hover())
        .on_press(f)
        .child(text(label).font(SMALL).color(soft()))
}

/// The one dark button per bar ("Add to palette", "Keep as a palette").
pub fn btn_dark<S: 'static>(key: impl Into<String>, label: &str, f: impl Fn(&mut S, &mut Tx) + 'static) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(label)
        .h(22.0)
        .px(9.0)
        .center()
        .radius(4.0)
        .fill(dark())
        .hover(Color::srgb(0x333333))
        .on_press(f)
        .child(text(label).font(SMALL).color(Color::srgb(0xffffff)))
}
