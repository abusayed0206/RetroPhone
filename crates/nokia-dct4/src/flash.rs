//! Flash data part (settings, file system, content) with the Intel-style command set.
//!
//! The firmware identifies the chip (`0x90` ID, `0x98` CFI) and then programs and erases blocks.
//! Both the descrambled and the raw view (address + 0x0800_0000) show the same bytes here; the
//! data part is not descrambled by the phone (assumption, see docs/dct4-notes.md).

/// One flash chip as the firmware sees it through the data part.
pub struct FlashChip {
    /// Bytes from `base`; erased bytes are 0xFF.
    pub data: Vec<u8>,
    pub base: u32,
    /// Maker, device, and any further ID words.
    pub id: Vec<u16>,
    /// CFI word address to value.
    pub cfi: Vec<(u16, u16)>,
    mode: Mode,
    seq: Seq,
    left: u32,
    pub programmed_words: u64,
    pub erased_blocks: u64,
    /// Status reads still to report busy after an erase or program (real chips take a while, and
    /// the 2600c-2 driver waits until it has seen busy once: RAM routine 0x102C).
    busy: std::cell::Cell<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Array,
    Id,
    Cfi,
    Status,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Seq {
    None,
    Program,
    Erase,
    Lock,
    BufCount,
    BufData,
    BufConfirm,
}

const BLOCK: usize = 0x1_0000;

impl FlashChip {
    pub fn new(base: u32, data: Vec<u8>, id: Vec<u16>, cfi: Vec<(u16, u16)>) -> Self {
        FlashChip {
            data,
            base,
            id,
            cfi,
            mode: Mode::Array,
            seq: Seq::None,
            left: 0,
            programmed_words: 0,
            erased_blocks: 0,
            busy: std::cell::Cell::new(0),
        }
    }

    pub fn contains(&self, addr: u32) -> bool {
        addr.wrapping_sub(self.base) < self.data.len() as u32
    }

    /// `size` is 1, 2 or 4 bytes; returns the big-endian value.
    pub fn read(&self, addr: u32, size: usize) -> u32 {
        let off = addr.wrapping_sub(self.base) as usize;
        let word = (off >> 1) as u16;
        match self.mode {
            Mode::Id => self.id.get(word as usize & 0xFF).copied().unwrap_or(0) as u32,
            Mode::Cfi => self
                .cfi
                .iter()
                .find(|(w, _)| *w == word & 0xFF)
                .map_or(0, |(_, v)| *v as u32),
            Mode::Status => {
                let n = self.busy.get();
                if n > 0 {
                    self.busy.set(n - 1);
                    0x00
                } else {
                    0x80
                }
            }
            Mode::Array => self.data.get(off..off + size).map_or(0xFFFF_FFFF, |b| {
                b.iter().fold(0u32, |acc, &x| acc << 8 | x as u32)
            }),
        }
    }

    pub fn write(&mut self, addr: u32, size: usize, value: u32) {
        let off = addr.wrapping_sub(self.base) as usize;
        let cmd = value as u8;
        match self.seq {
            Seq::Program => {
                self.program(off, size, value);
                self.seq = Seq::None;
                self.mode = Mode::Status;
            }
            Seq::BufCount => {
                self.left = (value & 0xFFFF) + 1;
                self.seq = Seq::BufData;
            }
            Seq::BufData => {
                self.program(off, size, value);
                self.left -= 1;
                if self.left == 0 {
                    self.seq = Seq::BufConfirm;
                }
            }
            Seq::BufConfirm | Seq::Lock => {
                self.seq = Seq::None;
                self.mode = Mode::Status;
            }
            Seq::Erase => {
                if cmd == 0xD0 {
                    let start = off & !(BLOCK - 1);
                    let end = (start + BLOCK).min(self.data.len());
                    if start < end {
                        self.data[start..end].fill(0xFF);
                        self.erased_blocks += 1;
                        self.busy.set(4);
                    }
                }
                self.seq = Seq::None;
                self.mode = Mode::Status;
            }
            Seq::None => match cmd {
                0x40 | 0x10 => (self.seq, self.mode) = (Seq::Program, Mode::Status),
                0xE8 => (self.seq, self.mode) = (Seq::BufCount, Mode::Status),
                0x20 => (self.seq, self.mode) = (Seq::Erase, Mode::Status),
                0x60 => (self.seq, self.mode) = (Seq::Lock, Mode::Status),
                0x90 => self.mode = Mode::Id,
                0x98 => self.mode = Mode::Cfi,
                0x70 => self.mode = Mode::Status,
                0xFF | 0xF0 => self.mode = Mode::Array,
                _ => {}
            },
        }
    }

    fn program(&mut self, off: usize, size: usize, value: u32) {
        if let Some(dst) = self.data.get_mut(off..off + size) {
            for (i, d) in dst.iter_mut().enumerate() {
                *d &= (value >> (8 * (size - 1 - i))) as u8; // flash only clears bits
            }
            self.programmed_words += 1;
            self.busy.set(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_program_erase() {
        let mut f = FlashChip::new(
            0x0200_0000,
            vec![0xFF; 0x2_0000],
            vec![0x89, 0x8981],
            vec![(0x15, 0x39)],
        );
        f.write(0x0200_0000, 2, 0x90);
        assert_eq!(f.read(0x0200_0002, 2), 0x8981);
        f.write(0x0200_0000, 2, 0x98);
        assert_eq!(f.read(0x0200_002A, 2), 0x39);
        f.write(0x0200_0000, 2, 0x40);
        f.write(0x0200_0010, 2, 0x1234);
        f.write(0x0200_0000, 2, 0xFF);
        assert_eq!(f.read(0x0200_0010, 2), 0x1234);
        f.write(0x0200_0000, 2, 0x20);
        f.write(0x0200_0000, 2, 0xD0);
        f.write(0x0200_0000, 2, 0xFF);
        assert_eq!(f.read(0x0200_0010, 2), 0xFFFF);
    }
}
