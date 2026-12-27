# DCT4 notes (Nokia 3100 first)

Facts for building a DCT4 emulator. Each line says where it comes from. Update as tasks N3-N8 learn more.

## Files (our own reading, 2026-12-27)

- Firmware ships inside Phoenix installers: `7z` → `data1.cab` → `unshield` → `products/<type>/archive.dpc`
  (`tools/dpc.py`), or use `tools/dct4_unpack.py` for all 45.
- Flash files start with `0xA2`; layout in `tools/dct4_flash.py` (header tags, `0x14` blocks with
  address, length and a header checksum `~sum`). The per-block data checksum is still unknown.
- 3100 (RH-19 v6.11): MCU `0x01000000`-`0x01543664` (338 blocks), PPM `.11a` `0x01550000`-`0x016379E4`.
  The header's flash ranges: `0x01000000`-`0x0100FFFF`, `0x01010000`-`0x0154FFFF`, `0x01680000`-
  `0x017EFFFF`, `0x01EB0000`-`0x01FEFFFF`.
- The MCU data is scrambled: entropy 8.0 bits per byte everywhere, no readable text. PPM data is
  partly readable (`PPM.V 06.11 / 17-05-05 / RH-19`).

## Memory map (PoC||GTFO 0x03, article 7, Nokia 1208 = DCT4+)

| Range | What |
| --- | --- |
| `0x0084_0000`-`0x0090_0000` | secured ROM (mask ROM, not in firmware updates) |
| `0x0100_0000`-`0x01CE_0000` | MCU software and PPM (flash) |
| `0x0218_0000`-`0x02FC_0000` | content image (CNT / IMAGE) |
| `0x0300_0000`-`0x0400_0000` | external RAM |
| `0x0500_0000`-`0x0510_0000` | API RAM |

- Flash after `0x0100_0084` is stored scrambled and **descrambled by hardware on read**. Reading the
  same address plus `0x0800_0000` returns the raw bytes. `0x0100_0000`-`0x0100_0084` is plain.
- The ROM checks the first megabyte of MCU code; if that fails the phone runs but the GSM baseband stays
  off. A 16-bit checksum near the start of the MCU must match or the phone shows "Contact Service".
- The CPU is ARM with ARM and Thumb code (the article shows `CODE32` at `FLASH:01085334`).

## Scrambling (g3gg0, "DCT4 #1: Nokia flash encryption", g3gg0.de, Dec 2026)

- Works on 16-bit words: `plain = D(cipher) XOR H(address) XOR K`.
  `D` is a fixed bit scrambler (two XOR chains rooted at bit 6), `H` a mask from address bits A1-A24,
  `K` a 16-bit key the phone loads into the "flash encryption peripheral" from the FAID at `0x0100002C`
  (behind the `PeaK` marker).
- Tools: g3gg0/DCT4Crypt (C); RobyRew/retro-phone-tools `js/dct4.js` (MIT, browser port);
  aryanazizkhani-new/nokia-recomp `recompiler/dct4decrypt.py` (MIT, Python port). nokia-recomp finds
  `K` without the FAID: the word at `0x0100_0084` descrambles to `0xFFFF`, so `K = D(...) ^ H(...) ^ 0xFFFF`.
  Its 6100 (NPL-2 v5.80) key is `0x026F`. Clones in `resources/tools/` (not in git).
- For the emulator: either descramble the image once when loading (simplest; the CPU then reads plain
  code) or model the peripheral so reads at `+0x0800_0000` stay raw. The firmware may read raw data on
  purpose, so the second is closer to the hardware.

## 3100 descrambled (N3, 2026-12-27)

Command (MIT tool from nokia-recomp, cloned in `resources/tools/nokia-recomp`):
`python -I resources/tools/nokia-recomp/recompiler/dct4decrypt.py <rh19__06.110> <out.bin>`.
MCU key found `0x9218`, PPM `.11a` key `0x19ED`. The output is 5,518,948 bytes from `0x0100_0000`
and contains `Nokia3100` at `0x01249A64`, `Copyright (c) 2000 Nokia Mobile Phones`, `V 06.11` at
`0x015358BC`, `MIDP-1.0`, and about 32,000 Thumb `push {..., lr}` bytes.

- **Big-endian ARM** (like DCT3): `0x01000100` holds `EA016C7E` = `b 0x0105B300`.
- `0x0100_0000`-`0x0100_0084`: plain header (`PeaK` marker at `0x01000028`). `0x0100_0088`: a table of
  region bases: `0x01550000` (PPM, matches the PPM file), `0x02000000`, `0x02600000`, `0x02800000`.
- Reset path (assumed entry `0x0100_0100`, the start of the ROM-checked megabyte):
  1. `0x0105B300` (ARM): `mrs`/`msr` to mode `0x1B` (undefined) with SP `0x0003F104`, then mode
     `0x13` (supervisor) with SP `0x0003F184`. So internal RAM sits low, around `0x0003_xxxx`.
  2. `r8 = 0x0600_0000` (hardware registers), `r7 = 0x0601_0000`, `r3 = 0x0600_9000`; `bx` to Thumb.
  3. `0x0105B340` (Thumb): `strh 0x0080 → 0x06010004`; `strh 0x0111 → 0x06009000`; short delay;
     loop until `ldrh 0x06009000` has bit 0 set (likely clock/PLL lock).
  4. SP = `0x0003EDC0`, jump to `0x012FCDC4` (Thumb), the C start-up.
- Disassemble in WSL: `arm-none-eabi-objdump -D -b binary -m arm -EB [-M force-thumb]
  --adjust-vma=0x01000000 --start-address=A --stop-address=B <out.bin>` (package
  `binutils-arm-none-eabi`).

## CPU and platform (nokia-recomp README and `config/6100.toml`)

- UPP ASIC with an ARM7TDMI (ARMv4T, ARM + Thumb) and a Lead DSP. Series 40 first edition, MIDP-1.0,
  128×128 colour LCD. MCU loads at `0x0100_0000`. Reset entry and RAM base are not known yet.

## 2600 classic (RM-340 / RM-341) is DCT4 (B1, 2026-12-27)

From the Nokia RM-340/RM-341 service manual on ManualsLib (manual 3133141), page numbers as ManualsLib counts:

- p.150: "The BB core is based on UPP8M CPU", "the digital ASIC of the DCT4 generation base band".
  "UPP8Mv6.11 includes ARM7TDMI rev4 16/32-bit RISC MCU core, TI Lead3 16-bit DSP phase2+ core with DMA
  controller", "4.5 MBit internal RAM".
- p.150: power and reset from **UEMCLite** (also audio codec, A/D converters); charging control inside it (p.152).
- p.150: "128 Mbit flash and 16 Mbit PsRAM"; NOR flash at 1.8 V.
- p.150: "TFT type color display with 65536 colors and 128 x 160 pixels"; p.159: display driven by the UPP.
- p.152: "BB4.0 LiteV2 base band". p.17: BT with FM radio, VGA camera.
- Not read yet: block diagrams (images), RF IC names. A page summary also named "Tiku" and "UEM D2200";
  not verified.

So the 3100 work (ARM7TDMI, UPP registers at `0x0600_0000`) carries over. Differences to expect: a newer
UPP revision, UEMCLite instead of UEM, double the flash, a 128×160 TFT, Bluetooth/FM and camera blocks.

## dct4-probe on the 3100 (N4, 2026-12-27)

Tool: `tools/dct4_probe.py` (Python + Unicorn, research only). Command and full log: `docs/dct4-probe-3100.txt`:

```
.venv/Scripts/python tools/dct4_probe.py resources/firmware/DCT4_unpacked/RH-19dp_v_9.00__mcu06.11/rh19__06.110.plain --max 30000000 --ram 0x07000000=0x100000
```

Unicorn needs **SCTLR.B and CPSR.E both set** for big-endian ARMv4 data; with B alone, loads are
byte-reversed. The probe sets both (and SCTLR.EE for exception entry).

What the firmware did, in order:

1. Reset code (`0x0105B300`): `0x06010004 = 0x80`, `0x06009000 = 0x0111`, waits for bit 0 of `0x06009000`
   (passes, since bit 0 was written).
2. C start-up `0x012FCDC4`: `0x06100000 = 0x2800`, `0x0600C008 = 3`, `0x06010008`-`0x06010020 = 0xFFFF`
   (likely interrupt masks), `0x06010024`/`28`, a block at `0x060102xx`/`0x060104xx`, and 8 writes at
   `0x0600F000`-`0x0600F00E` (`2A10 D004 C280 0080 0000 000F 0000 0000`, maybe the memory/bus controller).
3. `memset(0x07000000, 0, 0x1FE0)`: **RAM at `0x0700_0000`** (8 KB cleared; size unknown, mapped 1 MB).
4. 165 Thumb `svc 0xAB` and 6 ARM `svc 0x123456`: **ARM semihosting** (debugger I/O). The probe answers -1
   (no debugger).
5. **Debug trace port at `0x0400_0000 + channel << 16`**: printf output appears as bytes. Channel `0xEF`
   printed `*** assertion failed: hw_cbus.c, 432, "CBUS Busy!"` then `hw_reset_generate`.
6. `hw_reset_generate` (`0x0129D7C8`): polls bit 8 of `0x0600D000` up to 1024 times, writes 4 or 8 to the
   reset register (pool word at `0x0129DA68`), then halts in `b .` at `0x0129D7F8`.

So the first missing device is **CBUS**, the serial bus from the UPP to the UEM power/audio chip.
Likely registers: `0x0600D002 = 0x300`, `0x0600D004 = 0x205`, `0x0600D008 = 0`, then reads of
`0x0600D00E` and `0x0600D010`. 102 distinct register accesses in total before the stop.

## N5 progress (2026-12-27): from "CBUS Busy!" to the OS call timer

Command (log in `docs/dct4-probe-3100.txt`):

```
python tools/dct4_flash.py <dir>/rh19__06.110 <dir>/rh19__06.110.raw          # scrambled flat image
.venv/Scripts/python tools/dct4_probe.py <dir>/rh19__06.110.plain --raw <dir>/rh19__06.110.raw \
    --max 1500000000 --ram 0x07000000=0x100000 --ram 0x00700000=0x100000
```

Hardware found and modelled in `tools/dct4_probe.py`:

| Address | What | How the probe answers |
| --- | --- | --- |
| `0x0601_0400` | **CBUS controller** (driver `hw_cbus.c` at `0x0129BD90`): `+0x20` bit count \| `0xE0`, `+0x22` command = device<<5 \| register, `0x200` write / `0x100` read, bit 10 = transfer finished; `+0x24`/`+0x26` data high/low; `+0x30` clock | bit 10 always set; writes kept per (device, register); reads return them. 19 transfers to device 1 (UEM): reads of reg 0, 0x1A, 0x1F, then writes 0x09-0x1B |
| `0x0601_0000` `+0x24`, bit 9 of `+0x00` | lock used around CBUS transfers (`0x0129C41C`) | plain register |
| `0x0601_0100` | **timer**, `+0x12` 16-bit down-counter, `+0x14` compare; used by the delay calibration (`0x0129C7B8`) that sets the delay scale at RAM `0x25BC4` | shortcut: counter drops 256 per read, starting at 0 → scale 32 |
| `0x0600_8000`, `0x0600_9000` | **clock/PLL** blocks: write a control word, wait for bit 0 (routine in RAM at `0x0750`) | bit 0 always set |
| `0x0400_0000 + ch<<16` | **debug trace port** (printf) | text printed in the report |
| `0x0510_0000` | register window; `0x05100002` bit 0 set via read-modify-write (DSP interface?) | plain registers |
| `0x0700_0000` | RAM (8 KB cleared at start-up) | 1 MB RAM |
| `0x0070_0000`-`0x007F_FFFF` | RAM; flash header copied to `0x007FFF00` | 1 MB RAM |
| `0x0900_0000` | raw flash alias (`0x01000000 + 0x08000000`), read at `0x09EB0000` and `0x0900003A` | scrambled flat image; unknown bytes `0xFF` |
| `0x0084_0000` | **secured ROM** functions called from the firmware (code not in any file) | stand-ins, see below |

ROM functions seen (Thumb entries; all calls listed in the probe report):

- `0x840000(dst, src, len)`: copy (called with 40 bytes of the raw header at `0x0900003A`). Stand-in: copy.
- `0x84000E(data, len, buf, 0x20)`: in-place block decryption with the chip's own key: the "Claudia"
  SAFER K-64 block (g3gg0). Stand-in: nothing; the caller (`0x01353B28`) ignores the result.
- `0x840016(0x01550000, 0x02000000, 0x02600000, 0x02800000)`, `0x840014(0x0900006C, …)`,
  `0x84001C(…, 0xA, 0x25A5C, 0x100)`: unknown; return values unused so far. Stand-in: return 0.

Boot log on the trace port: `Reset, ctsi.CTSIARR, uem.UEMStatusR` → `HW init done, entering main().` →
`CALL TIMER#6` → `*** assertion failed: hw_call_timer.c, 288, "0"` → `hw_reset_generate`.

Next blocker: the **call timer** (the OS tick) and interrupts. The probe has no interrupt controller or
time-based timers yet. That is the next step: find the call timer registers from `hw_call_timer.c`, add
a cycle-based timer and IRQ delivery to the ARM exception vectors (`0x18` IRQ, `0x1C` FIQ).

## P6 progress (2026-12-27): call timer, clock mode, flash chip, settings storage

| Finding | Detail | Probe model |
| --- | --- | --- |
| Clock-mode register | `0x06010002` bits 3-6 = clock mode (setter `0x0129C6A2`, getter `0x0129C65C` returns 1-6; mode 0 is invalid and made `call_timer_setup` (`0x0254` in RAM) report `CALL TIMER#…`). A plain write of `0x2` (`0x0129D98E`) must not clear the mode bits | write without bits 3-6 keeps them (shortcut) |
| Flash ID (`hw_pmm.c`, `0x0129CEC8`) | ID routine in RAM `0x0650`: commands through `0x01EB0000`, answers read through the raw alias `0x09EB0000`. Accepted makers/devices: Intel `89:8808/8809/8874/8876`, Samsung `EC:22F0/22F2/22F8/22FA`, ST `20:88BE/88C0`, Fujitsu `04:227E` | Intel `0089:8808` |
| Flash configuration (`hw_conf.c`, table `0x01535AD0`, 24-byte entries) | entry = maker, device, third word; third word = CFI word `P + 0x3D`, where `P` = CFI word `0x15` and words `P..P+2` = `PRI` | CFI `P = 0x39`, third word `0x701E` (entry 12) |
| Flash data part (`0x01680000`-`0x01FFFFFF`) | settings storage (PMM, `pmm_page.c`) uses `0x50`, `0x60`+lock, `0x40` program, `0xE8` buffered program, erase | `FlashChip` via `mmio_map` (code part stays plain memory) |
| UEM register `0x1F` bit 1 | power-off routine `0x0129D7FA` waits for it, then `hw_reset_generate(4)` | open |

Unicorn notes: `mmio_map` callbacks pass values in host (little-endian) order on this big-endian guest, so
the probe swaps them. `emu_stop` inside a memory-write hook makes Unicorn re-run the store, so it cannot
be used to undo writes.

Current stop: the firmware runs `main()`, writes its settings, then calls the power-off routine. It most
likely finds no valid power-on reason in the UEM (power key, charger, alarm). Next: find the power-on
reason check (caller chain `0x012D4E84` → `0x0129D7FA`) and model the UEM status registers so the phone
believes the power key was pressed.

## New firmware and the 2626 stand-in (2026-12-27)

The user downloaded 212 Nokia firmware archives into `resources/firmware/firmware.center/` (7.8 GB).
`tools/firmware_index.py` lists them in `resources/firmware/INDEX.md` (129 phones; kinds: WinTesla
split, Care Suite `.mcusw`, Phoenix `.exe`, BB5 `.fpsx`). The download is incomplete: 204 of 416 manifest
files are missing, all with a letter after the model number (`2600c`, `6230i`, `3120c`, `E71`, …),
including both 2600c versions (RM-340 v05.61 and v06.82). The user needs to fetch those.

Closest relatives of the 2600c-2, extracted to `resources/firmware/extracted/` and prepared into
`resources/firmware/DCT4_unpacked/` (all `A2` format, descrambled by `tools/dct4_crypt.py`):

| Phone | Key | Strings | Fit |
| --- | --- | --- | --- |
| 2626 RM-291 v06.81 | MCU 0xC979 | Nokia2626, MIDP-2.0, `hw_*.c`, **UEMCLITE** | best stand-in (same power chip as the 2600c) |
| 2610 RH-86 v07.11 | MCU 0x1678 | Nokia2610, MIDP-2.0, **UEMCLITE** | near-identical to the 2626 |
| 2760 RM-258 v06.82 | MCU 0x8A1B | Nokia2760, TIKU | same versions as the 2600c (05.61/06.82) but TIKU |
| 1208 RH-105 v05.80 | MCU 0x1B85 | UPP8M ids, TIKU | the PoC||GTFO phone |

2626 probe command (log `docs/dct4-probe-2626.txt`):

```
.venv/Scripts/python tools/dct4_probe.py resources/firmware/DCT4_unpacked/2626_RM-291_06.81/flash.plain \
  --raw resources/firmware/DCT4_unpacked/2626_RM-291_06.81/flash.raw --code-end 0x1897154 \
  --flash-id 0020:8804 --ram 0x07000000=0x100000 --ram 0x00700000=0x100000 --max 1500000000
```

What the 2626 needed beyond the 3100 models:

- Code goes up to `0x01897154`, so the flash data device starts after the MCU (`--code-end`).
- The timer must read the same value twice in a row (`0x010992CE`): counter now ticks every third read.
- Flash table (`0x010BCD04`): Samsung EC:22F8/22E8/2404, Spansion 01:2C7E/327E, ST 20:8804, third word
  wildcard. ST `0020:8804` (Intel command set) passes.
- Power-on reason (`0x0109A332`): bit 0 = power key = UEM reg 0x1F bit 1 (field `0x1F0002`, read in
  `0x01220C3C`); without it the firmware powers off. Probe starts UEM with reg 0x1F = 0x0002.
- Battery check (`0x0129D99C`): ADC via UEM reg 0x19 (channel/start) → reg 0x1A (result); 0xFFFF meant
  "no battery" → power off. Probe answers 0x200 for every channel.

Boot log now: `Reset … UEMStatusR` → `HW init done, entering main().` → `AMAZON (ELBE, NAXOS) LCD
recognized` → `Warning: 'malloc' called instead of os_block_alloc` (OS heap running).

Open: the ROM block-decrypt stand-in (0x84000E) is called ~200,000 times; the firmware probably retries a
security check. The probe runs about 1 million instructions per second, so long boots take tens of
minutes; P9 (fast engine) matters before the screen work.

## The real 2600c-2 firmware (2026-12-27)

Source: the user's `resources/Nokia_2600_Classic_RM-340.zip` (Care Suite set v07.60; no programs inside,
only two `.url` shortcuts, which were not extracted). Files are in `resources/firmware/DCT4/RM-340/`:
`rm340__07.60.mcusw`, `.ppm_ad/ej/el/eo/eq`, `.image_ad/ej/el/eo`, plus the `.dcp`/`.vpl` product files
left in the zip.

`python tools/dct4_prepare.py resources/firmware/DCT4/RM-340 resources/firmware/DCT4_unpacked/RM-340_07.60 ej`
→ MCU `0x01000000`-`0x01AB4D30` (key `0x8A1B`), PPM `ej` `0x01C40000` (key `0x5BB8`), content `0x02000000`.
Strings: `Nokia 2600c-2`, `RM-340`, `RM-341`, `V 07.60`, `TIKU`. Same key and reset jump (`EA01FFBE`) as the
2760, so the **2760 (RM-258) is its real sibling**, not the 2626.

Probe command (log `docs/dct4-probe-2600c2.txt`):

```
.venv/Scripts/python tools/dct4_probe.py resources/firmware/DCT4_unpacked/RM-340_07.60/flash.plain \
  --raw resources/firmware/DCT4_unpacked/RM-340_07.60/flash.raw --code-end 0x1ab4d30 --flash-id 0089:8981 \
  --ram 0x07000000=0x100000 --ram 0x00700000=0x100000 --max 300000000
```

New for the 2600c-2:

- Flash space is 32 MB (`0x01000000`-`0x02FFFFFF`); the ID routine writes to `0x02DC0000`.
- Flash table at `0x0108ABC4` (pointer at `0x01089DB8` + 0xB0): Samsung EC:2208/2600, Spansion
  01:317E/397E, ST 20:882C/881C/883C, Intel **89:8981**; third word wildcard.
- Serial status `0x0601042A` (next to CBUS; `hal_i2c_init` just before): waits for bit 1 then bit 0
  (`0x011E6976`), data in `+0x2E`, control `+0x2C`. Probe now reports bits 0-1 set (untested run).

Start-up log reached (MTC = master task control):
`main()` → `hw_lcd_init() == 1` → `mon_init()` → `os_init()` → `hw_kbd_startup_timer_start()` →
`pmm_init()` → `Start ASIC WD` / `Start SW WD` → `adc_init()` → `em_boot_primary_init()` →
`hw_startup_reason_get() == 1` (power key) → **`MTC:SU:NORMAL`** → `em_boot_battery_info_get() == 1` →
`hal_i2c_init()` → `Exec…`. The LCD driver reads `SUEZ LCD Id1/Id2/Id3`; IDs come back 0.

Speed: the Python/Unicorn probe manages about 1 million instructions per second with its hooks, so every
step costs minutes. The next big step is P9: the fast Rust engine.

## P9: the Rust engine `crates/nokia-dct4` (2026-12-27)

- CPU: `armv4t_emu` 0.1.3 (MIT, ARMv4T = ARM7TDMI). Our `Bus` does big-endian memory, so no endian tricks.
- Ported from the probe: memory map (internal RAM, `0x0070_0000`, external RAM `0x0300_0000`, API RAM,
  `0x0700_0000`), 32 MB flash with raw alias, `FlashChip` (ID, CFI, program, buffered program, erase),
  CBUS + UEM registers (power key in reg 0x1F, ADC answer in reg 0x1A), clock lock bits, clock-mode
  register, serial status, trace port, semihosting (-1), ROM stand-ins (copy, Claudia decrypt no-op,
  others return 0).
- Better than the probe: the timer counts executed instructions (`Config::timer_div`, 64 per tick).
- Speed: **34 M instructions/s** (release build) against about 1 M/s for the probe.

Command (output in `docs/dct4-run-2600c2.txt`):

```
cargo build --release -p nokia-dct4
target/release/dct4-run.exe resources/firmware/DCT4_unpacked/RM-340_07.60/flash.plain \
    resources/firmware/DCT4_unpacked/RM-340_07.60/flash.raw 1ab4d30 --max 300000000
```

2600c-2 in 300 M instructions (8.7 s), after the probe's `hal_i2c_init()`:
`Execute startup selftests` → `st_startup_selftests_run()` → `SELFTEST_FAIL:FATAL` → start-up reason
`MTC_SELFTEST_FAIL` → `nmprtlib_init()` → `hw_init(HW_WARM_START)` → `hw_lcd_power_control(LCD_POWER_ON)` →
`sec_dct4_integrity_test()`. LCD driver: `LCD DMA timeout`, `LCD HW semaphore only!`. The ROM copy and
decrypt stand-ins run about 760,000 times (a security loop, still open).

Next: find which self-tests fail and make them pass; model the LCD controller and its DMA (the screen
comes through there); then interrupts and the OS timer.

## P11: the 2600c-2 display (2026-12-27)

Found by logging register writes in the engine (`dct4-run --mmio`) and reading the driver around the
`LCD DMA timeout` message (`0x011E6204`).

- **Serial display interface** in the CBUS block: `0x0601041A` = command byte, `0x0601041C` = data byte,
  `0x0601042A` = status (bit 0 / bit 1 waited for). The controller is called "SUEZ" in the firmware.
- **Commands** (standard display set): `11` sleep out, `DA/DB/DC` read ID, `0F`, `36 00`, `26 04`,
  `3A 05` (RGB565), `2D` colour table (32 red, 64 green, 32 blue entries), `2B`/`2A` row/column window
  (4 bytes: start hi, start lo, end hi, end lo), `2C` memory write (2 bytes per pixel, big-endian),
  `29` display on.
- **Geometry**: controller memory 132×162. The driver clears columns 0-1 and 130-131 and rows 0 and 161,
  then writes the visible window **columns 2-129, rows 1-160 = 128×160**.
- **DMA controller** `0x06100000`, channel registers at `+0x10·n`: `+0` control (bit 0 = start, e.g.
  `0x259`), `+4` count - 1, `+8/+A` destination (`0x0601041C`), `+C/+E` source. Big pictures go in 16 KB
  pieces (`0x3FFF`); the DMA-done interrupt handler starts the next piece and clears the driver's flag.
- Engine: `crates/nokia-dct4/src/lcd.rs` (controller model + PNG writer), DMA in `bus.rs`;
  `dct4-run ... --png FILE` saves the whole controller memory at 3× scale.

Result: `docs/screenshots/2600c2-first.png`: the top 64 rows of the visible window are white (the
firmware's start-up clear, first 16 KB piece); the rest stays black because the next pieces need the
DMA-done interrupt (P12).

## P12: interrupts on the 2600c-2 (2026-12-27)

- **Vectors**: RAM `0x00`-`0x1C` is empty; the secured ROM supplies `ldr pc, [pc, #0x18]` in each slot,
  jumping through the firmware's table at `0x20`-`0x3C` (undefined `0x0108A0A4`, SWI `0x0108A058`, aborts
  `0x2220`, IRQ `0x010E85F0`, FIQ `0x2290`). The engine now writes those 8 instructions at power-on.
- **Interrupt controller** (dispatcher `0x010831BC`, 79 sources, tables in RAM): group table at `0x2690`,
  12 bytes per group = status register, ack register, mask register:
  group 0 `0x060100B8`/`0x06010008`/`0x0601000A`, group 1 `0x060100BA`/`0x0601000C`/`0x0601000E`,
  groups 2-6 `0x06010100`..`0x06010108` (status) with ack/mask at `0x06010010`+4·(g-2) / +2.
  Pending = status & mask; ack is write-1-to-clear. Source table at `0x2AD8` (handler, descriptor →
  bit, group).
- Sources seen: group 2 bit 6 = **DMA done** (`0x01082F1D`), bit 0 (`0x11D5` in RAM), bit 2
  (`0x017B8555`, enabled when the OS starts, likely the OS tick), bits 7, 9, 10, 13, 14, 15; group 3 bits 2
  and 3; group 5 bit 7.
- **DMA done** is raised 2,000 instructions + transfer length after each DMA start: **full 128×160 frames
  now arrive** (3 pieces chained by the handler); `LCD DMA timeout` is gone.
- **Random number generator** (`0x01485278`): mixes timer counters into an 8-byte state and encrypts it with
  ROM function `0x84000E` mode `0x90`. With a do-nothing stand-in it repeated values and a unique-random
  loop (`0x01087316`) never ended. The engine now mixes the block with splitmix64 for mode `0x90`.
- **Flash busy**: the RAM flash driver (`0x102C`) waits until it has seen the chip busy once after an
  erase; the chip model now reports busy for a few status reads after program/erase.

Start-up log now continues past `sec_dct4_integrity_test()`: `pn_init()` → `filesys_init()` →
`file2_asl_init()` → `mulder_startup_dump_data()` → `gdi_init()` → `MTC_Prod_Init()` → **`Resume Core
tasks` → `Resume product tasks` → `Resume MTC_CTRL_TASK`**. Masks then: group 0 `0x0800`, group 1 `0x0003`,
group 2 `0x0004`, group 3 `0x0004`, group 5 `0x0080`.

Open: without a tick the CPU sits in an idle loop at `0x01541D48`; with `--tick 50000` (group 2 bit 2)
it takes 14 ticks and then calls `hw_reset_generate` (watchdog likely: `Start ASIC WD` / `Start SW WD`).
Next: find the timer that drives group 2 bit 2 (writes to `0x0601010A`-`0x06010132`) and the watchdog
(feed register) so the OS can run.

## Research: ngfxe, an open DCT4 emulator (2026-12-27)

Found while searching GitHub: **ngfxe** ([djr-747/ngfxe](https://github.com/djr-747/ngfxe), mirror
defteame/ngfxe, MPL-2.0, Rust, by the author of the DCT3 emulator). It runs real firmware on UPP phones
(6220, 6610i, 3220, 5140, 7250i; 3100 and others listed elsewhere), with the Lead3 DSP in full and an
emulated GSM network; TIKU (6230) is being brought up. Clone in `resources/tools/ngfxe` (commit `e9b41ea`).

- Its catalogue lists the **2600 classic RM-340/RM-341 as UPP8M v6.11, UEMCLite v3.0, family `upp`**
  (versions 05.21-07.60). So the 2600c-2 sits in ngfxe's main family even though its firmware names TIKU.
- Licence: MPL-2.0 is file-level copyleft and works with our GPL-3 app. We use its documented facts and
  reimplement them; copying a file would keep that file MPL-2.0 with its notice.
- Other projects seen: x1ongzhu/nokia_6600_recomp (UPP_WD2 Symbian, boot notes), Mr-Kumar-Abhishek/nokia1100
  (bare-metal Rust OS for UPP2M, a minimal boot reference), bitplane/nokia-dct3-re (MAME, DCT3).

Facts taken from ngfxe's `ngfxe-ip-upp/src/ctsi.rs` (CTSI = interrupt controller + MCU timer, `0x06010000`):

| Offset | Register | Behaviour |
| --- | --- | --- |
| `+0x00` | CTSIARR | bit 9 busy (reads 0); writing 4 or 8 = software reset |
| `+0x08+4g` | IMSR (mask set) | write 1 = disable source bits |
| `+0x0A+4g` | IMCR (mask clear) | write 1 = enable; reads back the enabled bits |
| `+0xB8`, `+0xBA`, `+0x100..+0x108` | IIDR (pending) | write 1 to clear; group 2 also shows bits 14-11 (software interrupts) |
| `+0x24` / `+0x26` | IMMR / IMMCVR | command `0x10` depth+1, `0x08` depth-1, `0x04` depth 0; IRQ only at depth 0 |
| `+0x28` / `+0x2A` | FMMR / FMMCVR | same for FIQ (groups 0-1 are FIQ, 2-6 IRQ) |
| `+0x112` | MTPCR | prescale counter, down from MTPLR |
| `+0x114` | MTPLR | prescaler load, 0x9F = divide by 160, input 32,768 Hz |
| `+0x116` | MTCR | free-running 16-bit counter |
| `+0x118` | MTITR | match: **OS tick = group 2 bit 7 (source 0x408)** |
| `+0x10E` | CTCWCR | call timer word; 1 ms call timer = group 2 bit 0 (0x40F) |

Group 2 sources by bit: 15 UEM (0x400), 14-11 software (0x401-0x404), 10/9 MDI DSP messages, 8 registered
time event (SCC = RET), 7 OS tick, 0 call timer. UEM (ngfxe `ngfxe-pmic-uem`): CBUS device 1, 32 registers,
`UEMStatusR` 0x1F (bit 1 power key, bit 3 charger), ADC control `CBCtrlR` 0x19 (channel bits 15-12, start bit
11) with 10-bit results, channels 1 BTEMP, 6 BSI, 9 VCHAR, 12 VBAT; **watchdog `WDR` 0x12** (firmware reloads
it with 0x20 = 32 s; 0 means power off).

My earlier guesses this corrected: `+0x08` was not "ack" (it is mask set); the mask must accumulate; the
OS tick is bit 7, not bit 2 (bit 2 is source 0x40D: firing it caused the reset after 14 "ticks").

## P12 result (2026-12-27)

Engine changes: CTSI with real mask set/clear, pending latches, IRQ/FIQ depth, FIQ delivery, and the MCU timer
(MTCR from 32,768 Hz ÷ (MTPLR+1), tick when MTCR reaches MTITR, `Config::instr_per_32k` = 793 ≈ 26 MHz).
Idle loops now **skip ahead to the next scheduled interrupt**.

2600c-2: 119 interrupts taken in 3 billion instructions; start-up completes:
`Resume MTC_CTRL_TASK` → `st_background_selftests_run()` → `os_reg_event_mode_start()` → **`mtc_idle_loop()`**.
Then `hw_reset_generate(0x18)`, called from `0x01679124` when an event value equals `0xA1`, most likely the
control task acting on the failed start-up self-tests (`SELFTEST_FAIL:FATAL`). Next: P10, the self-tests.

## P10: power-up self-tests pass (2026-12-27)

The "self-tests" are ngfxe's **13 power-up loop tests**: the UPP test interface (TESTIF, `0x0600F000`,
`+0x0C`/`+0x0E` = connection-test lines) switches a UPP↔UEM interface pin onto a GenIO bit of the PUP block
(`0x06010200`: set `+0x02/+0x06/+0x2C`, clear `+0x04/+0x08/+0x2E`, pin status `+0x0A/+0x0C/+0x30`, MBUS
`+0x1C` bit 9 direct mode, `+0x1E` bit 7 TX / bit 6 RX). The firmware drives a GenIO output and reads the
level back through a loop inside the UEM, enabled by a UEM register:

| Loop (UEM pins) | Lines (GenIO) | Enable |
| --- | --- | --- |
| EARDATA → MICDATA | 0 → 1 | UEM reg 0x0A bit 3 |
| TXID → RXID, TXQD → RXQD | 2 → 3, 4 → 5 | UEM reg 0x1B bit 10 |
| AUXD → UEMINT, SLEEPX → SLEEPCLK | 6 → 7, 8 → 9 | UEM reg 0x0C bit 5 |
| SIMCLKI → SIMIODAI (gate SIMIOCTRL) | 16 → 17 (gate 18) | UEM reg 0x0C bit 5 |
| MBUSTX → MBUSRX | MBUS pad | always |

Tables from ngfxe (`ngfxe-parts::upp::TESTIF_LINES_UPP8M`, `ngfxe-parts::uem::SELFTEST_LOOPS_UEMK`,
`ngfxe-ip-upp::stwire`); reimplemented in `crates/nokia-dct4/src/selftest.rs` (with a unit test).
Also added: the **1 ms call timer** (group 2 bit 0, every 26,000 instructions while enabled).

Result: `st_startup_selftests_run()` passes, start-up reason **`MTC_NORMAL`** (was `MTC_SELFTEST_FAIL`), and the
start-up again runs to `mtc_idle_loop()`.

## The next blocker: the DSP (2026-12-27)

After `mtc_idle_loop()` the phone still calls `hw_reset_generate(0x18)`. The cause, from `0x010FA56C`: the control
task logs `TRA_MTC_PNS_DEV_TIMEOUT` and picks action `0xA1` (reset) when a PhoNet device (code `0x7C`) has not
answered: the **Lead3 DSP**, which we do not emulate. ngfxe answers it either by running the DSP's own code
(LLE, `ngfxe-cpu-c55x`) or with an HLE stand-in at the MDI mailbox (`ngfxe-dsp-hle-mdi`, about 11,300 lines:
GSM layer 1, sleep-clock calibration, tones, MIDI, speech).

## Decision: the 2600c-2 runs on ngfxe (user, 2026-12-27)

Our own engine (`crates/nokia-dct4`) stays as the quick research tool; the phone itself is brought up on ngfxe
(`resources/tools/ngfxe`, MPL-2.0), which already emulates the DSP, sound, network, keys and Java on UPP phones.

**Building ngfxe here.** `git submodule update --init --depth 1` (the `modules/ngfxe-assets` submodule), then
`CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 cargo build --release -p ngfxe-cli`
(about 7 min). The default profile (fat LTO, one codegen unit) runs out of memory linking `ngfxe.exe` on this PC.

**Proof on a phone ngfxe supports.** `ngfxe factory build --installer RM-37_DP_ver_7_0_mcusw_04_20.exe` built the
6610i image in 15.6 s, byte-identical to ngfxe's tested image (`rm37-0420-bare`, die `66e13c39…`), into
`%LOCALAPPDATA%\ngfxe\dies\rm37-0420-bare\r3\final.nor`. `ngfxe run --flash <it> --steps 1.5G --screenshot`
reaches the standby screen: `docs/screenshots/ngfxe-6610i-idle.png`.

**The 2600c-2 on ngfxe today.** `ngfxe identify flash.plain` reads it (RM-340 V 07.60, 10-04-09, entry 0x01080000),
and ngfxe's catalog already has `dct4/2600-classic-rm340`. `ngfxe run` refuses it: no board for RM-340.
`cargo xtask new-product RM-340 --dry-run` names what is missing. Every item is data in ngfxe's own structure
(`docs/guide/adding-a-phone.md`):

1. **UPP8M v6.11**: a `SiliconRev` in `ngfxe-parts/src/upp.rs`, a row in `ngfxe-node-upp/src/capabilities.rs`
   `REVISIONS`, and the family's `CAPABILITIES.silicon`. Our engine supplies the facts: flash CS0 0x01000000,
   raw view +0x08000000, entry rule (B at 0x01000100), the TESTIF lines (self-tests passed with UPP8M's table).
2. **UEMCLite v3.0**: a companion part naming a model by key. The self-tests passed with `SELFTEST_LOOPS_UEMK`,
   so it is a candidate for `ModelKey("uemk-edge")` (to be checked against UEMCLite's own register use).
3. **The SUEZ serial panel**: 128x160 RGB565, commands at 0x0601041A, data at 0x0601041C (see P12 above).
   ngfxe has no SUEZ panel; its five phones have parallel 128x128 panels.
4. **The Intel 0089:8981 flash**: ngfxe has no part for it yet.
5. The board itself (`products/rm340/`): keys, battery, bands, and the DSP rule (`All(Lle)`, the DSP's own code).

## P13a: the UPP8M v6.11 die in ngfxe (2026-12-27)

Read on the 07.60 build (`flash.plain`, disassembled with `arm-none-eabi-objdump -M force-thumb`):

- The container `rm340__07.60.mcusw` has a 0xD4 token at file offset `0x75`: ASIC ids **3160 3161 3162 3164 3166**.
- `DSP_UPPIdR` (`0x0600B000`) readers: `0x011F55E6` (hw_mdi's family gate: `id & 0x0FF0` in {0x030, 0x040, 0x120,
  0x130, 0x140, 0x160}, else fault `0x0148534C`) and `0x010803E6` (equals `0x2140`? picks `0xC00`, else `0x800`).
  All five ids pass the gate; the model uses `0x3161`.
- hw_mdi's DSP bank table at `0x01860E64` is v3's, row for row.
- ngfxe branch `retrophone-2600c2` commit `0aaf6a9`; patch in `patches/ngfxe/`.

## P13b: UEMCLite v3.0 in ngfxe (2026-12-27)

- ngfxe's `dct4_uem` landmarks (masked SHA-256 of `hw_uem_read`'s table load) find the 6610i 04.20's `uem_bits[]` at
  `0x015CA7E0` (load at `0x0134DE60`), but nothing in the 2600c-2 07.60; the 6610i's 37 rows (4 bytes each) appear
  nowhere in 07.60. Its UEM driver differs. Script: a 30-line Python matcher over the published hashes.
- Strings in 07.60: `ST_UEM_CBUS_IF_TEST`, `Reset, ctsi.CTSIARR, uem.UEMStatusR`; no UEMCLite name.
- So `UEMCLITE_3_0` names `uemk-edge` as a choice [S], CBUS device 1 and the UEMK loops from our engine's run.

## P13d: the Intel 0089:8981 flash in ngfxe (2026-12-27)

- Accept table `0x0108ABC4`, 24-byte rows: maker, device, third word (FFFF = any), flags, script pointer, a size-like
  byte (0x09 or 0x0A). The Intel row is `0x0108AC6C`: `0089 8981 FFFF`, script `0x0108AF4C`, byte 0x0A.
- The Intel script writes `0x60, 0x03` at word `0x284B`: Intel "set read configuration register", which ngfxe models.
- 32 MiB: the image is 19.5 MB and the ID routine writes `0x02DC0000`; the manual's "128 Mbit" is too small.
- ngfxe `NOR_INTEL_8981` + `GEOM_256M_UNIFORM_128K` (block map [S]); test `test_nor_intel_8981_32m`.

## Upstream check (2026-12-27)

- `djr-747/ngfxe` has nothing past `e9b41ea`; the `defteame/ngfxe` mirror is 1,025 commits ahead (0.4.6): a `uemclite`
  power-chip model (Nokia 1600, RH-64, UPP2M v2), more UPP dies (v1.1, v4.3, UPP2M), monochrome panels, a `Dcs16`
  display model (16-bit windows, for the 7610 on the parallel port). No UPP8M v6, no SUEZ, no 8981 flash.
- ngfxe issue [#36](https://github.com/defteame/ngfxe/issues/36) asks for the 2600 classic; no work on it.
- GitHub search found no other 2600c-2 / UEMCLite emulator.

## P13e: the SUEZ panel in ngfxe (2026-12-27)

- 07.60's start-up stream (our engine's log): `11 DA DB DC 11 0F 36(00) 26(04) 3A(05) 2D(00 02 04 06 08 0A 0C 0E ...)`,
  four border clears, `2B(00 01 00 A0) 2A(00 02 00 81) 2C(FF...) 29`. Windows are 16-bit start/end pairs; RAM 132x162;
  visible columns 2..0x81, rows 1..0xA0.
- **DMA (P13f)**: the LCD driver's piece sender (`0x011E6182`) writes the piece's first byte to `UIF+0x1C` itself and
  starts hw_dma (`0x01082F38`) from buf+1 with size N-1, 16 KiB pieces. So the size register is the bytes DMA moves
  (our engine's "count - 1" read it wrong). hw_dma writes control bit 8 for mode 1, else bit 9: `0x259`. ngfxe's
  BRAIN ignores bits 8/9, raises IRQ 0x409 (group 2 bit 6) at the end; its UIF pulses a request a byte after each
  write. Covered with no change; test in `ngfxe-ip-upp/tests/brain_dma.rs`.
- `hw_lcd` id read at `0x011E7232`: each of DA/DB/DC, two reads, second kept (so a dummy byte first). Id3 and Id1 are
  then looked up in lists at `0x0185E684` that hold only `0x00FF`: nothing is refused.
- ngfxe: `UIF+0x1A` UIFLCDCR and `+0x1C` UIFLCDTDR are these registers. Added panel `suez` (`CmdSet::SerialWide`,
  `ram_rows` 162; the other panels keep 132), part `SUEZ` in `ngfxe-parts`, model key in the `upp` family.
