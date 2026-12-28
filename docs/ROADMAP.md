# Roadmap: desktop phones that boot

> **Halted on 2026-12-28.** The project is now an inventory and launcher over other people's emulators (see
> README and AGENTS.md rules 7-9). This file is kept as history of our own engine work; do not pick tasks from it.

Plan changed on 2026-12-27: **desktop only** (Windows first, Linux next). The app boots real Nokia
firmware where an engine exists, and shows phones and games by category. A `.jar` installer puts
games on a phone. The web build is frozen: keep it compiling only while that costs nothing.

How to use this file: pick the first task whose status is `todo` and whose "needs" are `done`.
Do one task, run its check, commit, then mark it `done` with the date and commit. A new session
starts here after [HANDOVER.md](../HANDOVER.md).

## Phone families and engines

| Family | Phones | Engine | How it boots | State |
| --- | --- | --- | --- | --- |
| DCT3 | 2100, 3210, 3310, 3330, 3410, 5210 (and 23 more in the engine) | [djr-747/nokia-dct3-emulator](https://github.com/djr-747/nokia-dct3-emulator), C, GPL-2 | real MCU firmware; DSP by HLE v2, so no DSP dump needed | engine exists, Linux-tested; clone in `resources/tools/nokia-dct3-emulator` (commit `ae58fee`) |
| Symbian S60 / N-Gage | N-Gage, N70, N95, 3650… | EKA2L1, C++ | real phone ROM + RPKG dump supplied by the user | engine exists; clone in `resources/tools/EKA2L1` |
| Series 40 (DCT4, BB5) | 3100, 6230, 6300… | **none exists** | — | stage 1: our own S40-style phone shell running `.jar` files in Kilox. Stage 2: research a real DCT4 engine |
| J2ME on any Java phone | everything with Java | Kilox (already in the app) | not a boot; runs the MIDlet | works |

Engine notes:

- The DCT3 engine has a headless host in `src/web/main.c` (functions `dct3_web_boot`, `dct3_web_run_cycles`,
  `dct3_web_fb`, key input). Our host copies that loop without Emscripten.
- **Licence:** the DCT3 repo says "GPLv2" with an OpenSSL exception, and one source file says
  GPL-2.0-or-later. Kilox is GPL-3.0-only. GPL-2.0-only code cannot ship in one binary with GPL-3.0-only
  code. So the DCT3 engine runs as a **separate program** (`dct3-host`) that our app starts and talks
  to over pipes. That is allowed whatever the answer, and a crash in C code cannot take the app down.
  EKA2L1 runs the same way.
- Our DCT3 files: `resources/firmware/DCT3/<pack>/`. `...E` = MCU+PPM flash file, `...0` = full flash
  (probably what the engine calls `.fls`). Confirm in task D2.
- Builds: the user's global rule says ask before any local build and prefer GitHub Actions. The repo has
  no remote yet, so each build task starts by asking.

## Stage A: app shell for phones and categories

| ID | Task | Needs | Done when | Status |
| --- | --- | --- | --- | --- |
| A1 | Phone list as data: extend `PHONES` with family, Java support and firmware engine + product code | — | unit test: every phone has an engine | done 2026-12-27: `Phone.family/java/firmware`, 14 phones (6 DCT3, N-Gage added); games match `java_phones()` only. Keypad layout per phone moves to D7 |
| A2 | Firmware scanner: find DCT3 packs under a user folder and match them to phones by product code (NHM-5 → 3310) | A1 | test maps all six packs in `resources/firmware/DCT3` | done 2026-12-27: `nokia_catalog::firmware::scan_dct3`. EKA2L1 ROMs move to S3 |
| A3 | Home screen with two tabs: **Phones** (grid, a badge saying "boots" / "needs firmware" / "Java shell") and **Games** (current catalog) | A1 | manual check: both tabs show; clicking a phone opens a detail page | todo |
| A4 | Game categories: genre, publisher, screen size, engine; keyword search | — | search "racing 240x320" returns matching games | todo |
| A5 | `.jar` installer: pick or drop a `.jar`/`.jad`, choose a phone, copy into the app library under that phone; refuse files that are not MIDlets | A1 | test installs a fixture `.jar` and rejects a text file | todo |
| A6 | `EmulatorCore` grows a `Media::Firmware` variant and a `PhoneSession` that owns a child process | A1 | trait compiles; Kilox still passes its tests | todo |

## Stage D: DCT3 phones boot in the app

Parked by the user on 2026-12-27 after D4: the DCT3 engine is proven, so bringing it into the app
(D5-D10) comes later. Newer phones come first: stage N below.

| ID | Task | Needs | Done when | Status |
| --- | --- | --- | --- | --- |
| D1 | Settle the DCT3 licence: read every licence header and `third_party/` notice; write the result here | — | this file names the licence of each part | done 2026-12-27, see notes |
| D2 | Find which of our files the engine accepts: read its flash loader (`src/hw/flash`, launcher in `run`) and the `.fls` format | — | notes here say which file to pass for each pack | done 2026-12-27, see notes |
| D3 | Build the engine in WSL (`make gui`, `make trace`) and boot our packs headless | D2 | screenshot of the standby screen recorded in TESTING.md | done 2026-12-27: 3410, 3210 standby; 3310, 3330 time prompt; 2100, 5210 CONTACT SERVICE |
| D4 | Write `dct3-host`: a headless C program from `src/web/main.c` minus Emscripten, with a stdin/stdout protocol | D3 | runs in WSL; a script boots the 3310 and saves a PNG of standby | done 2026-12-27: `tools/dct3-host/` (protocol in its README); `smoke.py` passes on 3410 and 3310 |
| D5 | Build `dct3-host` for Windows (MSYS2 clang or MinGW; drop OpenSSL/network parts behind the engine's own flags) | D4 | `dct3-host.exe` boots the 3310 on Windows | todo |
| D6 | Rust side: `Dct3Process` implements `EmulatorCore` by talking to `dct3-host` | A6, D4 | integration test boots to standby (ignored when firmware is absent) | todo |
| D7 | Phone skin and keypad for 3310/3410 in the app, keys mapped to the engine's keypad matrix (`docs/keypad-input-3310.md`) | D6, A3 | manual: play Snake II on the 3310 inside the app | todo |
| D8 | Buzzer sound through the existing audio output | D7 | manual: ringtone plays | todo |
| D9 | Save and resume: the engine's machine snapshot plus NVRAM, kept per phone | D6 | close and reopen resumes the same screen | todo |
| D10 | Add 2100, 3210, 3330, 5210 profiles | D7 | each boots to standby; TESTING.md row per phone | todo |

### D3 result: how to boot by hand

WSL copy: `~/dct3/nokia-dct3-emulator` (root user). Packages: build-essential clang lld python3 pkg-config
libsdl2-dev libssl-dev libgsm1 libgsm1-dev. `make gui` builds `build/dct3_boot_trace_gui`; `make trace`
builds `build/dct3_boot_trace` (make then fails on a demo run of a missing file; ignore it).

```sh
./run 3410 boot FW=<pack>/NHM2NX05.460 PPM=<pack>/NHM2NX05.46E "EEPROM=<pack>/3410 virgin eeprom.pmm" MODEL=3410 LCDOUT=/tmp/3410.pgm
./run 3410 gui  FW=... PPM=... EEPROM=... MODEL=3410      # live window through WSLg
```

`MODEL=` is required with our file names, or the engine guesses 3310. Boot takes about a minute.
The screen dump is a PGM (`LCDOUT`).

### D1 result: licences in the DCT3 engine

- Project code: GPL v2 text in `LICENSE`, plus an OpenSSL linking permission from the author. The
  README says "GPLv2" and calls the combined-binary review "open". Three files say
  `GPL-2.0-or-later`. Treat the whole engine as **GPL-2.0-only**, which cannot share a binary with
  Kilox (GPL-3.0-only). Decision: separate program (`dct3-host`). Our app talks to it only through pipes.
- Parts in `third_party/`: mGBA ARM core MPL-2.0; jsmn, klib, quicly MIT; GSM 06.10 codec
  (`gsm610/COPYRIGHT`, TU Berlin permissive); stb public domain/MIT; OpenSSL Apache-2.0 and picotls
  MIT (networking only). The C54x DSP interpreter (`src/lib/c54`) is GPL-2 (credited to QEMU
  Calypso / bbaranoff).
- `dct3-host` must ship with its source and these notices.

### D2 result: which files to pass

The engine (`tools/boot_trace.c`, `fw_load`) reads WinTesla FIASCO files directly: records start with
`0x0B`, a 24-bit big-endian address, a checksum byte, a 24-bit big-endian length and a header checksum.
So no assembly step is needed. Knobs (from `tools/boot_trace_config.c`): firmware path = MCU, `PPM=`,
`EEPROM=`, `MODEL=`. The engine's `tools/fls_assemble.py` is mentioned but not in the repo.

| Phone | MCU (path) | `PPM=` | `EEPROM=` | Engine-tested version? |
| --- | --- | --- | --- | --- |
| 2100 NAM-2 | `NAM205.840` | `NAM205.84E` | none (flash NVRAM; `2100sharp.pmm` is 2 MB, check) | yes, v5.84 |
| 3210 NSE-8 | `NSE8NX06.000` | one of `NSE8NX06.00A`…`.00Y` (language packs) | none (I²C EEPROM, built-in factory settings) | yes, v6.00 |
| 3310 NHM-5 | `NHM5NY06.390` | `NHM5NY06.39E` | `v.1.pmm` or `v.2.pmm` | no (engine pins v5.79; v6.39 appears as `3310v6` custom) |
| 3330 NHM-6 | `NHM6NX04.500` | `NHM6NX04.50E` | `3330 virgin eeprom.pmm` | yes, v4.50 |
| 3410 NHM-2 | `NHM2NX05.460` | `NHM2NX05.46E` | `3410 virgin eeprom.pmm` | yes, v5.46 (profile names these exact files) |
| 5210 NSM-5 | `nsm5_5.400` | `nsm5_5.40e` | `5210 virgin eeprom.pmm` | yes, v5.40 |

Checked from headers: `NHM5NY06.390` starts at 0x200000 (MCU), `NHM5NY06.39E` at 0x340000 (PPM).

## Priority now (2026-12-27): Nokia 2600c-2 boots in the emulator

The user's top goal. Path until 2026-12-27: our own DCT4 engine (P1-P12), which found the 2600c-2's hardware
facts. **From 2026-12-27 (user's choice): the phone runs on ngfxe** (`resources/tools/ngfxe`), task P13 below,
split into P13a-P13j. Our engine stays as the research tool.

**Firmware:** version **07.60** is the latest. A Care Suite set is three files, `rm340__07.60.mcusw`
(MCU), `rm340__07.60.ppm_<xx>` (language) and `rm340__07.60.image_<xx>` (content), per a Russian
download page found 2026-12-27. Nokia's servers (Navifirm) are gone, so copies exist only on third-party
file sites. **Claude does not download them** (untrusted sources); the user fetches them and puts them in
`resources/firmware/DCT4/RM-340/`. Then: `python tools/dct4_prepare.py resources/firmware/DCT4/RM-340
resources/firmware/DCT4_unpacked/RM-340_07.60` and run the probe command it prints.

| ID | Task | Needs | Done when | Status |
| --- | --- | --- | --- | --- |
| P1 | Own descrambler (`tools/dct4_crypt.py`, MIT port of nokia-recomp's, tables credited) | — | byte-identical to the approved nokia-recomp output on 3100 MCU and PPM | done 2026-12-27 |
| P2 | One-step prepare for a firmware folder (`tools/dct4_prepare.py`) | P1 | 3100 folder gives `mcu.plain`, `mcu.raw`, 21 PPMs | done 2026-12-27 |
| P3 | **User** puts the RM-340 files in `resources/firmware/DCT4/RM-340/` | — | files present | done 2026-12-27 (from the user's zip, v07.60) |
| P3b | Use the 2626 (RM-291, UEMCLite) as stand-in until P3 | — | 2626 probed as far as the 3100 | done 2026-12-27: past power-on reason and battery check, OS heap running |
| P4 | Prepare and inspect the 2600c-2 firmware: key, flash ranges, strings (`Nokia2600c`, version), reset path; compare with the 3100 in `docs/dct4-notes.md` | P3 | notes section "2600c-2 firmware" | done 2026-12-27: TIKU platform, sibling of the 2760 |
| P5 | Run the probe on the 2600c-2 with every 3100 device model; fix what differs (UPP8M v6.11, UEMCLite, bigger flash) | P4 | it reaches `HW init done, entering main().` | done 2026-12-27: reaches `MTC:SU:NORMAL` start-up and `hal_i2c_init()` |
| P6 | Call timer and interrupts (shared with N5; can be done on the 3100 first) | — | the OS gets past `hw_call_timer.c` | done 2026-12-27 (it was the clock-mode register); then flash ID, CFI and settings storage modelled; next blocker: power-on reason in the UEM (P6b) |
| P6b | UEM power-on reason: make the firmware see a power-key start instead of powering off (`0x0129D7FA`) | P6 | the OS keeps running past the power-off path | done 2026-12-27 on the 2626 (UEM reg 0x1F bit 1 + ADC answer) |
| P6c | ROM decrypt retry loop (0x84000E called ~200k times) and the next stop | P6b | the OS reaches its first task loop / LCD writes | todo |
| P7 | LCD: find the display driver writes (128×160 TFT, 16-bit colour), dump the frame buffer as PNG | P5, P6 | PNG of the first 2600c-2 screen | moved to P11 (Rust engine) |
| P8 | Keypad matrix and power key; boot to standby | P7 | standby PNG; a key press changes it | todo |
| P9 | Move the device models from the Python probe into a real engine (Rust crate `nokia-dct4`, fast ARM interpreter, our code) and add it as a backend | P8, A6 | the 2600c-2 boots inside the app | in progress 2026-12-27: crate + `dct4-run` done, 34 M instr/s, 2600c-2 reaches self-tests and LCD power-on; app backend later |
| P10 | Self-tests: find which fail (`st_startup_selftests_run`) and model what they check | P9 | no `SELFTEST_FAIL` | done 2026-12-27: loop-test wiring from ngfxe, `MTC_NORMAL`; reset remains (DSP, P13) |
| P11 | LCD controller + DMA in the engine; frame buffer to PNG (`dct4-run --png`) | P9 | first 2600c-2 screen as PNG | done 2026-12-27: `docs/screenshots/2600c2-first.png` (first DMA piece: white start-up clear) |
| P12 | (done 2026-12-27 with ngfxe's CTSI facts: masks, depth, MCU timer OS tick, idle skip; start-up reaches `mtc_idle_loop()`, then a reset on failed self-tests) Interrupt controller: DMA-done (to finish frames) and OS timer interrupts. Vectors in RAM at 0x20 (IRQ handler found in the 3100 at 0x0130E720); interrupt source table near `0x06010554`/`0x06010500` | P11 | full frames; OS tasks run; standby screen | done 2026-12-27 |
| P13 | Run the 2600c-2 on ngfxe (user's choice, 2026-12-27) | P10 | `ngfxe run` boots the 2600c-2 to standby and takes keys | in progress: ngfxe builds here, 6610i boots to standby from our installer; next P13a |

### P13: the 2600c-2 on ngfxe, step by step

**Revised 2026-12-27.** Upstream moved on: the `defteame/ngfxe` mirror is 1,025 commits past our base `e9b41ea`
(at `40b4b724`, ngfxe 0.4.6), with a real `uemclite` power-chip model (from the Nokia 1600, RH-64), more UPP dies and
boards, and a reworked display crate. Its [issue #36](https://github.com/defteame/ngfxe/issues/36) asks for the
2600 classic; no work on it yet. So our work moves to branch `retrophone-2600c2-up` on `defteame/main`:
P13a die and P13d flash re-applied, P13b now on the `uemclite` model (not `uemk-edge`), P13c regenerated with
upstream's xtask, P13e redone on the new display crate (`CmdSet::SerialWide { rows: 162 }`; upstream's `Dcs16`
model has 16-bit windows too but sits on the parallel port, and the UPP node is typed to `Lcd`). The old branch
`retrophone-2600c2` (on `e9b41ea`) is kept. On the new base (2026-12-27) the die, flash, power-chip, capability and
display tests pass (SUEZ test included). The full node, assembly, product and catalogue run passes but for two catalogue
tests that fail because RM-340 has no board yet (P13g fixes both).

Work in `resources/tools/ngfxe` on branch `retrophone-2600c2` (create it first); commit there after each step,
and record each step in `docs/dct4-notes.md` and `docs/TESTING.md`. Guide: `docs/guide/adding-a-phone.md` in
ngfxe. Every value is a `Fact` with evidence: `Fact::c` (read in the firmware or seen in a run), `Fact::d`
(derived), `Fact::s` (supposed), `Fact::u` (unknown); cite "RetroPhone nokia-dct4 run" or the firmware address.
Check after each step: `cargo xtask new-product RM-340 --dry-run` (what is still missing), `cargo test` of the
crates touched, and the thin-LTO CLI build (HANDOVER "Rules for ngfxe work").

| ID | Task | Files (in ngfxe) | Facts to use | Done when | Status |
| --- | --- | --- | --- | --- | --- |
| P13a | Die **UPP8M v6.11**: a `SiliconRev` `upp8m-v6.11`, copied from `UPP8M_V3_5` | `src/emulator/libs/phones/ngfxe-parts/src/upp.rs`; row in `src/emulator/libs/nodes/ngfxe-node-upp/src/capabilities.rs` `REVISIONS`; `CAPABILITIES.silicon` in `src/emulator/libs/phones/ngfxe-products-upp/src/lib.rs`; `ngfxe-assembly` `tests/capabilities.rs` keeps them equal | flash CS0 `0x01000000`, raw alias `0x09000000`, entry B at `0x01000100` (`ngfxe identify`: `0xEA01FFBE` → `0x01080000`), TESTIF lines = `TESTIF_LINES_UPP8M` (self-tests pass with them, P10), PDRAM 1 MiB at 0 (our engine). `asic_id`: find what the firmware compares DSPMIF+0x00 with (as v3.5's notes do at `0x0139456E`); candidates if unsure. Marking, code, process, package: `src/product-catalog/data/hardware.yaml`, else `Fact::u` | dry run no longer names the die | done 2026-12-27 (ngfxe `0aaf6a9`): `asic_id` candidates 0x3161 (chosen) / 3160 / 3162 / 3164 / 3166 from the 0xD4 token; gate at `0x011F55E6`; bank table at `0x01860E64` equals v3's; marking and package unknown |
| P13b | Power chip **UEMCLite v3.0**: a `CompanionPart` that names a model by key | `src/emulator/libs/phones/ngfxe-parts/src/uem.rs` | candidate `ModelKey("uemk-edge")`: the 2600c-2 self-tests pass with `SELFTEST_LOOPS_UEMK` (P10), CBUS device 1, ADC. Evidence the way `UEMK_4_4` did it: compare the firmware's `uem_bits[]` table with 04.08's at `0x016BB428` | dry run no longer names the power chip | done 2026-12-27 as a choice (ngfxe `UEMCLITE_3_0`): `uemk-edge` [S], CBUS device 1 and the UEMK loops from our engine's run. 07.60 has no `uem_bits[]` the `dct4_uem` landmarks find, nor the 6610i's 37 rows. The dry run still names the chip: it only matches a model key starting `uemclite` |
| P13c | Product skeleton | `cargo xtask new-product RM-340` writes `src/emulator/libs/phones/ngfxe-products-upp/src/products/rm340/` | example to copy: `products/nhl4jx/mod.rs` (7250i) | ngfxe builds with the empty product | done 2026-12-27: `cargo check -p ngfxe-products-upp -p ngfxe-cli` passes; 154 product and catalogue tests pass |
| P13d | Flash part **Intel 0089:8981** | the flash parts in `src/emulator/libs/hardware/ngfxe-part-mem/` | ID `0089:8981` (table at fw `0x0108ABC4`), 32 MiB `0x01000000`-`0x02FFFFFF` (the TIKU ID routine writes `0x02DC0000`), Intel command set + CFI as in our `crates/nokia-dct4/src/flash.rs` | the image's flash ID check passes in an ngfxe run | part done 2026-12-27 (ngfxe `NOR_INTEL_8981`, 32 MiB, Intel set by maker code; block map uniform 128 KiB [S]); a unit test answers 0089:8981 at `0x01DC0000` and erases one 128 KiB block. The run check waits for the board (P13g/h) |
| P13e | Panel **SUEZ** (serial, 128x160 RGB565) | `src/emulator/libs/hardware/ngfxe-part-display/` (its five phones have parallel 128x128 panels) | commands at `0x0601041A`, data at `0x0601041C`, status `0x0601042A`; commands 11, DA/DB/DC (ID read), 36, 26, 3A 05, 2D, 2A/2B, 2C, 29; RAM 132x162, visible cols 2-129 x rows 1-160; IDs logged as `SUEZ LCD Id1/Id2/Id3`. Our `crates/nokia-dct4/src/lcd.rs` | white start-up frame as in `docs/screenshots/2600c2-first.png` | done 2026-12-27 in a unit test (ngfxe `suez` panel, `tests/suez.rs`: 07.60's start-up stream gives a white 128x160 glass); in a run with P13h. The UIF's `+0x1A`/`+0x1C` are the panel's command/data registers already |
| P13f | LCD **DMA** | check ngfxe's UPP DMA block covers it | controller `0x06100000`, channel n at +0x10*n (+0 control bit 0 start, +4 count-1, +8/+A dest, +C/+E source); DMA-done IRQ group 2 bit 6 | full frames reach the panel | done 2026-12-27: ngfxe's BRAIN covers it, no change. Same registers, done = IRQ 0x409 (group 2 bit 6), the size is the units moved (the driver writes byte 0 itself and DMAs buf+1 with N-1), control `0x259`'s bit 9 is ignored as bit 8 is; new test `the_2600_classic_control_word_moves_the_same_piece`. Full frames in a run: P13h |
| P13g | **Board** `rm340-r1` | `products/rm340/mod.rs` | keys (find the keypad matrix in the firmware; the 6610i's `shared/keypad.rs` as model), battery, bands GSM 900/1800, DSP rule `All(Lle)` with the DSP program from the catalog's `builds.yaml`; then `cargo xtask new-product RM-340 --pin` | `ngfxe run --board list` shows it | done 2026-12-27 (quick: keypad, UEMCLite setup, battery borrowed [S]); first runs boot and trace, then a CTSI data abort at `0x06010132`; see HANDOVER |
| P13h | **First run** | — | `ngfxe run --flash resources/firmware/DCT4_unpacked/RM-340_07.60/flash.plain --steps 100M`, then 1.5G with `--screenshot`; fix what stops it (compare with our engine's trace, `docs/dct4-run-2600c2.txt`). Risk: the firmware mentions TIKU; if the UPP node lacks a TIKU-era block, the `tiku` family (6230, in bring-up behind a feature) may hold it | start-up screen PNG; **stop for the user to test** | todo |
| P13i | Image **from the installer** (Care Suite set `rm340__07.60.mcusw` / `.ppm_*` / `.image_*`) | the product's `PackageRule`; `ngfxe factory` | `factory build --installer` refused the folder ("Access is denied") and a `.image_*` alone ("content image"); find which input it takes, else add a rule for this set | `ngfxe factory build` makes an RM-340 die with its content | todo |
| P13j | **Standby, keys, sound** | — | `--screenshot` at standby, a key script, tones | standby PNG; a key press changes it; **stop for the user to test** | todo |
| P14 | ngfxe as the **DCT4 backend in the app** (`crates/nokia-backends`, like `dct3-host`: a process, or link the crates; MPL-2.0 is compatible with GPL-3) | — | phone list entry for the 2600c-2 in `nokia-catalog` (`FirmwareEngine::Dct4`) | the 2600c-2 boots and takes keys inside RetroPhone | todo |

## Stage N: newer phones (revised 2026-12-27, user asked for the 2600 classic)

**B1 result changes the plan:** the RM-340 service manual says the 2600 classic is built on the **UPP8M**
chip, "the digital ASIC of the DCT4 generation base band" (ARM7TDMI + TI Lead3 DSP, UEMCLite power chip,
128 Mbit NOR flash, 16 Mbit PSRAM, 128×160 TFT). So it is a late DCT4 phone, not BB5, and it moves to
track N-DCT4 (tasks N9-N12). The BB5 engines below stay useful for the 2700 classic, 6300, X2-01, C3-00
and X3-00.

Three tracks. Each one can be picked up on its own.

| Track | Phones | Engine | State |
| --- | --- | --- | --- |
| **N-DCT4** (tasks N1-N12) | **Nokia 2600c-2 (2600 classic, RM-340/341, UPP8M) is the user's first target** (2026-12-27). Until its firmware arrives, `dct4-probe` is built and tested on the 3100 (same ARM7TDMI/UPP family). Then 3200, 6100, 6610, 7210 … (23 phones with firmware in `resources/firmware/DCT4_unpacked`) | none exists: we build `dct4-probe` / `dct4-host` on the DCT3 engine's ARM core | N1-N3 done; 3100 code descrambled, reset path known |
| **N-BB5** (tasks B1-B9) | 2700 classic (RM-561) first, then 6300 (RM-217) | [lori47/nokia-series40-emulator](https://github.com/lori47/nokia-series40-emulator) (Rust, GPL-3.0-or-later, fork of c3emu: ARM926 interpreter + JIT, desktop/web/Android). [thorstenduval/Taurus](https://github.com/thorstenduval/Taurus) (C++, GPL-3.0) as a second reference | no firmware yet; clones in `resources/tools/` |
| **N-ready** (tasks R1-R3) | X2-01 (RM-709), C3-00 (RM-614): boot to home screen in nokia-series40-emulator. X3-00 (RM-540): boots to the S40 UI with Java games in Taurus | existing engines | needs the user's firmware only |

Why these engines fit: both are GPL-3, the same family as Kilox, so unlike the DCT3 engine they could be
linked into the app. nokia-series40-emulator is Rust with a desktop build
(`cargo build --release -p c3emu`), so it can become a backend crate. Neither includes firmware.

**2600 classic facts (to verify in B1):** RM-340 (EU/Asia, GSM 900/1800) and RM-341 (AT&T, 850/1900),
2008, Series 40 5th Edition Lite (Wikipedia), 128×160 screen. Its chip is not confirmed. Its closest
emulated relatives are the 2700 classic and 6300 (Nokia **RAPGSM**, ARM9, RETU/TAHVO power chips;
2700 reaches its date/time screen in the research harness, 6300 stops at an I2C ID check). If the
2600 classic is RAPGSM too, B6 starts from the 2700 work.

**Firmware:** BB5 phones ship as `.mcusw` (MCU), `.ppm_*` (language) and `.image_*` (content) files.
We have none. The user supplies them (Claude does not download phone firmware) into
`resources/firmware/BB5/<type>/`.

### Track N-BB5 tasks

| ID | Task | Needs | Done when | Status |
| --- | --- | --- | --- | --- |
| B1 | Confirm the 2600 classic chip and memory size: RM-340 service manual (ManualsLib) | — | chip named with its source | done 2026-12-27: UPP8M (DCT4), see `docs/dct4-notes.md`; the 2600 classic leaves this track |
| B2 | User puts RM-561 (2700 classic) firmware (`.mcusw`, `.ppm_*`, `.image_*`) in `resources/firmware/BB5/RM-561/` | — | files present; `resources/README.md` lists them | waiting for user |
| B3 | Read the files with our own parser (FIASCO/BB5 layout per Taurus `docs/firmware.md` and the S40 repo's `tools/`): segments, load addresses, whether code is plain | B2 | segment table in `docs/bb5-notes.md` | todo |
| B4 | Build nokia-series40-emulator's desktop binary on Windows (`cargo build --release -p c3emu`) | — | binary runs and asks for firmware | done 2026-12-27: builds in about 3 min, 0 errors; `target/release/c3emu.exe` (1.6 MB) prints `usage: c3emu <firmware.mcusw> [--ppm FILE] [--content FILE] [--storage DIR] [--headless]` |
| B5 | Read the S40 repo's `docs/reports/rm561-*.md` and list what the 2700 still lacks | B3 | gap list in `docs/bb5-notes.md` | todo |
| B6 | Continue the RM-561 profile in our fork of the engine; boot until it stops; fix one device model at a time | B4, B5 | first LCD output (PNG) | todo |
| B7 | Keypad and boot to standby | B6 | PNG of standby; key changes the screen | todo |
| B8 | Run a built-in Java game on the real firmware | B7 | game screen PNG | todo |
| B9 | Backend in the app: `nokia-backends` gains an S40 engine (linked crate, GPL-3) | B7, A6 | Phones tab boots a BB5 phone | todo |

### Track N-ready tasks

| ID | Task | Needs | Done when | Status |
| --- | --- | --- | --- | --- |
| R1 | User supplies X2-01 (RM-709) firmware; boot with nokia-series40-emulator desktop build | B4 | home screen; result in TESTING.md | waiting for user |
| R2 | Same for C3-00 (RM-614) | B4 | home screen | waiting for user |
| R3 | Build Taurus (CMake) and boot X3-00 (RM-540) firmware | user files | S40 UI | waiting for user |

### Track N-DCT4

How we unpack DCT4 installers without running Nokia programs: `7z x <installer>.exe` gives
`Disk1/data1.cab`; `D:/temp/unshield/unshield.exe -d out x data1.cab` gives `products/<type>/archive.dpc`
and `.ini` files. We do **not** run the bundled `DPcompactor.exe` (a downloaded program); task N1 reads
`.dpc` files with our own code. The `.dpc` starts `5D 00 00 80 00` and then holds a list of
file names, which looks like LZMA-compressed parts.

| ID | Task | Needs | Done when | Status |
| --- | --- | --- | --- | --- |
| N1 | `.dpc` reader: a script in `tools/` that lists and extracts files from `archive.dpc` | — | extracts `rh19__06.110` and the PPMs from the RH-19 v9.00 installer | done 2026-12-27: `tools/dpc.py` (format in its header; `--self-test`) |
### N1 result

`python tools/dpc.py extract <archive.dpc> <out> 'rh19__06.*'` gave 149 files into
`resources/firmware/DCT4_unpacked/RH-19_v9.00/` (git-ignored):

- `rh19__06.110`: MCU image, 5,522,505 bytes.
- `rh19__06.11a`…`.11w`: language packs (PPM), header text `V 06.11 / 17-05-05 / RH-19`.
- `rh19__06.01d`: an older 6.01 pack.
- `rh19__06.11.ucp_*`: 126 operator content images, some for the 3120.

All start `A2 00 00 00 <u32 LE> 0E C8 ...`. That is not the DCT3 `0x0B` record format;
N3 decodes it. The `.dpc` also holds about 1,190 operator settings files (`.pp`, `.mcs`, `.ws2`, …)
that Phoenix writes to the phone; we skip them for now.

| N2 | Unpack all 45 DCT4 installers with N1; write which phones and versions have an MCU image | N1 | table in this file | done 2026-12-27: `tools/dct4_unpack.py`; 25 installers have an MCU, see N2 result |
### N2 result

`python tools/dct4_unpack.py resources/firmware/DCT4 resources/firmware/DCT4_unpacked "C:/Program Files/7-Zip/7z.exe" D:/temp/unshield/unshield.exe`
(about 5 minutes, 1.2 GB out, git-ignored). It keeps MCU images and language packs. Add `--ucp` for
content images. Phone names come from `resources/reference/phonedb3.htm`; codes it lacks are marked *.

| Type | Phone | MCU image (version) | PPMs |
| --- | --- | --- | --- |
| RH-19 | 3100 / 3120 | `rh19__06.110` (6.11) | 21 |
| RH-30 | 3200 | `rh3010pra05.340` (5.34) | 19 |
| RH-9 | 3510i * | `rh9__05.350` (5.35) | 18 |
| NPL-5 | 5140 | `npl4_npl5_50pra3.170` (3.17) | 11 |
| RM-74 | 6030 | `rm74__y3.430` (y3.43) | 32 |
| NPL-2 | 6100 | `npl2__06.200` (6.20), `npl2__06.310` (6.31) | 18 each |
| NPL-3 | 6200 * | `npl360pr04.220` (4.22) | 2 |
| RH-12 | 6230 | `rh12_28_11005.500` (5.50) | 20 |
| RM-72 | 6230i (DCT4.5) | `rm72_73_11003.500`, `.880`, `.890` | 19-38 |
| NPL-1 | 6310i | `npl110_7.000` (7.00) | 14 |
| NHL-4U | 6610 * | `nhl4__05.650` (5.65) | 18 |
| RM-37 | 6610i | `rm-3704.200` (4.20) | 17 |
| NHM-1 | 6650 (3G) | `nhm1_05.400_bt` (5.40) | 6 |
| NHL-6 | 6800 * | `nhl6_5105.460` (5.46) | 20 |
| RH-23 | 7200 * | `rh23_33b40pra04.300` (4.30) | 19 |
| NHL-4 | 7210 * | `nhl4__05.630` (5.63) | 18 |
| NHL-4JX | 7250i * | `nhl4jx05.410` (5.41) | 18 |
| RM-17 | 7260 | `rm17__05.100` (5.10) | 21 |
| NMM-3 | 7600 (3G) | `nmm3_04.030_bt` (4.03) | 8 |
| RM-13 | 8800 | `rm13_33_11004.160`, `.170` | 22 each |
| NHM-4 | 8910 * | `nhm4__04.030` (4.03) | 16 |
| NHM-4NX | 8910i | `nhm4nx5.310` (5.31) | 17 |
| NPE-4 | unknown * | `npe4__05.100` (5.10) | 15 |

No MCU (update or content-only packages): NHL-4U 13.1, NHM-7 (8310), NPL-5 18.1, RH-19 9.10/9.20,
RH-30 17.1, RM-13 153.1, RM-17 5.10/5.20, RM-37 7.1/7.2, RM-72 134.1/134.2, NPM-9 (6510).
Not InstallShield, unpacker needed: RH-18 (1100), RM-104 (5140i) x2, RM-4.

| N3 | Read the 3100 MCU image: format, load address, entry point, Thumb/ARM | N1 | notes in `docs/dct4-notes.md` | done 2026-12-27: format in `tools/dct4_flash.py`; descrambled with nokia-recomp `dct4decrypt.py`; big-endian ARM7, reset code at `0x0105B300`, first registers `0x06009000`/`0x06010004` |
| N4 | `dct4-probe`: run the MCU image on an ARM core and log every hardware register access until it stops | N3 | log of the first registers touched and where boot halts | done 2026-12-27: `tools/dct4_probe.py` (Python + Unicorn, research only); 3100 runs to a CBUS assertion (`hw_cbus.c` 432 "CBUS Busy!"), see `docs/dct4-notes.md` |
| N5 | Map the hardware from N4 (first: the CBUS controller, found at `0x06010400`, and the UEM chip behind it): UPP ASIC timers, interrupts, keypad, LCD controller, CCONT/UEM power chip. Reuse public DCT4 notes (Blacksphere, Nokix, osmocom list) | N4 | each register group named in `docs/dct4-notes.md` | in progress 2026-12-27: CBUS, clocks, timer calibration, trace port, RAM windows and ROM stand-ins done; firmware reaches `main()` and the OS; next: call timer + interrupts (see notes) |
| N6 | Fake each peripheral just enough to pass boot, one at a time | N5 | boot reaches the first LCD write | todo |
| N7 | LCD model (128×128 colour) and screen dump | N6 | PNG of the first screen | todo |
| N8 | Keypad and boot to standby | N7 | PNG of 3100 standby; key press changes the screen | todo |
| N9 | User supplies 2600 classic (RM-340) firmware into `resources/firmware/DCT4/RM-340/` (installer, or Care Suite files) | — | files present | waiting for user |
| N10 | Unpack and read it with `dct4_unpack.py` / `dct4_flash.py`; check the descrambler key; note how it differs from the 3100 (UPP8M v6.11, "BB4.0 LiteV2", flash size) | N9, N3 | notes in `docs/dct4-notes.md` | todo |
| N11 | Run it in `dct4-probe`; model the differences (UEMCLite, 128×160 TFT, larger flash) | N10, N6 | first screen PNG | todo |
| N12 | Keypad, standby, a built-in game | N11 | standby PNG and a game PNG | todo |

## Stage S: Symbian phones boot in the app (EKA2L1)

| ID | Task | Needs | Done when | Status |
| --- | --- | --- | --- | --- |
| S1 | Read EKA2L1's frontends: is there a headless or library mode, and how are device ROMs installed? | — | notes here | todo |
| S2 | **Ask the user**, then build EKA2L1 for Windows (CI preferred) | S1 | the stock app runs | todo |
| S3 | Start EKA2L1 from our app for a chosen phone, in its own window first | A6, S2 | Phones tab "Boot" opens an N-Gage/N70 when the user has the ROM | todo |
| S4 | Embed: render EKA2L1's screen in our window (shared texture or frame pipe) | S3 | screen inside our skin | todo |
| S5 | `.sis`/`.sisx` installer through EKA2L1's install command | S3 | installs a free test `.sis` | todo |

## Stage J: Series 40 phones (Java shell now, real engine later)

| ID | Task | Needs | Done when | Status |
| --- | --- | --- | --- | --- |
| J1 | S40 shell: a phone screen with a simple menu (Games, Gallery-free) listing the jars installed on that phone; opening one runs Kilox at that phone's resolution | A3, A5 | manual: 6300 shell lists and runs two games | todo |
| J2 | Preinstalled games: offer the 133 jars from `resources/firmware/DCT4_extracted` on the matching phone (Bounce on 6610/3200, Snake EX2 on 3100…) | J1, A2 | each phone shows its own built-in games | todo |
| J3 | Research a real DCT4 engine: CPU (ARM7TDMI in UPP), memory map and peripherals from the RH-19 (3100) firmware; reuse the DCT3 engine's ARM core (mGBA). Write findings in `docs/dct4-notes.md` | — | notes list the boot ROM path, flash layout and first peripherals touched | todo |
| J4 | DCT4 boot prototype: run 3100 MCU firmware to the first LCD write | J3 | trace shows the first LCD command | todo |

## Later

- Game screenshots: match `j2me-full-romset/Photos/` to games (see IMPROVEMENTS.md).
- 3D J2ME games: FreeJ2ME-Plus as a child process.
- The 3410 firmware has its own Java; installing a `.jar` into the real 3410 would need the engine's flash or FBUS path.

## Done

(move tasks here with date and commit)
