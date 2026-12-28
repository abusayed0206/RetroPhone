//! Emulator backends. Kilox runs J2ME games on native and in the browser.

#[cfg(not(target_arch = "wasm32"))]
pub mod external;

use kilox_ffi::{
    DeviceProfile, EngineConfig, EngineState, KiloxEngine, PointerAction, RunStatus, SoundBank,
};
use kilox_host::{RecordStorage, RecordStorageError};
use nokia_core::{EmulatorCore, Key, Media, Phone, Pointer, Status};
use std::sync::{Arc, Mutex, PoisonError};

/// Instructions allowed per frame, about 15 million a second at 60 Hz.
const FRAME_BUDGET: usize = 250_000;

#[derive(Default)]
struct Records {
    data: Option<Vec<u8>>,
    changed: bool,
}

#[derive(Clone)]
struct SharedRecords(Arc<Mutex<Records>>);

impl SharedRecords {
    fn lock(&self) -> std::sync::MutexGuard<'_, Records> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl RecordStorage for SharedRecords {
    fn load(&self) -> Result<Option<Vec<u8>>, RecordStorageError> {
        Ok(self.lock().data.clone())
    }

    fn save(&mut self, data: &[u8]) -> Result<(), RecordStorageError> {
        *self.lock() = Records {
            data: Some(data.to_vec()),
            changed: true,
        };
        Ok(())
    }
}

pub struct KiloxCore {
    engine: KiloxEngine,
    records: SharedRecords,
    /// Soft keys currently consumed by an on-screen command.
    command_keys: [bool; 2],
}

impl EmulatorCore for KiloxCore {
    fn load_media(media: Media, phone: &Phone) -> Result<Self, String> {
        let records = SharedRecords(Arc::new(Mutex::new(Records {
            data: media.records,
            changed: false,
        })));
        let mut config = EngineConfig::default();
        config.device_profile = if phone.touch {
            DeviceProfile::NokiaTouch
        } else {
            DeviceProfile::NokiaS40
        };
        config.key_repeat_supported = false;
        config.initial_wall_clock_millis = Some(media.unix_millis);
        config.audio_sample_rate_hz = media.audio_rate;
        config.record_storage = Some(Box::new(records.clone()));
        config.sound_bank = media
            .sound_font
            .map(|bytes| SoundBank::from_bytes(&bytes))
            .transpose()
            .map_err(|error| format!("The soundfont could not be read: {error}"))?;
        let mut engine =
            KiloxEngine::prepare_runtime(&media.game, None, 1, phone.width, phone.height, config)
                .map_err(text)?;
        engine.set_frame_budget(FRAME_BUDGET);
        Ok(Self {
            engine,
            records,
            command_keys: [false; 2],
        })
    }

    fn step_frame(&mut self, elapsed_nanos: u64) -> Result<Status, String> {
        if self.engine.is_booting() {
            let status = self.engine.boot(elapsed_nanos).map_err(text)?;
            if status != RunStatus::Complete {
                return Ok(Status::Running);
            }
        }
        let step = self.engine.step_frame(elapsed_nanos).map_err(text)?;
        Ok(if step.state == EngineState::Destroyed {
            Status::Exited
        } else {
            Status::Running
        })
    }

    fn framebuffer_rgba(&self) -> Option<(Vec<u8>, [usize; 2])> {
        let (width, height) = self.engine.framebuffer_dimensions();
        let pixels = self.engine.framebuffer_argb();
        (!pixels.is_empty()).then(|| {
            let rgba = pixels
                .iter()
                .flat_map(|pixel| {
                    let [_, r, g, b] = pixel.to_be_bytes();
                    [r, g, b, 255]
                })
                .collect();
            (rgba, [width as usize, height as usize])
        })
    }

    fn send_key_event(&mut self, key: Key, pressed: bool) -> Result<(), String> {
        let slot = match key {
            Key::SoftLeft => Some(0),
            Key::SoftRight => Some(1),
            _ => None,
        };
        // Soft keys trigger on-screen commands first; games without any get the raw key.
        if let Some(slot) = slot {
            if pressed && self.engine.activate_visible_command(slot).map_err(text)? {
                self.command_keys[slot] = true;
                return Ok(());
            }
            if !pressed && std::mem::take(&mut self.command_keys[slot]) {
                return Ok(());
            }
        }
        self.engine.send_key(key.code(), pressed).map_err(text)
    }

    fn send_pointer_event(&mut self, x: i32, y: i32, action: Pointer) -> Result<(), String> {
        let action = match action {
            Pointer::Pressed => PointerAction::Pressed,
            Pointer::Dragged => PointerAction::Dragged,
            Pointer::Released => PointerAction::Released,
        };
        self.engine.send_pointer(x, y, action).map_err(text)
    }

    fn pull_audio(&mut self, out: &mut [i16]) {
        self.engine.pull_audio_pcm(out);
    }

    fn save_state(&mut self) -> Result<Option<Vec<u8>>, String> {
        if self.engine.is_booting() {
            return Ok(None);
        }
        self.engine.save_state().map(Some).map_err(text)
    }

    fn load_state(&mut self, state: &[u8]) -> Result<(), String> {
        self.engine.load_state(state).map_err(text)?;
        self.command_keys = [false; 2];
        Ok(())
    }

    fn take_records(&mut self) -> Option<Vec<u8>> {
        let mut records = self.records.lock();
        std::mem::take(&mut records.changed)
            .then(|| records.data.clone())
            .flatten()
    }
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}
