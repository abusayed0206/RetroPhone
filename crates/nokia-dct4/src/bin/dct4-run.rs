//! Runs DCT4 firmware prepared by tools/dct4_prepare.py and reports how far it got.
//!
//! usage: dct4-run <flash.plain> <flash.raw> <code-end hex> [--max N] [--flash-id 0089:8981] [--break ADDR]...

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
    while i + 1 < args.len() {
        match args[i].as_str() {
            "--max" => max = args[i + 1].replace('_', "").parse().expect("--max N"),
            "--flash-id" => cfg.flash_id = args[i + 1].split(':').map(|w| hex(w) as u16).collect(),
            "--break" => breaks.push(hex(&args[i + 1]) as u32),
            other => panic!("unknown option {other}"),
        }
        i += 2;
    }
    let mut m = Machine::new(Bus::new(&plain, &raw, code_end, cfg));
    m.breakpoints = breaks;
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
    for (ch, text) in m.trace_text() {
        if !text.is_empty() {
            println!("--- trace channel {ch:#04x}\n{text}");
        }
    }
}
