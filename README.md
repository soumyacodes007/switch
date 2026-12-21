# Swatch

A personal color tool for Windows. Press **Ctrl+Alt+C** anywhere, click a color, and Swatch keeps it with where you found it.

Built in Rust with [Rune](https://github.com/anomalyco/rune).

## Picking

- **Ctrl+Alt+C** freezes every screen and shows a loupe under the mouse.
- **Click** keeps the color and copies its hex.
- **Shift-click** keeps several without closing.
- **Alt-click** names the color before keeping it.
- **Esc** or right-click cancels.

Each color remembers the app and file or site it came from ("Yellow from Siam_lilacpoint.jpg") and a screenshot of the moment.

## The dashboard

- **Days**: everything you kept, grouped by day, with an R O Y G B I V hue filter. − and + change the chip size. Shift-click to select several, then take them to the table or make a palette.
- **Color card**: name it, see hex / rgb / oklch, how it reads, similar colors, others from the same place, its palettes, and a scratch pad. Switch to **Source** to see where you picked it.
- **Palettes**: pinned colors and your palettes. Rename, copy, or pin one to the desktop as a small always-on-top strip.
- **Spectrum**: a fan of cards sorted by hue. Arrow keys move through it.
- **Table**: a free canvas. Drag, resize, change the backdrop (white, mid gray, black, or all three), search for colors to add, and keep what's on it as a palette.

The tray icon is tinted with your last color and has quick copy for recent and pinned colors.

## Run

Needs Rust (the pinned toolchain in `rust-toolchain.toml` installs itself).

```powershell
cargo run --release
```

Data lives in `%APPDATA%\Swatch` (set `SWATCH_DIR` to use another folder).

## Develop

```powershell
cargo test
# Render a screen headlessly with sample data:
cargo run -- --scene days --snap snaps/days.png --settle --size 1180x780
```

Scenes: `days`, `selection`, `card`, `palettes`, `spectrum`, `table`, `empty`.
