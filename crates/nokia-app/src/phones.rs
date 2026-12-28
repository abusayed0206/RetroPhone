//! The phone inventory: a card per phone with its picture and emulator. Clicking one opens the
//! emulator, after showing the steps the user takes there.

use crate::{Outbox, theme};
use eframe::egui::{self, RichText};
use nokia_catalog::inventory::{self, Model};
use nokia_core::FirmwareEngine;
use std::collections::HashMap;
use std::path::PathBuf;

/// Cards never get narrower than this; the column count follows the window width.
const MIN_CARD: f32 = 172.0;
const CARD_PADDING: i8 = 12;
const FILTERS: [(Option<FirmwareEngine>, &str); 4] = [
    (None, "All"),
    (Some(FirmwareEngine::Dct3), "DCT3"),
    (Some(FirmwareEngine::Ngfxe), "ngfxe"),
    (Some(FirmwareEngine::Series40), "Series 40"),
];

pub struct Phones {
    models: Vec<Model>,
    /// The `catalog/` folder holding `phones.tsv` and the pictures.
    folder: PathBuf,
    pictures: HashMap<String, Option<egui::TextureHandle>>,
    open: Option<usize>,
    query: String,
    filter: Option<FirmwareEngine>,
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
            query: String::new(),
            filter: None,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, outbox: &Outbox) {
        self.toolbar(ui);
        ui.add_space(16.0);
        let query = self.query.trim().to_lowercase();
        let shown: Vec<usize> = (0..self.models.len())
            .filter(|&i| {
                let m = &self.models[i];
                self.filter.is_none_or(|e| m.engine == e)
                    && (m.name.to_lowercase().contains(&query)
                        || m.code.to_lowercase().contains(&query))
            })
            .collect();
        let mut clicked = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if shown.is_empty() {
                    ui.label(RichText::new("No phone matches.").color(theme::TEXT_SOFT));
                    return;
                }
                let width = ui.available_width();
                let columns = ((width + theme::GAP) / (MIN_CARD + theme::GAP))
                    .floor()
                    .max(1.0);
                let card = (width - theme::GAP * (columns - 1.0)) / columns;
                for row in shown.chunks(columns as usize) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = theme::GAP;
                        for &index in row {
                            if self.card(ui, index, card).clicked() {
                                clicked = Some(index);
                            }
                        }
                    });
                    ui.add_space(theme::GAP);
                }
            });
        if let Some(index) = clicked {
            let model = &self.models[index];
            let skip = ui
                .ctx()
                .data_mut(|d| d.get_persisted(skip_id(model)).unwrap_or(false));
            if model.runs() && skip {
                start(model, outbox);
            } else {
                self.open = Some(index);
            }
        }
        self.steps_ui(ui, outbox);
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let working = self.models.iter().filter(|m| m.runs()).count();
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search by name or type code")
                    .desired_width(260.0),
            );
            ui.add_space(8.0);
            for (engine, label) in FILTERS {
                ui.selectable_value(&mut self.filter, engine, label);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} phones, {working} working", self.models.len()))
                        .color(theme::TEXT_SOFT),
                );
            });
        });
    }

    fn card(&mut self, ui: &mut egui::Ui, index: usize, width: f32) -> egui::Response {
        let picture = self.picture(ui.ctx(), index);
        let model = &self.models[index];
        let inner = width - 2.0 * f32::from(CARD_PADDING) - 2.0;
        let id = ui.id().with(("card", index));
        let hovered = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        let border = if hovered {
            theme::BORDER_HOVER
        } else {
            theme::BORDER
        };
        let frame = egui::Frame::new()
            .fill(theme::CASE_LIGHT)
            .stroke(egui::Stroke::new(1.0, border))
            .corner_radius(8)
            .inner_margin(CARD_PADDING)
            .show(ui, |ui| {
                ui.set_width(inner);
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(inner, (inner * 0.95).min(180.0)),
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
                        ui.painter().rect_filled(rect, 6.0, theme::CASE);
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "No picture",
                            egui::FontId::proportional(12.0),
                            theme::TEXT_SOFT,
                        );
                    }
                }
                ui.add_space(8.0);
                ui.add(egui::Label::new(RichText::new(&model.name).size(15.0).strong()).truncate());
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("{} · {}", year(model), model.code))
                            .small()
                            .color(theme::TEXT_SOFT),
                    )
                    .truncate(),
                );
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(model.engine.name())
                            .small()
                            .color(theme::TEXT_SOFT),
                    );
                    if !model.runs() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(&model.status).small().color(theme::WARN));
                        });
                    }
                });
            });
        let response = frame
            .response
            .interact(egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let now = response.hovered();
        if now != hovered {
            ui.ctx().data_mut(|d| d.insert_temp(id, now));
        }
        response
    }

    fn steps_ui(&mut self, ui: &mut egui::Ui, outbox: &Outbox) {
        let Some(index) = self.open else { return };
        let model = &self.models[index];
        let (mut go, mut cancel) = (false, false);
        let response = egui::Modal::new(egui::Id::new("phone-steps")).show(ui.ctx(), |ui| {
            ui.set_width(420.0);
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
            ui.add_space(16.0);
            if !model.runs() {
                ui.label(
                    RichText::new(format!(
                        "The emulator lists this phone as {}. It may not start yet.",
                        model.status
                    ))
                    .color(theme::WARN),
                );
                ui.add_space(12.0);
            }
            for (number, step) in inventory::steps(model).iter().enumerate() {
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new(format!("{}.", number + 1)).color(theme::TEXT_SOFT));
                    ui.add(egui::Label::new(step.as_str()).wrap());
                });
                ui.add_space(4.0);
            }
            ui.add_space(12.0);
            let id = skip_id(model);
            let mut skip = ui.ctx().data_mut(|d| d.get_persisted(id).unwrap_or(false));
            let label = format!(
                "Skip these steps for {} phones next time",
                model.engine.name()
            );
            if ui.checkbox(&mut skip, label).changed() {
                ui.ctx().data_mut(|d| d.insert_persisted(id, skip));
            }
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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

fn start(model: &Model, outbox: &Outbox) {
    start_engine(model.engine, &model.name, outbox);
}

#[cfg(not(target_arch = "wasm32"))]
fn start_engine(engine: FirmwareEngine, phone: &str, outbox: &Outbox) {
    let firmware = if engine == FirmwareEngine::Series40 {
        let picked = rfd::FileDialog::new()
            .set_title(format!("{phone} firmware (.mcusw)"))
            .add_filter("Series 40 firmware", &["mcusw"])
            .pick_file();
        let Some(picked) = picked else { return };
        Some(picked)
    } else {
        None
    };
    if let Err(error) = nokia_backends::external::start(engine, firmware.as_deref()) {
        outbox.error(format!("{phone}: {error}"));
    }
}

#[cfg(target_arch = "wasm32")]
fn start_engine(_engine: FirmwareEngine, phone: &str, outbox: &Outbox) {
    outbox.error(format!("{phone}: emulators open from the desktop app."));
}

#[cfg(not(target_arch = "wasm32"))]
use nokia_backends::external::{status, stop};

#[cfg(target_arch = "wasm32")]
fn status(_engine: FirmwareEngine) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn stop(_engine: FirmwareEngine) {}

/// One line per emulator: running or stopped, with Start or Stop.
pub fn status_ui(ui: &mut egui::Ui, outbox: &Outbox) {
    let mut any = false;
    ui.horizontal(|ui| {
        ui.set_height(40.0);
        for engine in FILTERS.iter().filter_map(|(engine, _)| *engine) {
            ui.label(RichText::new(engine.name()).strong());
            match status(engine) {
                Some(detail) => {
                    any = true;
                    let text = if detail.starts_with("http") {
                        format!("Ready at {detail}")
                    } else {
                        format!("Running, {detail}")
                    };
                    ui.label(RichText::new(text).color(theme::LCD));
                    if ui.small_button("Stop").clicked() {
                        stop(engine);
                    }
                }
                None => {
                    ui.label(RichText::new("Stopped").color(theme::TEXT_SOFT));
                    if ui.small_button("Start").clicked() {
                        start_engine(engine, engine.name(), outbox);
                    }
                }
            }
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
        }
    });
    if any {
        // Notices an emulator window closed by the user.
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(1));
    }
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
