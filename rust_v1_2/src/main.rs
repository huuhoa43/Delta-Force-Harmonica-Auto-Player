#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod config;
mod engine;
mod midi;
mod recorder;
mod share;
mod tray;
mod ui;
mod updater;
mod win32;

use eframe::egui;
use std::sync::Arc;

const ICON_PNG: &[u8] = include_bytes!("../assets/harmonica_icon.png");

fn load_harmonica_icon() -> egui::IconData {
    let img = image::load_from_memory(ICON_PNG)
        .expect("Invalid embedded icon PNG")
        .to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Delta Force Harmonica v2.1")
            .with_inner_size([860.0, 500.0])
            .with_min_inner_size([780.0, 450.0])
            .with_drag_and_drop(true)
            .with_icon(Arc::new(load_harmonica_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "Delta Force Harmonica v2.1",
        options,
        Box::new(|cc| Ok(Box::new(ui::HarmonicaApp::new(cc)))),
    )
}
