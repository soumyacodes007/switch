//! Swatch: press Ctrl+Alt+C anywhere, click a color, and keep it with where you found it.

#![windows_subsystem = "windows"]

mod capture;
mod color;
mod demo;
mod desk;
mod picker;
mod store;
mod tray;
mod ui;

use std::path::PathBuf;

use rune::{App, AppSpec};

use store::Store;
use ui::Swatch;

const HOTKEY: &str = "ctrl+alt+c";

fn data_dir() -> PathBuf {
    std::env::var_os("SWATCH_DIR").map(PathBuf::from).unwrap_or_else(Store::default_dir)
}

/// Rune's headless flags render to files instead of opening windows.
fn headless() -> bool {
    std::env::args().any(|a| {
        matches!(a.as_str(), "--snap" | "--tree" | "--script" | "--list-scenes" | "--list-windows" | "--trace" | "--strip" | "--video")
    })
}

fn main() {
    let spec = AppSpec::<Swatch> {
        poll: Some(ui::poll),
        on_key: Some(ui::on_key),
        min_size: Some((780.0, 620.0)),
        scenes: &[
            ("days", demo::days),
            ("selection", demo::selection),
            ("card", demo::card),
            ("palettes", demo::palettes),
            ("spectrum", demo::spectrum),
            ("table", demo::table),
            ("empty", demo::empty),
        ],
        ..AppSpec::new("Swatch", (1160.0, 720.0), || Swatch::new(Store::open(data_dir())), ui::view)
    };
    let app = App::new(spec).centered().keep_running().global_shortcut(HOTKEY, |s, _| picker::start(s));
    let handle = app.handle();
    let me = handle.clone();
    let app = app.init(move || {
        let mut s = Swatch::new(Store::open(data_dir()));
        s.me = Some(me);
        s
    });
    if !headless() {
        // Runs on the UI thread once the loop starts.
        let tray_handle = handle.clone();
        handle.update(move |s, _| {
            let tray = tray::create(s, tray_handle);
            if let Ok(mut slot) = s.tray.lock() {
                *slot = tray;
            }
            desk::sync(s);
        });
    }
    app.run();
}
