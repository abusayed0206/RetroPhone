use crate::player::{Player, records_name, state_name};
use crate::store::{SOUND_FONT, Store};
use crate::{Msg, Outbox, theme};
use eframe::egui::{self, RichText, vec2};
use nokia_catalog::{Game, PHONES, java_phones, phone_by_id, read_jar};
use nokia_core::{Phone, Status};
use std::sync::mpsc;

struct Entry {
    game: Game,
    icon: Option<egui::TextureHandle>,
}

/// A game with its saved files, ready to start.
pub struct Launch {
    game_id: String,
    title: String,
    phone: &'static Phone,
    /// JAR, records, soundfont, saved position.
    files: [Option<Vec<u8>>; 4],
}

enum Action {
    Play(usize),
    Remove(usize),
}

pub struct App {
    outbox: Outbox,
    inbox: mpsc::Receiver<Msg>,
    store: Store,
    entries: Vec<Entry>,
    loading: bool,
    player: Option<Player>,
    notice: Option<String>,
    show_keys: bool,
}

impl App {
    pub fn new(ctx: &egui::Context) -> Self {
        theme::apply(ctx);
        let (sender, inbox) = mpsc::channel();
        let outbox = Outbox {
            sender,
            ctx: ctx.clone(),
        };
        let store = Store::new(outbox.clone());
        store.load_library();
        Self {
            outbox,
            inbox,
            store,
            entries: Vec::new(),
            loading: true,
            player: None,
            notice: None,
            show_keys: false,
        }
    }

    fn receive(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.inbox.try_recv() {
            match msg {
                Msg::Import(files) => self.import(ctx, files),
                Msg::Library(files) => self.load_library(ctx, &files),
                Msg::Launch(launch) => self.start(*launch),
                Msg::Error(text) => self.notice = Some(text),
            }
        }
    }

    fn load_library(&mut self, ctx: &egui::Context, files: &[(String, Vec<u8>)]) {
        for (name, bytes) in files {
            if name.ends_with(".jar")
                && let Ok(game) = read_jar(name, bytes)
            {
                self.add(ctx, game);
            }
        }
        for (name, bytes) in files {
            if let Some(id) = name.strip_suffix(".phone")
                && let Some(phone) = std::str::from_utf8(bytes).ok().and_then(phone_by_id)
                && let Some(entry) = self.entries.iter_mut().find(|entry| entry.game.id == id)
            {
                entry.game.phone = phone;
            }
        }
        self.loading = false;
    }

    fn add(&mut self, ctx: &egui::Context, game: Game) {
        if self.entries.iter().any(|entry| entry.game.id == game.id) {
            return;
        }
        let icon = game.icon.as_deref().and_then(|bytes| {
            let image = decode_icon(bytes)?;
            Some(ctx.load_texture(&game.id, image, egui::TextureOptions::NEAREST))
        });
        self.entries.push(Entry { game, icon });
        self.entries
            .sort_by_key(|entry| entry.game.title.to_lowercase());
    }

    fn import(&mut self, ctx: &egui::Context, files: Vec<(String, Vec<u8>)>) {
        let mut problems = Vec::new();
        for (name, bytes) in files {
            let lower = name.to_lowercase();
            if lower.ends_with(".sf2") {
                self.store.put(SOUND_FONT, bytes);
                self.notice = Some("Soundfont added. Music plays from the next game start.".into());
            } else if lower.ends_with(".jar") {
                match read_jar(&name, &bytes) {
                    Ok(game) => {
                        if self.entries.iter().all(|entry| entry.game.id != game.id) {
                            self.store.put(&format!("{}.jar", game.id), bytes);
                            self.save_phone(&game.id, game.phone);
                            self.add(ctx, game);
                        }
                    }
                    Err(error) => problems.push(format!("{name}: {error}")),
                }
            } else {
                problems.push(format!(
                    "{name}: only .jar games and .sf2 soundfonts work so far."
                ));
            }
        }
        if !problems.is_empty() {
            self.notice = Some(problems.join("\n"));
        }
    }

    fn save_phone(&self, game_id: &str, phone: &Phone) {
        self.store.put(&format!("{game_id}.phone"), phone.id.into());
    }

    fn launch(&self, game_id: String, title: String, phone: &'static Phone) {
        let names = vec![
            format!("{game_id}.jar"),
            records_name(&game_id),
            SOUND_FONT.to_owned(),
            state_name(&game_id, phone),
        ];
        self.store.fetch(names, move |files| {
            Msg::Launch(Box::new(Launch {
                game_id,
                title,
                phone,
                files: files.try_into().unwrap_or_default(),
            }))
        });
    }

    fn start(&mut self, launch: Launch) {
        let [game, records, sound_font, state] = launch.files;
        let Some(game) = game else {
            self.notice = Some("The game file is missing. Add it again.".into());
            return;
        };
        let (id, title, phone) = (launch.game_id, launch.title, launch.phone);
        match Player::start(id, title, phone, game, records, sound_font) {
            Ok(mut player) => {
                if let Some(state) = state
                    && let Err(error) = player.resume(&state)
                {
                    self.notice = Some(format!("Started from the beginning: {error}"));
                }
                self.player = Some(player);
            }
            Err(error) => self.notice = Some(format!("This game cannot start: {error}")),
        }
    }

    fn close_player(&mut self) {
        if let Some(mut player) = self.player.take() {
            player.save(&self.store);
        }
    }

    fn remove(&mut self, index: usize) {
        let id = self.entries.remove(index).game.id;
        for name in [
            format!("{id}.jar"),
            format!("{id}.phone"),
            records_name(&id),
        ] {
            self.store.delete(&name);
        }
        for phone in &PHONES {
            self.store.delete(&state_name(&id, phone));
        }
    }

    /// Starts another project's emulator for `phone` as its own program.
    #[cfg(not(target_arch = "wasm32"))]
    fn start_external(&self, phone: &Phone) {
        let Some(engine) = phone.firmware.map(|f| f.engine) else {
            return;
        };
        let firmware = if engine == nokia_core::FirmwareEngine::Series40 {
            let picked = rfd::FileDialog::new()
                .set_title(format!("{} firmware (.mcusw)", phone.name))
                .add_filter("Series 40 firmware", &["mcusw"])
                .pick_file();
            let Some(picked) = picked else { return };
            Some(picked)
        } else {
            None
        };
        if let Err(error) = nokia_backends::external::start(engine, firmware.as_deref()) {
            self.outbox.error(format!("{}: {error}", phone.name));
        }
    }

    fn pick_files(&self) {
        let dialog = rfd::AsyncFileDialog::new()
            .add_filter("Phone games and soundfonts", &["jar", "sf2"])
            .pick_files();
        let outbox = self.outbox.clone();
        spawn(async move {
            let mut files = Vec::new();
            for file in dialog.await.unwrap_or_default() {
                files.push((file.file_name(), file.read().await));
            }
            outbox.send(Msg::Import(files));
        });
    }

    fn take_dropped(&self, ctx: &egui::Context) {
        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let outbox = self.outbox.clone();
        spawn(async move {
            let mut files = Vec::new();
            for file in dropped {
                let name = file
                    .path()
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                #[cfg(target_arch = "wasm32")]
                let bytes = file.bytes_async().await;
                #[cfg(not(target_arch = "wasm32"))]
                let bytes = file.bytes();
                match bytes {
                    Ok(bytes) => files.push((name, bytes)),
                    Err(error) => outbox.error(format!("{name}: {error}")),
                }
            }
            outbox.send(Msg::Import(files));
        });
    }

    fn library_ui(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("header").show(ui, |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.heading(RichText::new("RetroPhone").size(26.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = RichText::new("Add games").color(theme::INK);
                    if ui.add(egui::Button::new(label).fill(theme::LCD)).clicked() {
                        self.pick_files();
                    }
                });
            });
            ui.label(
                RichText::new("Classic keypad phone games, preserved and playable everywhere.")
                    .color(theme::TEXT_SOFT),
            );
            ui.add_space(10.0);
        });
        let start = egui::Panel::left("phones")
            .resizable(true)
            .default_size(240.0)
            .show(ui, phones_ui)
            .inner;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(phone) = start {
            self.start_external(phone);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = start;
        let mut action = None;
        egui::CentralPanel::default().show(ui, |ui| {
            if self.entries.is_empty() {
                let text = if self.loading {
                    "Opening your games…"
                } else {
                    "No games yet.\n\nDrop .jar files here or choose Add games.\nThey stay on this device."
                };
                ui.centered_and_justified(|ui| ui.label(RichText::new(text).size(16.0)));
                return;
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_width(ui.available_width());
                for phone in java_phones() {
                    let mut games = self
                        .entries
                        .iter()
                        .enumerate()
                        .filter(|(_, entry)| entry.game.phone == phone)
                        .peekable();
                    if games.peek().is_none() {
                        continue;
                    }
                    ui.add_space(12.0);
                    ui.label(RichText::new(phone.name).size(18.0).strong());
                    ui.label(
                        RichText::new(format!(
                            "{}, {}×{} screen",
                            phone.year, phone.width, phone.height
                        ))
                        .color(theme::TEXT_SOFT),
                    );
                    ui.add_space(4.0);
                    for (index, entry) in games {
                        action = entry_ui(ui, entry, index).or(action.take());
                    }
                }
            });
        });
        match action {
            Some(Action::Play(index)) => {
                let game = &self.entries[index].game;
                self.launch(game.id.clone(), game.title.clone(), game.phone);
            }
            Some(Action::Remove(index)) => self.remove(index),
            None => {}
        }
    }

    fn player_ui(&mut self, ui: &mut egui::Ui) {
        let Some(player) = &mut self.player else {
            return;
        };
        let mut close = false;
        let mut restart = false;
        let mut phone = player.phone;
        egui::Panel::top("player").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                close = ui.button("Back").clicked();
                restart = ui.button("Restart").clicked();
                ui.toggle_value(&mut self.show_keys, "Keys");
                egui::ComboBox::from_id_salt("phone")
                    .selected_text(phone.name)
                    .show_ui(ui, |ui| {
                        for option in java_phones() {
                            ui.selectable_value(&mut phone, option, option.name);
                        }
                    });
                ui.label(RichText::new(&player.title).strong());
            });
            if let Some(error) = &player.error {
                ui.label(error);
            }
            ui.add_space(6.0);
        });
        let status = egui::CentralPanel::default()
            .show(ui, |ui| player.ui(ui, &self.store))
            .inner;

        let (id, title, old_phone) = (player.game_id.clone(), player.title.clone(), player.phone);
        if status == Status::Exited || restart {
            // Records were saved during the frame; only the position is dropped.
            self.store.delete(&state_name(&id, old_phone));
            self.player = None;
            if restart {
                self.launch(id, title, old_phone);
            }
        } else if phone != old_phone {
            self.close_player();
            self.save_phone(&id, phone);
            if let Some(entry) = self.entries.iter_mut().find(|entry| entry.game.id == id) {
                entry.game.phone = phone;
            }
            self.launch(id, title, phone);
        } else if close {
            self.close_player();
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.take_dropped(&ctx);
        self.receive(&ctx);
        let mut dismissed = false;
        if let Some(notice) = &self.notice {
            egui::Panel::bottom("notice").show(ui, |ui| {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    dismissed = ui.button("OK").clicked();
                    ui.label(notice);
                });
                ui.add_space(6.0);
            });
        }
        if dismissed {
            self.notice = None;
        }
        if self.player.is_some() {
            self.player_ui(ui);
        } else {
            self.library_ui(ui);
        }
        egui::Window::new("Keyboard")
            .open(&mut self.show_keys)
            .resizable(false)
            .show(&ctx, |ui| {
                egui::Grid::new("keys").show(ui, |ui| {
                    for (keys, action) in [
                        ("Arrows", "Move"),
                        ("Enter or Space", "OK"),
                        ("Q or F1", "Left soft key"),
                        ("E or F2", "Right soft key"),
                        ("0 to 9", "Digits"),
                        ("- or Z", "*"),
                        ("= or X", "#"),
                    ] {
                        ui.label(keys);
                        ui.label(action);
                        ui.end_row();
                    }
                });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.close_player();
    }
}

/// Every catalog phone with the engines that run it; returns the phone whose Start was clicked.
fn phones_ui(ui: &mut egui::Ui) -> Option<&'static Phone> {
    let mut start = None;
    ui.add_space(12.0);
    ui.label(
        RichText::new(format!("Phones ({})", PHONES.len()))
            .size(18.0)
            .strong(),
    );
    egui::ScrollArea::vertical().show(ui, |ui| {
        for phone in &PHONES {
            let mut engines: Vec<&str> = phone.firmware.iter().map(|f| f.engine.name()).collect();
            if phone.java {
                engines.push("Java games (Kilox)");
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(phone.name).strong());
                let external = phone.firmware.is_some_and(|f| f.engine.external());
                if cfg!(not(target_arch = "wasm32"))
                    && external
                    && ui.small_button("Start").clicked()
                {
                    start = Some(phone);
                }
            });
            ui.label(
                RichText::new(format!("{} · {}", phone.year, engines.join(", ")))
                    .color(theme::TEXT_SOFT),
            );
        }
    });
    start
}

fn entry_ui(ui: &mut egui::Ui, entry: &Entry, index: usize) -> Option<Action> {
    let mut action = None;
    ui.horizontal(|ui| {
        let (icon, _) = ui.allocate_exact_size(vec2(40.0, 40.0), egui::Sense::hover());
        match &entry.icon {
            Some(texture) => {
                egui::Image::new(texture)
                    .fit_to_exact_size(icon.size())
                    .paint_at(ui, icon);
            }
            None => {
                ui.painter().rect_filled(icon, 6.0, theme::LCD);
                ui.painter().text(
                    icon.center(),
                    egui::Align2::CENTER_CENTER,
                    entry.game.title.chars().next().unwrap_or('?'),
                    egui::FontId::proportional(22.0),
                    theme::INK,
                );
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Removal sits one level down, so a stray click cannot delete saves.
            ui.menu_button("More", |ui| {
                if ui.button("Remove game and its saves").clicked() {
                    action = Some(Action::Remove(index));
                    ui.close();
                }
            });
            if ui.button("Play").clicked() {
                action = Some(Action::Play(index));
            }
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.add(egui::Label::new(RichText::new(&entry.game.title).strong()).truncate());
                let details = format!("{} {}", entry.game.vendor, entry.game.version);
                ui.add(
                    egui::Label::new(RichText::new(details.trim()).color(theme::TEXT_SOFT))
                        .truncate(),
                );
            });
        });
    });
    action
}

fn decode_icon(bytes: &[u8]) -> Option<egui::ColorImage> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(512);
    limits.max_image_height = Some(512);
    reader.limits(limits);
    let image = reader.decode().ok()?.into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, &image))
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn(job: impl Future<Output = ()> + Send + 'static) {
    std::thread::spawn(move || pollster::block_on(job));
}

#[cfg(target_arch = "wasm32")]
fn spawn(job: impl Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(job);
}
