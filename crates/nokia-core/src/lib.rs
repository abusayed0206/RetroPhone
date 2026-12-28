//! Types shared by the inventory and the launcher.

/// Another project's emulator that RetroPhone opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FirmwareEngine {
    /// djr-747/nokia-dct3-emulator; its browser build is served locally and opened.
    Dct3,
    /// defteame/ngfxe; its desktop app is started.
    Ngfxe,
    /// lori47/nokia-series40-emulator (based on androettop/c3emu); started on a chosen firmware.
    Series40,
}

impl FirmwareEngine {
    /// Name shown in the app.
    pub fn name(self) -> &'static str {
        match self {
            FirmwareEngine::Dct3 => "DCT3 emulator",
            FirmwareEngine::Ngfxe => "ngfxe",
            FirmwareEngine::Series40 => "Series 40 emulator",
        }
    }
}
