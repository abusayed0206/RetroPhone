//! The power-up loop tests' wiring: the UPP test interface (TESTIF, `0x0600F000`) switches an interface
//! pin onto a GenIO data bit of the PUP block (`0x06010200`); the firmware drives one pin and reads another,
//! and the loop closes inside the UEM when the UEM register that enables it is set.
//!
//! Facts and tables from ngfxe (MPL-2.0, github.com/djr-747/ngfxe): `ngfxe-ip-upp::stwire`, `::pup`, `::testif`,
//! `ngfxe-parts::upp::TESTIF_LINES_UPP8M` and `ngfxe-parts::uem::SELFTEST_LOOPS_UEMK`, measured there on UPP8M
//! firmware. Reimplemented here; see docs/dct4-notes.md.

pub const PUP: u32 = 0x0601_0200;
pub const TESTIF: u32 = 0x0600_F000;
const TIFCTLPC: u32 = TESTIF + 0x0C; // connection-test lines 0-11
const TIFCTHPC: u32 = TESTIF + 0x0E; // lines 12+
/// Per bank: set, clear, status (pin levels) register offsets in the PUP block.
const PSR: [u32; 3] = [0x02, 0x06, 0x2C];
const PCR: [u32; 3] = [0x04, 0x08, 0x2E];
const PSTR: [u32; 3] = [0x0A, 0x0C, 0x30];
const MBUS_CR2: u32 = 0x1C; // bit 9: MBUS pad in pin-direct mode
const MBUS_SR: u32 = 0x1E; // bit 7: TX level, bit 6: RX level

/// (line, GenIO bit, driven into the UPP, UPP pin)
const LINES: [(u8, u8, bool, &str); 13] = [
    (0, 0, false, "EARDATA"),
    (1, 1, true, "MICDATA"),
    (2, 2, false, "TXID"),
    (3, 3, true, "RXID"),
    (4, 4, false, "TXQD"),
    (5, 5, true, "RXQD"),
    (6, 6, false, "AUXDA"),
    (7, 7, true, "UEMINT"),
    (8, 8, false, "SLEEPX"),
    (9, 9, true, "SLEEPCLK"),
    (12, 16, false, "GENIO29"),
    (13, 17, true, "GENIO31"),
    (14, 18, false, "GENIO30"),
];

/// Board nets: UPP pin to UEM pin (same name unless listed).
fn uem_pin(upp: &str) -> &str {
    match upp {
        "AUXDA" => "AUXD",
        "GENIO29" => "SIMCLKI",
        "GENIO31" => "SIMIODAI",
        "GENIO30" => "SIMIOCTRL",
        p => p,
    }
}

fn upp_pin(uem: &str) -> &str {
    match uem {
        "AUXD" => "AUXDA",
        "SIMCLKI" => "GENIO29",
        "SIMIODAI" => "GENIO31",
        "SIMIOCTRL" => "GENIO30",
        p => p,
    }
}

/// A loop inside the UEM: from pin, to pin, gate pin, idle level, enable (UEM register, mask, value).
struct Loop {
    from: &'static str,
    to: &'static str,
    gate: Option<&'static str>,
    idle: u8,
    cond: Option<(usize, u16, u16)>,
}

const LOOPS: [Loop; 6] = [
    Loop {
        from: "EARDATA",
        to: "MICDATA",
        gate: None,
        idle: 0,
        cond: Some((0x0A, 0x0008, 0x0008)),
    },
    Loop {
        from: "TXID",
        to: "RXID",
        gate: None,
        idle: 0,
        cond: Some((0x1B, 0x0400, 0x0400)),
    },
    Loop {
        from: "TXQD",
        to: "RXQD",
        gate: None,
        idle: 0,
        cond: Some((0x1B, 0x0400, 0x0400)),
    },
    Loop {
        from: "AUXD",
        to: "UEMINT",
        gate: None,
        idle: 0,
        cond: Some((0x0C, 0x0020, 0x0020)),
    },
    Loop {
        from: "SLEEPX",
        to: "SLEEPCLK",
        gate: None,
        idle: 0,
        cond: Some((0x0C, 0x0020, 0x0020)),
    },
    Loop {
        from: "SIMCLKI",
        to: "SIMIODAI",
        gate: Some("SIMIOCTRL"),
        idle: 1,
        cond: Some((0x0C, 0x0020, 0x0020)),
    },
];

/// The GenIO output latches and the test lines.
#[derive(Default)]
pub struct Wiring {
    pub out: [u16; 3],
    pub tif_lo: u16,
    pub tif_hi: u16,
    pub mbus_cr2: u16,
    pub mbus_sr: u16,
    pub sensed: u64,
}

impl Wiring {
    fn line_active(&self, line: u8) -> bool {
        if line < 12 {
            self.tif_lo >> line & 1 != 0
        } else {
            self.tif_hi >> (line - 12) & 1 != 0
        }
    }

    fn genio(&self, bit: u8) -> u8 {
        (self.out[bit as usize / 16] >> (bit % 16) & 1) as u8
    }

    /// Level the UPP drives on `pin` (0 when no active output line carries it).
    fn upp_out(&self, pin: &str) -> u8 {
        LINES
            .iter()
            .find(|l| !l.2 && l.3 == pin && self.line_active(l.0))
            .map_or(0, |l| self.genio(l.1))
    }

    /// Level a UPP input pin reads: through the UEM loop that drives its UEM pin.
    fn upp_in(&self, pin: &str, uem: &[u16; 32]) -> u8 {
        let target = uem_pin(pin);
        let Some(lp) = LOOPS.iter().find(|l| l.to == target) else {
            return 1;
        }; // undriven pads float high
        let enabled = lp.cond.is_none_or(|(r, m, v)| uem[r] & m == v)
            && lp.gate.is_none_or(|g| self.upp_out(upp_pin(g)) == 1);
        if enabled {
            self.upp_out(upp_pin(lp.from))
        } else {
            lp.idle
        }
    }

    /// Handles a write in the TESTIF or PUP window; false if the address is not one of ours.
    pub fn write(&mut self, addr: u32, v: u16) -> bool {
        match addr {
            TIFCTLPC => self.tif_lo = v,
            TIFCTHPC => self.tif_hi = v,
            a if (PUP..PUP + 0x50).contains(&a) => {
                let off = a - PUP;
                if let Some(b) = PSR.iter().position(|&o| o == off) {
                    self.out[b] |= v;
                } else if let Some(b) = PCR.iter().position(|&o| o == off) {
                    self.out[b] &= !v;
                } else if off == MBUS_CR2 {
                    self.mbus_cr2 = v;
                } else if off == MBUS_SR {
                    self.mbus_sr = v;
                } else {
                    return false;
                }
            }
            _ => return false,
        }
        true
    }

    /// Value of a read in the PUP window that the wiring decides; None for other registers.
    pub fn read(&mut self, addr: u32, uem: &[u16; 32]) -> Option<u16> {
        if !(PUP..PUP + 0x50).contains(&addr) {
            return None;
        }
        let off = addr - PUP;
        if let Some(bank) = PSTR.iter().position(|&o| o == off) {
            let mut v = self.out[bank];
            let mut sensed = 0;
            for l in LINES
                .iter()
                .filter(|l| l.2 && l.1 as usize / 16 == bank && self.line_active(l.0))
            {
                let lvl = self.upp_in(l.3, uem);
                sensed += 1;
                v = (v & !(1 << (l.1 % 16))) | (lvl as u16) << (l.1 % 16);
            }
            self.sensed += sensed;
            return Some(v);
        }
        if let Some(b) = PSR.iter().chain(PCR.iter()).position(|&o| o == off) {
            return Some(self.out[b % 3]);
        }
        if off == MBUS_SR {
            let mut v = self.mbus_sr;
            if self.mbus_cr2 >> 9 & 1 != 0 {
                // MBUS loop (always on): RX follows TX.
                v = (v & !0x40) | (v >> 7 & 1) << 6;
            }
            return Some(v);
        }
        if off == MBUS_CR2 {
            return Some(self.mbus_cr2);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ear_mic_loop_follows_only_when_enabled() {
        let mut w = Wiring::default();
        let mut uem = [0u16; 32];
        w.write(TIFCTLPC, 0b11); // lines 0 (EARDATA out) and 1 (MICDATA in)
        w.write(PUP + PSR[0], 1); // drive GenIO 0 high
        assert_eq!(
            w.read(PUP + PSTR[0], &uem).unwrap() & 2,
            0,
            "loop off: MICDATA idle low"
        );
        uem[0x0A] = 0x0008;
        assert_eq!(
            w.read(PUP + PSTR[0], &uem).unwrap() & 2,
            2,
            "loop on: MICDATA follows EARDATA"
        );
        w.write(PUP + PCR[0], 1);
        assert_eq!(w.read(PUP + PSTR[0], &uem).unwrap() & 2, 0);
    }
}
