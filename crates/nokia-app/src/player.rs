//! The running game: phone screen, keypad, sound and autosave.

use crate::audio::Audio;
use crate::store::Store;
use crate::theme;
use eframe::egui::{self, Color32, CornerRadius, Rect, Sense, Vec2, pos2, vec2};
use nokia_backends::KiloxCore;
use nokia_core::{EmulatorCore, Key, Media, Phone, Pointer, Status};
use std::time::Duration;
use web_time::{Instant, SystemTime};

/// Save this long after the last key press...
const SAVE_AFTER_IDLE: Duration = Duration::from_secs(2);
/// ...and at least this often while keys keep coming.
const SAVE_AT_LEAST: Duration = Duration::from_secs(15);

pub struct Player {
    pub game_id: String,
    pub title: String,
    pub phone: &'static Phone,
    pub error: Option<String>,
    core: KiloxCore,
    audio: Option<Audio>,
    screen: Option<egui::TextureHandle>,
    whole_pixels: bool,
    held: Vec<Key>,
    touch: Option<(i32, i32)>,
    last_step: Instant,
    last_key: Instant,
    last_save: Instant,
    unsaved: bool,
}

pub fn state_name(game_id: &str, phone: &Phone) -> String {
    format!("{game_id}.{}.state", phone.id)
}

pub fn records_name(game_id: &str) -> String {
    format!("{game_id}.records")
}

impl Player {
    pub fn start(
        game_id: String,
        title: String,
        phone: &'static Phone,
        game: Vec<u8>,
        records: Option<Vec<u8>>,
        sound_font: Option<Vec<u8>>,
    ) -> Result<Self, String> {
        let audio = Audio::open();
        let unix_millis = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |time| time.as_millis() as i64);
        let media = Media {
            game,
            records,
            sound_font,
            unix_millis,
            audio_rate: audio.as_ref().map_or(44_100, |audio| audio.rate),
        };
        let now = Instant::now();
        Ok(Self {
            core: KiloxCore::load_media(media, phone)?,
            game_id,
            title,
            phone,
            error: None,
            audio,
            screen: None,
            whole_pixels: false,
            held: Vec::new(),
            touch: None,
            last_step: now,
            last_key: now,
            last_save: now,
            unsaved: false,
        })
    }

    pub fn resume(&mut self, state: &[u8]) -> Result<(), String> {
        self.core.load_state(state)
    }

    /// Writes the exact position. Skipped after a crash, so the last good save survives.
    pub fn save(&mut self, store: &Store) {
        if self.error.is_some() {
            return;
        }
        match self.core.save_state() {
            Ok(Some(state)) => store.put(&state_name(&self.game_id, self.phone), state),
            Ok(None) => {}
            Err(error) => self.error = Some(format!("Could not save your position: {error}")),
        }
        self.save_records(store);
        self.last_save = Instant::now();
        self.unsaved = false;
    }

    fn save_records(&mut self, store: &Store) {
        if let Some(records) = self.core.take_records() {
            store.put(&records_name(&self.game_id), records);
        }
    }

    /// Draws the phone and advances the game by one frame.
    pub fn ui(&mut self, ui: &mut egui::Ui, store: &Store) -> Status {
        let area = ui.available_rect_before_wrap();
        let (screen_area, keypad_area) = split(area);
        let screen = self.draw_screen(ui, screen_area);
        let mut held = draw_keypad(ui, keypad_area);
        // A focused widget owns the keyboard, so Tab navigation keeps working.
        if ui.ctx().memory(|memory| memory.focused().is_none()) {
            held.extend(keyboard(ui));
        }

        let status = if self.error.is_none() {
            match self.advance(ui, screen, &held) {
                Ok(status) => status,
                Err(error) => {
                    self.error = Some(format!("The game stopped: {error}"));
                    Status::Running
                }
            }
        } else {
            Status::Running
        };
        self.save_records(store);
        if status == Status::Running
            && self.unsaved
            && (self.last_key.elapsed() > SAVE_AFTER_IDLE
                || self.last_save.elapsed() > SAVE_AT_LEAST)
        {
            self.save(store);
        }
        ui.ctx().request_repaint();
        status
    }

    fn advance(&mut self, ui: &egui::Ui, screen: Rect, held: &[Key]) -> Result<Status, String> {
        for key in Key::ALL {
            let (before, now) = (self.held.contains(&key), held.contains(&key));
            if before != now {
                self.core.send_key_event(key, now)?;
                self.unsaved = true;
                self.last_key = Instant::now();
            }
        }
        self.held = held.to_vec();
        if self.phone.touch {
            self.send_touch(ui, screen)?;
        }

        // Cap the step, so returning from a hidden tab does not fast-forward the game.
        let elapsed = self.last_step.elapsed().min(Duration::from_millis(100));
        self.last_step = Instant::now();
        let status = self.core.step_frame(elapsed.as_nanos() as u64)?;
        if let Some(audio) = &self.audio {
            audio.fill(&mut self.core);
        }
        if let Some((rgba, size)) = self.core.framebuffer_rgba() {
            let image = egui::ColorImage::from_rgba_unmultiplied(size, &rgba);
            let options = if self.whole_pixels {
                egui::TextureOptions::NEAREST
            } else {
                egui::TextureOptions::LINEAR
            };
            match &mut self.screen {
                Some(texture) => texture.set(image, options),
                None => {
                    self.screen = Some(ui.ctx().load_texture("screen", image, options));
                }
            }
        }
        Ok(status)
    }

    fn send_touch(&mut self, ui: &egui::Ui, screen: Rect) -> Result<(), String> {
        let response = ui.interact(
            screen,
            ui.scope_id().with("screen"),
            Sense::click_and_drag(),
        );
        let now = response
            .interact_pointer_pos()
            .filter(|_| response.is_pointer_button_down_on())
            .map(|pos| {
                let at = (pos - screen.min) / screen.size();
                let scale =
                    |at: f32, size: u32| (at * size as f32).clamp(0.0, size as f32 - 1.0) as i32;
                (
                    scale(at.x, self.phone.width),
                    scale(at.y, self.phone.height),
                )
            });
        match (self.touch, now) {
            (None, Some((x, y))) => self.core.send_pointer_event(x, y, Pointer::Pressed)?,
            (Some(old), Some((x, y))) if old != (x, y) => {
                self.core.send_pointer_event(x, y, Pointer::Dragged)?;
            }
            (Some((x, y)), None) => {
                self.core.send_pointer_event(x, y, Pointer::Released)?;
                self.unsaved = true;
                self.last_key = Instant::now();
            }
            _ => {}
        }
        self.touch = now;
        Ok(())
    }

    fn draw_screen(&mut self, ui: &egui::Ui, area: Rect) -> Rect {
        let size = vec2(self.phone.width as f32, self.phone.height as f32);
        let area = area.shrink(12.0);
        let pixels = ui.ctx().pixels_per_point();
        let mut scale = (area.width() / size.x).min(area.height() / size.y).max(0.1) * pixels;
        // Whole multiples keep every phone pixel the same size, but below 3x they waste
        // too much room; linear filtering hides the uneven pixels there.
        if scale >= 3.0 {
            scale = scale.floor();
        }
        self.whole_pixels = scale.fract() == 0.0;
        let rect = Rect::from_center_size(area.center(), size * scale / pixels);
        let painter = ui.painter();
        painter.rect_filled(rect.expand(8.0), 10.0, theme::BEZEL);
        match &self.screen {
            Some(texture) => {
                let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                painter.image(texture.id(), rect, uv, Color32::WHITE);
            }
            None => {
                painter.rect_filled(rect, 0.0, theme::LCD);
            }
        }
        rect
    }
}

/// Screen above keypad like a real phone; side by side when the window is short.
fn split(area: Rect) -> (Rect, Rect) {
    if area.height() < 520.0 && area.width() > area.height() {
        area.split_left_right_at_x(area.right() - (area.width() * 0.45).min(300.0))
    } else {
        let keypad = (area.height() * 0.4).clamp(230.0, 340.0);
        area.split_top_bottom_at_y(area.bottom() - keypad)
    }
}

const PAD: [[(Key, &str, &str); 3]; 4] = [
    [
        (Key::Digit(1), "1", ""),
        (Key::Digit(2), "2", "abc"),
        (Key::Digit(3), "3", "def"),
    ],
    [
        (Key::Digit(4), "4", "ghi"),
        (Key::Digit(5), "5", "jkl"),
        (Key::Digit(6), "6", "mno"),
    ],
    [
        (Key::Digit(7), "7", "pqrs"),
        (Key::Digit(8), "8", "tuv"),
        (Key::Digit(9), "9", "wxyz"),
    ],
    [
        (Key::Star, "*", "+"),
        (Key::Digit(0), "0", "space"),
        (Key::Hash, "#", "shift"),
    ],
];

// shortcut: egui reports one pointer, so two on-screen keys cannot be held at once;
// read raw touch events when a game needs it
fn draw_keypad(ui: &egui::Ui, area: Rect) -> Vec<Key> {
    let area = Rect::from_center_size(
        area.center(),
        vec2(area.width().min(320.0), area.height()) - Vec2::splat(12.0),
    );
    let cell = vec2(area.width() / 3.0, area.height() / 6.0);
    let at = |column: f32, row: f32, width: f32, height: f32| {
        let min = area.min + vec2(column * cell.x, row * cell.y);
        Rect::from_min_size(min, vec2(width * cell.x, height * cell.y)).shrink(3.0)
    };
    let mut held = Vec::new();
    let mut key = |rect, key, label, letters, name| {
        if draw_key(ui, rect, label, letters, name) {
            held.push(key);
        }
    };
    key(
        at(0.0, 0.0, 0.8, 1.0),
        Key::SoftLeft,
        "—",
        "",
        "Left soft key",
    );
    key(
        at(2.2, 0.0, 0.8, 1.0),
        Key::SoftRight,
        "—",
        "",
        "Right soft key",
    );
    key(at(1.0, 0.0, 1.0, 0.7), Key::Up, "⏶", "", "Up");
    key(at(1.0, 1.3, 1.0, 0.7), Key::Down, "⏷", "", "Down");
    key(at(0.4, 1.0, 0.6, 1.0), Key::Left, "⏴", "", "Left");
    key(at(2.0, 1.0, 0.6, 1.0), Key::Right, "⏵", "", "Right");
    key(at(1.0, 0.7, 1.0, 0.6), Key::Ok, "OK", "", "OK");
    for (row, keys) in PAD.iter().enumerate() {
        for (column, &(code, label, letters)) in keys.iter().enumerate() {
            let rect = at(column as f32, row as f32 + 2.0, 1.0, 1.0);
            key(rect, code, label, letters, label);
        }
    }
    held
}

fn draw_key(ui: &egui::Ui, rect: Rect, label: &str, letters: &str, name: &str) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(name), Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    // A tap shorter than one frame only shows up as a click.
    let held = response.is_pointer_button_down_on() || response.clicked();
    let fill = if held {
        theme::LCD
    } else if response.hovered() || response.has_focus() {
        theme::KEY_HOVER
    } else {
        theme::KEY
    };
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same((rect.height() / 2.0).min(100.0) as u8),
        fill,
    );
    let font = egui::FontId::proportional((rect.height() * 0.5).clamp(12.0, 22.0));
    let shift = if letters.is_empty() {
        0.0
    } else {
        rect.width() * 0.18
    };
    painter.text(
        rect.center() - vec2(shift, 0.0),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        theme::INK,
    );
    painter.text(
        rect.center() + vec2(shift * 0.4, 0.0),
        egui::Align2::LEFT_CENTER,
        letters,
        egui::FontId::proportional(11.0),
        theme::INK,
    );
    held
}

fn keyboard(ui: &egui::Ui) -> Vec<Key> {
    use egui::Key as K;
    const KEYS: [(K, Key); 25] = [
        (K::ArrowUp, Key::Up),
        (K::ArrowDown, Key::Down),
        (K::ArrowLeft, Key::Left),
        (K::ArrowRight, Key::Right),
        (K::Enter, Key::Ok),
        (K::Space, Key::Ok),
        (K::Q, Key::SoftLeft),
        (K::F1, Key::SoftLeft),
        (K::E, Key::SoftRight),
        (K::F2, Key::SoftRight),
        (K::Num0, Key::Digit(0)),
        (K::Num1, Key::Digit(1)),
        (K::Num2, Key::Digit(2)),
        (K::Num3, Key::Digit(3)),
        (K::Num4, Key::Digit(4)),
        (K::Num5, Key::Digit(5)),
        (K::Num6, Key::Digit(6)),
        (K::Num7, Key::Digit(7)),
        (K::Num8, Key::Digit(8)),
        (K::Num9, Key::Digit(9)),
        (K::Minus, Key::Star),
        (K::Equals, Key::Hash),
        (K::Slash, Key::Hash),
        (K::Z, Key::Star),
        (K::X, Key::Hash),
    ];
    ui.input(|input| {
        KEYS.iter()
            .filter(|(key, _)| input.key_down(*key) || input.key_pressed(*key))
            .map(|&(_, key)| key)
            .collect()
    })
}
