//! The phone inventory: every phone another project's emulator runs, read from
//! `catalog/phones.tsv`. `tools/update_inventory.py` rebuilds that file from the emulators' repos.

use nokia_core::FirmwareEngine;

/// The copy built into the app; a newer `catalog/phones.tsv` next to the app replaces it.
pub const BUILT_IN: &str = include_str!("../../../catalog/phones.tsv");

#[derive(Debug, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub name: String,
    /// Nokia type designation such as `NHM-5`.
    pub code: String,
    pub year: Option<u16>,
    pub engine: FirmwareEngine,
    /// `runs`, `in progress` or `research`, as the emulator's own docs say.
    pub status: String,
    /// Picture path relative to `catalog/`.
    pub image: Option<String>,
}

impl Model {
    pub fn runs(&self) -> bool {
        self.status == "runs"
    }
}

/// Reads the TSV; skips comments, the header and rows for emulators this app does not know.
pub fn parse(text: &str) -> Vec<Model> {
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("id\t"))
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let [id, name, code, year, emulator, status, image] = f[..] else {
                return None;
            };
            let engine = match emulator {
                "dct3" => FirmwareEngine::Dct3,
                "ngfxe" => FirmwareEngine::Ngfxe,
                "series40" => FirmwareEngine::Series40,
                _ => return None,
            };
            Some(Model {
                id: id.into(),
                name: name.into(),
                code: code.into(),
                year: year.parse().ok(),
                engine,
                status: status.into(),
                image: (!image.is_empty()).then(|| image.into()),
            })
        })
        .collect()
}

/// What the user does after the emulator opens.
pub fn steps(model: &Model) -> Vec<String> {
    let (name, code) = (&model.name, &model.code);
    match model.engine {
        FirmwareEngine::Dct3 => vec![
            "Your web browser opens the DCT3 emulator.".into(),
            format!(
                "Choose the {name}'s firmware files there ({code}): the MCU image, the PPM language pack and the EEPROM or settings file."
            ),
            "The emulator recognises the phone from its firmware and switches it on.".into(),
        ],
        FirmwareEngine::Ngfxe => vec![
            "ngfxe opens in its own window.".into(),
            format!("On Home, open the {name} card and choose New from firmware."),
            format!(
                "Pick Nokia's installer for {code} (the .exe setup file). ngfxe unpacks it and switches the phone on."
            ),
            "Next time the phone is already listed in ngfxe.".into(),
        ],
        FirmwareEngine::Series40 => vec![
            format!("A file picker opens: choose the {name}'s .mcusw firmware ({code})."),
            "Keep its .ppm_* and .image_* files in the same folder; they load too.".into(),
            "The emulator opens in its own window.".into(),
        ],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rows_and_skips_the_rest() {
        let text = "# dct3 abc\nid\tname\tcode\tyear\temulator\tstatus\timage\n\
                    dct3-3310\tNokia 3310\tNHM-5\t2000\tdct3\truns\timages/dct3-3310.png\n\
                    x-1\tNokia X\tRM-1\t\tother\truns\t\n\
                    s40-2700\tNokia 2700\tRM-561\t\tseries40\tresearch\t\n";
        let models = parse(text);
        assert_eq!(models.len(), 2);
        assert_eq!(models[0].year, Some(2000));
        assert_eq!(models[0].image.as_deref(), Some("images/dct3-3310.png"));
        assert!(models[0].runs());
        assert_eq!(models[1].year, None);
        assert_eq!(models[1].image, None);
        assert!(!models[1].runs());
        assert_eq!(steps(&models[1]).len(), 3);
    }

    #[test]
    fn built_in_inventory_is_complete() {
        let models = parse(BUILT_IN);
        assert!(models.len() >= 40, "{} phones", models.len());
        assert!(
            models
                .iter()
                .all(|m| !m.name.is_empty() && !m.code.is_empty())
        );
    }
}
