//! "Pin to the desktop": a small floating strip of one palette, always at hand.
//! Click a color to copy its hex code.

use rune::{AppHandle, AppSpec, Color, Cx, El, TextStyle, Tx, WindowOptions, WindowSpec, col, el, row, text};

use crate::color::{self, Rgb};
use crate::ui::Swatch;

pub struct Desk {
    name: String,
    colors: Vec<Rgb>,
    main: AppHandle<Swatch>,
    copied: Option<usize>,
}

fn view(d: &Desk, _: &mut Cx<Desk>) -> El {
    let mut strip = row().key("desk-strip").w_full().h(46.0).radius(3.0).clip_rounded(3.0);
    for (i, rgb) in d.colors.iter().enumerate() {
        let hex = color::hex(*rgb).to_uppercase();
        let mut seg = el()
            .key(format!("seg-{i}"))
            .grow(1.0)
            .h_full()
            .fill(color::ui(*rgb))
            .help(hex.clone())
            .hover_scale(1.06)
            .on_press(move |d: &mut Desk, tx: &mut Tx| {
                tx.copy(hex.clone());
                d.copied = Some(i);
            });
        if d.copied == Some(i) {
            seg = seg.child(text("✓").font(TextStyle::new(12.0, 500.0)).color(color::ink(*rgb)).self_center().mx(6.0));
        }
        strip = strip.child(seg);
    }
    col()
        .key("desk")
        .w_full()
        .h_full()
        .padding(6.0)
        .gap(5.0)
        .radius(6.0)
        .fill(Color::srgb(0xffffff))
        .border(1.0, Color::srgb(0xe4e4e4))
        .child(
            row()
                .w_full()
                .items_center()
                .window_drag()
                .child(text(d.name.clone()).font(TextStyle::new(10.5, 400.0)).color(Color::srgb(0x8a8a8a)).grow(1.0).truncate())
                .child(
                    text("×")
                        .font(TextStyle::new(13.0, 300.0))
                        .color(Color::srgb(0x8a8a8a))
                        .key("desk-close")
                        .role("button")
                        .label("Take off the desktop")
                        .on_press(|d: &mut Desk, _: &mut Tx| {
                            d.main.update(|s, _| {
                                for p in &mut s.store.data.palettes {
                                    p.on_desktop = false;
                                }
                                s.store.save();
                                sync(s);
                            });
                        }),
                ),
        )
        .child(strip)
}

/// Opens, replaces or closes the desktop strip to match the palette marked "on the desktop".
pub fn sync(s: &mut Swatch) {
    if let Some(old) = s.desk.take() {
        old.close();
    }
    let Some(p) = s.store.data.palettes.iter().find(|p| p.on_desktop) else { return };
    let Some(main) = s.me.clone() else { return };
    let colors: Vec<Rgb> = p.color_ids.iter().filter_map(|id| s.store.color(id)).map(|c| c.rgb).collect();
    let width = (colors.len() as f32 * 44.0).clamp(180.0, 520.0) + 12.0;
    let state = Desk { name: p.name.clone(), colors, main, copied: None };
    s.pick_seq += 1;
    let spec = AppSpec::<Desk>::new("Swatch palette", (width, 80.0), || unreachable!(), view);
    let mut options = WindowOptions::default()
        .borderless(true)
        .always_on_top(true)
        .resizable(false)
        .transparent(true)
        .min_size((0.0, 0.0))
        .windows(|w| w.skip_taskbar(true));
    // Bottom-right of the primary screen's work area (above the taskbar).
    // Right at launch Rune hasn't read the displays yet, so ask Windows directly.
    let primary = rune::displays()
        .into_iter()
        .find(|d| d.primary)
        .map(|d| (d.work_area(), d.scale as f32))
        .or_else(|| Some((work_area()?, rune::primary_display_scale()?)));
    let mut at = None;
    if let Some((((x, y), (w, h)), scale)) = primary {
        let (pw, ph) = ((width * scale).round() as u32, (80.0 * scale).round() as u32);
        let gap = 16.0 * scale;
        options = options.physical_size((pw, ph));
        // Logical desktop points: Rune scales them to the screen itself.
        let px = (x + w as i32 - pw as i32) as f32 - gap;
        let py = (y + h as i32 - ph as i32) as f32 - gap;
        at = Some(((px / scale) as f64, (py / scale) as f64));
    }
    let mut spec = WindowSpec::new(format!("desk-{}", s.pick_seq), spec).state(state).options(options);
    if let Some(at) = at {
        spec = spec.logical_position(at);
    }
    s.desk = Some(rune::open_window(spec));
}

/// The primary screen minus the taskbar, in physical pixels.
#[cfg(windows)]
fn work_area() -> Option<((i32, i32), (u32, u32))> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW};
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: SPI_GETWORKAREA writes one RECT we own.
    let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut r as *mut RECT).cast(), 0) } != 0;
    ok.then(|| ((r.left, r.top), ((r.right - r.left) as u32, (r.bottom - r.top) as u32)))
}

#[cfg(not(windows))]
fn work_area() -> Option<((i32, i32), (u32, u32))> {
    None
}
