//! The dashboard window: Days, Palettes, Spectrum and Table, plus the color card.

mod days;
mod palettes;
mod specimen;
mod spectrum;
pub mod style;
mod table;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{Datelike, Local, TimeZone};
use rune::{
    AppHandle, Color, Cx, El, Key, KeyEvent, Pixels, PopupItem, PopupMenu, PointerPress, ScrollSpec, TextEdit, Tray,
    Tx, WindowHandle, col, el, row, text, text_input,
};

use crate::color::{self, FAMILIES, Rgb};
use crate::store::{Kept, Source, Store, TableItem};
use style::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Days,
    Palettes,
    Spectrum,
    Table,
}

pub struct Swatch {
    pub store: Store,
    pub me: Option<AppHandle<Swatch>>,
    pub tray: Arc<Mutex<Option<Tray>>>,
    pub picking: Arc<Mutex<Vec<WindowHandle>>>,
    pub pick_seq: u32,
    pub desk: Option<WindowHandle>,

    pub view: View,
    /// 0 = smallest chips, no labels; 2 = largest.
    pub zoom: usize,
    pub hue: Option<char>,
    pub search_open: bool,
    pub query: TextEdit,
    pub selected: Vec<String>,
    pub hover: Option<String>,

    pub open: Option<String>,
    pub show_source: bool,
    pub source_close: bool,
    pub name_edit: TextEdit,
    pub notes_edit: TextEdit,
    pub images: HashMap<String, Option<Pixels>>,

    pub focus: usize,
    pub renaming: Option<String>,
    pub rename_edit: TextEdit,
    pub table_query: TextEdit,
    pub table_drag: Option<TableItem>,
    pub toast: Option<(String, Instant)>,
}

impl Swatch {
    pub fn new(store: Store) -> Swatch {
        Swatch {
            store,
            me: None,
            tray: Arc::new(Mutex::new(None)),
            picking: Arc::new(Mutex::new(Vec::new())),
            pick_seq: 0,
            desk: None,
            view: View::Days,
            zoom: 1,
            hue: None,
            search_open: false,
            query: TextEdit::new(""),
            selected: Vec::new(),
            hover: None,
            open: None,
            show_source: false,
            source_close: true,
            name_edit: TextEdit::new(""),
            notes_edit: TextEdit::new(""),
            images: HashMap::new(),
            focus: 0,
            renaming: None,
            rename_edit: TextEdit::new(""),
            table_query: TextEdit::new(""),
            table_drag: None,
            toast: None,
        }
    }

    /// A color arrived from the picker.
    pub fn kept(&mut self, rgb: Rgb, name: Option<String>, capture_id: String, point: [f32; 2], source: Source, tx: &mut Tx) {
        self.store.add_color(rgb, name, capture_id, point, source);
        let hex = color::hex(rgb).to_uppercase();
        tx.copy(hex.clone());
        self.say(format!("Kept {hex} · copied"), tx);
        crate::tray::refresh(self);
    }

    pub fn say(&mut self, message: impl Into<String>, tx: &mut Tx) {
        self.toast = Some((message.into(), Instant::now()));
        tx.wake_after(Duration::from_millis(1700));
    }

    pub fn copy(&mut self, value: String, tx: &mut Tx) {
        tx.copy(value.clone());
        self.say(format!("Copied {value}"), tx);
    }

    /// Colors for Days and Spectrum after the hue letter and search, newest first.
    pub fn visible(&self) -> Vec<&Kept> {
        let q = self.query.text.trim().to_lowercase();
        self.store
            .recent()
            .into_iter()
            .filter(|c| self.hue.is_none_or(|h| color::family(c.rgb).0 == h))
            .filter(|c| {
                q.is_empty()
                    || c.title().to_lowercase().contains(&q)
                    || c.hex().contains(&q)
                    || c.source.title.to_lowercase().contains(&q)
                    || c.notes.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn open_color(&mut self, id: &str) {
        self.commit_card();
        let Some(c) = self.store.color(id) else { return };
        self.name_edit = TextEdit::new(c.title());
        self.notes_edit = TextEdit::new(c.notes.clone());
        let capture_id = c.capture_id.clone();
        self.image(&capture_id);
        self.open = Some(id.to_string());
        self.show_source = false;
        self.source_close = true;
    }

    /// Saves the name and notes typed into the open card.
    pub fn commit_card(&mut self) {
        let Some(id) = self.open.clone() else { return };
        let name = self.name_edit.text.trim().to_string();
        let notes = self.notes_edit.text.clone();
        if let Some(c) = self.store.color_mut(&id) {
            let auto = format!("{} from {}", color::family(c.rgb).1, c.source.label);
            c.name = if name.is_empty() || name == auto { None } else { Some(name) };
            c.notes = notes;
        }
        self.store.save();
    }

    pub fn close_card(&mut self) {
        self.commit_card();
        self.open = None;
    }

    pub fn toggle_pin(&mut self, id: &str) {
        if let Some(c) = self.store.color_mut(id) {
            c.pinned = !c.pinned;
        }
        self.store.save();
        crate::tray::refresh(self);
    }

    pub fn delete(&mut self, id: &str) {
        if self.open.as_deref() == Some(id) {
            self.open = None;
        }
        self.selected.retain(|s| s != id);
        self.store.delete_color(id);
        crate::tray::refresh(self);
    }

    /// "Palette from Siam_lilacpoint.jpg" when the colors share a source.
    pub fn palette_name(&self, ids: &[String]) -> String {
        let labels: Vec<&str> =
            ids.iter().filter_map(|id| self.store.color(id)).map(|c| c.source.label.as_str()).collect();
        match labels.first() {
            Some(first) if labels.iter().all(|l| l == first) => format!("Palette from {first}"),
            _ => format!("{} colors", ids.len()),
        }
    }

    pub fn new_palette(&mut self, ids: Vec<String>, tx: &mut Tx) {
        if ids.is_empty() {
            return;
        }
        let name = self.palette_name(&ids);
        self.store.create_palette(name, ids);
        self.say("Saved as a palette", tx);
    }

    pub fn add_to_table(&mut self, ids: &[String]) {
        let start = self.store.data.table.items.len() as f32;
        for (i, id) in ids.iter().enumerate() {
            let n = start + i as f32;
            self.store.data.table.items.push(TableItem {
                color_id: id.clone(),
                x: 260.0 + (n % 6.0) * 96.0,
                y: 120.0 + (n / 6.0).floor() * 40.0 + (n % 2.0) * 18.0,
                size: 128.0,
            });
        }
        self.store.save();
    }

    pub fn image(&mut self, capture_id: &str) -> Option<Pixels> {
        if !self.images.contains_key(capture_id) {
            let loaded = self
                .store
                .capture(capture_id)
                .and_then(|c| crate::capture::load_jpeg(&self.store.captures_dir().join(&c.image)));
            self.images.insert(capture_id.to_string(), loaded);
        }
        self.images.get(capture_id).cloned().flatten()
    }

    /// Right-click menu shared by every chip.
    pub fn chip_menu(&mut self, id: String, at: PointerPress, tx: &mut Tx) {
        let Some(c) = self.store.color(&id) else { return };
        let hex = c.hex().to_uppercase();
        let menu = PopupMenu::new()
            .item(PopupItem::new("pin", if c.pinned { "Unpin" } else { "Pin" }))
            .item(PopupItem::new("hex", format!("Copy {hex}")))
            .item(PopupItem::new("rgb", format!("Copy rgb({})", c.rgb.map(|v| v.to_string()).join(", "))))
            .item(PopupItem::new("select", if self.selected.contains(&id) { "Deselect" } else { "Select" }))
            .separator()
            .item(PopupItem::new("delete", "Delete"));
        tx.popup_menu(menu, at, move |s: &mut Swatch, picked, tx| {
            let Some(c) = s.store.color(&id) else { return };
            let (hex, rgb) = (c.hex().to_uppercase(), format!("rgb({})", c.rgb.map(|v| v.to_string()).join(", ")));
            match picked {
                Some("pin") => s.toggle_pin(&id),
                Some("hex") => s.copy(hex, tx),
                Some("rgb") => s.copy(rgb, tx),
                Some("select") => s.toggle_select(&id),
                Some("delete") => s.delete(&id),
                _ => {}
            }
        });
    }

    pub fn toggle_select(&mut self, id: &str) {
        if let Some(i) = self.selected.iter().position(|s| s == id) {
            self.selected.remove(i);
        } else {
            self.selected.push(id.to_string());
        }
    }
}

// ---- Dates ----------------------------------------------------------------------------------

pub fn local(ms: i64) -> chrono::DateTime<Local> {
    Local.timestamp_millis_opt(ms).single().unwrap_or_else(Local::now)
}

pub fn day_label(ms: i64) -> String {
    let d = local(ms).date_naive();
    let today = Local::now().date_naive();
    if d == today {
        "Today".into()
    } else if Some(d) == today.pred_opt() {
        "Yesterday".into()
    } else if d.year() == today.year() {
        d.format("%B %-d").to_string()
    } else {
        d.format("%B %-d, %Y").to_string()
    }
}

pub fn short_day(ms: i64) -> String {
    let d = local(ms).date_naive();
    if d == Local::now().date_naive() { "today".into() } else { d.format("%B %-d").to_string() }
}

pub fn kept_at(ms: i64) -> String {
    local(ms).format("%B %-d, %-I:%M %p").to_string()
}

// ---- Chrome ---------------------------------------------------------------------------------

fn tab(view: View, label: &'static str, current: View) -> El {
    let on = view == current;
    col()
        .key(format!("tab-{label}"))
        .role("tab")
        .label(label)
        .px(9.0)
        .h(48.0)
        .justify_center()
        .items_center()
        .gap(3.0)
        .on_press(move |s: &mut Swatch, _: &mut Tx| {
            s.commit_card();
            s.open = None;
            s.view = view;
        })
        .child(text(label).font(BODY).color(if on { ink() } else { muted() }))
        .child(el().h(1.0).w(if on { 22.0 } else { 0.0 }).fill(ink()))
}

fn icon_btn(key: &str, label: &str, glyph: &str, f: impl Fn(&mut Swatch, &mut Tx) + 'static) -> El {
    row()
        .key(key.to_string())
        .role("button")
        .label(label)
        .help(label)
        .size(26.0, 26.0)
        .center()
        .radius(4.0)
        .hover(button())
        .on_press(f)
        .child(text(glyph.to_string()).font(rune::TextStyle::new(14.0, 300.0)).color(soft()))
}

fn top_bar(s: &Swatch) -> El {
    let last = s.store.recent().first().map(|c| color::ui(c.rgb)).unwrap_or(faint());
    let left = row()
        .grow(1.0)
        .items_center()
        .gap(8.0)
        .child(
            el().key("mark")
                .role("button")
                .label("Pick a color (Ctrl+Alt+C)")
                .help("Pick a color  ·  Ctrl+Alt+C")
                .size(14.0, 14.0)
                .radius(7.0)
                .fill(last)
                .motion(rune::tok::motion::SNAPPY)
                .hover_scale(1.2)
                .on_press(|s: &mut Swatch, _: &mut Tx| crate::picker::start(s)),
        )
        .child(text("Swatch").font(SMALL).color(muted()));
    let tabs = row()
        .key("tabs")
        .role("tablist")
        .child(tab(View::Days, "Days", s.view))
        .child(tab(View::Palettes, "Palettes", s.view))
        .child(tab(View::Spectrum, "Spectrum", s.view))
        .child(tab(View::Table, "Table", s.view));
    let mut right = row().grow(1.0).justify_end().items_center().gap(2.0);
    if s.search_open {
        right = right.child(
            el().key("search-field")
                .w(180.0)
                .h(24.0)
                .px(8.0)
                .radius(4.0)
                .fill(button())
                .center_y()
                .child(
                    text_input(&s.query, SMALL)
                        .key("search")
                        .label("Search colors")
                        .placeholder("Search names, sources, hex", muted())
                        .color(ink())
                        .w_full()
                        .on_edit(|s: &mut Swatch| &mut s.query),
                ),
        );
    }
    right = right
        .child(icon_btn("search-btn", "Search", "⌕", |s, tx| {
            s.search_open = !s.search_open;
            if s.search_open {
                tx.focus("search", false);
            } else {
                s.query = TextEdit::new("");
            }
        }))
        .child(icon_btn("zoom-out", "Smaller", "−", |s, _| s.zoom = s.zoom.saturating_sub(1)))
        .child(icon_btn("zoom-in", "Larger", "+", |s, _| s.zoom = (s.zoom + 1).min(2)));
    row()
        .key("top")
        .w_full()
        .h(48.0)
        .px(20.0)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], line())
        .child(left)
        .child(tabs)
        .child(right)
}

fn hue_row(s: &Swatch, right: El) -> El {
    let mut letters = row().key("hues").gap(14.0).items_center();
    for f in FAMILIES {
        let on = s.hue == Some(f);
        letters = letters.child(
            col()
                .key(format!("hue-{f}"))
                .role("button")
                .label(format!("Only {f}"))
                .gap(2.0)
                .items_center()
                .on_press(move |s: &mut Swatch, _: &mut Tx| {
                    if s.view == View::Spectrum {
                        spectrum::jump(s, f);
                    } else {
                        s.hue = if s.hue == Some(f) { None } else { Some(f) };
                    }
                })
                .child(text(f.to_string()).font(LETTER).color(if on { ink() } else { muted() }))
                .child(el().h(1.0).w(if on { 8.0 } else { 0.0 }).fill(ink())),
        );
    }
    row().key("subbar").w_full().h(40.0).px(20.0).items_center().justify_between().child(letters).child(right)
}

fn count(n: usize, what: &str) -> El {
    text(format!("{n} {what}{}", if n == 1 { "" } else { "s" })).font(TINY).color(muted())
}

fn toast(s: &Swatch) -> Option<El> {
    let (message, at) = s.toast.as_ref()?;
    if at.elapsed() > Duration::from_millis(1600) {
        return None;
    }
    Some(
        row().key("toast").w_full().justify_center().pin(Some(0.0), None, Some(0.0), Some(24.0)).child(
            row()
                .px(12.0)
                .py(7.0)
                .radius(5.0)
                .fill(dark())
                .child(text(message.clone()).font(SMALL).color(Color::srgb(0xffffff))),
        ),
    )
}

pub fn view(s: &Swatch, cx: &mut Cx<Swatch>) -> El {
    let right = match s.view {
        View::Days if !s.selected.is_empty() => days::selection_bar(s),
        View::Days => count(s.visible().len(), "color"),
        View::Palettes => count(s.store.data.palettes.len(), "palette"),
        View::Spectrum => count(spectrum::ordered(s).len(), "color"),
        View::Table => table::controls(s),
    };
    let body = match s.view {
        View::Days => days::view(s),
        View::Palettes => palettes::view(s),
        View::Spectrum => spectrum::view(s),
        View::Table => table::view(s),
    };
    let mut root = col()
        .key("root")
        .w_full()
        .h_full()
        .fill(bg())
        .child(top_bar(s))
        .child(hue_row(s, right))
        .child(col().key("body").w_full().grow(1.0).min_h(0.0).child(body));
    if s.open.is_some() {
        root = root.child(specimen::view(s, cx));
    }
    if let Some(t) = toast(s) {
        root = root.child(t);
    }
    root
}

pub fn poll(s: &mut Swatch, _: f64, _: &mut Tx) -> bool {
    if let Some((_, at)) = &s.toast
        && at.elapsed() > Duration::from_millis(1600)
    {
        s.toast = None;
        return true;
    }
    false
}

pub fn on_key(s: &mut Swatch, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if tx.text_focused() {
        return false;
    }
    match (&ev.key, s.view, s.open.is_some()) {
        (Key::Escape, _, true) => s.close_card(),
        (Key::Escape, View::Days, false) if !s.selected.is_empty() => s.selected.clear(),
        (Key::Left, _, true) => specimen::step(s, -1),
        (Key::Right, _, true) => specimen::step(s, 1),
        (Key::Left, View::Spectrum, false) => spectrum::step(s, -1),
        (Key::Right, View::Spectrum, false) => spectrum::step(s, 1),
        (Key::Text(t), _, false) if t == "+" || t == "=" => s.zoom = (s.zoom + 1).min(2),
        (Key::Text(t), _, false) if t == "-" => s.zoom = s.zoom.saturating_sub(1),
        _ => return false,
    }
    true
}

/// A vertical scroller that fills the body.
pub fn scroller(key: &str) -> El {
    col().key(key.to_string()).w_full().h_full().min_h(0.0).scroll(ScrollSpec { stick_bottom: false })
}

/// A flat chip of color with its two-line label, as in Days and Pinned.
pub fn chip(s: &Swatch, c: &Kept, w: f32, h: f32, labels: bool) -> El {
    let selected = s.selected.contains(&c.id);
    let hovered = s.hover.as_deref() == Some(&c.id);
    let ink = color::ink(c.rgb);
    let id = c.id.clone();
    let id_hover = c.id.clone();
    let id_menu = c.id.clone();
    let mut chip = el()
        .key(format!("chip/{}", c.id))
        .role("button")
        .label(c.title())
        .size(w, h)
        .fill(color::ui(c.rgb))
        .motion(rune::tok::motion::SNAPPY)
        .hover_scale(1.035)
        .on_hover_change(move |s: &mut Swatch, inside, _| {
            if inside {
                s.hover = Some(id_hover.clone());
            } else if s.hover.as_deref() == Some(&id_hover) {
                s.hover = None;
            }
        })
        .on_press(move |s: &mut Swatch, tx: &mut Tx| {
            let mods = tx.mods();
            if mods.shift || mods.ctrl || !s.selected.is_empty() && s.view == View::Days {
                s.toggle_select(&id);
            } else {
                s.open_color(&id);
            }
        })
        .on_secondary_press(move |s: &mut Swatch, at: PointerPress, tx: &mut Tx| s.chip_menu(id_menu.clone(), at, tx));
    if selected {
        chip = chip.border(1.5, Color::srgb(0xffffff));
    }
    if hovered && labels {
        chip = chip.child(text(format!("{:03}", c.number)).font(TINY).color(ink).absolute(7.0, 6.0));
    }
    if c.pinned || selected {
        chip = chip.child(el().size(5.0, 5.0).radius(2.5).fill(Color::srgb(0xffffff)).pin(None, Some(6.0), Some(6.0), None));
    }
    if labels {
        let lines = match &c.name {
            Some(name) => col().child(text(name.clone()).font(SMALL).color(ink).truncate()),
            None => col()
                .child(text(color::family(c.rgb).1).font(SMALL).color(ink).truncate())
                .child(text(format!("from {}", c.source.label)).font(SMALL).color(ink).truncate()),
        };
        chip = chip.child(lines.max_w(w - 14.0).pin(Some(7.0), None, None, Some(7.0)));
    }
    chip
}
