//! Zeedle, rebuilt with CPUI.
// Release Windows builds are GUI-subsystem apps: no console window behind
// the player. Debug builds keep the console so `cargo run` shows the log
// output; the logger also writes to `~/.zeedle.log` either way.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod components;
mod config;
mod i18n;
mod library;
mod logger;
mod pages;
#[cfg(test)]
mod render_tests;
mod spectrum;
mod theme;
mod tray;
mod types;

use cpui::{Appearance, Options};

use crate::app::App;
use crate::config::Config;
use crate::theme::{cpui_themes, default_font_family};

fn main() -> Result<(), cpui::Error> {
    logger::init_default_logger(None);
    let config = Config::load();
    let (light, dark) = cpui_themes();
    let fonts = {
        let mut fonts = cpui::FontSet::default();
        fonts.ui = vec![cpui::FontSpec::Name(default_font_family().into())];
        fonts
    };
    let appearance = if config.follow_system_theme {
        Appearance::System
    } else if config.light_ui {
        Appearance::Light
    } else {
        Appearance::Dark
    };
    // The window stays hidden until the first library scan has finished; the
    // app shows it from `update` once the songs are in.
    let mut options = Options::new("Zeedle CPUI")
        .visible(false)
        .size(900, 510)
        .min_size(850, 500)
        .centered()
        .resizable(true)
        .decorations(false)
        .app_id("dev.zeedle.music-player")
        .fonts(fonts)
        .themes(light, dark)
        .appearance(appearance);
    if let Ok(icon) = cpui::Bitmap::from_png(app::COVER_PNG) {
        options = options.icon(icon);
    }
    cpui::run(options, App::new(config))
}
