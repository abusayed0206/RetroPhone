#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod phones;
mod player;
mod store;
mod theme;

use eframe::egui;
use std::sync::mpsc;

/// Results of background work, handled on the next frame.
pub enum Msg {
    /// Files the user chose or dropped, by name.
    Import(Vec<(String, Vec<u8>)>),
    /// Everything saved in earlier sessions.
    Library(Vec<(String, Vec<u8>)>),
    Launch(Box<app::Launch>),
    Error(String),
}

#[derive(Clone)]
pub struct Outbox {
    sender: mpsc::Sender<Msg>,
    ctx: egui::Context,
}

impl Outbox {
    pub fn send(&self, msg: Msg) {
        // Only fails while the app is closing.
        let _ = self.sender.send(msg);
        self.ctx.request_repaint();
    }

    pub fn error(&self, text: String) {
        self.send(Msg::Error(text));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([460.0, 820.0])
            .with_min_inner_size([320.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native(
        "RetroPhone",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .and_then(|window| window.document())
            .expect("a browser page");
        let canvas = document
            .get_element_by_id("app")
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("the app canvas in index.html");
        let started = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx)))),
            )
            .await;
        if let Some(loading) = document.get_element_by_id("loading") {
            match started {
                Ok(()) => loading.remove(),
                Err(_) => loading.set_text_content(Some(
                    "RetroPhone could not start. It needs a browser with WebGL.",
                )),
            }
        }
    });
}
