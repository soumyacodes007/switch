//! Sample colors for headless snapshots (`--scene ...`). Never touches your real data.

use crate::store::{Kept, Palette, Source, TableItem};
use crate::ui::{Swatch, View};

const DAY: i64 = 86_400_000;

fn src(app: &str, label: &str, title: &str) -> Source {
    Source { app: app.into(), label: label.into(), title: title.into() }
}

pub fn seed(s: &mut Swatch) {
    let now = crate::store::now_ms();
    let safari = src("Google Chrome", "Siam_lilacpoint.jpg", "Siam_lilacpoint.jpg 982×1,000 pixels");
    let rows: [(i64, [u8; 3], Option<&str>, &Source); 8] = [
        (0, [0xb3, 0xab, 0xa3], None, &safari),
        (0, [0x47, 0x3a, 0x33], None, &safari),
        (0, [0xb1, 0xa5, 0x9c], None, &safari),
        (0, [0xc2, 0xc0, 0xc1], None, &safari),
        (0, [0x3d, 0x2c, 0x25], None, &safari),
        (0, [0x76, 0x5a, 0x2a], None, &safari),
        (0, [0x86, 0x66, 0x38], None, &safari),
        (0, [0x22, 0x2b, 0x38], Some("cat eye"), &safari),
    ];
    let vimeo = src("Google Chrome", "vimeo.com", "Interiors on Vimeo");
    let pdf = src("Acrobat", "references_2.pdf", "references_2.pdf - Adobe Acrobat");
    let arena = src("Google Chrome", "are.na", "Book covers — Are.na");
    let photos = src("Photos", "Photos", "Diner booth");
    let older: [(i64, [u8; 3], Option<&str>, &Source); 16] = [
        (2, [0xb2, 0x3b, 0x2e], None, &vimeo),
        (2, [0x4a, 0x48, 0x48], None, &vimeo),
        (3, [0x6a, 0x26, 0x10], None, &pdf),
        (3, [0x8a, 0x6a, 0x0e], None, &pdf),
        (3, [0x3a, 0x3a, 0x38], Some("Faded fern"), &pdf),
        (4, [0x1f, 0x4f, 0xd8], Some("Old fern"), &arena),
        (7, [0x0f, 0x4a, 0x52], None, &arena),
        (9, [0x2b, 0x4a, 0x5e], Some("Pale ember"), &arena),
        (9, [0x23, 0x5e, 0x62], Some("Deep ink"), &arena),
        (9, [0x2a, 0x68, 0x70], None, &arena),
        (9, [0x2d, 0x7a, 0x78], None, &arena),
        (12, [0x4c, 0xb0, 0xc4], None, &photos),
        (12, [0x8b, 0xc3, 0x4a], None, &photos),
        (13, [0xd9, 0x5f, 0x8e], None, &arena),
        (13, [0x6a, 0x3d, 0x9a], Some("Bright pollen"), &arena),
        (14, [0xf2, 0xa0, 0x3c], Some("Winter wheat"), &photos),
    ];
    s.store.data = Default::default();
    for (i, (days_ago, rgb, name, source)) in rows.iter().chain(older.iter()).enumerate() {
        let n = s.store.data.next_number;
        s.store.data.next_number += 1;
        s.store.data.colors.push(Kept {
            id: format!("c{i}"),
            number: n,
            rgb: *rgb,
            name: name.map(String::from),
            notes: String::new(),
            pinned: [4, 5, 9, 13, 21, 22].contains(&i),
            created_at: now - days_ago * DAY - i as i64 * 60_000,
            capture_id: format!("cap-{}", source.label),
            point: [0.5, 0.4],
            source: (*source).clone(),
        });
    }
    let ids = |list: &[usize]| list.iter().map(|i| format!("c{i}")).collect::<Vec<_>>();
    s.store.data.palettes = vec![
        Palette { id: "p1".into(), name: "Palette from Siam_lilacpoint.jpg".into(), color_ids: ids(&[3, 2, 1, 7]), created_at: now, on_desktop: true },
        Palette { id: "p2".into(), name: "Palette from Siam_lilacpoint.jpg".into(), color_ids: ids(&[1, 0, 3, 4, 5, 6]), created_at: now, on_desktop: false },
        Palette { id: "p3".into(), name: "Park in the fall".into(), color_ids: ids(&[21, 8, 13, 22, 23, 9, 10]), created_at: now - 9 * DAY, on_desktop: false },
    ];
    s.store.data.table.items = vec![
        TableItem { color_id: "c20".into(), x: 380.0, y: 150.0, size: 130.0 },
        TableItem { color_id: "c18".into(), x: 450.0, y: 170.0, size: 130.0 },
        TableItem { color_id: "c5".into(), x: 610.0, y: 120.0, size: 90.0 },
    ];
}

pub fn days(s: &mut Swatch) {
    seed(s);
}

pub fn selection(s: &mut Swatch) {
    seed(s);
    s.selected = vec!["c3".into(), "c4".into(), "c5".into(), "c2".into()];
}

pub fn card(s: &mut Swatch) {
    seed(s);
    s.open_color("c5");
}

pub fn palettes(s: &mut Swatch) {
    seed(s);
    s.view = View::Palettes;
}

pub fn spectrum(s: &mut Swatch) {
    seed(s);
    s.view = View::Spectrum;
    s.focus = 12;
}

pub fn table(s: &mut Swatch) {
    seed(s);
    s.view = View::Table;
    s.table_query = rune::TextEdit::new("red");
}

pub fn empty(s: &mut Swatch) {
    s.store.data = Default::default();
}
