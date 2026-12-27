//! Runs DCT4 firmware prepared by tools/dct4_prepare.py and reports how far it got.
//!
//! usage: dct4-run <flash.plain> <flash.raw> <code-end hex> [--max N] [--flash-id 0089:8981] [--break ADDR]... [--mmio] [--png FILE] [--dump FILE] [--tick PERIOD]

use nokia_dct4::{Bus, Config, Machine};
use std::time::Instant;

fn hex(s: &str) -> u64 {
    u64::from_str_radix(s.trim_start_matches("0x"), 16).unwrap_or_else(|_| panic!("not hex: {s}"))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!(
            "usage: dct4-run <flash.plain> <flash.raw> <code-end hex> [--max N] [--flash-id M:D] [--break ADDR]"
        );
        std::process::exit(2);
    }
    let plain = std::fs::read(&args[0]).expect("read flash.plain");
    let raw = std::fs::read(&args[1]).expect("read flash.raw");
    let code_end = hex(&args[2]) as u32;
    let mut cfg = Config::default();
    let mut max = 300_000_000u64;
    let mut breaks = Vec::new();
    let mut i = 3;
    let mut log_mmio = false;
    let mut png_path: Option<String> = None;
    let mut dump_path: Option<String> = None;
    while i < args.len() {
        if args[i] == "--mmio" {
            log_mmio = true;
            i += 1;
            continue;
        }
        match args[i].as_str() {
            "--max" => max = args[i + 1].replace('_', "").parse().expect("--max N"),
            "--flash-id" => cfg.flash_id = args[i + 1].split(':').map(|w| hex(w) as u16).collect(),
            "--break" => breaks.push(hex(&args[i + 1]) as u32),
            "--png" => png_path = Some(args[i + 1].clone()),
            "--tick" => {
                cfg.os_tick = Some((
                    2,
                    1 << 2,
                    args[i + 1].replace('_', "").parse().expect("--tick PERIOD"),
                ))
            }
            "--dump" => dump_path = Some(args[i + 1].clone()),
            other => panic!("unknown option {other}"),
        }
        i += 2;
    }
    let mut m = Machine::new(Bus::new(&plain, &raw, code_end, cfg));
    m.breakpoints = breaks;
    m.bus.log_mmio = log_mmio;
    let t = Instant::now();
    let stop = m.run(max);
    let secs = t.elapsed().as_secs_f64();
    println!(
        "stopped: {stop:x?} after {} instructions in {secs:.1} s ({:.1} M/s)",
        m.steps,
        m.steps as f64 / secs / 1e6
    );
    let regs: Vec<String> = (0..16).map(|r| format!("r{r}={:08x}", m.reg(r))).collect();
    println!("{} cpsr={:08x}", regs.join(" "), m.reg(16));
    println!(
        "ROM calls: {:x?}; semihosting calls: {}",
        m.rom_calls, m.semihosting_calls
    );
    println!(
        "interrupts: {} raised, {} taken; pending {:04x?}; masks {:04x?}",
        m.bus.irqs_raised, m.irqs_taken, m.bus.irq_pending, m.bus.irq_mask
    );
    for ((entry, lr), (n, a)) in &m.rom_callers {
        println!("  ROM {entry:#x} from {lr:#010x}: {n} calls, last args {a:08x?}");
    }
    for (entry, st) in &m.rom_stack {
        println!("  ROM {entry:#x} stack: {st:08x?}");
    }
    println!(
        "flash data: {} words programmed, {} blocks erased",
        m.bus.data.programmed_words, m.bus.data.erased_blocks
    );
    let tail: Vec<String> = m
        .bus
        .cbus_log
        .iter()
        .rev()
        .take(12)
        .rev()
        .map(|(w, r, v)| format!("{}{r:#x}={v:#x}", if *w { "w" } else { "r" }))
        .collect();
    println!(
        "CBUS ({} transfers), last: {}",
        m.bus.cbus_log.len(),
        tail.join(" ")
    );
    let cmds: Vec<String> = m
        .bus
        .lcd
        .history
        .iter()
        .take(40)
        .map(|(c, p)| format!("{c:02x}{p:02x?}"))
        .collect();
    println!(
        "display: {} commands, {} pixels written, {} DMA transfers; first: {}",
        m.bus.lcd.history.len(),
        m.bus.lcd.pixels_written,
        m.bus.dma_transfers,
        cmds.join(" ")
    );
    if let Some(path) = &dump_path {
        std::fs::write(path, &m.bus.iram).expect("write dump");
        println!("internal RAM (0x0-0xFFFFF) saved to {path}");
    }
    if let Some(path) = &png_path {
        let rgb = m.bus.lcd.rgb();
        std::fs::write(
            path,
            nokia_dct4::lcd::png(nokia_dct4::lcd::RAM_W, nokia_dct4::lcd::RAM_H, &rgb, 3),
        )
        .expect("write png");
        println!(
            "screen saved to {path} (whole controller memory {}x{}, 3x)",
            nokia_dct4::lcd::RAM_W,
            nokia_dct4::lcd::RAM_H
        );
    }
    if log_mmio {
        println!(
            "--- display serial / DMA writes (first {})",
            m.bus.serial_log.len()
        );
        let line: Vec<String> = m
            .bus
            .serial_log
            .iter()
            .map(|(a, v)| format!("{:x}={v:x}", a & 0xFFFF))
            .collect();
        println!("{}", line.join(" "));
        println!("--- registers (first access: r/w value, count)");
        for (a, (w, v, n)) in &m.bus.mmio_seen {
            println!("{a:#010x} {} {v:#x} x{n}", if *w { "w" } else { "r" });
        }
    }
    for (ch, text) in m.trace_text() {
        if !text.is_empty() {
            println!("--- trace channel {ch:#04x}\n{text}");
        }
    }
}
