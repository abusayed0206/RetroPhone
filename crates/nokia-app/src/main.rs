#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod phones;
mod theme;

use eframe::egui;
use std::sync::mpsc;

/// A message shown at the bottom of the window until dismissed.
pub struct Msg(String);

#[derive(Clone)]
pub struct Outbox {
    sender: mpsc::Sender<Msg>,
    ctx: egui::Context,
}

impl Outbox {
    pub fn error(&self, text: String) {
        // Only fails while the app is closing.
        let _ = self.sender.send(Msg(text));
        self.ctx.request_repaint();
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 760.0])
            .with_min_inner_size([420.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "RetroPhone",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx)))),
    )
}
