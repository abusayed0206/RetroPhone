//! The phone inventory: a card per phone with its picture and emulator. Clicking one opens the
//! emulator, after showing the steps the user takes there.

use crate::{Outbox, theme};
use eframe::egui::{self, Color32, RichText};
use nokia_catalog::inventory::{self, Model};
use std::collections::HashMap;
use std::path::PathBuf;

const CARD_WIDTH: f32 = 150.0;
const PICTURE_HEIGHT: f32 = 150.0;
const WARN: Color32 = Color32::from_rgb(240, 190, 90);

pub struct Phones {
    models: Vec<Model>,
    /// The `catalog/` folder holding `phones.tsv` and the pictures.
    folder: PathBuf,
    pictures: HashMap<String, Option<egui::TextureHandle>>,
    open: Option<usize>,
}

impl Phones {
    pub fn new() -> Self {
        let folder = catalog_folder();
        let text = read(&folder.join("phones.tsv"))
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .unwrap_or_else(|| inventory::BUILT_IN.to_owned());
        Self {
            models: inventory::parse(&text),
            folder,
            pictures: HashMap::new(),
            open: None,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, outbox: &Outbox) {
        let working = self.models.iter().filter(|m| m.runs()).count();
        ui.label(
            RichText::new(format!(
                "{} phones, {working} working. Click one to open its emulator.",
                self.models.len()
            ))
            .color(theme::TEXT_SOFT),
        );
        ui.add_space(8.0);
        let mut clicked = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
                for index in 0..self.models.len() {
                    if self.card(ui, index).clicked() {
                        clicked = Some(index);
                    }
                }
            });
        });
        if let Some(index) = clicked {
            let model = &self.models[index];
            if model.runs()
                && ui
                    .ctx()
                    .data_mut(|d| d.get_persisted(skip_id(model)).unwrap_or(false))
            {
                start(model, outbox);
            } else {
                self.open = Some(index);
            }
        }
        self.steps_ui(ui, outbox);
    }

    fn card(&mut self, ui: &mut egui::Ui, index: usize) -> egui::Response {
        let picture = self.picture(ui.ctx(), index);
        let model = &self.models[index];
        let frame = egui::Frame::group(ui.style())
            .fill(theme::CASE_LIGHT)
            .corner_radius(8.0)
            .show(ui, |ui| {
                ui.set_width(CARD_WIDTH);
                ui.vertical_centered(|ui| {
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(CARD_WIDTH, PICTURE_HEIGHT),
                        egui::Sense::hover(),
                    );
                    match picture {
                        Some(texture) => {
                            let size = texture.size_vec2();
                            let scale = (rect.width() / size.x).min(rect.height() / size.y);
                            let fit = egui::Rect::from_center_size(rect.center(), size * scale);
                            egui::Image::new(&texture).paint_at(ui, fit);
                        }
                        None => {
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "No picture",
                                egui::FontId::proportional(13.0),
                                theme::TEXT_SOFT,
                            );
                        }
                    }
                    ui.label(RichText::new(&model.name).strong());
                    ui.label(
                        RichText::new(format!("{} · {}", year(model), model.engine.name()))
                            .color(theme::TEXT_SOFT)
                            .size(12.0),
                    );
                    let (text, color) = if model.runs() {
                        ("Works", theme::LCD)
                    } else {
                        (model.status.as_str(), WARN)
                    };
                    ui.label(RichText::new(text).color(color).size(12.0));
                });
            });
        frame
            .response
            .interact(egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn steps_ui(&mut self, ui: &mut egui::Ui, outbox: &Outbox) {
        let Some(index) = self.open else { return };
        let model = &self.models[index];
        let (mut go, mut cancel) = (false, false);
        let response = egui::Modal::new(egui::Id::new("phone-steps")).show(ui.ctx(), |ui| {
            ui.set_width(400.0);
            ui.heading(&model.name);
            ui.label(
                RichText::new(format!(
                    "{} · {} · {}",
                    year(model),
                    model.code,
                    model.engine.name()
                ))
                .color(theme::TEXT_SOFT),
            );
            ui.add_space(8.0);
            if !model.runs() {
                ui.label(
                    RichText::new(format!(
                        "The emulator lists this phone as \"{}\". It may not start yet.",
                        model.status
                    ))
                    .color(WARN),
                );
                ui.add_space(6.0);
            }
            for (number, step) in inventory::steps(model).iter().enumerate() {
                ui.label(format!("{}. {step}", number + 1));
            }
            ui.add_space(8.0);
            let id = skip_id(model);
            let mut skip = ui.ctx().data_mut(|d| d.get_persisted(id).unwrap_or(false));
            let label = format!(
                "Open {} phones straight away next time",
                model.engine.name()
            );
            if ui.checkbox(&mut skip, label).changed() {
                ui.ctx().data_mut(|d| d.insert_persisted(id, skip));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let open = RichText::new(format!("Open {}", model.engine.name())).color(theme::INK);
                go = ui.add(egui::Button::new(open).fill(theme::LCD)).clicked();
                cancel = ui.button("Cancel").clicked();
            });
        });
        if go {
            start(model, outbox);
        }
        if go || cancel || response.should_close() {
            self.open = None;
        }
    }

    fn picture(&mut self, ctx: &egui::Context, index: usize) -> Option<egui::TextureHandle> {
        let path = self.models[index].image.clone()?;
        let folder = &self.folder;
        self.pictures
            .entry(path.clone())
            .or_insert_with(|| {
                let bytes = read(&folder.join(&path))?;
                let image = image::load_from_memory(&bytes).ok()?.to_rgba8();
                let size = [image.width() as usize, image.height() as usize];
                let pixels = egui::ColorImage::from_rgba_unmultiplied(size, &image);
                Some(ctx.load_texture(path, pixels, egui::TextureOptions::LINEAR))
            })
            .clone()
    }
}

fn year(model: &Model) -> String {
    model
        .year
        .map_or_else(|| "Year unknown".into(), |y| y.to_string())
}

fn skip_id(model: &Model) -> egui::Id {
    egui::Id::new(("skip-steps", model.engine.name()))
}

#[cfg(not(target_arch = "wasm32"))]
fn start(model: &Model, outbox: &Outbox) {
    let firmware = if model.engine == nokia_core::FirmwareEngine::Series40 {
        let picked = rfd::FileDialog::new()
            .set_title(format!("{} firmware (.mcusw)", model.name))
            .add_filter("Series 40 firmware", &["mcusw"])
            .pick_file();
        let Some(picked) = picked else { return };
        Some(picked)
    } else {
        None
    };
    if let Err(error) = nokia_backends::external::start(model.engine, firmware.as_deref()) {
        outbox.error(format!("{}: {error}", model.name));
    }
}

#[cfg(target_arch = "wasm32")]
fn start(model: &Model, outbox: &Outbox) {
    outbox.error(format!(
        "{}: emulators open from the desktop app.",
        model.name
    ));
}

/// `catalog/` next to the app (the Windows build ships it), else the repo's own copy.
fn catalog_folder() -> PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("catalog")))
        .filter(|dir| dir.is_dir())
    {
        return dir;
    }
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalog"))
}

#[cfg(not(target_arch = "wasm32"))]
fn read(path: &std::path::Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}

#[cfg(target_arch = "wasm32")]
fn read(_path: &std::path::Path) -> Option<Vec<u8>> {
    None
}
