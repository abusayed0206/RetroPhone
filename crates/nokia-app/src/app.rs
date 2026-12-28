use crate::phones::{self, Phones};
use crate::{Msg, Outbox, theme};
use eframe::egui::{self, RichText};
use std::sync::mpsc;

pub struct App {
    outbox: Outbox,
    inbox: mpsc::Receiver<Msg>,
    notice: Option<String>,
    phones: Phones,
}

impl App {
    pub fn new(ctx: &egui::Context) -> Self {
        theme::apply(ctx);
        let (sender, inbox) = mpsc::channel();
        Self {
            outbox: Outbox {
                sender,
                ctx: ctx.clone(),
            },
            inbox,
            notice: None,
            phones: Phones::new(),
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        while let Ok(Msg(text)) = self.inbox.try_recv() {
            self.notice = Some(text);
        }
        let bar = egui::Frame::side_top_panel(ui.style())
            .inner_margin(egui::Margin::symmetric(theme::PAGE, 0))
            .stroke(egui::Stroke::new(1.0, theme::BORDER));
        egui::Panel::top("header").frame(bar).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(52.0);
                ui.label(RichText::new("RetroPhone").size(18.0).strong());
            });
        });
        egui::Panel::bottom("emulators")
            .frame(bar)
            .show(ui, |ui| phones::status_ui(ui, &self.outbox));
        if let Some(notice) = &self.notice {
            let mut dismissed = false;
            egui::Panel::bottom("notice").frame(bar).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.set_min_height(40.0);
                    dismissed = ui.button("OK").clicked();
                    ui.label(notice);
                });
            });
            if dismissed {
                self.notice = None;
            }
        }
        let page = egui::Frame::central_panel(ui.style()).inner_margin(theme::PAGE);
        egui::CentralPanel::default()
            .frame(page)
            .show(ui, |ui| self.phones.ui(ui, &self.outbox));
    }
}
