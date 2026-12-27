//! Display controller of the 2600c-2 ("SUEZ" in the firmware), fed through the serial interface:
//! CBUS block + 0x1A takes command bytes, + 0x1C data bytes (by the CPU or by DMA).
//!
//! The commands seen are the usual display-controller set: 0x11 sleep out, 0x36 memory access control,
//! 0x3A pixel format (0x05 = 16-bit RGB565), 0x2D colour table, 0x2A / 0x2B column / row window,
//! 0x2C memory write. Window parameters are taken as four bytes: start high, start low, end high,
//! end low (shortcut: unverified for this controller; check against a real screen).

pub const RAM_W: usize = 132;
pub const RAM_H: usize = 162;

pub struct Lcd {
    /// Controller memory, RGB565, row-major.
    pub ram: Vec<u16>,
    cmd: u8,
    params: Vec<u8>,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    x: usize,
    y: usize,
    half: Option<u8>,
    /// Commands received, with up to 8 parameter bytes, for reports.
    pub history: Vec<(u8, Vec<u8>)>,
    pub pixels_written: u64,
}

impl Default for Lcd {
    fn default() -> Self {
        Lcd {
            ram: vec![0; RAM_W * RAM_H],
            cmd: 0,
            params: Vec::new(),
            x0: 0,
            x1: RAM_W - 1,
            y0: 0,
            y1: RAM_H - 1,
            x: 0,
            y: 0,
            half: None,
            history: Vec::new(),
            pixels_written: 0,
        }
    }
}

impl Lcd {
    pub fn command(&mut self, c: u8) {
        self.cmd = c;
        self.params.clear();
        self.half = None;
        if c == 0x2C {
            self.x = self.x0;
            self.y = self.y0;
        }
        if self.history.len() < 2000 {
            self.history.push((c, Vec::new()));
        }
    }

    pub fn data(&mut self, b: u8) {
        if let Some(last) = self.history.last_mut()
            && last.1.len() < 8
        {
            last.1.push(b);
        }
        match self.cmd {
            0x2C => {
                let Some(hi) = self.half.take() else {
                    self.half = Some(b);
                    return;
                };
                let px = (hi as u16) << 8 | b as u16;
                if self.x < RAM_W && self.y < RAM_H {
                    self.ram[self.y * RAM_W + self.x] = px;
                }
                self.pixels_written += 1;
                self.x += 1;
                if self.x > self.x1 {
                    self.x = self.x0;
                    self.y += 1;
                    if self.y > self.y1 {
                        self.y = self.y0;
                    }
                }
            }
            0x2A | 0x2B => {
                self.params.push(b);
                if self.params.len() == 4 {
                    let p = &self.params;
                    let start = (p[0] as usize) << 8 | p[1] as usize;
                    let end = (p[2] as usize) << 8 | p[3] as usize;
                    if self.cmd == 0x2A {
                        (self.x0, self.x1) = (start.min(RAM_W - 1), end.min(RAM_W - 1));
                    } else {
                        (self.y0, self.y1) = (start.min(RAM_H - 1), end.min(RAM_H - 1));
                    }
                }
            }
            _ => {}
        }
    }

    /// The whole controller memory as 8-bit RGB.
    pub fn rgb(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.ram.len() * 3);
        for &p in &self.ram {
            out.push(((p >> 11) as u8) << 3 | (p >> 13) as u8);
            out.push(((p >> 5 & 0x3F) as u8) << 2 | (p >> 9 & 3) as u8);
            out.push(((p & 0x1F) as u8) << 3 | (p >> 2 & 7) as u8);
        }
        out
    }
}

/// Minimal PNG writer (stored deflate blocks, no compression): enough for screenshots.
pub fn png(width: usize, height: usize, rgb: &[u8], scale: usize) -> Vec<u8> {
    fn crc(data: &[u8]) -> u32 {
        let mut c = 0xFFFF_FFFFu32;
        for &b in data {
            c ^= b as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 {
                    0xEDB8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend((data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend(data);
        out.extend(&body);
        out.extend(crc(&body).to_be_bytes());
    }
    let (w, h) = (width * scale, height * scale);
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        for x in 0..w {
            let i = ((y / scale) * width + x / scale) * 3;
            raw.extend(&rgb[i..i + 3]);
        }
    }
    let mut z = vec![0x78, 0x01];
    for (i, block) in raw.chunks(0xFFFF).enumerate() {
        let last = (i + 1) * 0xFFFF >= raw.len();
        z.push(last as u8);
        z.extend((block.len() as u16).to_le_bytes());
        z.extend((!(block.len() as u16)).to_le_bytes());
        z.extend(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend((b << 16 | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = (w as u32).to_be_bytes().to_vec();
    ihdr.extend((h as u32).to_be_bytes());
    ihdr.extend([8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_and_pixels() {
        let mut l = Lcd::default();
        l.command(0x2A);
        for b in [0, 2, 0, 3] {
            l.data(b);
        }
        l.command(0x2B);
        for b in [0, 1, 0, 1] {
            l.data(b);
        }
        l.command(0x2C);
        for b in [0xF8, 0x00, 0x07, 0xE0] {
            l.data(b);
        }
        assert_eq!(l.ram[RAM_W + 2], 0xF800);
        assert_eq!(l.ram[RAM_W + 3], 0x07E0);
        let p = png(2, 1, &[255, 0, 0, 0, 255, 0], 1);
        assert_eq!(&p[1..4], b"PNG");
    }
}
