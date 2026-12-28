//! Identifies imported games and matches them to Nokia handsets.

pub mod firmware;
pub mod inventory;

use nokia_core::{Family, Firmware, FirmwareEngine, Phone};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// Ordered oldest first; the library lists them in this order.
pub const PHONES: [Phone; 51] = [
    dct3("5110", "Nokia 5110", 1998, 84, 48, "NSE-1"),
    dct3("5130", "Nokia 5130", 1998, 84, 48, "NSK-1"),
    dct3("5190", "Nokia 5190", 1998, 84, 48, "NSB-1"),
    dct3("6110", "Nokia 6110", 1998, 84, 48, "NSE-3"),
    dct3("6130", "Nokia 6130", 1998, 84, 48, "NSK-3"),
    dct3("6150", "Nokia 6150", 1998, 84, 48, "NSM-1"),
    dct3("6190", "Nokia 6190", 1998, 84, 48, "NSB-3"),
    dct3("8810", "Nokia 8810", 1998, 84, 48, "NSE-6"),
    dct3("3210", "Nokia 3210", 1999, 84, 48, "NSE-8"),
    dct3("5110i", "Nokia 5110i", 1999, 84, 48, "NSE-2"),
    dct3("7110", "Nokia 7110", 1999, 96, 65, "NSE-5"),
    dct3("8210", "Nokia 8210", 1999, 84, 48, "NSM-3"),
    dct3("8850", "Nokia 8850", 1999, 84, 48, "NSM-2"),
    dct3("3310", "Nokia 3310", 2000, 84, 48, "NHM-5"),
    dct3("3390", "Nokia 3390", 2000, 84, 48, "NPB-1"),
    dct3("6210", "Nokia 6210", 2000, 96, 60, "NPE-3"),
    dct3("6250", "Nokia 6250", 2000, 96, 60, "NHM-3"),
    dct3("8250", "Nokia 8250", 2000, 84, 48, "NSM-3D"),
    dct3("8290", "Nokia 8290", 2000, 84, 48, "NSB-7"),
    dct3("8855", "Nokia 8855", 2000, 84, 48, "NSM-4"),
    dct3("8890", "Nokia 8890", 2000, 84, 48, "NSB-6"),
    dct3("3330", "Nokia 3330", 2001, 84, 48, "NHM-6"),
    dct3("5510", "Nokia 5510", 2001, 84, 48, "NPM-5"),
    ngfxe("8310", "Nokia 8310", 2001, 84, 48, "NHM-7"),
    dct3("2100", "Nokia 2100", 2002, 96, 65, "NAM-2"),
    // Same NHM-5 image as the 3310; the emulator tells them apart by EEPROM, so files match the 3310.
    dct3("3315", "Nokia 3315", 2002, 84, 48, "NHM-5NY"),
    dct3("3350", "Nokia 3350", 2002, 96, 65, "NHM-9"),
    Phone {
        java: true,
        ..dct3("3410", "Nokia 3410", 2002, 96, 65, "NHM-2")
    },
    dct3("3610", "Nokia 3610", 2002, 96, 65, "NAM-1"),
    dct3("5210", "Nokia 5210", 2002, 84, 48, "NSM-5"),
    java("6610", "Nokia 6610", 2002, 128, 128, Family::Series40),
    ngfxe("1100", "Nokia 1100", 2003, 96, 65, "RH-18"),
    Phone {
        java: true,
        ..ngfxe("3100", "Nokia 3100", 2003, 128, 128, "RH-19")
    },
    ngfxe("6220", "Nokia 6220", 2003, 128, 128, "RH-20"),
    ngfxe("7250i", "Nokia 7250i", 2003, 128, 128, "NHL-4JX"),
    s60("ngage", "Nokia N-Gage", 2003, 176, 208, "NEM-4"),
    ngfxe("3220", "Nokia 3220", 2004, 128, 128, "RH-37"),
    ngfxe("5140", "Nokia 5140", 2004, 128, 128, "NPL-5"),
    ngfxe("6610i", "Nokia 6610i", 2004, 128, 128, "RM-37"),
    ngfxe("2300", "Nokia 2300", 2005, 96, 65, "RM-4"),
    ngfxe("6020", "Nokia 6020", 2005, 128, 128, "RM-30"),
    java("6230i", "Nokia 6230i", 2005, 208, 208, Family::Series40),
    Phone {
        firmware: eka2l1("RM-84"),
        ..java("n70", "Nokia N70", 2005, 176, 208, Family::S60)
    },
    ngfxe("1600", "Nokia 1600", 2006, 96, 68, "RH-64"),
    java("6300", "Nokia 6300", 2007, 240, 320, Family::Series40),
    Phone {
        firmware: eka2l1("RM-159"),
        ..java("n95", "Nokia N95", 2007, 240, 320, Family::S60)
    },
    Phone {
        firmware: eka2l1("RM-346"),
        ..java("e71", "Nokia E71", 2008, 320, 240, Family::S60)
    },
    Phone {
        touch: true,
        firmware: eka2l1("RM-356"),
        ..java(
            "5800",
            "Nokia 5800 XpressMusic",
            2008,
            360,
            640,
            Family::S60,
        )
    },
    // Series 40 5th Edition Lite on the DCT4-generation UPP8M chip (RM-340 service manual, p.150).
    Phone {
        firmware: Some(Firmware {
            engine: FirmwareEngine::Dct4,
            product_code: "RM-340",
        }),
        ..java(
            "2600c",
            "Nokia 2600 classic",
            2008,
            128,
            160,
            Family::Series40,
        )
    },
    s40emu("c3-00", "Nokia C3-00", 2010, 320, 240, "RM-614"),
    s40emu("x2-01", "Nokia X2-01", 2011, 320, 240, "RM-709"),
];

const fn java(
    id: &'static str,
    name: &'static str,
    year: u16,
    width: u32,
    height: u32,
    family: Family,
) -> Phone {
    Phone {
        id,
        name,
        year,
        width,
        height,
        touch: false,
        family,
        java: true,
        firmware: None,
    }
}

const fn dct3(
    id: &'static str,
    name: &'static str,
    year: u16,
    width: u32,
    height: u32,
    product_code: &'static str,
) -> Phone {
    Phone {
        java: false,
        firmware: Some(Firmware {
            engine: FirmwareEngine::Dct3,
            product_code,
        }),
        ..java(id, name, year, width, height, Family::Dct3)
    }
}

const fn s60(
    id: &'static str,
    name: &'static str,
    year: u16,
    width: u32,
    height: u32,
    product_code: &'static str,
) -> Phone {
    Phone {
        java: false,
        firmware: eka2l1(product_code),
        ..java(id, name, year, width, height, Family::S60)
    }
}

/// shortcut: the 1100, 1600, 2300 and 8310 are not Series 40, but no code groups by family yet.
const fn ngfxe(
    id: &'static str,
    name: &'static str,
    year: u16,
    width: u32,
    height: u32,
    product_code: &'static str,
) -> Phone {
    Phone {
        java: false,
        firmware: Some(Firmware {
            engine: FirmwareEngine::Ngfxe,
            product_code,
        }),
        ..java(id, name, year, width, height, Family::Series40)
    }
}

const fn s40emu(
    id: &'static str,
    name: &'static str,
    year: u16,
    width: u32,
    height: u32,
    product_code: &'static str,
) -> Phone {
    Phone {
        java: false,
        firmware: Some(Firmware {
            engine: FirmwareEngine::Series40,
            product_code,
        }),
        ..java(id, name, year, width, height, Family::Series40)
    }
}

const fn eka2l1(product_code: &'static str) -> Option<Firmware> {
    Some(Firmware {
        engine: FirmwareEngine::Eka2l1,
        product_code,
    })
}

/// Phones that run `.jar` games.
pub fn java_phones() -> impl Iterator<Item = &'static Phone> {
    PHONES.iter().filter(|phone| phone.java)
}

pub fn phone_by_id(id: &str) -> Option<&'static Phone> {
    PHONES.iter().find(|phone| phone.id == id)
}

const MAX_MANIFEST: u64 = 256 * 1024;
const MAX_ICON: u64 = 1024 * 1024;

#[derive(Debug)]
pub struct Game {
    /// SHA-256 of the JAR in hex; identifies the exact dump.
    pub id: String,
    pub title: String,
    pub vendor: String,
    pub version: String,
    /// Raw icon file, normally PNG.
    pub icon: Option<Vec<u8>>,
    /// Handset whose screen best fits the game.
    pub phone: &'static Phone,
}

/// Reads a J2ME `.jar`. `file_name` only helps guess the screen size.
pub fn read_jar(file_name: &str, bytes: &[u8]) -> Result<Game, String> {
    let mut zip = ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| "This is not a readable .jar file.".to_owned())?;
    let manifest = read_entry(&mut zip, "META-INF/MANIFEST.MF", MAX_MANIFEST)
        .ok_or("This .jar has no manifest, so it is not a phone game.")?;
    let manifest = parse_manifest(&String::from_utf8_lossy(&manifest));
    let get = |key: &str| {
        manifest
            .get(key)
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
    };
    // MIDlet-1 is "name, icon, class".
    let midlet = get("midlet-1").ok_or("This .jar is a Java program, but not a phone game.")?;
    let mut midlet = midlet.split(',').map(str::trim);
    let midlet_name = midlet.next().filter(|name| !name.is_empty());
    let midlet_icon = midlet.next().filter(|icon| !icon.is_empty());

    let icon = get("midlet-icon")
        .into_iter()
        .chain(midlet_icon)
        .find_map(|path| read_entry(&mut zip, path.trim_start_matches('/'), MAX_ICON));
    let size = [
        "nokia-midlet-original-display-size",
        "nokia-midlet-target-display-size",
    ]
    .into_iter()
    .find_map(|key| parse_size(get(key)?, ','))
    .or_else(|| size_in_name(file_name));

    Ok(Game {
        id: Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
        title: get("midlet-name")
            .or(midlet_name)
            .unwrap_or(file_name)
            .to_owned(),
        vendor: get("midlet-vendor").unwrap_or("Unknown maker").to_owned(),
        version: get("midlet-version").unwrap_or_default().to_owned(),
        icon,
        phone: phone_for(size),
    })
}

fn read_entry(zip: &mut ZipArchive<Cursor<&[u8]>>, path: &str, limit: u64) -> Option<Vec<u8>> {
    // Old packers disagree about the case of META-INF.
    let name = zip
        .file_names()
        .filter_map(Result::ok)
        .find(|name| name.eq_ignore_ascii_case(path))?
        .into_owned();
    let mut out = Vec::new();
    zip.by_name(&name)
        .ok()?
        .take(limit + 1)
        .read_to_end(&mut out)
        .ok()?;
    (out.len() as u64 <= limit).then_some(out)
}

/// Keys are lowercased; lines starting with a space continue the previous one.
fn parse_manifest(text: &str) -> HashMap<String, String> {
    let mut entries: Vec<(String, String)> = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        if let Some(rest) = line.strip_prefix(' ') {
            if let Some((_, value)) = entries.last_mut() {
                value.push_str(rest);
            }
        } else if let Some((key, value)) = line.split_once(':') {
            entries.push((
                key.trim().to_ascii_lowercase(),
                value.trim_start().to_owned(),
            ));
        }
    }
    entries.into_iter().collect()
}

fn parse_size(text: &str, separator: char) -> Option<(u32, u32)> {
    let (width, height) = text.split_once(separator)?;
    Some((width.trim().parse().ok()?, height.trim().parse().ok()?))
}

/// Finds sizes such as `Snake_240x320.jar`, or a lone screen width as in `Snake-128.jar`.
fn size_in_name(name: &str) -> Option<(u32, u32)> {
    let name = name.to_ascii_lowercase();
    name.split(|c: char| !c.is_ascii_digit() && c != 'x')
        .find_map(|part| parse_size(part, 'x').filter(|&(w, h)| w >= 84 && h >= 48))
        .or_else(|| {
            // The first part is the title, which may be a number itself.
            name.split(['-', '_', '.']).skip(1).find_map(|part| {
                let width: u32 = part.parse().ok()?;
                let phone = java_phones().find(|phone| phone.width == width)?;
                Some((phone.width, phone.height))
            })
        })
}

fn phone_for(size: Option<(u32, u32)>) -> &'static Phone {
    // 240x320 was the most common target, so it is the fallback too.
    let (width, height) = size.unwrap_or((240, 320));
    java_phones()
        .min_by_key(|phone| phone.width.abs_diff(width) + phone.height.abs_diff(height))
        .expect("some phones run Java")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::{SimpleFileOptions, ZipWriter};

    fn jar(files: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, body) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn reads_title_icon_and_screen_size() {
        let bytes = jar(&[
            (
                "meta-inf/manifest.mf",
                "MIDlet-1: Snake, /i.png, S\r\nMIDlet-Name: Very Long\r\n  Snake\r\nMIDlet-Vendor: Me\r\nNokia-MIDlet-Original-Display-Size: 128, 128\r\n",
            ),
            ("i.png", "icon"),
        ]);
        let game = read_jar("snake_240x320.jar", &bytes).unwrap();
        assert_eq!(game.title, "Very Long Snake");
        assert_eq!(game.vendor, "Me");
        assert_eq!(game.icon.as_deref(), Some(&b"icon"[..]));
        assert_eq!(game.phone.id, "6610");
        assert_eq!(game.id.len(), 64);
    }

    #[test]
    fn picks_phone_from_file_name_then_default() {
        let bytes = jar(&[("META-INF/MANIFEST.MF", "MIDlet-1: A,,A\n")]);
        let phone = |name| read_jar(name, &bytes).unwrap().phone.id;
        assert_eq!(phone("game-176x208-v1.0.jar"), "n70");
        assert_eq!(phone("game_2x4.jar"), "6300");
        assert_eq!(phone("game-128.jar"), "6610");
        assert_eq!(phone("game_360_demo.jar"), "5800");
        assert_eq!(phone("128-game.jar"), "6300");
        assert_eq!(phone("game.jar"), "6300");
    }

    #[test]
    fn every_phone_runs_java_or_boots() {
        for phone in &PHONES {
            assert!(
                phone.java || phone.firmware.is_some(),
                "{} has no engine",
                phone.id
            );
            assert_eq!(
                phone_by_id(phone.id),
                Some(phone),
                "duplicate id {}",
                phone.id
            );
        }
        assert!(PHONES.windows(2).all(|w| w[0].year <= w[1].year));
        let dct3 = PHONES.iter().filter(|p| p.family == Family::Dct3).count();
        assert_eq!(dct3, 29);
        let ngfxe = PHONES
            .iter()
            .filter(|p| {
                p.firmware
                    .is_some_and(|f| f.engine == FirmwareEngine::Ngfxe)
            })
            .count();
        assert_eq!(ngfxe, 11);
    }

    #[test]
    fn rejects_other_files() {
        assert!(read_jar("a.jar", b"nope").is_err());
        assert!(read_jar("a.jar", &jar(&[("a", "b")])).is_err());
        assert!(
            read_jar(
                "a.jar",
                &jar(&[("META-INF/MANIFEST.MF", "Main-Class: A\n")])
            )
            .is_err()
        );
    }
}
