//! Everything Swatch keeps: one JSON file plus a folder of source screenshots,
//! in %APPDATA%\Swatch.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::color::{self, Rgb};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Source {
    /// The app, e.g. "Google Chrome".
    pub app: String,
    /// The window title when the color was kept.
    pub title: String,
    /// Short form shown on chips: a file name, a site, or the app.
    pub label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Capture {
    pub id: String,
    /// File name inside the captures folder.
    pub image: String,
    pub created_at: i64,
    pub source: Source,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kept {
    pub id: String,
    pub number: u32,
    pub rgb: Rgb,
    pub name: Option<String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub pinned: bool,
    pub created_at: i64,
    pub capture_id: String,
    /// Where on the screenshot it was picked, 0–1 on each axis.
    pub point: [f32; 2],
    pub source: Source,
}

impl Kept {
    pub fn hex(&self) -> String {
        color::hex(self.rgb)
    }

    /// The name you gave it, or "Yellow from Safari".
    pub fn title(&self) -> String {
        self.name.clone().unwrap_or_else(|| format!("{} from {}", color::family(self.rgb).1, self.source.label))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Palette {
    pub id: String,
    pub name: String,
    pub color_ids: Vec<String>,
    pub created_at: i64,
    #[serde(default)]
    pub on_desktop: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Backdrop {
    #[default]
    White,
    Gray,
    Black,
    All,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TableItem {
    pub color_id: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Table {
    pub backdrop: Backdrop,
    pub show_names: bool,
    pub items: Vec<TableItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Data {
    pub next_number: u32,
    pub colors: Vec<Kept>,
    pub captures: Vec<Capture>,
    pub palettes: Vec<Palette>,
    pub table: Table,
}

impl Default for Data {
    fn default() -> Self {
        Data { next_number: 1, colors: Vec::new(), captures: Vec::new(), palettes: Vec::new(), table: Table::default() }
    }
}

pub struct Store {
    pub dir: PathBuf,
    pub data: Data,
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn new_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    format!("{nanos:x}{:x}", COUNTER.fetch_add(1, Ordering::Relaxed))
}

impl Store {
    pub fn default_dir() -> PathBuf {
        let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        base.join("Swatch")
    }

    pub fn open(dir: PathBuf) -> Store {
        let _ = std::fs::create_dir_all(dir.join("captures"));
        let file = dir.join("swatch.json");
        let data = match std::fs::read_to_string(&file) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|err| {
                // Keep the unreadable file aside rather than overwrite it.
                eprintln!("swatch: could not read {}: {err}", file.display());
                let _ = std::fs::rename(&file, dir.join(format!("swatch.unreadable-{}.json", now_ms())));
                Data::default()
            }),
            Err(_) => Data::default(),
        };
        Store { dir, data }
    }

    pub fn captures_dir(&self) -> PathBuf {
        self.dir.join("captures")
    }

    pub fn save(&self) {
        let file = self.dir.join("swatch.json");
        let tmp = self.dir.join("swatch.json.tmp");
        match serde_json::to_vec(&self.data) {
            Ok(bytes) => {
                if std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, &file)).is_err() {
                    eprintln!("swatch: could not save {}", file.display());
                }
            }
            Err(err) => eprintln!("swatch: could not encode data: {err}"),
        }
    }

    pub fn color(&self, id: &str) -> Option<&Kept> {
        self.data.colors.iter().find(|c| c.id == id)
    }

    pub fn color_mut(&mut self, id: &str) -> Option<&mut Kept> {
        self.data.colors.iter_mut().find(|c| c.id == id)
    }

    pub fn capture(&self, id: &str) -> Option<&Capture> {
        self.data.captures.iter().find(|c| c.id == id)
    }

    pub fn add_capture(&mut self, capture: Capture) {
        self.data.captures.push(capture);
        self.save();
    }

    pub fn add_color(&mut self, rgb: Rgb, name: Option<String>, capture_id: String, point: [f32; 2], source: Source) -> String {
        let id = new_id();
        let number = self.data.next_number;
        self.data.next_number += 1;
        self.data.colors.push(Kept {
            id: id.clone(),
            number,
            rgb,
            name: name.filter(|n| !n.trim().is_empty()),
            notes: String::new(),
            pinned: false,
            created_at: now_ms(),
            capture_id,
            point,
            source,
        });
        self.save();
        id
    }

    pub fn delete_color(&mut self, id: &str) {
        let Some(pos) = self.data.colors.iter().position(|c| c.id == id) else { return };
        let gone = self.data.colors.remove(pos);
        for p in &mut self.data.palettes {
            p.color_ids.retain(|c| c != id);
        }
        self.data.palettes.retain(|p| !p.color_ids.is_empty());
        self.data.table.items.retain(|i| i.color_id != id);
        // Drop the screenshot once no color points at it.
        if !self.data.colors.iter().any(|c| c.capture_id == gone.capture_id) {
            if let Some(cap) = self.data.captures.iter().position(|c| c.id == gone.capture_id) {
                let cap = self.data.captures.remove(cap);
                let _ = std::fs::remove_file(self.captures_dir().join(cap.image));
            }
        }
        self.save();
    }

    pub fn create_palette(&mut self, name: String, color_ids: Vec<String>) -> String {
        let id = new_id();
        self.data.palettes.insert(0, Palette { id: id.clone(), name, color_ids, created_at: now_ms(), on_desktop: false });
        self.save();
        id
    }

    pub fn palette_mut(&mut self, id: &str) -> Option<&mut Palette> {
        self.data.palettes.iter_mut().find(|p| p.id == id)
    }

    /// Newest first.
    pub fn recent(&self) -> Vec<&Kept> {
        let mut list: Vec<&Kept> = self.data.colors.iter().collect();
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list
    }
}
