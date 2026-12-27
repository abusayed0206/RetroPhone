//! Memory map and device registers of a DCT4 / DCT4+ phone, as found with tools/dct4_probe.py.
//! All memory is big-endian. Addresses and reasons are in docs/dct4-notes.md.

use crate::flash::FlashChip;
use crate::lcd::Lcd;
use std::collections::BTreeMap;

pub const FLASH: u32 = 0x0100_0000;
pub const FLASH_END: u32 = 0x0300_0000; // 32 MB space (TIKU phones use up to 0x02FFFFFF)
pub const RAW_ALIAS: u32 = 0x0800_0000; // same flash, not descrambled
pub const ROM: u32 = 0x0084_0000;
pub const ROM_END: u32 = 0x0090_0000;
const CTSI: u32 = 0x0601_0000; // reset / clock control; +2 bits 3-6 = clock mode
const TIMER: u32 = 0x0601_0100; // +0x12: 16-bit down-counter
const CBUS: u32 = 0x0601_0400; // serial bus to the UEM power chip
const UEM_ADC_RESULT: u8 = 0x1A;
const DMA: u32 = 0x0610_0000; // DMA controller; channel n registers at DMA + 0x10 * n (n >= 1)
/// Interrupt groups 0-6: status registers (pending bits) and their ack / mask registers
/// (dispatcher 0x010831BC, group table in RAM at 0x2690 on the 2600c-2).
const IRQ_STATUS: [u32; 7] = [
    0x0601_00B8,
    0x0601_00BA,
    0x0601_0100,
    0x0601_0102,
    0x0601_0104,
    0x0601_0106,
    0x0601_0108,
];
const IRQ_ACK0: u32 = 0x0601_0008; // group g: ack at +4g, mask at +4g+2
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
    /// CPU instructions per timer tick.
    pub timer_div: u64,
    /// OS tick interrupt: (group, bit mask, period in instructions). Raised while unmasked.
    pub os_tick: Option<(usize, u16, u64)>,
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
            timer_div: 64,
            // Off by default: with group 2 bit 2 every 50,000 instructions the 2600c-2 runs 14 ticks
            // and then resets itself (watchdog?). Enable with dct4-run --tick while P12 continues.
            os_tick: None,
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
    /// Pending interrupt bits per group.
    pub irq_pending: [u16; 7],
    /// Interrupts to raise later: (instruction count, group, bits).
    pub irq_events: Vec<(u64, usize, u16)>,
    pub irqs_raised: u64,
    pub irq_mask: [u16; 7],
    next_event: u64,
    next_tick: u64,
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
            irq_pending: [0; 7],
            irq_events: Vec::new(),
            irqs_raised: 0,
            irq_mask: [0; 7],
            next_event: u64::MAX,
            next_tick: 0,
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
        let v = match addr {
            0x0600_8000 | 0x0600_9000 => self.reg(addr) | 1, // clock/PLL lock bit
            a if a == TIMER + 0x12 => (0u64.wrapping_sub(self.now / self.cfg.timer_div)) as u16,
            a if IRQ_STATUS.contains(&a) => {
                self.irq_pending[IRQ_STATUS.iter().position(|&x| x == a).unwrap_or(0)]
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
        let dma_setup = (0x0610_000C..0x0610_0100).contains(&addr);
        if (dma_setup
            || ((addr == CBUS + 0x1C || addr == CBUS + 0x1A) && self.serial_log.len() < 600))
            && self.serial_log.len() < 20000
        {
            self.serial_log.push((addr, v));
        }
        if (IRQ_ACK0..IRQ_ACK0 + 28).contains(&addr) {
            let g = ((addr - IRQ_ACK0) / 4) as usize;
            if (addr - IRQ_ACK0).is_multiple_of(4) {
                self.irq_pending[g] &= !v; // write 1 to clear
            } else {
                self.irq_mask[g] = v;
            }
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
    /// Raises due interrupt events; true when an enabled interrupt is pending.
    pub fn irq_line(&mut self) -> bool {
        if let Some((g, bits, period)) = self.cfg.os_tick
            && self.now >= self.next_tick
        {
            self.next_tick = self.now + period;
            if self.irq_mask[g] & bits != 0 {
                self.irq_pending[g] |= bits;
                self.irqs_raised += 1;
            }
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
        (0..7).any(|g| self.irq_pending[g] & self.irq_mask[g] != 0)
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
