//! Color math: names, OKLCH values, similarity and the spectrum order.

pub type Rgb = [u8; 3];

/// The letters in the hue row, in spectrum order.
pub const FAMILIES: [char; 7] = ['R', 'O', 'Y', 'G', 'B', 'I', 'V'];

pub fn hex(rgb: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

pub fn ui(rgb: Rgb) -> rune::Color {
    rune::Color::srgb_u8(rgb[0], rgb[1], rgb[2])
}

fn linear(c: u8) -> f32 {
    let v = c as f32 / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

pub fn oklab(rgb: Rgb) -> [f32; 3] {
    let [r, g, b] = rgb.map(linear);
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// Lightness 0–1, chroma, hue in degrees.
pub fn oklch(rgb: Rgb) -> [f32; 3] {
    let [l, a, b] = oklab(rgb);
    let mut h = b.atan2(a).to_degrees();
    if h < 0.0 {
        h += 360.0;
    }
    [l, a.hypot(b), h]
}

pub fn distance(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (oklab(a), oklab(b));
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Text color that reads on top of this color.
pub fn ink(rgb: Rgb) -> rune::Color {
    if oklab(rgb)[0] > 0.7 {
        rune::Color::srgba_u8(0, 0, 0, 158)
    } else {
        rune::Color::srgba_u8(255, 255, 255, 210)
    }
}

const HUES: [(f32, &str, char); 9] = [
    (40.0, "red", 'R'),
    (72.0, "orange", 'O'),
    (112.0, "yellow", 'Y'),
    (160.0, "green", 'G'),
    (215.0, "teal", 'G'),
    (268.0, "blue", 'B'),
    (295.0, "indigo", 'I'),
    (345.0, "violet", 'V'),
    (361.0, "red", 'R'),
];

/// Dark colors read as colored at lower chroma than light ones (a dark brown is still orange).
fn neutral(l: f32, c: f32) -> bool {
    c < (0.03 * l / 0.6).clamp(0.016, 0.03)
}

/// The hue letter (or 'N' for neutrals) and a plain name such as "Light teal".
pub fn family(rgb: Rgb) -> (char, String) {
    let [l, c, h] = oklch(rgb);
    let (key, base) = if neutral(l, c) {
        if l > 0.96 {
            return ('N', "White".into());
        }
        if l < 0.18 {
            return ('N', "Black".into());
        }
        ('N', if c > 0.008 { "neutral" } else { "gray" })
    } else {
        let (_, name, key) = HUES.iter().find(|(max, _, _)| h < *max).copied().unwrap_or(HUES[0]);
        (key, name)
    };
    let prefix = if l > 0.72 { "light " } else if l < 0.4 { "dark " } else { "" };
    let name = format!("{prefix}{base}");
    let mut chars = name.chars();
    let first = chars.next().map(|c| c.to_ascii_uppercase()).unwrap_or(' ');
    (key, format!("{first}{}", chars.as_str()))
}

pub fn reads_as(rgb: Rgb) -> String {
    let [l, c, h] = oklch(rgb);
    let warmth = if neutral(l, c) { "Neutral" } else if h < 115.0 || h >= 330.0 { "Warm" } else { "Cool" };
    let value = if l > 0.72 { "Light value" } else if l < 0.45 { "Dark value" } else { "Mid value" };
    let chroma = if c >= 0.13 { "Vivid" } else if c >= 0.03 { "Muted" } else { "Grayed" };
    format!("{warmth}, {value}, {chroma}")
}

/// Sort key for the spectrum: hues from red around, then neutrals from light to dark.
pub fn spectrum_key(rgb: Rgb) -> f32 {
    let [l, c, h] = oklch(rgb);
    if neutral(l, c) { 1000.0 + (1.0 - l) } else { (h - 15.0 + 360.0) % 360.0 }
}

pub fn rgb_text(rgb: Rgb) -> String {
    format!("{} {} {}", rgb[0], rgb[1], rgb[2])
}

pub fn oklch_text(rgb: Rgb) -> String {
    let [l, c, h] = oklch(rgb);
    format!("{:.1}% {:.3} {:.0}°", l * 100.0, c, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_follow_the_screenshots() {
        assert_eq!(family([0x76, 0x5a, 0x2a]).1, "Yellow");
        assert_eq!(family([0x3a, 0x2c, 0x24]).0, 'O');
        assert_eq!(family([0xb9, 0xb4, 0xae]).1, "Light neutral");
        assert_eq!(reads_as([0x76, 0x5a, 0x2a]), "Warm, Mid value, Muted");
        assert_eq!(oklch_text([0x76, 0x5a, 0x2a]), "48.6% 0.075 79°");
        assert_eq!(family([0x3d, 0x2c, 0x25]).1, "Dark orange");
        assert_eq!(family([0xc2, 0xc0, 0xc1]).1, "Light gray");
        assert_eq!(family([0x4a, 0x48, 0x48]).1, "Gray");
        assert_eq!(family([0xb2, 0x3b, 0x2e]).1, "Red");
        assert_eq!(family([0xf2, 0xa0, 0x3c]).0, 'O');
    }
}
