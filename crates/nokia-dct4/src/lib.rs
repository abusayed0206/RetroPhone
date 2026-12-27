//! Engine for Nokia DCT4 / DCT4+ phones (3100, 2626, 2600c-2, ...) running their real firmware.
//!
//! An ARM7TDMI (armv4t_emu) runs the descrambled MCU image (tools/dct4_prepare.py). The bus models
//! the hardware found with tools/dct4_probe.py. What the secured ROM would do is stood in for here.
//! Facts and addresses: docs/dct4-notes.md.

pub mod bus;
pub mod flash;
pub mod lcd;

use armv4t_emu::{Cpu, Exception, Memory, Mode, reg};
pub use bus::{Bus, Config, Fault};
use std::collections::BTreeMap;

/// Why `run` returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    Budget,
    Fault(Fault),
    /// The same register read over and over from one place.
    Polling {
        pc: u32,
        addr: u32,
    },
    Breakpoint(u32),
    Undefined(u32),
}

pub struct Machine {
    pub cpu: Cpu,
    pub bus: Bus,
    pub steps: u64,
    pub rom_calls: BTreeMap<u32, u64>,
    pub semihosting_calls: u64,
    pub breakpoints: Vec<u32>,
}

const POLL_LIMIT: u32 = 200_000;

impl Machine {
    /// Starts at 0x0100_0100, where the ROM hands over (supervisor mode, IRQ and FIQ off).
    pub fn new(bus: Bus) -> Machine {
        let mut cpu = Cpu::new();
        cpu.reg_set(Mode::Supervisor, reg::CPSR, 0xD3);
        cpu.reg_set(Mode::Supervisor, reg::PC, bus::FLASH + 0x100);
        Machine {
            cpu,
            bus,
            steps: 0,
            rom_calls: BTreeMap::new(),
            semihosting_calls: 0,
            breakpoints: Vec::new(),
        }
    }

    pub fn pc(&self) -> u32 {
        self.cpu.reg_get(self.cpu.mode(), reg::PC)
    }

    pub fn reg(&self, r: u8) -> u32 {
        self.cpu.reg_get(self.cpu.mode(), r)
    }

    fn set_reg(&mut self, r: u8, v: u32) {
        let mode = self.cpu.mode();
        self.cpu.reg_set(mode, r, v);
    }

    /// Return from a stood-in function like `bx lr`.
    fn return_to_lr(&mut self) {
        let lr = self.reg(reg::LR);
        let cpsr = self.reg(reg::CPSR);
        self.set_reg(
            reg::CPSR,
            if lr & 1 != 0 {
                cpsr | 0x20
            } else {
                cpsr & !0x20
            },
        );
        self.set_reg(reg::PC, lr & !1);
    }

    /// The secured ROM's functions, as far as the firmware's calls tell (docs/dct4-notes.md).
    fn rom_call(&mut self, pc: u32) {
        *self.rom_calls.entry(pc).or_default() += 1;
        let (r0, r1, r2) = (self.reg(0), self.reg(1), self.reg(2));
        match pc - bus::ROM {
            0x00 => {
                // copy(dst, src, len): seen copying 40 header bytes from the raw flash
                for i in 0..r2.min(0x1_0000) {
                    let b = self.bus.read(r1 + i, 1);
                    self.bus.write(r0 + i, 1, b);
                }
            }
            0x0E => {} // in-place SAFER K-64 block decryption with the chip's own key: unknown, left as is
            _ => self.set_reg(0, 0), // unknown: return 0 (results unused so far)
        }
        self.return_to_lr();
    }

    /// ARM semihosting (debugger I/O) answers -1: no debugger. Other SWIs go to the vector.
    fn swi(&mut self, pc: u32, thumb: bool) -> bool {
        let semi = if thumb {
            self.bus.read(pc, 2) == 0xDFAB
        } else {
            self.bus.read(pc, 4) & 0x0FFF_FFFF == 0x0F12_3456
        };
        if semi {
            self.semihosting_calls += 1;
            self.set_reg(0, 0xFFFF_FFFF);
            self.set_reg(reg::PC, pc + if thumb { 2 } else { 4 });
        }
        semi
    }

    /// Runs up to `budget` instructions.
    pub fn run(&mut self, budget: u64) -> Stop {
        let mut poll = (0u32, 0u32);
        let end = self.steps + budget;
        while self.steps < end {
            let pc = self.pc();
            let thumb = self.cpu.thumb_mode();
            if (bus::ROM..bus::ROM_END).contains(&pc) {
                self.rom_call(pc);
                continue;
            }
            if self.breakpoints.contains(&pc) {
                return Stop::Breakpoint(pc);
            }
            // SWI: Thumb 0xDFxx, ARM cond 1111 xxxx
            let is_swi = if thumb {
                self.bus.read(pc, 2) >> 8 == 0xDF
            } else {
                self.bus.read(pc, 4) >> 24 & 0xF == 0xF
            };
            if is_swi && self.swi(pc, thumb) {
                self.steps += 1;
                continue;
            }
            self.bus.now = self.steps;
            let polled_before = self.bus.cbus_log.len();
            if !self.cpu.step(&mut self.bus) {
                return Stop::Undefined(pc);
            }
            self.steps += 1;
            if let Some(f) = self.bus.fault.take() {
                return Stop::Fault(f);
            }
            // Poll detection: the same instruction repeated with no CBUS traffic in between.
            if pc == poll.0 && self.bus.cbus_log.len() == polled_before {
                poll.1 += 1;
                if poll.1 > POLL_LIMIT {
                    return Stop::Polling { pc, addr: 0 };
                }
            } else if self.pc() < pc || self.pc() > pc + 64 {
                poll = (pc, 0); // only count tight loops: the next pc jumped back
            }
        }
        Stop::Budget
    }

    /// Text written to the debug trace port, per channel (NULs become new lines).
    pub fn trace_text(&self) -> Vec<(u8, String)> {
        self.bus
            .trace
            .iter()
            .map(|(&ch, bytes)| {
                let text: String = bytes
                    .split(|&b| b == 0)
                    .map(|s| {
                        s.iter()
                            .filter(|&&b| (0x20..0x7F).contains(&b))
                            .map(|&b| b as char)
                            .collect::<String>()
                    })
                    .filter(|s| s.len() > 3)
                    .collect::<Vec<_>>()
                    .join("\n");
                (ch, text)
            })
            .collect()
    }

    /// Raise an interrupt (unused until the interrupt controller is modelled).
    pub fn irq(&mut self) {
        self.cpu.exception(Exception::Interrupt);
    }
}

/// Lets tests and tools read memory without going through the CPU.
pub fn peek(bus: &mut Bus, addr: u32) -> u32 {
    bus.r32(addr)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// mov r0,#0x06000000; ldr r1,=0x111 ... uses the bus big-endian and returns from a ROM call.
    #[test]
    fn runs_big_endian_arm_and_thumb() {
        let mut code = vec![0xFFu8; 0x200];
        let words: [u32; 6] = [
            0xE3A0_0406, // mov r0, #0x06000000
            0xE3A0_1F44, // mov r1, #0x110
            0xE281_1001, // add r1, r1, #1
            0xE580_1000, // str r1, [r0]
            0xE590_2000, // ldr r2, [r0]
            0xEAFF_FFFE, // b .
        ];
        for (i, w) in words.iter().enumerate() {
            code[0x100 + 4 * i..0x104 + 4 * i].copy_from_slice(&w.to_be_bytes());
        }
        let bus = Bus::new(&code, &code, 0x0100_0200, Config::default());
        let mut m = Machine::new(bus);
        m.run(5);
        assert_eq!(m.reg(2), 0x111);
        assert_eq!(m.pc(), 0x0100_0114);
    }

    #[test]
    fn semihosting_returns_minus_one() {
        let mut code = vec![0xFFu8; 0x200];
        code[0x100..0x104].copy_from_slice(&0xEF12_3456u32.to_be_bytes()); // swi 0x123456
        let mut m = Machine::new(Bus::new(&code, &code, 0x0100_0200, Config::default()));
        m.run(1);
        assert_eq!(m.reg(0), 0xFFFF_FFFF);
        assert_eq!(m.pc(), 0x0100_0104);
    }
}
