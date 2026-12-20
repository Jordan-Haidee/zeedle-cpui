# AGENTS.md

## Role and Mission

You are a **Rust CPUI expert**. This repository recreates the UI/UX of the sibling reference
project `../zeedle-nsh` with [CPUI](https://github.com/DEEIX-AI/cpui) ([cpui.io](https://cpui.io/)):

- component design (layout, sizes, spacing, hierarchy, states),
- theme design (light/dark, typography, radii, control heights),
- color scheme (every token in `theme.json`),
- pointer interaction (hover, press, double click, context menu, long press, wheel, drag, hit slop),
- keyboard interaction (shortcuts, focus, suppression while editing text),
- authored motion (durations, easing, reduced-motion behavior).

**Fidelity comes first.** Match every detail you can. When a detail cannot be matched, choose the
closest CPUI equivalent and record the difference and its reason in the handoff. Do not redesign
from memory: read the nsh source and screenshots first.

## Reference Sources

Priority order:

1. `../zeedle-nsh` code, `theme.json`, `DESIGN.md`, and `docs/screenshots/`: source of truth for UX.
2. CPUI documentation and crate source: source of truth for API usage.
3. If they conflict: nsh wins for interaction/visual behavior, CPUI wins for how the API is written.
   Never add an nsh dependency or copy nsh component APIs just to look similar.

CPUI documentation:

- Local API docs: `cargo doc -p cpui --no-deps --open`
- Online docs: <https://cpui.io/>; repository docs: <https://github.com/DEEIX-AI/cpui/tree/dev/docs>
- Crate source and examples: `$CARGO_HOME/registry/src/*/cpui-<version>/` (`examples/gallery.rs`,
  `catalog.rs`, `theme.rs`, `canvas.rs`, `list.rs`, ...)

Reference project (read-only, **never modify**):

| Path | Contents |
| --- | --- |
| `App.tsx` | application entry |
| `ui/AppView.tsx` | shell: title bar, sidebar, five pages, player panel, dialogs |
| `ui/components/` | `PlayerControls.tsx`, `ProgressSlider.tsx`, `Text.tsx` |
| `ui/icons.tsx`, `ui/icons/*.svg` | Lucide icon map and SVG assets |
| `ui/translations.ts` | English/Chinese strings |
| `theme.json` | every color token, light and dark |
| `DESIGN.md` | motion inventory and keyboard decisions |
| `nsh.json` | window: 900×510 default, 850×500 minimum, centered |
| `docs/screenshots/` | visual baseline |
| `src/*.rs` | native audio, library, spectrum behavior (behavior reference only) |

## Hard Rules

- **Offscreen rendering only.** The user is working in the foreground; never open an on-screen
  window, never bring the app to the front, and never capture the shared desktop. CPUI supports
  in-memory frames through `cpui::Offscreen` + `cpui::Context::frame`; use them for every
  screenshot and UI check. See [Visual Verification](#visual-verification).
- Do not modify `../zeedle-nsh` or `../zeedle-gpui`.
- Do not add `nsh`, `nsh-core`, `gpui`, or `gpui-kit` as dependencies.
- **Reuse the nsh backend modules** (audio, spectrum, logging, config, library) by porting their
  Rust code instead of rewriting them from scratch; keep their file formats and behavior
  compatible. See [Backend Reuse](#backend-reuse-audio-logging-config).
- Do not commit generated screenshots or `target/` output.
- Never use foolish, stupied and ‌extremely time-consuming commands, e.g., `find / -maxdepth 6`.

## Project Structure

The repository currently contains only `src/main.rs`. Organize new code like this (adjust only if
there is a clear reason, and keep module boundaries explicit):

```
src/
  main.rs          # cpui::run(Options, App)
  app.rs           # application state + impl cpui::App for App
  theme.rs         # theme.json -> cpui::Theme mapping + app-specific tokens
  i18n.rs          # English/Chinese strings
  components/      # reusable controls (title bar, sidebar item, transport, seek bar, ...)
  pages/           # gallery / search / lyrics / settings / about
  audio.rs         # ported from ../zeedle-nsh/src/audio.rs
  spectrum.rs      # ported from ../zeedle-nsh/src/spectrum.rs
  library.rs       # ported from ../zeedle-nsh/src/library.rs
  config.rs        # ported from ../zeedle-nsh/src/config.rs
  logger.rs        # ported from ../zeedle-nsh/src/logger.rs
  assets/          # icons, cover art
```

`Cargo.toml` uses `cpui = "0.4.1"` and edition 2024. Application state lives in fields of the `App`
struct; the interface is rebuilt every frame (immediate mode). Do not mechanically translate TSX
structure into Rust.

## Backend Reuse: Audio, Logging, Config

Port the nsh Rust modules with minimal adaptation rather than reimplementing them. The goal is
behavioral and file-format compatibility with `../zeedle-nsh`, so an existing nsh installation keeps
its settings, log, and playback semantics.

| Module | Reuse | Adapt |
| --- | --- | --- |
| `src/logger.rs` | Almost verbatim (`env_logger`, `home`, `log`). Keep the `~/.zeedle.log` path, 10 MiB rotation, and entry format. | Nothing nsh-specific. |
| `src/audio.rs` | Keep the rodio backend, its command channel, worker thread, `PlaybackState` fields, and volume/seek/load/toggle behavior. | Replace nsh `Signal`/`ModuleCx` publication with CPUI app state that the UI reads each frame. |
| `src/spectrum.rs` | Keep the `TapSource`, FFT size, and 48 bins (24 per channel). | Nothing nsh-specific. |
| `src/config.rs` | Keep the `Config` struct, serde defaults, enum spellings, TOML load/save, `ZEEDLE_CONFIG_PATH`, and `~/.config/zeedle/config.toml`. | Remove `nsh_core`, `PropEnum`, `JsObject`, and the TSX `AppSettings` bridge; keep the same field names and defaults. |
| `src/library.rs` | Keep lofty scanning, tag reading/editing, cover and lyric extraction. | Move `SongInfo`, `LyricItem`, `EditorMetadata` into local Rust types without nsh module attributes. |

Rules:

- Do not bring in `nsh-core`, `#[module]`, `#[native_module]`, `Signal`, `ModuleCx`, or the TSX
  bridge. Port the logic, not the framework glue.
- Keep the config TOML schema, file path, log path/format, and spectrum bin count unchanged. If a
  field must change, deserialize the old name with `#[serde(alias = ...)]` and keep backward
  compatibility.
- Keep dependency versions aligned with nsh where possible: `rodio 0.22.2`, `rustfft 6.2`,
  `lofty 0.24`, `serde 1`, `toml 0.9.5`, `home 0.5.11`, `chrono 0.4.42`, `env_logger 0.11.8`,
  `log 0.4.28`, `base64 0.22`, `open 5.4.0`, `rfd 0.15`. If CPUI forces a different version,
  document the deviation and check that playback and config compatibility still hold.
- Port nsh's tests for these modules (config round-trip, invalid TOML fallback, log rotation,
  spectrum math) and add a test that an existing nsh `config.toml` loads unchanged.

## Toolchain and Build Configuration

`rust-toolchain.toml` and `.cargo/config.toml` are aligned with `../zeedle-gpui` to shorten compile
time and keep `target/` small:

- Pinned nightly `nightly-2026-12-08`, minimal profile, with
  `rustc-codegen-cranelift-preview`.
- Eight rustc frontend jobs: `rustflags = ["-Zunstable-options", "--jobs-frontend=8"]`.
- Development profile uses the Cranelift backend, `debug = "line-tables-only"`,
  `incremental = false`, and `debug = false` for dependencies.
- `[unstable] codegen-backend = true` is required for the per-profile backend setting.

This configuration has been verified on Windows with CPUI 0.4.1 (`cargo check` and `cargo build`
succeed). Do not change the pinned nightly without checking Cranelift component compatibility. If a
future CPUI version fails under Cranelift, remove `codegen-backend = "cranelift"` and document why;
never fall back to an on-screen run for verification.

Commands:

- `cargo check` / `cargo build`: compile checks.
- `cargo test`: unit and offscreen rendering tests.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`: required before handoff
  (`cargo fmt` applies formatting).
- `cargo doc -p cpui --no-deps`: build local CPUI docs.
- `cargo run` exists for the user, but **agents must not run it** during this task because it opens a
  window.

## CPUI Conventions

- Entry point: `impl cpui::App for App { fn ui(&mut self, ui: &mut Ui<'_>) { ... } }`, launched with
  `cpui::run(options, App::default())`.
- Chain styles: `Style::row().p(12).gap(8).bg(color).rounded(8)`; widgets continue the chain, e.g.
  `ui.button("Play").primary()`.
- Key list items with `ui.key(...)` or a stable-key list API so scrolling and reuse stay correct.
- Animate with stable keys: `ui.animate(key, target)`,
  `ui.animate_with(key, target, Motion::new(0.2).ease_out())`, `ui.spring(key, target)`.
- Respect reduced motion: check `ui.theme().motion_enabled(MotionEffect::...)` or
  `MotionEffects`; when disabled, jump to the final value.
- Themes are passed as `Options.themes = (light, dark)` and changed at runtime with
  `ui.set_appearance(...)` / `ui.set_theme(...)`. Read colors from `ui.theme()`; never scatter
  hard-coded colors through widgets.
- Fonts: set "Microsoft YaHei UI" through `Options.fonts` (`FontSet`), falling back to the platform's
  font when it is missing.
- Window: use `Options` fields (`size`, `min_size`, `centered`, `integrated_title_bar`,
  `decorations`, ...) to match the nsh window behavior.

## Theme and Colors

`../zeedle-nsh/theme.json` is the only source of truth for colors. Copy values exactly; do not
approximate or "improve" them. Mapping from `cpui::Theme` to nsh tokens:

| cpui::Theme | nsh token |
| --- | --- |
| `background` | `page` |
| `foreground` | `foreground` |
| `surface` | `panel` |
| `muted` | `muted` |
| `muted_foreground` | `text-secondary` |
| `border` | `border` |
| `border_strong` | `input-border` |
| `accent` | `primary` |
| `accent_hover` | `hover` (handle primary-specific hover cases separately) |
| `accent_active` | `pressed` |
| `accent_foreground` | `primary-foreground` |
| `secondary` | `secondary` |
| `secondary_foreground` | `secondary-foreground` |
| `danger` | `danger` |
| `danger_foreground` | `destructive-foreground` |
| `ring` | `ring` |
| `shadow` | `shadow` |
| `selection` | `accent-soft` |

Tokens CPUI does not expose (`song-hover`, `track`, `track-thumb-border`, `divider`, `button`,
`checkbox-border`, `danger-surface`, `danger-text`, `text-tertiary`, `sidebar*`, ...) belong in an
app-level `AppTheme` extension built in `theme.rs` from the same-named values in `theme.json`.
Widgets must never hard-code them.

Key values (see `theme.json` for all):

- Light: page `#FFFFFF`, panel `#F5F5F6`, primary `#005FB8`, border `#DEDFE2`,
  text-secondary `#666666`, track `#DDDDDD`.
- Dark: page `#141414`, panel `#272727`, primary `#6CC4FF`, border `#3B3B3B`,
  text-secondary `#C4C4C4`, track `#2A2A2A`.

## Layout and Geometry Baseline

Key dimensions from `ui/AppView.tsx` (nsh Tailwind units: 1 = 4px):

- Window content: `1px` border, `page` background; minimum 850×500, default 900×510.
- Title bar: 40px high, `panel` background; 18px app icon + "Zeedle NSH" at 13px/600 on the left;
  theme toggle and window controls on the right, each 42×40px, hover `hover`, close hover
  `#E81123`.
- Sidebar: 200px expanded / 54px collapsed; padding `6px 9px 10px`; nav item 38px high, 8px radius,
  14px left / 10px right padding; selected background `hover` plus a 3×16px rounded accent bar;
  18px icon, 14px label (600 selected, 400 otherwise).
- Content pane: 10px radius on the top-left corner only; the other three corners are square;
  `page` background.
- Player panel: 72px high; seek track 4px high, 10px side margins, `track` background; control row
  68px; width shares: song info 35%, each of five controls 6%, time 25%, volume 10%.
- Song row: 30px high; three 33% columns (title/artist/duration), text offset 40% from the left.
  The playing row uses `hover` background and primary/600 text; other rows hover with
  `song-hover`.
- Type scale: body 14px; secondary 13/12px; error 11px; title 13px/600.

## Interaction Parity

### Pointer

- Hover: nav items/buttons use `hover`; song rows use `song-hover`; transport icons turn primary;
  color transitions last 120ms ease-out.
- Press: nav item drops to `opacity 0.7`; transport buttons use `pressed`.
- Double click: song row plays; player metadata/time opens Lyrics; blank area on Lyrics returns to
  Gallery.
- Context menu / long press: song row menu (edit metadata, separator, delete song).
- Seek bar: click to seek, drag to preview, seek on release, 8px vertical hit slop.
- Volume: slider appears on hover; drag changes volume.
- Wheel: song and lyric lists scroll; lyric auto-follow pauses briefly after manual scrolling.
- Window: title bar drag/double-click maximize; minimize, maximize, close buttons.

### Keyboard

App-level shortcuts, disabled while a text input is focused (`when: "notEditing"`):

| Key | Action |
| --- | --- |
| `Space` | play/pause |
| `Left` / `Right` | seek -15s / +15s |
| `Up` / `Down` | previous / next track |
| `F1`…`F5` | Gallery / Search / Lyrics / Settings / About |

- Leaving Search blurs the input; clicking the sidebar or blank content returns focus to the main
  content area.
- Text editing must suppress the shortcuts above; dialog behavior (`Esc`, etc.) matches nsh.

### Motion

`../zeedle-nsh/DESIGN.md` is authoritative:

- Sidebar expand/collapse: 200ms `easeOut`, content opacity 120ms. This is the only major layout
  animation.
- Transport hover/press: 120ms ease-out color transition.
- Everything else (song change, lyrics, cover, page content, seek) has **no animation** and updates
  immediately.
- All motion is disabled under reduced motion; use CPUI's `MotionEffects`/`motion_enabled`.

## Visual Verification

Always render offscreen. A minimal loop:

```rust
use cpui::{Context, Offscreen, Theme};

let mut target = Offscreen::new(900.0, 510.0, 1.0)?; // logical size, scale
let mut ctx = Context::new(Theme::light());
ctx.frame(&mut target, &mut app);
let snapshot = target.snapshot(); // width, height, pixels: Vec<u32> row-major
```

- Put screenshot helpers in a test or example and write PNGs under `target/screenshots/` (convert
  `snapshot.pixels`; add `png` as a dev-dependency only if needed). Never commit them.
- Capture every page (Gallery, Search, Lyrics, Settings, About) in light and dark, at the default
  900×510 and the minimum 850×500, plus sidebar expanded/collapsed, empty list, long-title
  truncation, and error states.
- Compare against `../zeedle-nsh/docs/screenshots/` and the running reference if available.
- Exercise interactions in tests: pointer hover/press/double-click/context menu/drag, and every
  shortcut; shortcuts must not fire while editing text.
- If something cannot be verified offscreen, record the limitation explicitly. "Looks close
  enough" is not verification.

## Code Style

- Run `cargo fmt`; use snake_case for modules/functions/variables, CamelCase for types.
- Centralize colors, sizes, and motion durations in `theme.rs` or a constants module; pages and
  components refer to semantic names.
- Route all user-visible text through `i18n.rs`; no hard-coded English or Chinese in widgets.
- Keep components stateless or limited to local interaction state; application data lives in `App`.
- Use Conventional Commit subjects such as `feat(ui): ...`, `fix(theme): ...`, `docs: ...`.
