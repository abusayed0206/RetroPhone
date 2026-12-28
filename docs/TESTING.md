# Test log

Add rows; never delete old ones. A pass only covers the platform, engine version, phone and game named.

Engine versions: **K1** = Kilox `bf1f4070`.

## How to test

```sh
sh scripts/fetch-games.sh
cargo test --workspace --no-fail-fast -- --include-ignored
```

The starter game test runs each game on its default phone, presses OK, Right and 5, saves, loads the
save into a second copy, and checks that both draw the same picture 30 frames later.

To test your own collection, point `GAMES_DIR` at a folder of `.jar` files (PowerShell):

```powershell
$env:GAMES_DIR = "D:\MyGames"; cargo test -p nokia-backends --test starter_games -- --ignored --nocapture folder_report
```

It prints PASS or FAIL and the time for each file, and a total. A game that closes itself also counts as FAIL, and a
PASS does not prove the picture is right, so look at new games in the app too.

## Automated results

| Date | Platform | Engine | Phone | Game or file | Result |
| --- | --- | --- | --- | --- | --- |
| 2026-12-26 | Windows 11 | K1 | 6300 | Lost Keep | Pass, 608 KiB save |
| 2026-12-26 | Windows 11 | K1 | 6300 | Shooter | Pass, 2758 KiB save |
| 2026-12-26 | Windows 11 | K1 | 6300 | Picross | Pass, 903 KiB save |
| 2026-12-26 | Windows 11 | K1 | 6300 | Oki | Pass, 677 KiB save |
| 2026-12-26 | Windows 11 | K1 | 6300 | Sudoku J2ME 0.1 | **Fail**: `UnresolvedField`, does not start |
| 2026-12-26 | Windows 11 | K1 | 6300 | RustJ2ME samples (4) | **Fail**: Java 8 class files, which phones never supported |
| 2026-12-26 | Windows 11 | none | none | Catalog: manifest, icon, screen size, bad files | Pass, 3 tests |
| 2026-12-26 | Windows 11 | K1 | 6300 | Asteroids | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Retro Snake | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Asteroid Belt | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Dungeons of Hack | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Labyrinth J2ME | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Minesweeper (Herenyi) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Minesweeper (George) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Sudoku (Ströbel) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Sudoku (Parker) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Sudoku (Pernice) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | SudokuME (Schoerk) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | jSudoku (de Vries) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Pong | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Reversi (Bunton) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Reversi (eIrOcA) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | jtReversi (Jataka) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | RogueLikeMobile | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | SimpleXonix | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Xonix | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Sokoban (lotec) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Sokoban (Tux) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Solitaire (jhvm) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | MidpMan, MobiChess | Pass; left out of the set (Pac-Man copy; copyright notice on screen) |
| 2026-12-26 | Windows 11 | K1 | 6300 | Brick Bend, Ruby Rush | **Fail**: `UnsupportedProfile`, made for KDDI phones |
| 2026-12-26 | Windows 11 | K1 | 6300 | Mole Pop, Three Marks | **Fail**: Java 8 class files |
| 2026-12-26 | Windows 11 | none | none | Flag Drop, Pulse Ring, Star Lift, Tile Twins | Not run: no manifest, so not phone games |
| 2026-12-26 | Windows 11 | K1 | 6300 | Addiction demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Adventures of Aggto demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Alien Hunter demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 5800 | AMazingTD | Pass |
| 2026-12-26 | Windows 11 | K1 | N70 | Arkanoid 2006 demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | BattleBrain demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6610 | Blazers demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Block Breaker Holidays demo (Gameloft) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Bomber (Tabatsky) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6610 | Bon Bonn Cafe demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 3410 | Brickoid demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | BubbleBreaker (Dutt) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Carrom demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6610 | Castle Phraktus 1 and 2 demos | Pass |
| 2026-12-26 | Windows 11 | K1 | N70 | Contr Terrorism 3D episode 2 demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Countermove demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Crazy Rat demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | DiceME | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | digitsME | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | DS BlackJack demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Encantadia demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Escluderlate | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Falldown | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Frog Escape | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Goldminer Trium demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | FreeCell (hazel) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | I-play Bowling demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6610 | I-Volt demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Jnake | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | jTiles | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Lost in Paris | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Lunar Lander | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Macroman demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Mayhem Plus demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Mega Block | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Mobile Bungee demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | MobileTD demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Monster-Tris | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | OutRun demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Pentiko demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Phantasy Star demo | Pass |
| 2026-12-26 | Windows 11 | K1 | N70 | Project A demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6610 | Push Box demo | Pass |
| 2026-12-26 | Windows 11 | K1 | N70 | Shadows of Malquidious demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 3410 | Shooter (JavaXpert) | Pass |
| 2026-12-26 | Windows 11 | K1 | 5800 | Silent Hill 3 demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | SnakeMIDlet | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Snakies demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6610 | Solar Legend trial | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Stack demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | StrangeMaze 3D trial | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Sudoku Suite demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Sun sample games | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | S.M. Blackjack Supreme demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | S.M. Sudoku demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Super Yum Yum demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Tank Ace 1944 demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Glass Cube demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Time Cops demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Tiny Go | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Turbo Jet Ski 3D demo (Gameloft) | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Virus Buster demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | War of Dragons demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Wolfram X demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | xUno ME | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Yokiyo demo | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Road Pizza | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Video Poker | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | Stalker (SerGreen), Transforma123 demo | Pass, but 32 s for about 130 frames |
| 2026-12-26 | Windows 11 | K1 | 6300 | CovertOps 3D demo | Pass, but 12 s for about 130 frames |
| 2026-12-26 | Windows 11 | K1 | 6300 | Word Snake ME | Blank after 1 s of game time; pass after 25 s of real time |
| 2026-12-26 | Windows 11 | K1 | 6300 | AMazingTD | Refuses this phone: needs 360×640. Passes on the 5800 |
| 2026-12-26 | Windows 11 | K1 | 6300 | Dark Woods, Mobile Sand demo | **Fail**: blank after 25 s |
| 2026-12-26 | Windows 11 | K1 | 6300 | Billiards demo (Motorola) | **Fail**: `UnsupportedClassOperation` |
| 2026-12-26 | Windows 11 | K1 | 6300 | RollerBot demo | **Fail**: `UnsupportedMethod`, constructor |
| 2026-12-26 | Windows 11 | K1 | 6300 | Sudoku J2ME (Vault copy) | **Fail**: `UnresolvedField` |
| 2026-12-26 | Windows 11 | K1 | 6300 | DynamoKid demo, SimME | Pass; left out (cracker's tag; needs an online login) |
| 2026-12-26 | Windows 11 | none | none | Catalog: screen width at the end of a file name | Pass |
| 2026-12-26 | Windows 11 | K1 | 6300 | agneay/j2me-100-games (MIT), 98 new files, folder_report | Pass, 98 of 98, about 0.5 s each |
| 2026-12-27 | Windows 11 | K1 | 6300 | 9 open-source games (Bomber 2, Bombman x2, jtReversi, MobileBG, Pocket Sudoku, Bomber Spectrum, Solitaire4j, MegaBlock), folder_report | Pass, 9 of 9, 0.57 s total |

| 2026-12-27 | WSL2 Ubuntu 24.04 | DCT3 `ae58fee` HLE v2, headless boot 250M steps | 3410 | NHM-2 v5.46 MCU+PPM+virgin EEPROM | Pass: standby "Telstra", Menu/Names (`docs/screenshots/dct3-3410-boot.png`) |
| 2026-12-27 | WSL2 Ubuntu 24.04 | DCT3 `ae58fee` HLE v2 | 3210 | NSE-8 v6.00, PPM `.00A`, no EEPROM file | Pass: standby "Telstra" |
| 2026-12-27 | WSL2 Ubuntu 24.04 | DCT3 `ae58fee` HLE v2 | 3310 | NHM-5 v6.39 + `v.1.pmm` | Pass: boots to the first-start "Time: hh:mm" prompt |
| 2026-12-27 | WSL2 Ubuntu 24.04 | DCT3 `ae58fee` HLE v2 | 3330 | NHM-6 v4.50 + virgin EEPROM | Pass: boots to "Time: hh:mm" prompt |
| 2026-12-27 | WSL2 Ubuntu 24.04 | DCT3 `ae58fee` HLE v2 | 2100 | NAM-2 v5.84, no EEPROM file | Fail: "CONTACT SERVICE" (engine profile is a scaffold; try `2100sharp.pmm` or the engine's factory EEPROM) |
| 2026-12-27 | WSL2 Ubuntu 24.04 | DCT3 `ae58fee` HLE v2 | 5210 | NSM-5 v5.40 + virgin EEPROM | Fail: "CONTACT SERVICE" (engine profile is a scaffold) |
| 2026-12-27 | WSL2 Ubuntu 24.04 | dct3-host (engine `ae58fee`, HLE, `-O2`) | 3410 | NHM-2 v5.46 + virgin EEPROM via `smoke.py` | Pass: standby, left soft key opens Menu > Messages; 0.89x real time; 53 s identity search at boot |
| 2026-12-27 | WSL2 Ubuntu 24.04 | dct3-host (`-O2 -flto`) | 3310 | NHM-5 v6.39 + `v.1.pmm` via `smoke.py` | Pass: time prompt, OK answers "Invalid time"; 0.85x real time |
| 2026-12-27 | Windows 11, Python 3 | tools/dpc.py | 3100 (RH-19) | `RH-19dp_v_9.00__mcu06.11.exe` → `archive.dpc` | Pass: 1,339 entries, stream size matches the table (93,475,247 bytes); MCU, 20 PPMs and 126 UCP images extracted; `--self-test` passes |
| 2026-12-27 | Windows 11, Python 3, 7-Zip, unshield | tools/dct4_unpack.py | 45 DCT4 installers | `resources/firmware/DCT4/*.exe` | Pass: 25 MCU images (23 phone types); 16 packages have no MCU; 4 fail (not InstallShield: RH-18, RM-104 x2, RM-4) |
| 2026-12-27 | Windows 11, Python 3 | tools/dct4_flash.py | 3100, 6100 | `rh19__06.110`, `rh19__06.11a`, `npl2__06.200` | Pass: all block header checksums match; self-test passes |
| 2026-12-27 | Windows 11, Python 3 | nokia-recomp dct4decrypt.py (MIT) | 3100 | `rh19__06.110` (key 0x9218), `.11a` (key 0x19ED) | Pass: self-test; output has `Nokia3100`, `V 06.11`, MIDP-1.0 strings and ARM reset code |
| 2026-12-27 | Windows 11, Rust stable | nokia-series40-emulator `28c494b` (c3emu) | — | `cargo build --release -p c3emu`, run with no firmware | Pass: builds with 4 warnings; prints its usage. No phone tested (no BB5 firmware) |
| 2026-12-27 | Windows 11, Python 3 + Unicorn 2.1.4 | tools/dct4_probe.py | 3100 | descrambled `rh19__06.110` | Pass (probe): self-test passes; firmware runs reset code and C start-up, 102 register accesses, stops at "CBUS Busy!" assertion then `hw_reset_generate` |
| 2026-12-27 | Windows 11, Python 3 + Unicorn 2.1.4 | tools/dct4_probe.py with CBUS, clock, timer, ROM stand-ins | 3100 | descrambled `rh19__06.110` + raw alias | Progress: "HW init done, entering main()", OS starts, stops at `hw_call_timer.c` 288 assertion after about 1.5 billion instructions |
| 2026-12-27 | Windows 11, Python 3 | tools/dct4_crypt.py (own port) + dct4_prepare.py | 3100 | `rh19__06.110`, `.11a`-`.11w` | Pass: self-test; same keys (0x9218, 0x19ED) and byte-identical to nokia-recomp in all 338 + 58 blocks; only the uncovered gap 0x2C-0x63 differs (0xFF vs 0) |
| 2026-12-27 | Windows 11, Python 3 + Unicorn 2.1.4 | tools/dct4_probe.py + clock mode, Intel flash (ID, CFI, program, erase) | 3100 | descrambled `rh19__06.110` + raw alias | Progress: passes call timer, flash ID and configuration; settings storage writes 220 words; then the firmware enters its power-off routine (waits on UEM reg 0x1F bit 1) |
| 2026-12-27 | Windows 11, Python 3 | tools/firmware_index.py, dct4_prepare.py | 2760, 2626, 2610, 1208 | user download (firmware.center) | Pass: 210 archives indexed; four phones extracted and descrambled (model strings found) |
| 2026-12-27 | Windows 11, Python 3 + Unicorn | tools/dct4_probe.py (`--flash-id 0020:8804`, UEM power key, ADC 0x200) | 2626 RM-291 v06.81 | `flash.plain` + `flash.raw` | Progress: main(), LCD recognized, power-on reason and battery check pass, OS heap running; run stopped by hand after ~25 min (too slow) |
| 2026-12-27 | Windows 11, Python 3 + Unicorn | tools/dct4_probe.py (32 MB flash, `--flash-id 0089:8981`) | 2600c-2 RM-340 v07.60 | user zip, `ej` variant | Progress: start-up log to `MTC:SU:NORMAL`, startup reason 1 (power key), battery info 1, `hal_i2c_init()`; LCD ID read returns 0; stopped at serial status poll (now modelled, rerun stopped by user for time) |
| 2026-12-27 | Windows 11, Rust release | nokia-dct4 (dct4-run), 5 unit tests | 2600c-2 RM-340 v07.60 | `flash.plain` + `flash.raw` | Pass (tests); boot progress: 300 M instr in 8.7 s (34 M/s), past i2c to self-tests (FATAL fail), warm start, LCD power on, integrity test; `LCD DMA timeout` |
| 2026-12-27 | Windows 11, Rust release | nokia-dct4 + display model + DMA (6 unit tests) | 2600c-2 RM-340 v07.60 | `dct4-run --png` | Partial pass: tests pass; first screen saved: 26 display commands, window 128x160, top 64 rows white (start-up clear); rest needs DMA-done interrupt |
| 2026-12-27 | Windows 11, Rust release | nokia-dct4 + interrupt controller, DMA-done, RNG mixing, flash busy | 2600c-2 RM-340 v07.60 | `dct4-run --png` | Progress: full 128x160 white start-up frame; start-up log to `Resume MTC_CTRL_TASK`; then idle loop (no tick) or reset after 14 ticks (`--tick 50000`) |
| 2026-12-27 | Windows 11, Rust release | nokia-dct4 + CTSI (ngfxe facts), MCU timer, idle skip | 2600c-2 RM-340 v07.60 | `dct4-run --max 3e9` | Progress: 119 interrupts, start-up completes to `mtc_idle_loop()`; then `hw_reset_generate(0x18)` (self-test failure suspected); 33 M instr/s |
| 2026-12-27 | Windows 11, Rust release | nokia-dct4 + loop-test wiring + call timer (7 unit tests) | 2600c-2 RM-340 v07.60 | `dct4-run --max 3e9` | Pass for self-tests (`MTC_NORMAL`); start-up to `mtc_idle_loop()`; then reset: DSP not answering (`TRA_MTC_PNS_DEV_TIMEOUT`) |
| 2026-12-27 | Windows 11, ngfxe 0.4.2 CLI (thin LTO) | ngfxe factory + run | 6610i RM-37 04.20 (RM-37_DP_ver_7_0) | `factory build`, `run --steps 1.5G --screenshot` | Pass: image byte-identical to ngfxe's tested die; standby screen (Menu / Contacts) |
| 2026-12-27 | Windows 11, ngfxe 0.4.2 CLI | ngfxe identify + run | 2600c-2 RM-340 07.60 (flash.plain) | `identify`, `run` | identify pass; run refused: no RM-340 board (missing UPP8M v6.11, UEMCLite, SUEZ panel, 8981 flash) |
| 2026-12-27 | Windows 11, ngfxe `retrophone-2600c2` `0aaf6a9` | ngfxe tests + `xtask new-product --dry-run` | 2600c-2 RM-340 | P13a: UPP8M v6.11 die | Pass: `ngfxe-node-upp` capabilities, `ngfxe-assembly` capabilities (3), `ngfxe-parts` clippy; dry run now accepts the die, names only UEMCLite v3.0. No run yet (no board) |
| 2026-12-27 | Windows 11, ngfxe `retrophone-2600c2` | `ngfxe-parts` tests + clippy, `xtask new-product --dry-run` | 2600c-2 RM-340 | P13b: UEMCLite v3.0 part | Pass (compiles, clippy clean). Dry run still names the chip (it matches model keys by name only). No run yet |
| 2026-12-27 | Windows 11, ngfxe `retrophone-2600c2` | `cargo check` products-upp + cli; `cargo test` products-upp + catalogue | 2600c-2 RM-340 | P13c: empty product `products/rm340/` | Pass: check clean, 154 tests pass (1 ignored). No board, so no run yet |
| 2026-12-27 | Windows 11, ngfxe `retrophone-2600c2` | `cargo test -p ngfxe-part-mem --test nor_die`, clippy | 2600c-2 RM-340 | P13d: Intel 0089:8981 die, 32 MiB | Pass: 15 tests incl. new `test_nor_intel_8981_32m` (ID 0089:8981 at `0x01DC0000`, CFI size 2^25, 128 KiB block erase). Not yet run with the firmware |
| 2026-12-27 | Windows 11, ngfxe `retrophone-2600c2` | `cargo test` part-display, node-upp, assembly capabilities, products-upp + catalogue; clippy | 2600c-2 RM-340 | P13e: SUEZ panel | Pass: new `suez_takes_the_2600_classic_start_up_stream` (no unknown opcode, 4-byte windows, white 128x160 glass); 154 catalogue tests unchanged (other phones' digests hold). Not yet run with the firmware |
| 2026-12-27 | Windows 11, ngfxe `retrophone-2600c2-up` on `defteame/main` (0.4.6+) | `cargo test` node-upp lib, assembly capabilities, part-mem `nor_die`, part-display (all), parts; clippy | 2600c-2 RM-340 | P13a-e re-applied on upstream (die, `uemclite` power chip, skeleton, 8981 flash, SUEZ) | Pass: node 64, nor_die 21, display 17+15+5+1(suez)+1, capabilities 3; `new-product --dry-run` accepts die and power chip. Not run: products-upp + catalogue (disk full) |
| 2026-12-27 | Windows 11, ngfxe `retrophone-2600c2-up` `8f78961` | `cargo test --no-fail-fast` node-upp, assembly, products-upp, catalogue (no debug info) | 2600c-2 RM-340 | Every other phone unaffected by P13a-e | All suites pass but 2 catalogue tests: `a_pairing_names_its_landmark_set_by_its_key_alone` and `every_phone_has_its_keys_in_the_file` ("RM-340: no row, for it has no board"). Both come from the board-less skeleton; expected to pass after P13g |
| 2026-12-27 | Windows 11, ngfxe `retrophone-2600c2-up` | `cargo test -p ngfxe-ip-upp --test brain_dma`, clippy | 2600c-2 RM-340 | P13f: display DMA (control 0x259, prime byte, 16 KiB pieces) | Pass: 7 tests incl. new `the_2600_classic_control_word_moves_the_same_piece`. Not yet in a firmware run |
| 2026-12-27 | Windows 11, ngfxe `retrophone-2600c2-up` (release, thin LTO) | `ngfxe run flash.plain --steps 100M` | 2600c-2 RM-340 07.60 | P13g/h first runs | Boots: firmware trace, flash ID 0089:8981 read. Fails: data abort at step 1,517,355 writing `0x06010132` (CTSI past 0x12E), then `hw_reset_generate` loop; no LCD command. Fixes for the abort committed (`d335852`) but not run: the last build refused with "RHEA bus: 'ctsi-v6-ext' is not a device", patched, not rebuilt |
| 2026-12-28 | GitHub Actions (Ubuntu, Windows, macOS) + Chromium pane | — | all 51 | catalog Phones panel, commit e8f313d | fmt and clippy pass on all three; web build passes and shows the panel with 51 phones and their engines. Tests did not run: `scripts/fetch-games.sh` is missing from the repo. |
| 2026-12-28 | — | — | — | cleanup of main | Halted work moved to branch archive/own-work; Games tab, Kilox, web build and engine code removed from main. Checked by the next GitHub build. |
| 2026-12-28 | GitHub Actions windows-latest | launcher, DCT3 web | — | run 52204007971 | builds; catalog, inventory and launcher tests pass, incl. the local server start/status/stop test; DCT3 bundle now has asset-manifest.json. Release step failed (HTTP 403 re-creating the release after delete); fixed to replace files instead. User saw 'asset-manifest.json 404' on the earlier bundle. |
| 2026-12-28 | GitHub Actions windows-latest | inventory, launcher | 47 phones | run 52202421893, release windows-latest | inventory refreshed from upstream (47 phones, 43 pictures, incl. the new DCT3 3395); inventory, catalog and launcher tests pass; release published with emulator sources. Phones tab not yet tried by hand. |
| 2026-12-28 | GitHub Actions windows-latest | catalog, launcher | — | Windows build run 52198818876 | catalog tests and the launcher's path test pass; app, c3emu built; ngfxe v0.4.6 and DCT3 web bundled. Start buttons not yet tried by hand. |

## Manual results

| Date | Tester | Platform | Engine | What | Result |
| --- | --- | --- | --- | --- | --- |
| 2026-12-27 | user | Windows 11, WSL2 | dct3-host `-O2 -flto` via smoke.py | 3410 v5.46: standby, Menu key, PNGs saved; 0.87x real time; identity search 64.7 s | Pass |
| 2026-12-27 | user | Windows 11, WSLg | DCT3 `ae58fee` SDL GUI | 3410 v5.46 and 3310 v6.39 booted live; menus and games work | Pass |
| 2026-12-26 | Claude | Browser pane, Windows 11 | K1 | Drop four games and one `.fls` file | Pass; `.fls` refused with a message |
| 2026-12-26 | Claude | Browser pane, Windows 11 | K1 | Lost Keep: play, reload page, resume | Pass, same menu row |
| 2026-12-26 | Claude | Browser pane, Windows 11 | K1 | Lost Keep: on-screen OK key, switch 6300 to 6610, exit | Pass |
| 2026-12-26 | Claude | Browser pane, Windows 11 | K1 | Two Down presses sent back to back | **Fail**: one was missed |
| 2026-12-26 | Claude | Browser pane, Windows 11 | K1 | Shooter, Oki, Picross: open and draw | Pass; not played through |
| 2026-12-26 | Claude | Browser pane, Windows 11 | K1 | Remove Picross and its saves | Pass |
| 2026-12-26 | Claude | Browser pane, Windows 11 | K1 | Portrait 460×820 and landscape 780×380 layout | Pass |
| 2026-12-26 | Claude | Desktop app, Windows 11 | K1 | Open and stay running for 8 seconds | Pass; nothing else tried |
| 2026-12-26 | Claude | Browser pane, Windows 11 | K1 | Drop 26 games at once, scroll the library | Pass |
| 2026-12-26 | Claude | Browser pane, Windows 11 | K1 | Sudoku (Ströbel): choose level, create puzzle | Pass; soft keys have no labels |
| 2026-12-26 | Claude | Screens captured without a window | K1 | First screen of each new game | Real title, menu or play screen, no error screens |
| 2026-12-26 | Claude | Screens captured without a window | K1 | RogueLikeMobile, Sokoban (Tux), Sudoku (Parker), Dungeons of Hack: about 20 seconds with keys | Pass |

## Tests still needed

- Play the new games properly; most were only checked on their first screens.
- The slow games in a release build.
- Desktop app: add by picker and by drop, play, close, reopen, resume.
- Sound: effects, and MIDI with a soundfont, on desktop and in the browser.
- Touch on the Nokia 5800 profile, and the keypad on a real phone.
- Every phone model; only the 6300 and 6610 have been used.
- The Phones panel (2026-12-28): 51 phones with their engines, on Windows and in the browser. ngfxe and Series 40 emulator phones cannot be started from the app yet.
- High scores surviving Restart and a change of phone.
- A damaged save, a full disk or full browser storage, and a game that crashes.
- Linux and macOS builds, and Firefox and Safari.
- Larger commercial games, including 3D ones, from the user's own copies (folder report above).
