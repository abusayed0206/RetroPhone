//! Finds DCT3 firmware in a folder and matches it to phones.
//!
//! Files are WinTesla FIASCO images: records of `0x0B`, a 24-bit big-endian address, a checksum
//! byte, a 24-bit big-endian length and a header checksum. The first record's address tells the
//! part: 0x200000 is the MCU, higher addresses are the language pack (PPM) or settings (`.pmm`).

use crate::PHONES;
use nokia_core::{FirmwareEngine, Phone};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const MCU_BASE: u32 = 0x20_0000;
const MAX_FILE: u64 = 16 * 1024 * 1024;

/// Firmware files for one phone, all from the same folder.
#[derive(Debug)]
pub struct FirmwareSet {
    pub phone: &'static Phone,
    /// Such as `06.39`, from the language pack header.
    pub version: Option<String>,
    pub mcu: PathBuf,
    /// Language packs; the player picks one (the 3210 ships seven).
    pub ppms: Vec<PathBuf>,
    /// Saved settings images (`.pmm`); may be empty.
    pub eeproms: Vec<PathBuf>,
}

/// Scans `root` and its subfolders. Unreadable files are skipped.
pub fn scan_dct3(root: &Path) -> Vec<FirmwareSet> {
    let mut by_dir: BTreeMap<PathBuf, Vec<(PathBuf, u32, Vec<u8>)>> = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(path);
            } else if meta.len() <= MAX_FILE
                && starts_with_record(&path)
                && let Ok(bytes) = fs::read(&path)
                && let Some(addr) = first_record(&bytes)
            {
                by_dir
                    .entry(dir.clone())
                    .or_default()
                    .push((path, addr, bytes));
            }
        }
    }
    by_dir.into_values().filter_map(group).collect()
}

fn group(mut files: Vec<(PathBuf, u32, Vec<u8>)>) -> Option<FirmwareSet> {
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let is_pmm = |p: &Path| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pmm"));
    let mcu = files
        .iter()
        .find(|(p, addr, _)| *addr == MCU_BASE && !is_pmm(p))?;
    let ppm: Vec<_> = files
        .iter()
        .filter(|(p, addr, _)| *addr > MCU_BASE && !is_pmm(p))
        .collect();
    // A language pack names exactly one product; an MCU image often names several.
    let phone = ppm
        .iter()
        .find_map(|(_, _, b)| only_phone(b))
        .or_else(|| only_phone(&mcu.2))?;
    let version = ppm.iter().find_map(|(_, _, b)| version(b));
    Some(FirmwareSet {
        phone,
        version,
        mcu: mcu.0.clone(),
        ppms: ppm.iter().map(|(p, _, _)| p.clone()).collect(),
        eeproms: files
            .iter()
            .filter(|(p, addr, _)| is_pmm(p) && *addr > MCU_BASE)
            .map(|(p, _, _)| p.clone())
            .collect(),
    })
}

/// Avoids reading whole installers and other large files that are not FIASCO images.
fn starts_with_record(path: &Path) -> bool {
    use std::io::Read;
    let mut first = [0u8];
    fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut first))
        .is_ok()
        && first[0] == 0x0b
}

fn first_record(b: &[u8]) -> Option<u32> {
    if b.len() < 9 || b[0] != 0x0b {
        return None;
    }
    let be24 = |i: usize| u32::from(b[i]) << 16 | u32::from(b[i + 1]) << 8 | u32::from(b[i + 2]);
    let (addr, len) = (be24(1), be24(5));
    (len as usize <= b.len() - 9 && addr >= MCU_BASE).then_some(addr)
}

fn only_phone(bytes: &[u8]) -> Option<&'static Phone> {
    let mut found = PHONES.iter().filter(|phone| {
        phone.firmware.is_some_and(|f| {
            f.engine == FirmwareEngine::Dct3 && contains(bytes, f.product_code.as_bytes())
        })
    });
    let phone = found.next()?;
    found.next().is_none().then_some(phone)
}

/// Header text such as `V 06.39\n23-12-04\nNHM-5`.
fn version(bytes: &[u8]) -> Option<String> {
    let head = &bytes[..bytes.len().min(256)];
    let at = head.windows(2).position(|w| w == b"V ")? + 2;
    let v = head.get(at..at + 5)?;
    (v[2] == b'.'
        && v.iter()
            .enumerate()
            .all(|(i, c)| i == 2 || c.is_ascii_digit()))
    .then(|| String::from_utf8_lossy(v).into_owned())
}

/// Whole codes only, so `NSM-3` does not match inside `NSM-3D`.
fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).enumerate().any(|(i, w)| {
        w == needle
            && !hay
                .get(i + needle.len())
                .is_some_and(u8::is_ascii_alphanumeric)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(addr: u32, payload: &[u8]) -> Vec<u8> {
        let len = payload.len() as u32;
        let mut r = vec![0x0b, (addr >> 16) as u8, (addr >> 8) as u8, addr as u8, 0];
        r.extend([(len >> 16) as u8, (len >> 8) as u8, len as u8, 0]);
        r.extend(payload);
        r
    }

    #[test]
    fn groups_mcu_ppm_and_settings() {
        let dir = std::env::temp_dir().join(format!("rp-fw-{}", std::process::id()));
        let pack = dir.join("pack");
        fs::create_dir_all(&pack).unwrap();
        fs::write(pack.join("A.0"), record(0x20_0000, b"code NHM-5 NHM-2")).unwrap();
        fs::write(
            pack.join("A.E"),
            record(0x34_0000, b"PPM.V 06.39\n23-12-04\nNHM-5"),
        )
        .unwrap();
        fs::write(pack.join("v.pmm"), record(0x3d_0000, b"settings")).unwrap();
        fs::write(pack.join("notes.txt"), b"not firmware").unwrap();
        let sets = scan_dct3(&dir);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(sets.len(), 1);
        let set = &sets[0];
        assert_eq!(set.phone.id, "3310");
        assert_eq!(set.version.as_deref(), Some("06.39"));
        assert!(set.mcu.ends_with("A.0"));
        assert_eq!(set.ppms.len(), 1);
        assert_eq!(set.eeproms.len(), 1);
    }

    #[test]
    fn product_codes_match_whole() {
        assert!(contains(b"x NSM-3D\n", b"NSM-3D"));
        assert!(!contains(b"x NSM-3D\n", b"NSM-3"));
        assert!(contains(b"x NSM-3", b"NSM-3"));
    }

    /// Runs on the user's own downloads in `resources/`.
    #[test]
    #[ignore]
    fn finds_all_six_packs_in_resources() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/firmware/DCT3");
        let mut ids: Vec<_> = scan_dct3(&root).iter().map(|s| s.phone.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, ["2100", "3210", "3310", "3330", "3410", "5210"]);
    }
}
