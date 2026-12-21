# Fidelity notes

This app recreates the interface of `../zeedle-nsh` (NSH) with CPUI. The NSH
source, `theme.json`, `DESIGN.md` and `docs/screenshots/` are the reference for
behavior and appearance; CPUI's own source and examples are the reference for
how each API is written.

## What is ported from NSH

| Area | Where | Notes |
| --- | --- | --- |
| Every color token | `src/theme.rs` (`Palette`) | Values copied exactly from `theme.json`; CPUI's `Theme` is filled from them. |
| Layout sizes | `src/theme.rs` constants and each page | Tailwind units × 4, as in the TSX. |
| Config file | `src/config.rs` | Same TOML schema, enum spellings, `ZEEDLE_CONFIG_PATH` and `~/.config/zeedle/config.toml`. |
| Log file | `src/logger.rs` | `~/.zeedle.log`, same entry format, 10 MiB rotation. |
| Audio engine | `src/audio.rs` | rodio backend, command channel, worker thread, volume/seek/load/toggle. |
| Spectrum | `src/spectrum.rs` | Same FFT size (256) and 48 bars (24 per channel). |
| Library | `src/library.rs` | lofty scanning, tags, cover and lyric extraction, tag editing. |
| Icons | `src/components/icons.rs`, `src/assets/icons/` | The exact Lucide SVGs from `../zeedle-nsh/ui/icons`, copied unchanged and stroked through CPUI's vector painter. |
| Strings | `src/i18n.rs` | All 72 keys of `locales/app.yml` in the six languages. |
| Cover art | `src/assets/cover.png` | The reference cover, unchanged. |
| System tray | `src/tray.rs` | `tray-icon` + `muda` icon and menu (Show window, Rescan songs, separator, Exit), with the same labels as `../zeedle-nsh/ui/tray.ts`. Left click shows the window. |

The `base64`, `JsObject`, `PropEnum`, `Signal`, `ModuleCx` and `#[module]` glue is
gone: CPUI has no JS bridge. Types are plain Rust structs in `src/types.rs`.

## Color mapping

CPUI's `Theme` only names a subset of the tokens. `Palette` holds all of them,
and `cpui_theme` fills the CPUI fields the built-in widgets read:

| CPUI | NSH token |
| --- | --- |
| `background` | `page` |
| `foreground` | `foreground` |
| `surface` | `panel` |
| `muted` | `hover` (CPUI uses it for hover washes; `theme.json`'s `muted` equals `panel`) |
| `muted_foreground` | `text-secondary` |
| `border` | `border` |
| `border_strong` | `input-border` |
| `accent` | `primary` |
| `accent_hover` | `hover` |
| `accent_active` | `pressed` |
| `accent_foreground` | `primary-foreground` |
| `secondary` | `secondary` |
| `secondary_foreground` | `foreground` |
| `danger` | `danger` |
| `danger_foreground` | `destructive-foreground` |
| `ring` | `ring` |
| `shadow` | `shadow` |
| `selection` | `accent-soft` |
| `tooltip` / `tooltip_foreground` | `popover` / `popover-foreground` |
| `scrim` | transparent: the reference dialogs have no dimming backdrop |

Tokens with no CPUI field (`song-hover`, `track`, `track-thumb-border`,
`divider`, `button`, `checkbox-border`, `danger-surface`, `danger-text`,
`text-tertiary`, `raised`, `pressed`, …) are read from `Palette` by the app's own
components; no widget hard-codes a color.

## Motion

`DESIGN.md` is followed: the sidebar is the only layout animation (200 ms
ease-out, labels fading over 120 ms), control colors transition over 120 ms,
and everything else (song change, lyrics, cover, page content, seek) updates at
once. `MotionEffects` turns the motion off when the theme asks for reduced
motion; the CPUI motion duration is 0.12 s by default, as in the reference.
The sidebar animates a 0–1 progress value and maps it to pixels: CPUI times a
change across the whole 0–1 range, so animating the 146 px width directly took
29 s instead of 200 ms.

## Build backend

`.cargo/config.toml` keeps the pinned nightly and the parallel rustc frontend
flags, but no longer selects Cranelift: decoding audio at runtime reaches
`llvm.x86.avx2.pmul.hr.sw`, which Cranelift does not implement
(rust-lang/rustc_codegen_cranelift#171), and the process aborts. The default
LLVM backend builds and runs the same code. `rust-toolchain.toml` is unchanged.

## Known differences

| Difference | Reason |
| --- | --- |
| The window title and title-bar text read "Zeedle CPUI". | This is the CPUI recreation, not the NSH build. The layout and type are unchanged. |
| The main window opens hidden and is shown once the first library scan finishes. | The scan runs on a worker thread; the window waits for it instead of appearing empty. |
| The config is written only when the window closes (or the tray's Exit is chosen), not 250 ms after each change. | Fewer disk writes; playback position and settings are still current at close. |
| On Linux the tray uses the pure-Rust `ksni` StatusNotifierItem backend instead of GTK/AppIndicator. | No GTK system libraries are needed; menu behavior is the same, and the desktop's tray host delivers icon clicks. |
| The player cover is nudged 6 px right, so it starts at or just right of the seek track. | In the reference the 40 px cover, centered in a 7% column, hangs a few pixels past the track's 10 px inset. |
| The volume slider is 30 px tall and vertically centered, and its thumb stays inside the track at both ends. | Keeps it clear of the panel edges; the reference's 40 px slider lets the thumb clip at volume 0 and 1. |
| The seek bar commits on release; a plain press only previews. | CPUI's canvas gives press, drag and release; the reference seeks immediately on press and on drag end. |
| The volume slider applies the new volume while dragging. | The reference previews and applies on release. Both use the same vertical slider geometry. |
| Long press is not app-authored; on touch screens CPUI turns a long press into a secondary click, which opens the row's context menu. | CPUI has no long-press callback. |
| Library scanning runs on a worker thread and the UI polls it; lyric, cover and tag reads run synchronously when a song changes. | CPUI is immediate mode with no async runtime. The scan keeps the window responsive; tag reads are short. |
| A double click on a song row plays it, but the double-click count is supplied by the window layer. Offscreen tests can only check single clicks. | CPUI's offscreen `Input` has no click count. |
| The metadata editor's content is ~4 px taller than the reference at 500 px height, so its bottom padding is 12 px instead of 16. | Font metrics differ slightly; the panel keeps the reference's 450 px height. |
| The Settings Browse button carries a 1 px `input-border` edge the reference does not have. | Deliberate, requested deviation: the `button` token sits within a couple of shades of the `panel` card in both themes, so the edge sets the button apart without changing its fill. |
| Menu items have no icons. | CPUI menus show built-in icons only and the reference context menu has none. |
| `repeat-2` is used for recursive mode, `repeat` for in-order and primary-colored for both. | Same as the reference. |
| The spectrum is analysed at most every 80 ms, once per player-panel redraw, instead of for every 256-sample window. | The bars cannot be seen faster than the panel redraws; nsh ran an FFT per window (about 172 a second at 44.1 kHz) and most of them were never displayed. The FFT size, window function and 48 bars are unchanged. |
| The audio output device and the spectrum worker open on the first play, not at startup. The first track is still decoded at load, so its duration and a paused seek behave the same. | An idle-paused app then holds no WASAPI stream, device enumeration or FFT thread. First play pays the one-time device open (tens of ms, with no layout or interaction change); rodio recording and the MP4/AAC demuxer are also dropped because the library scan only surfaces MP3/FLAC/WAV/OGG files. |
| Cover art is capped at a 512 px longest edge when decoded, area-averaged with CPUI's own scaler. | Covers are displayed at most ~190 logical px; a full-resolution embedded image (several MB decoded) otherwise stayed resident all session. The bundled 420 px cover is below the cap and untouched. |
| Gallery order and search results are cached as index lists, and cover bytes go straight from the tag to CPUI's decoders. | The same order and scores, computed once per library/sort/query change instead of cloning every song each frame; embedded JPEG/PNG/WebP covers render identically without a decode-to-PNG-to-decode round trip through the `image` crate (now a test-only PNG writer). |

## Alignment check

The reference screenshots are 1078×611 for a 900×510 window. Resizing
`docs/screenshots/gallery.png` to 900×510 and comparing with the offscreen
render at the same size gives:

| Element | Reference | This app |
| --- | --- | --- |
| Title column (header / row) | x 166 / 167 | x 167 / 167 |
| Artist column (header / row) | x 449 / 449 | x 449 / 449 |
| Duration column (header / row) | x 733 / 732 | x 732 / 731 |
| Header text top | y 49 | y 49 |
| First row text top | y 78 | y 79 |
| Time label box | x 666–750, y 469–480 | x 667–752, y 470–482 |

The remaining differences are one to two pixels, from glyph rasterization.

## Verification

`cargo test` covers config round trips (including an existing NSH config),
i18n, logger formatting and rotation, spectrum window pacing, library parsing,
playlist selection, icon parsing, and offscreen renders of every page in both
themes at 900×510 and 850×500, plus sidebar states, empty/error states,
dialogs, and pointer/keyboard interactions (sidebar navigation, sidebar
collapse, theme toggle, seek drag, typing in search, shortcut suppression
while editing). A timing test checks that the sidebar slide settles within its
200 ms instead of the 29 s a raw pixel animation would take.

Screenshots are written to `target/screenshots/` by the render tests and are
never committed. `cargo run` is left to the user: it opens a window.

The tray icon and the delayed window show need a running event loop and
`AppControl`, which an offscreen target has not; they are compile-checked here
and exercised when the user runs the app.
