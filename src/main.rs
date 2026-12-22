#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod chromecast;
mod geocities;
mod i18n;
mod metadata;
mod realtone;
mod recorder;
mod stations;
mod theme;
mod updater;

use eframe::egui;

fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/radiotochka.ico");
    let img = image::load_from_memory(bytes).ok()?;
    let rgba = img.to_rgba8();
    Some(egui::IconData {
        rgba: rgba.to_vec(),
        width: img.width(),
        height: img.height(),
    })
}

fn main() -> eframe::Result<()> {
    let mut capture_dir: Option<std::path::PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--capture-shots" {
            if let Some(dir) = args.next() {
                capture_dir = Some(std::path::PathBuf::from(dir));
            }
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([920.0, 730.0])
        .with_min_inner_size([660.0, 82.0])
        .with_title("Радіо-Точка 95 — Суспільне Радіо");

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Радіо-Точка 95 — Суспільне Радіо",
        options,
        Box::new(move |cc| Ok(Box::new(app::RadiotochkaApp::new(cc, capture_dir)))),
    )
}
