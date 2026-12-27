//! Memory map and device registers of a DCT4 / DCT4+ phone, as found with tools/dct4_probe.py.
//! All memory is big-endian. Addresses and reasons are in docs/dct4-notes.md.

use crate::flash::FlashChip;
use crate::lcd::Lcd;
use crate::selftest::Wiring;
use std::collections::BTreeMap;

pub const FLASH: u32 = 0x0100_0000;
pub const FLASH_END: u32 = 0x0300_0000; // 32 MB space (TIKU phones use up to 0x02FFFFFF)
pub const RAW_ALIAS: u32 = 0x0800_0000; // same flash, not descrambled
pub const ROM: u32 = 0x0084_0000;
pub const ROM_END: u32 = 0x0090_0000;
const CTSI: u32 = 0x0601_0000; // reset / clock control; +2 bits 3-6 = clock mode
const CBUS: u32 = 0x0601_0400; // serial bus to the UEM power chip
const UEM_ADC_RESULT: u8 = 0x1A;
const DMA: u32 = 0x0610_0000; // DMA controller; channel n registers at DMA + 0x10 * n (n >= 1)
/// CTSI, the interrupt controller and MCU timer (facts from ngfxe's `ngfxe-ip-upp::ctsi`, MPL-2.0, and the
/// 2600c-2 dispatcher 0x010831BC). Group g: pending latch (write 1 to clear) at IIDR, mask set (disable) at
/// +0x08+4g, mask clear (enable; reads back the enabled bits) at +0x0A+4g. Groups 0-1 are FIQ, 2-6 IRQ.
const IIDR: [u32; 7] = [0x00B8, 0x00BA, 0x0100, 0x0102, 0x0104, 0x0106, 0x0108];
const IMMR: u32 = CTSI + 0x24; // IRQ master command: 0x10 depth+1, 0x08 depth-1, 0x04 depth 0
const IMMCVR: u32 = CTSI + 0x26; // IRQ-disable nesting depth
const FMMR: u32 = CTSI + 0x28;
const FMMCVR: u32 = CTSI + 0x2A;
const MTPCR: u32 = CTSI + 0x112; // MCU timer prescale counter (counts down from MTPLR)
const MTPLR: u32 = CTSI + 0x114; // prescaler load (firmware writes 0x9F: divide by 160)
const MTCR: u32 = CTSI + 0x116; // free-running 16-bit counter
const MTITR: u32 = CTSI + 0x118; // match: the OS tick fires when MTCR reaches it
/// Group 2 bits 14-11: level-high MCU software interrupts, pending whenever read.
const SWINT: u16 = 0x7800;
/// OS tick (source 0x408): group 2 bit 7.
pub const IRQ_OS_TICK: (usize, u16) = (2, 1 << 7);
/// 1 ms call timer (source 0x40F): group 2 bit 0, raised every millisecond while enabled.
pub const IRQ_CALL_TIMER: (usize, u16) = (2, 1 << 0);
/// DMA done: group 2 bit 6 (handler 0x01082F1D); raised this many instructions after a transfer.
pub const IRQ_DMA: (usize, u16) = (2, 1 << 6);
const DMA_IRQ_DELAY: u64 = 2_000;
const LCD_CMD: u32 = CBUS + 0x1A; // display serial interface: command byte
const LCD_DATA: u32 = CBUS + 0x1C; // display serial interface: data byte

/// Settings that differ between phones.
#[derive(Clone, Debug)]
pub struct Config {
    /// Flash ID words the chip answers (maker, device, ...).
    pub flash_id: Vec<u16>,
    /// CFI word address to value.
    pub flash_cfi: Vec<(u16, u16)>,
    /// UEM registers at power-on (reg 0x1F bit 1 = power key held).
    pub uem: Vec<(u8, u16)>,
    /// UEM ADC result for every channel.
    pub adc: u16,
    /// CPU instructions per edge of the 32,768 Hz timer clock (about 26 MHz / 32,768).
    pub instr_per_32k: u64,
    /// CPU instructions per millisecond (call timer).
    pub instr_per_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            flash_id: vec![0x0089, 0x8981],
            flash_cfi: vec![
                (0x10, 0x51),
                (0x11, 0x52),
                (0x12, 0x59),
                (0x15, 0x39),
                (0x39, 0x50),
                (0x3A, 0x52),
                (0x3B, 0x49),
                (0x39 + 0x3D, 0x701E),
            ],
            uem: vec![(0x1F, 0x0002)],
            adc: 0x0200,
            instr_per_32k: 793,
            instr_per_ms: 26_000,
        }
    }
}

/// Why the bus asked the machine to stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    Unmapped { addr: u32, write: bool },
}

pub struct Bus {
    pub iram: Vec<u8>,   // 0x0000_0000, 1 MB
    pub ram7: Vec<u8>,   // 0x0070_0000, 1 MB
    pub ext: Vec<u8>,    // 0x0300_0000, 16 MB external RAM
    pub api: Vec<u8>,    // 0x0500_0000, 1 MB
    pub ram07: Vec<u8>,  // 0x0700_0000, 1 MB
    pub code: Vec<u8>,   // descrambled flash from FLASH to `data.base`
    pub raw: Vec<u8>,    // raw flash from FLASH to `data.base`
    pub data: FlashChip, // flash above the code, both views
    regs: BTreeMap<u32, u16>,
    pub uem: [u16; 32],
    cbus_cmd: u16,
    pub cbus_log: Vec<(bool, u8, u16)>, // (write, reg, value), device 1 only
    pub trace: BTreeMap<u8, Vec<u8>>,
    pub fault: Option<Fault>,
    pub now: u64, // instructions executed, the time base for timers
    /// First access to each register: address -> (write, value, count). Filled when `log_mmio`.
    pub mmio_seen: BTreeMap<u32, (bool, u32, u64)>,
    pub log_mmio: bool,
    /// Writes to the display serial data register (CBUS block + 0x1C), and DMA register writes.
    pub serial_log: Vec<(u32, u16)>,
    pub lcd: Lcd,
    /// Power-up loop-test wiring (TESTIF + GenIO + UEM loops).
    pub wiring: Wiring,
    /// Pending interrupt bits per group.
    pub irq_pending: [u16; 7],
    /// Disabled (masked) bits per group; all masked at reset.
    pub irq_masked: [u16; 7],
    pub irq_depth: u16,
    pub fiq_depth: u16,
    /// When the OS tick is next due (instruction count).
    tick_due: u64,
    call_due: u64,
    /// Interrupts to raise later: (instruction count, group, bits).
    pub irq_events: Vec<(u64, usize, u16)>,
    pub irqs_raised: u64,
    next_event: u64,
    pub dma_transfers: u64,
    cfg: Config,
}

fn get(mem: &[u8], off: usize, size: usize) -> u32 {
    mem.get(off..off + size)
        .map_or(0, |b| b.iter().fold(0, |a, &x| a << 8 | x as u32))
}

fn put(mem: &mut [u8], off: usize, size: usize, v: u32) {
    if let Some(b) = mem.get_mut(off..off + size) {
        for (i, x) in b.iter_mut().enumerate() {
            *x = (v >> (8 * (size - 1 - i))) as u8;
        }
    }
}

impl Bus {
    /// `plain` / `raw`: flash images from 0x0100_0000; `code_end`: end of the MCU code.
    pub fn new(plain: &[u8], raw: &[u8], code_end: u32, cfg: Config) -> Bus {
        let data_base = (code_end + 0xFFFF) & !0xFFFF;
        let split = (data_base - FLASH) as usize;
        let mut code = vec![0xFF; split];
        let n = plain.len().min(split);
        code[..n].copy_from_slice(&plain[..n]);
        let mut rawc = vec![0xFF; split];
        let n = raw.len().min(split);
        rawc[..n].copy_from_slice(&raw[..n]);
        let mut data = vec![0xFF; (FLASH_END - data_base) as usize];
        if plain.len() > split {
            let tail = &plain[split..plain.len().min(split + data.len())];
            data[..tail.len()].copy_from_slice(tail);
        }
        let mut uem = [0u16; 32];
        for &(r, v) in &cfg.uem {
            uem[r as usize & 31] = v;
        }
        let mut iram = vec![0; 0x10_0000];
        for slot in 0..8 {
            iram[slot * 4..slot * 4 + 4].copy_from_slice(&0xE59F_F018u32.to_be_bytes()); // ldr pc, [pc, #0x18]
        }
        Bus {
            iram,
            ram7: vec![0; 0x10_0000],
            ext: vec![0; 0x100_0000],
            api: vec![0; 0x10_0000],
            ram07: vec![0; 0x10_0000],
            code,
            raw: rawc,
            data: FlashChip::new(data_base, data, cfg.flash_id.clone(), cfg.flash_cfi.clone()),
            regs: BTreeMap::new(),
            uem,
            cbus_cmd: 0,
            cbus_log: Vec::new(),
            trace: BTreeMap::new(),
            fault: None,
            now: 0,
            mmio_seen: BTreeMap::new(),
            log_mmio: false,
            serial_log: Vec::new(),
            lcd: Lcd::default(),
            wiring: Wiring::default(),
            irq_pending: [0; 7],
            irq_masked: [0xFFFF; 7],
            irq_depth: 0,
            fiq_depth: 0,
            tick_due: u64::MAX,
            call_due: 0,
            irq_events: Vec::new(),
            irqs_raised: 0,
            next_event: u64::MAX,
            dma_transfers: 0,
            cfg,
        }
    }

    fn unmapped(&mut self, addr: u32, write: bool) {
        self.fault.get_or_insert(Fault::Unmapped { addr, write });
    }

    pub fn read(&mut self, addr: u32, size: usize) -> u32 {
        let a = addr as usize;
        match addr >> 20 {
            0x000 => get(&self.iram, a, size),
            0x007 => get(&self.ram7, a - 0x70_0000, size),
            0x008 => 0, // secured ROM: no code in any file; calls are handled in lib.rs
            0x010..=0x02F => {
                let off = a - FLASH as usize;
                if off < self.code.len() {
                    get(&self.code, off, size)
                } else {
                    self.data.read(addr, size)
                }
            }
            0x090..=0x0AF => {
                let flash = addr - RAW_ALIAS;
                let off = (flash - FLASH) as usize;
                if off < self.raw.len() {
                    get(&self.raw, off, size)
                } else {
                    self.data.read(flash, size)
                }
            }
            0x030..=0x03F => get(&self.ext, a - 0x300_0000, size),
            0x050 => get(&self.api, a - 0x500_0000, size),
            0x051 | 0x060..=0x06F => self.mmio_read(addr, size),
            0x070 => get(&self.ram07, a - 0x700_0000, size),
            _ => {
                self.unmapped(addr, false);
                0
            }
        }
    }

    pub fn write(&mut self, addr: u32, size: usize, v: u32) {
        let a = addr as usize;
        match addr >> 20 {
            0x000 => put(&mut self.iram, a, size, v),
            0x007 => put(&mut self.ram7, a - 0x70_0000, size, v),
            0x010..=0x02F if (a - FLASH as usize) >= self.code.len() => {
                self.data.write(addr, size, v)
            }
            0x090..=0x0AF if (a - (FLASH + RAW_ALIAS) as usize) >= self.raw.len() => {
                self.data.write(addr - RAW_ALIAS, size, v)
            }
            0x010..=0x02F | 0x090..=0x0AF => {} // command writes into the code part: ignored
            0x030..=0x03F => put(&mut self.ext, a - 0x300_0000, size, v),
            0x040..=0x04F => {
                // debug trace port: 0x0400_0000 + channel << 16
                let ch = (addr >> 16) as u8;
                let buf = self.trace.entry(ch).or_default();
                for i in (0..size).rev() {
                    buf.push((v >> (8 * i)) as u8);
                }
            }
            0x050 => put(&mut self.api, a - 0x500_0000, size, v),
            0x051 | 0x060..=0x06F => self.mmio_write(addr, size, v),
            0x070 => put(&mut self.ram07, a - 0x700_0000, size, v),
            _ => self.unmapped(addr, true),
        }
    }

    fn reg(&self, addr: u32) -> u16 {
        self.regs.get(&addr).copied().unwrap_or(0)
    }

    fn seen(&mut self, addr: u32, write: bool, v: u32) {
        if self.log_mmio {
            self.mmio_seen.entry(addr).or_insert((write, v, 0)).2 += 1;
        }
    }

    fn mmio_read(&mut self, addr: u32, size: usize) -> u32 {
        if size == 2
            && let Some(v) = self.wiring.read(addr, &self.uem)
        {
            self.seen(addr, false, v as u32);
            return v as u32;
        }
        let v = match addr {
            0x0600_8000 | 0x0600_9000 => self.reg(addr) | 1, // clock/PLL lock bit
            MTPCR => {
                let load = self.mtplr() as u64 + 1;
                (self.mtplr() as u64 - (self.now / self.cfg.instr_per_32k) % load) as u16
            }
            MTCR => self.mtcr(),
            IMMCVR => self.irq_depth,
            FMMCVR => self.fiq_depth,
            a if (CTSI..CTSI + 0x110).contains(&a) && self.ctsi_read(a - CTSI).is_some() => {
                self.ctsi_read(a - CTSI).unwrap_or(0)
            }
            a if a == CBUS + 0x22 => self.reg(addr) | 0x400, // transfer finished
            a if a == CBUS + 0x2A => self.reg(addr) | 0x0003, // serial status: data ready, done
            _ => self.reg(addr & !1),
        };
        if size == 4 {
            (v as u32) << 16 | self.reg(addr + 2) as u32
        } else {
            v as u32
        }
    }

    fn mmio_write(&mut self, addr: u32, size: usize, v: u32) {
        if size == 4 {
            self.mmio_write(addr, 2, v >> 16);
            self.mmio_write(addr + 2, 2, v & 0xFFFF);
            return;
        }
        self.seen(addr, true, v);
        let mut v = v as u16;
        if addr == CTSI + 2 && v & 0x78 == 0 {
            v |= self.reg(addr) & 0x78; // a control write keeps the clock mode bits
        }
        self.regs.insert(addr, v);
        self.wiring.write(addr, v);
        let dma_setup = (0x0610_000C..0x0610_0100).contains(&addr);
        if (dma_setup
            || ((addr == CBUS + 0x1C || addr == CBUS + 0x1A) && self.serial_log.len() < 600))
            && self.serial_log.len() < 20000
        {
            self.serial_log.push((addr, v));
        }
        if (CTSI..CTSI + 0x110).contains(&addr) {
            self.ctsi_write(addr - CTSI, v);
        }
        match addr {
            IMMR => cmd(&mut self.irq_depth, v),
            FMMR => cmd(&mut self.fiq_depth, v),
            MTITR => self.schedule_tick(),
            _ => {}
        }
        if addr == LCD_CMD {
            self.lcd.command(v as u8);
        } else if addr == LCD_DATA {
            self.lcd.data(v as u8);
        } else if addr > DMA
            && addr < DMA + 0x100
            && (addr - DMA).is_multiple_of(0x10)
            && v & 1 != 0
        {
            self.dma_start(addr);
        }
        if addr == CBUS + 0x22 {
            self.cbus_cmd = v;
            if v & 0x100 != 0 && (v >> 5) & 7 == 1 {
                let r = (v & 0x1F) as u8;
                let val = if r == UEM_ADC_RESULT {
                    self.cfg.adc
                } else {
                    self.uem[r as usize]
                };
                self.regs.insert(CBUS + 0x24, 0);
                self.regs.insert(CBUS + 0x26, val);
                self.cbus_log.push((false, r, val));
            }
        } else if addr == CBUS + 0x26 && self.cbus_cmd & 0x200 != 0 && (self.cbus_cmd >> 5) & 7 == 1
        {
            let r = (self.cbus_cmd & 0x1F) as u8;
            if r != UEM_ADC_RESULT {
                self.uem[r as usize] = v;
            }
            self.cbus_log.push((true, r, v));
        }
    }
}

impl Bus {
    fn mtplr(&self) -> u16 {
        self.regs.get(&MTPLR).copied().unwrap_or(0x9F)
    }

    /// Instructions per MTCR count.
    fn mtcr_period(&self) -> u64 {
        (self.mtplr() as u64 + 1) * self.cfg.instr_per_32k
    }

    fn mtcr(&self) -> u16 {
        (self.now / self.mtcr_period()) as u16
    }

    /// Next time MTCR reaches MTITR.
    fn schedule_tick(&mut self) {
        let target = self.reg(MTITR);
        let dist = match target.wrapping_sub(self.mtcr()) {
            0 => 0x1_0000u64,
            d => d as u64,
        };
        let period = self.mtcr_period();
        self.tick_due = (self.now / period + dist) * period;
    }

    /// Group registers of the interrupt controller, by offset.
    fn ctsi_read(&self, off: u32) -> Option<u16> {
        for (g, &iidr) in IIDR.iter().enumerate() {
            if off == iidr {
                return Some(self.irq_pending[g] | if g == 2 { SWINT } else { 0 });
            }
            if off == 0x08 + 4 * g as u32 {
                return Some(self.irq_masked[g]);
            }
            if off == 0x0A + 4 * g as u32 {
                return Some(!self.irq_masked[g]);
            }
        }
        None
    }

    fn ctsi_write(&mut self, off: u32, v: u16) {
        for (g, &iidr) in IIDR.iter().enumerate() {
            if off == iidr {
                self.irq_pending[g] &= !v;
            } else if off == 0x08 + 4 * g as u32 {
                self.irq_masked[g] |= v;
            } else if off == 0x0A + 4 * g as u32 {
                self.irq_masked[g] &= !v;
            }
        }
    }

    fn live(&self, g: usize) -> u16 {
        (self.irq_pending[g] | if g == 2 { SWINT } else { 0 }) & !self.irq_masked[g]
    }

    /// Raises due events; true when an unmasked IRQ is pending and the IRQ depth is 0.
    pub fn irq_line(&mut self) -> bool {
        if self.now >= self.call_due {
            // shortcut: runs whenever unmasked (the real one also needs CTSI CC1 bit 11)
            self.call_due = self.now + self.cfg.instr_per_ms;
            if self.irq_masked[IRQ_CALL_TIMER.0] & IRQ_CALL_TIMER.1 == 0 {
                self.irq_pending[IRQ_CALL_TIMER.0] |= IRQ_CALL_TIMER.1;
                self.irqs_raised += 1;
            }
        }
        if self.now >= self.tick_due {
            self.irq_pending[IRQ_OS_TICK.0] |= IRQ_OS_TICK.1;
            self.irqs_raised += 1;
            self.tick_due += 0x1_0000 * self.mtcr_period(); // until MTITR is written again
        }
        if self.now >= self.next_event {
            let now = self.now;
            let mut i = 0;
            while i < self.irq_events.len() {
                let (due, g, bits) = self.irq_events[i];
                if due <= now {
                    self.irq_pending[g] |= bits;
                    self.irqs_raised += 1;
                    self.irq_events.swap_remove(i);
                } else {
                    i += 1;
                }
            }
            self.next_event = self
                .irq_events
                .iter()
                .map(|e| e.0)
                .min()
                .unwrap_or(u64::MAX);
        }
        self.irq_depth == 0 && (2..7).any(|g| self.live(g) != 0)
    }

    /// The next instruction count at which an interrupt is scheduled, if any.
    pub fn next_due(&self) -> Option<u64> {
        let call = if self.irq_masked[IRQ_CALL_TIMER.0] & IRQ_CALL_TIMER.1 == 0 {
            self.call_due
        } else {
            u64::MAX
        };
        let d = self.tick_due.min(self.next_event).min(call);
        (d != u64::MAX).then_some(d)
    }

    /// True when an unmasked FIQ source (groups 0-1) is pending and the FIQ depth is 0.
    pub fn fiq_line(&self) -> bool {
        self.fiq_depth == 0 && (0..2).any(|g| self.live(g) != 0)
    }

    /// DMA channel at `ch`: +4 = byte count - 1, +8/+A = destination, +C/+E = source (2600c-2 0x01082F38).
    /// Runs the whole transfer at once and raises the DMA-done interrupt a little later.
    fn dma_start(&mut self, ch: u32) {
        let count = self.reg(ch + 4) as u32 + 1;
        let dst = (self.reg(ch + 8) as u32) << 16 | self.reg(ch + 0xA) as u32;
        let src = (self.reg(ch + 0xC) as u32) << 16 | self.reg(ch + 0xE) as u32;
        self.dma_transfers += 1;
        let due = self.now + DMA_IRQ_DELAY + count as u64;
        self.irq_events.push((due, IRQ_DMA.0, IRQ_DMA.1));
        self.next_event = self.next_event.min(due);
        for i in 0..count {
            let b = self.read(src + i, 1) as u8;
            if dst == LCD_DATA {
                self.lcd.data(b);
            } else {
                self.write(dst + i, 1, b as u32);
            }
        }
    }
}

/// IRQ / FIQ master command (ngfxe `mm_cmd`).
fn cmd(depth: &mut u16, v: u16) {
    match v {
        0x10 => *depth = depth.saturating_add(1),
        0x08 => *depth = depth.saturating_sub(1),
        0x04 => *depth = 0,
        _ => {}
    }
}

impl armv4t_emu::Memory for Bus {
    fn r8(&mut self, addr: u32) -> u8 {
        self.read(addr, 1) as u8
    }
    fn r16(&mut self, addr: u32) -> u16 {
        self.read(addr, 2) as u16
    }
    fn r32(&mut self, addr: u32) -> u32 {
        self.read(addr, 4)
    }
    fn w8(&mut self, addr: u32, val: u8) {
        self.write(addr, 1, val as u32)
    }
    fn w16(&mut self, addr: u32, val: u16) {
        self.write(addr, 2, val as u32)
    }
    fn w32(&mut self, addr: u32, val: u32) {
        self.write(addr, 4, val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_endian_ram_and_flash_split() {
        let plain = [0x12, 0x34, 0x56, 0x78];
        let mut b = Bus::new(&plain, &plain, 0x0100_0004, Config::default());
        assert_eq!(b.read(FLASH, 4), 0x1234_5678);
        assert_eq!(b.read(FLASH, 2), 0x1234);
        b.write(0x100, 4, 0xDEAD_BEEF);
        assert_eq!(b.read(0x102, 2), 0xBEEF);
        assert_eq!(b.data.base, 0x0101_0000);
    }

    #[test]
    fn uem_read_over_cbus() {
        let mut b = Bus::new(&[], &[], FLASH, Config::default());
        b.write(CBUS + 0x22, 2, 0x100 | 1 << 5 | 0x1F); // read UEM reg 0x1F
        assert_eq!(b.read(CBUS + 0x26, 2), 0x0002);
        assert_ne!(b.read(CBUS + 0x22, 2) & 0x400, 0);
    }
}
