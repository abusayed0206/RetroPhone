//! Contracts shared by the UI and every emulator backend.

/// A physical key on a Nokia handset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Ok,
    SoftLeft,
    SoftRight,
    Digit(u8),
    Star,
    Hash,
}

impl Key {
    pub const ALL: [Self; 19] = [
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::Ok,
        Self::SoftLeft,
        Self::SoftRight,
        Self::Digit(0),
        Self::Digit(1),
        Self::Digit(2),
        Self::Digit(3),
        Self::Digit(4),
        Self::Digit(5),
        Self::Digit(6),
        Self::Digit(7),
        Self::Digit(8),
        Self::Digit(9),
        Self::Star,
        Self::Hash,
    ];

    /// Key code Nokia's Java runtime reports to `Canvas.keyPressed`.
    pub fn code(self) -> i32 {
        match self {
            Self::Up => -1,
            Self::Down => -2,
            Self::Left => -3,
            Self::Right => -4,
            Self::Ok => -5,
            Self::SoftLeft => -6,
            Self::SoftRight => -7,
            Self::Digit(n) => i32::from(b'0') + i32::from(n),
            Self::Star => i32::from(b'*'),
            Self::Hash => i32::from(b'#'),
        }
    }
}

/// A Nokia handset: a target for J2ME games, a firmware to boot, or both.
#[derive(Debug, PartialEq, Eq)]
pub struct Phone {
    /// Stable identifier used in saved data.
    pub id: &'static str,
    pub name: &'static str,
    pub year: u16,
    pub width: u32,
    pub height: u32,
    pub touch: bool,
    pub family: Family,
    /// Runs `.jar` games (through Kilox).
    pub java: bool,
    /// How its own firmware boots, if any engine can boot it.
    pub firmware: Option<Firmware>,
}

/// Platform generation, used to group phones in the catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Dct3,
    Series40,
    S60,
}

/// A firmware engine and the product code (type designation) it is matched by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Firmware {
    pub engine: FirmwareEngine,
    /// Nokia type designation such as `NHM-5`; firmware files carry it.
    pub product_code: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FirmwareEngine {
    /// djr-747/nokia-dct3-emulator; its browser build is served locally and opened.
    Dct3,
    /// EKA2L1, run as a child process.
    Eka2l1,
    /// Our own DCT4 engine (UPP ASIC, ARM7TDMI), being built: docs/ROADMAP.md track N-DCT4.
    Dct4,
    /// defteame/ngfxe, the open DCT4 emulator; its desktop app is started as a program.
    Ngfxe,
    /// lori47/nokia-series40-emulator (c3emu fork) for BB5 phones, started as a program.
    Series40,
}

impl FirmwareEngine {
    /// Another project's emulator, which the desktop app starts as its own program.
    pub fn external(self) -> bool {
        matches!(
            self,
            FirmwareEngine::Dct3 | FirmwareEngine::Ngfxe | FirmwareEngine::Series40
        )
    }

    /// Name shown in the catalog.
    pub fn name(self) -> &'static str {
        match self {
            FirmwareEngine::Dct3 => "DCT3 emulator",
            FirmwareEngine::Eka2l1 => "EKA2L1",
            FirmwareEngine::Dct4 => "RetroPhone DCT4",
            FirmwareEngine::Ngfxe => "ngfxe",
            FirmwareEngine::Series40 => "Series 40 emulator",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    Pressed,
    Dragged,
    Released,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    /// The game closed itself.
    Exited,
}

/// Everything needed to start a game.
pub struct Media {
    pub game: Vec<u8>,
    /// Records the game itself saved earlier, such as high scores.
    pub records: Option<Vec<u8>>,
    /// SF2 bank used for MIDI music.
    pub sound_font: Option<Vec<u8>>,
    /// Current Unix time, for games that show a clock.
    pub unix_millis: i64,
    /// Sample rate wanted from [`EmulatorCore::pull_audio`].
    pub audio_rate: u32,
}

/// A running game. Errors are messages for the player.
pub trait EmulatorCore {
    fn load_media(media: Media, phone: &Phone) -> Result<Self, String>
    where
        Self: Sized;
    fn step_frame(&mut self, elapsed_nanos: u64) -> Result<Status, String>;
    /// Opaque RGBA rows with their width and height, or `None` before the first frame.
    fn framebuffer_rgba(&self) -> Option<(Vec<u8>, [usize; 2])>;
    fn send_key_event(&mut self, key: Key, pressed: bool) -> Result<(), String>;
    fn send_pointer_event(&mut self, x: i32, y: i32, action: Pointer) -> Result<(), String>;
    /// Fills `out` with interleaved stereo samples.
    fn pull_audio(&mut self, out: &mut [i16]);
    /// `None` while the game is still starting.
    fn save_state(&mut self) -> Result<Option<Vec<u8>>, String>;
    /// Leaves the running game untouched on error.
    fn load_state(&mut self, state: &[u8]) -> Result<(), String>;
    /// Returns the game's own records if they changed since the last call.
    fn take_records(&mut self) -> Option<Vec<u8>>;
}
