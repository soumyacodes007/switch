//! Freezing the screen: which app was in front, a screenshot of every monitor,
//! and saving the one a color came from.

use std::path::PathBuf;
use std::sync::Arc;

use crate::store::Source;

/// One monitor, captured at its physical resolution.
pub struct Shot {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// Physical pixels per window point on this monitor.
    pub scale: f32,
    pub rgba: Arc<[u8]>,
    pub pixels: rune::Pixels,
}

impl Shot {
    pub fn rgb_at(&self, x: i64, y: i64) -> [u8; 3] {
        let x = x.clamp(0, self.width as i64 - 1) as usize;
        let y = y.clamp(0, self.height as i64 - 1) as usize;
        let i = (y * self.width as usize + x) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]]
    }
}

pub fn screens() -> Vec<Shot> {
    let monitors = match xcap::Monitor::all() {
        Ok(m) => m,
        Err(err) => {
            eprintln!("swatch: no monitors: {err}");
            return Vec::new();
        }
    };
    monitors
        .into_iter()
        .filter_map(|m| {
            let image = m.capture_image().map_err(|err| eprintln!("swatch: capture failed: {err}")).ok()?;
            let (width, height) = (image.width(), image.height());
            let rgba: Arc<[u8]> = image.into_raw().into();
            Some(Shot {
                x: m.x().ok()?,
                y: m.y().ok()?,
                width,
                height,
                scale: m.scale_factor().unwrap_or(1.0),
                pixels: rune::Pixels::from_shared(width, height, rgba.clone()),
                rgba,
            })
        })
        .collect()
}

/// Saves a smaller JPEG of the screen a color came from, off the UI thread.
pub fn save_jpeg(shot: &Shot, path: PathBuf) {
    let (w, h, rgba) = (shot.width, shot.height, shot.rgba.clone());
    std::thread::spawn(move || {
        let step = w.div_ceil(1600).max(1);
        let (ow, oh) = (w / step, h / step);
        let mut rgb = Vec::with_capacity((ow * oh * 3) as usize);
        for oy in 0..oh {
            for ox in 0..ow {
                // Average each step×step block so text and edges stay readable.
                let mut sum = [0u32; 3];
                for dy in 0..step {
                    for dx in 0..step {
                        let i = (((oy * step + dy) * w + ox * step + dx) * 4) as usize;
                        for c in 0..3 {
                            sum[c] += rgba[i + c] as u32;
                        }
                    }
                }
                let n = step * step;
                rgb.extend(sum.map(|s| (s / n) as u8));
            }
        }
        let result = std::fs::File::create(&path).map_err(|e| e.to_string()).and_then(|file| {
            let mut out = std::io::BufWriter::new(file);
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 86)
                .encode(&rgb, ow, oh, image::ExtendedColorType::Rgb8)
                .map_err(|e| e.to_string())
        });
        if let Err(err) = result {
            eprintln!("swatch: could not save {}: {err}", path.display());
        }
    });
}

pub fn load_jpeg(path: &std::path::Path) -> Option<rune::Pixels> {
    let bytes = std::fs::read(path).ok()?;
    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg).ok()?.to_rgba8();
    let (w, h) = (image.width(), image.height());
    Some(rune::Pixels::from_rgba(w, h, image.into_raw()))
}

// ---- Which window was in front -------------------------------------------------------------

const BROWSERS: [&str; 8] = ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "zen"];
const FILE_TYPES: [&str; 20] = [
    "jpg", "jpeg", "png", "gif", "webp", "avif", "heic", "tif", "tiff", "bmp", "svg", "pdf", "psd", "ai", "fig", "sketch",
    "mp4", "mov", "indd", "afdesign",
];

fn friendly_app(process: &str) -> String {
    let known = [
        ("chrome", "Google Chrome"),
        ("msedge", "Microsoft Edge"),
        ("firefox", "Firefox"),
        ("brave", "Brave"),
        ("figma", "Figma"),
        ("photos", "Photos"),
        ("microsoft.photos", "Photos"),
        ("photoshop", "Photoshop"),
        ("illustrator", "Illustrator"),
        ("acrobat", "Acrobat"),
        ("explorer", "File Explorer"),
        ("code", "VS Code"),
        ("slack", "Slack"),
        ("discord", "Discord"),
        ("spotify", "Spotify"),
        ("mspaint", "Paint"),
        ("winword", "Word"),
        ("excel", "Excel"),
        ("powerpnt", "PowerPoint"),
        ("acrord32", "Acrobat"),
        ("notepad", "Notepad"),
    ];
    let lower = process.to_lowercase();
    known
        .iter()
        .find(|(p, _)| *p == lower)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| {
            let mut c = process.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_else(|| "Screen".into())
        })
}

/// "Siam_lilacpoint.jpg", "Wikimedia Commons", or the app's name.
pub fn label(process: &str, title: &str) -> String {
    let title: String = title.chars().filter(|c| !matches!(c, '\u{200e}' | '\u{200f}')).collect();
    for word in title.split(|c: char| c == '|' || c == '—' || c == '–' || c == '\\' || c == '/' || c == '"') {
        let word = word.trim();
        for part in word.split(" - ") {
            let part = part.trim();
            if let Some((stem, ext)) = part.rsplit_once('.')
                && !stem.is_empty()
                && FILE_TYPES.contains(&ext.to_lowercase().as_str())
            {
                return part.to_string();
            }
        }
    }
    let app = friendly_app(process);
    if BROWSERS.contains(&process.to_lowercase().as_str()) && !title.is_empty() {
        let mut parts: Vec<&str> = title.split(" - ").collect();
        // Drop "Google Chrome", "Personal", "and 3 more pages".
        while parts.len() > 1 {
            let last = parts[parts.len() - 1].trim();
            let lower = last.to_lowercase();
            if lower.contains("chrome") || lower.contains("edge") || lower.contains("firefox") || lower.contains("brave")
                || lower == "personal" || lower == "work" || lower.starts_with("profile")
            {
                parts.pop();
            } else {
                break;
            }
        }
        let site = parts.last().map(|s| s.split(" | ").last().unwrap_or(s).trim()).unwrap_or("");
        if !site.is_empty() {
            let mut s: String = site.chars().take(40).collect();
            if site.chars().count() > 40 {
                s.push('…');
            }
            return s;
        }
    }
    // "swatch-test-colors - Paint": the document before the app's own name.
    if let Some((doc, last)) = title.rsplit_once(" - ")
        && last.trim().eq_ignore_ascii_case(&app)
        && !doc.trim().is_empty()
    {
        return doc.trim().chars().take(40).collect();
    }
    app
}

#[cfg(windows)]
pub fn foreground() -> Source {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId};

    // SAFETY: plain Win32 queries on the foreground window; buffers outlive the calls and the
    // process handle is closed before returning.
    let (title, process) = unsafe {
        let hwnd = GetForegroundWindow();
        let mut buf = [0u16; 512];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        let title = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let mut process = String::new();
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if !handle.is_null() {
            let mut path = [0u16; 1024];
            let mut len = path.len() as u32;
            if QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut len) != 0 {
                let full = String::from_utf16_lossy(&path[..len as usize]);
                process = std::path::Path::new(&full)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
            }
            CloseHandle(handle);
        }
        (title, process)
    };
    Source { app: friendly_app(&process), label: label(&process, &title), title }
}

#[cfg(not(windows))]
pub fn foreground() -> Source {
    Source { app: "Screen".into(), title: String::new(), label: "Screen".into() }
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn labels_name_the_file_or_site() {
        assert_eq!(label("Photos", "Siam_lilacpoint.jpg \u{200e}- Photos"), "Siam_lilacpoint.jpg");
        assert_eq!(label("chrome", "Siam lilacpoint - Wikimedia Commons - Google Chrome"), "Wikimedia Commons");
        assert_eq!(label("mspaint", "swatch-test-colors - Paint"), "swatch-test-colors");
        assert_eq!(label("msedge", "(3) Some video - YouTube - Personal - Microsoft\u{200b} Edge"), "YouTube");
        assert_eq!(label("figma", "Brand board"), "Figma");
    }
}

/// Where the mouse is now, in physical screen pixels.
#[cfg(windows)]
pub fn mouse() -> Option<(i32, i32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut p = POINT { x: 0, y: 0 };
    // SAFETY: GetCursorPos writes one POINT we own.
    (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
}

#[cfg(not(windows))]
pub fn mouse() -> Option<(i32, i32)> {
    None
}
