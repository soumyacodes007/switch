//! The tray icon is a dot in the last color you kept; its menu holds recent and pinned colors.

use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};

use crate::color::{self, Rgb};
use crate::store::Kept;
use crate::ui::Swatch;

/// An antialiased dot with a soft gray edge, so it reads on light and dark taskbars.
pub fn icon(rgb: Option<Rgb>) -> TrayIcon {
    const SIZE: u32 = 32;
    let c = SIZE as f32 / 2.0;
    let r = SIZE as f32 * 0.42;
    let mut px = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            let outer = (r - d + 0.5).clamp(0.0, 1.0);
            if outer == 0.0 {
                continue;
            }
            let fill = (r - 2.0 - d + 0.5).clamp(0.0, 1.0);
            let [cr, cg, cb] = match rgb {
                Some(rgb) => rgb.map(|v| (v as f32 * fill + 128.0 * (1.0 - fill)) as u8),
                None => [140, 140, 140],
            };
            let a = match rgb {
                Some(_) => outer,
                None => outer * (1.0 - fill), // an empty ring until the first color
            };
            let i = ((y * SIZE + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&[cr, cg, cb, (a * 255.0) as u8]);
        }
    }
    TrayIcon::rgba(SIZE, SIZE, px)
}

fn color_item(c: &Kept) -> TrayItem {
    let hex = c.hex().to_uppercase();
    let label = match &c.name {
        Some(name) => format!("{hex}    {name}"),
        None => hex.clone(),
    };
    TrayItem::submenu(
        label,
        vec![
            TrayItem::action(format!("copy:{hex}"), format!("Copy {hex}")),
            TrayItem::action(format!("copy:rgb({})", c.rgb.map(|v| v.to_string()).join(", ")), format!("Copy rgb({})", color::rgb_text(c.rgb).replace(' ', ", "))),
            TrayItem::Separator,
            TrayItem::action(format!("card:{}", c.id), "Open its card"),
        ],
    )
}

fn menu(s: &Swatch) -> Vec<TrayItem> {
    let recent = s.store.recent();
    let mut items = vec![TrayItem::action("pick", "Pick a color    Ctrl+Alt+C"), TrayItem::Separator];
    if recent.is_empty() {
        items.push(TrayItem::action("none", "Nothing kept yet"));
    }
    items.extend(recent.iter().take(7).map(|c| color_item(c)));
    let pinned: Vec<&&Kept> = recent.iter().filter(|c| c.pinned).collect();
    if !pinned.is_empty() {
        items.push(TrayItem::Separator);
        items.push(TrayItem::submenu("Pinned", pinned.iter().take(30).map(|c| color_item(c)).collect::<Vec<_>>()));
    }
    items.extend([TrayItem::Separator, TrayItem::action("open", "Open Swatch"), TrayItem::action("quit", "Quit")]);
    items
}

pub fn create(s: &Swatch, app: AppHandle<Swatch>) -> Option<Tray> {
    let last = s.store.recent().first().map(|c| c.rgb);
    let spec = TraySpec::new("swatch", "Swatch", icon(last)).tooltip("Swatch").menu(menu(s)).menu_on_primary_click(true);
    let result = Tray::new(spec, move |event| match event {
        TrayEvent::Activate { .. } => app.open(),
        TrayEvent::Menu(id) => {
            if id == "pick" {
                app.update(|s, _| crate::picker::start(s));
            } else if id == "open" {
                app.open();
                app.focus();
            } else if id == "quit" {
                app.quit();
            } else if let Some(value) = id.strip_prefix("copy:") {
                let value = value.to_string();
                app.update(move |s, tx| s.copy(value, tx));
            } else if let Some(cid) = id.strip_prefix("card:") {
                let cid = cid.to_string();
                app.open();
                app.focus();
                app.update(move |s, _| {
                    s.view = crate::ui::View::Days;
                    s.open_color(&cid);
                });
            }
        }
        _ => {}
    });
    result.map_err(|err| eprintln!("swatch: no tray icon: {err}")).ok()
}

/// Recolors the dot and rebuilds the menu after a change.
pub fn refresh(s: &Swatch) {
    let Ok(guard) = s.tray.lock() else { return };
    let Some(tray) = guard.as_ref() else { return };
    let last = s.store.recent().first().map(|c| (c.rgb, c.hex().to_uppercase()));
    if let Err(err) = tray.set_icon(icon(last.as_ref().map(|l| l.0))) {
        eprintln!("swatch: tray icon: {err}");
    }
    tray.set_tooltip(match &last {
        Some((_, hex)) => format!("Swatch · last kept {hex}"),
        None => "Swatch".into(),
    });
    tray.set_menu(menu(s));
}
