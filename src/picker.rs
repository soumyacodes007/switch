//! The hotkey flow: freeze every monitor, follow the cursor with a loupe, keep what you click.
//! Click keeps one color and closes. Shift-click keeps going. Alt-click asks for a name.

use std::sync::{Arc, Mutex};

use rune::{
    AppHandle, AppSpec, Color, Cursor, Cx, El, Key, KeyEvent, Pixels, PointerEvent, TextEdit, TextStyle, Tx,
    WindowHandle, WindowOptions, WindowSpec, el, row, text, text_input,
};

use crate::capture::{self, Shot};
use crate::color::{self, Rgb};
use crate::store::Source;
use crate::ui::Swatch;

const LENS: f32 = 132.0;
const SPAN: i64 = 11;

pub struct Pick {
    shot: Arc<Shot>,
    source: Source,
    main: AppHandle<Swatch>,
    windows: Arc<Mutex<Vec<WindowHandle>>>,
    captures_dir: std::path::PathBuf,
    capture_id: Option<String>,
    /// Pointer in window points, and the window's scale.
    cursor: [f32; 2],
    scale: f32,
    lens: Pixels,
    marks: Vec<([f32; 2], Rgb)>,
    naming: Option<([f32; 2], bool)>,
    name: TextEdit,
    hint: bool,
}

impl Pick {
    fn pixel(&self, at: [f32; 2]) -> (i64, i64) {
        ((at[0] * self.scale).floor() as i64, (at[1] * self.scale).floor() as i64)
    }

    fn rgb(&self, at: [f32; 2]) -> Rgb {
        let (x, y) = self.pixel(at);
        self.shot.rgb_at(x, y)
    }

    /// Paints the magnified pixels into a round lens at the window's real resolution.
    fn draw_lens(&mut self) {
        let size = (LENS * self.scale).round().max(1.0) as i64;
        let cell = size as f32 / SPAN as f32;
        let (cx, cy) = self.pixel(self.cursor);
        let ring = self.rgb(self.cursor);
        let r = size as f32 / 2.0;
        let mut out = vec![0u8; (size * size * 4) as usize];
        for oy in 0..size {
            for ox in 0..size {
                let (fx, fy) = (ox as f32 + 0.5 - r, oy as f32 + 0.5 - r);
                let d = (fx * fx + fy * fy).sqrt();
                if d > r {
                    continue;
                }
                let gx = (ox as f32 / cell).floor() as i64;
                let gy = (oy as f32 / cell).floor() as i64;
                let mut px = self.shot.rgb_at(cx - SPAN / 2 + gx, cy - SPAN / 2 + gy);
                // Outline the pixel you'll get: white inside, dark outside.
                if gx == SPAN / 2 && gy == SPAN / 2 {
                    let (lx, ly) = (ox as f32 - gx as f32 * cell, oy as f32 - gy as f32 * cell);
                    let edge = lx < 1.5 || ly < 1.5 || lx > cell - 1.5 || ly > cell - 1.5;
                    if edge {
                        px = [255, 255, 255];
                    }
                }
                let near = ((SPAN / 2 - gx).abs()).max((SPAN / 2 - gy).abs()) == 1;
                if near {
                    let (lx, ly) = (ox as f32 - gx as f32 * cell, oy as f32 - gy as f32 * cell);
                    let touches = (gx == SPAN / 2 + 1 && lx < 1.2) || (gx == SPAN / 2 - 1 && lx > cell - 1.2)
                        || (gy == SPAN / 2 + 1 && ly < 1.2) || (gy == SPAN / 2 - 1 && ly > cell - 1.2);
                    if touches && (gx - SPAN / 2).abs() <= 1 && (gy - SPAN / 2).abs() <= 1 {
                        px = [20, 20, 20];
                    }
                }
                // A ring in the color itself, so you see it without reading the pixels.
                let ring_w = 7.0 * self.scale;
                if d > r - ring_w {
                    px = ring;
                }
                let alpha = ((r - d).clamp(0.0, 1.0) * 255.0) as u8;
                let i = ((oy * size + ox) * 4) as usize;
                out[i..i + 4].copy_from_slice(&[px[0], px[1], px[2], alpha]);
            }
        }
        self.lens = Pixels::from_rgba(size as u32, size as u32, out);
    }

    fn keep(&mut self, at: [f32; 2], name: Option<String>, keep_open: bool) {
        let rgb = self.rgb(at);
        self.marks.push((at, rgb));
        let capture_id = match &self.capture_id {
            Some(id) => id.clone(),
            None => {
                let id = crate::store::new_id();
                let image = format!("{id}.jpg");
                capture::save_jpeg(&self.shot, self.captures_dir.join(&image));
                let capture = crate::store::Capture {
                    id: id.clone(),
                    image,
                    created_at: crate::store::now_ms(),
                    source: self.source.clone(),
                };
                self.main.update(move |s, _| s.store.add_capture(capture));
                self.capture_id = Some(id.clone());
                id
            }
        };
        let (px, py) = self.pixel(at);
        let point = [px as f32 / self.shot.width as f32, py as f32 / self.shot.height as f32];
        let source = self.source.clone();
        self.main.update(move |s, tx| s.kept(rgb, name, capture_id, point, source, tx));
        if !keep_open {
            close_all(&self.windows);
        }
    }
}

pub fn close_all(windows: &Arc<Mutex<Vec<WindowHandle>>>) {
    let list: Vec<WindowHandle> = windows.lock().map(|mut w| w.drain(..).collect()).unwrap_or_default();
    for w in list {
        w.close();
    }
}

fn pill(label: impl Into<String>) -> El {
    row()
        .px(8.0)
        .py(4.0)
        .radius(4.0)
        .fill(Color::srgba_u8(20, 20, 20, 214))
        .child(text(label.into()).font(TextStyle::new(11.0, 500.0)).color(Color::srgb(0xffffff)))
}

fn view(s: &Pick, _: &mut Cx<Pick>) -> El {
    let [x, y] = s.cursor;
    let rgb = s.rgb(s.cursor);
    let mut root = el()
        .key("screen")
        .w_full()
        .h_full()
        .pixels(&s.shot.pixels)
        .cursor(Cursor::Hidden)
        .on_pointer_move_local(|s: &mut Pick, p: PointerEvent, tx: &mut Tx| {
            if s.naming.is_some() {
                return;
            }
            s.scale = tx.scale();
            s.cursor = [p.window_x, p.window_y];
            s.draw_lens();
        })
        .on_press(|s: &mut Pick, tx: &mut Tx| {
            let mods = tx.mods();
            s.hint = false;
            if s.naming.is_some() {
                s.naming = None;
                return;
            }
            if mods.alt {
                s.naming = Some((s.cursor, mods.shift));
                s.name = TextEdit::new("");
                tx.focus("name", false);
                return;
            }
            let at = s.cursor;
            s.keep(at, None, mods.shift);
        })
        .on_secondary_press(|s: &mut Pick, _, _| close_all(&s.windows));

    for (i, (at, rgb)) in s.marks.iter().enumerate() {
        root = root.child(
            el().key(format!("mark-{i}"))
                .size(12.0, 12.0)
                .radius(6.0)
                .fill(color::ui(*rgb))
                .border(1.5, Color::srgb(0xffffff))
                .shadow(1.0, 3.0, Color::srgba_u8(0, 0, 0, 90))
                .absolute(at[0] - 6.0, at[1] - 6.0),
        );
    }

    if s.hint {
        root = root.child(
            row().key("hint").w_full().justify_center().absolute(0.0, 18.0).child(pill(
                "Click to keep  ·  Shift-click to keep several  ·  Alt-click to name it  ·  Esc when done",
            )),
        );
    }

    if let Some((at, keep_open)) = s.naming {
        root = root.child(
            el().key("namer")
                .w(200.0)
                .h(30.0)
                .px(8.0)
                .radius(4.0)
                .fill(Color::srgb(0xffffff))
                .shadow(4.0, 18.0, Color::srgba_u8(0, 0, 0, 80))
                .center_y()
                .absolute(at[0] + 18.0, at[1] + 18.0)
                .child(
                    text_input(&s.name, TextStyle::new(12.0, 400.0))
                        .key("name")
                        .label("Name this color")
                        .placeholder("Name this color", Color::srgb(0x9a9a9a))
                        .color(Color::srgb(0x111111))
                        .w_full()
                        .on_edit(|s: &mut Pick| &mut s.name)
                        .on_submit(move |s: &mut Pick, _| {
                            if let Some((at, keep_open)) = s.naming.take() {
                                let name = s.name.text.trim().to_string();
                                s.keep(at, Some(name), keep_open);
                            }
                        }),
                ),
        );
        let _ = keep_open;
    } else {
        root = root
            .child(
                el().key("lens")
                    .size(LENS, LENS)
                    .radius(LENS / 2.0)
                    .pixels(&s.lens)
                    .shadow(6.0, 24.0, Color::srgba_u8(0, 0, 0, 70))
                    .absolute(x - LENS / 2.0, y - LENS / 2.0),
            )
            .child(
                row().key("hex")
                    .w(LENS)
                    .justify_center()
                    .absolute(x - LENS / 2.0, y + LENS / 2.0 + 8.0)
                    .child(pill(color::hex(rgb).to_uppercase())),
            );
    }
    root
}

fn on_key(s: &mut Pick, ev: &KeyEvent, _: &mut Tx) -> bool {
    if ev.key == Key::Escape {
        if s.naming.take().is_none() {
            close_all(&s.windows);
        }
        return true;
    }
    false
}

/// Freezes every monitor and opens one picking window over each.
pub fn start(s: &mut Swatch) {
    if s.picking.lock().map(|w| !w.is_empty()).unwrap_or(true) {
        return;
    }
    let Some(main) = s.me.clone() else { return };
    let source = capture::foreground();
    let shots = capture::screens();
    let mouse = capture::mouse();
    let mut handles = Vec::new();
    for shot in shots {
        s.pick_seq += 1;
        let shot = Arc::new(shot);
        // xcap can report 1.0 on scaled screens, so prefer Rune's own reading of this display.
        let scale = rune::displays()
            .iter()
            .find(|d| d.position == (shot.x, shot.y))
            .map(|d| d.scale as f32)
            .unwrap_or(shot.scale);
        // Start the lens under the mouse so a click before any movement keeps the right pixel.
        let cursor = match mouse {
            Some((mx, my)) if (shot.x..shot.x + shot.width as i32).contains(&mx) && (shot.y..shot.y + shot.height as i32).contains(&my) => {
                [(mx - shot.x) as f32 / scale, (my - shot.y) as f32 / scale]
            }
            _ => [-500.0, -500.0],
        };
        let mut state = Pick {
            shot: shot.clone(),
            source: source.clone(),
            main: main.clone(),
            windows: s.picking.clone(),
            captures_dir: s.store.captures_dir(),
            capture_id: None,
            cursor,
            scale,
            lens: Pixels::new(),
            marks: Vec::new(),
            naming: None,
            name: TextEdit::new(""),
            hint: true,
        };
        state.draw_lens();
        let spec = AppSpec::<Pick> { on_key: Some(on_key), ..AppSpec::new("Swatch picker", (800.0, 600.0), || unreachable!(), view) };
        let options = WindowOptions::default()
            .borderless(true)
            .always_on_top(true)
            .visible(true)
            .resizable(false)
            .position((shot.x, shot.y))
            .physical_size((shot.width, shot.height))
            .min_size((0.0, 0.0))
            .windows(|w| w.skip_taskbar(true));
        let handle = rune::open_window(WindowSpec::new(format!("pick-{}", s.pick_seq), spec).state(state).options(options));
        handle.focus();
        handles.push(handle);
    }
    if let Ok(mut w) = s.picking.lock() {
        *w = handles;
    }
}
