# Improvements needed

Open work only, most important first in each group. Remove an item when it is done and tested.

## DCT4 / 2600c-2

- The 2600c-2 does not run on ngfxe yet: P13a-P13j in [ROADMAP.md](ROADMAP.md).
- ngfxe's default release profile (fat LTO, one codegen unit) runs out of memory linking `ngfxe.exe` on this PC.
  Use thin LTO (HANDOVER). If it ever fails too, build on a GitHub runner (the user allowed it; no remote yet).
- `ngfxe factory build --installer` refuses the 2600c-2's Care Suite set: the folder gives "Access is denied" and a
  `.image_*` file alone "a content image". Find the input it takes (the `.mcusw`?) or add a package rule (P13i).
- Our engine `crates/nokia-dct4` shortcuts, if it is used again: the call timer fires whenever unmasked (the real one
  also needs CTSI CC1 bit 11); the boot ROM calls are stand-ins (the RNG is splitmix64); no DSP, so start-up
  resets after `mtc_idle_loop()` (`TRA_MTC_PNS_DEV_TIMEOUT`).
- P6c (ROM decrypt retry loop, 200k calls) is open in the Python probe only; the Rust engine gets past it.
- ngfxe's changes for the 2600c-2 are kept as patches in `patches/ngfxe/` (apply with `git am` on `defteame/main`
  `40b4b724`). The older series on `e9b41ea` is branch `retrophone-2600c2` in the clone only.
  Upstream them once the phone runs.
- UPP8M v6.11 facts still borrowed from v3.5 (ngfxe `upp.rs`): the raw flash alias `0x09000000`, the DSP DMA local
  map, the process; the RAM is 1 MiB though the manual says 4.5 Mbit; the asic id is one of five. Check each in P13h.
- UEMCLite v3.0 now uses upstream ngfxe's `uemclite` model, written for the 1600's V2.2. Compare 07.60's power-chip
  driver with the 1600's 7.02 if P13h stops in the power chip.
- The 2600c-2's flash block map (uniform 128 KiB) and timings in ngfxe are borrowed. Read 07.60's PMM page table to
  measure the map, the way ngfxe did for the 6220.
- ngfxe 2600c-2 shortcuts to replace: v6's CTSI rows `0x0601012E`-`0x0601018E` are a plain store (TIKU's `TikuCtsi`
  part models them); the NOR window split (16 MiB code + data) only covers dies with code below 16 MiB; the board's
  keypad, UEMCLite setup, battery and GenIO lines are borrowed; the flash die is Intel 8981, the schematic's Samsung
  K5N5633ATM is not modelled.
- ngfxe's SUEZ panel extends `Lcd` (`CmdSet::SerialWide`). Upstream's `Dcs16` model is the closer fit (16-bit windows,
  RAM its panel's size) but is fed by the parallel port; moving SUEZ onto it needs the UPP node to take either model.
  Worth it before offering the change upstream.
- ngfxe's SUEZ panel: the window commands' high bytes are ignored (07.60 sends 0); its id bytes are 0 (any passes);
  its table holds only the start-up opcodes plus the usual sleep/display ones. The standby and sleep path is not read.

## Engine and formats

- dct3-host runs at 0.85-0.89x real time in WSL (`-O2 -flto`), while the engine's SDL app reached
  1.00x for the user. Compare its build flags (PGO, `-O3`) and whether it skips idle CPU time.
- A blank settings file (`3410 virgin eeprom.pmm`) makes every boot search 16.7 M keys for the phone
  identity (53 s). Keep the phone's own settings after the first boot (task D9) so this runs once,
  or use the engine's identity manifest.

- Kilox cannot start Sudoku J2ME: `UnresolvedField` at pc 20. Find the field, then report it upstream.
- Stalker and Transforma123 need about 0.25 s per frame, CovertOps 3D about 0.1 s, so they lag. Word
  Snake takes over 15 s to start. Profile the engine, then add all four to the automatic tests.
- Dark Woods and Mobile Sand stay blank after 25 s without an error.
- Motorola Billiards stops with `UnsupportedClassOperation`; RollerBot with
  `UnsupportedMethod("constructor outside supported void subset")`.
- The 99 test games are hobby games and demos. Try full commercial ones with the folder report in
  [TESTING.md](TESTING.md).
- Before moving the pinned Kilox commit, check that old saved positions still load. If they do not,
  tell the player before the first autosave replaces them.
- Phone firmware (`.fls`) and Symbian (`.sis`) files are not supported.

## Firmware unpacking

- `.image_*` / `.ucp_*` content images are kept raw by `dct4_prepare.py`; find their file system (FAT, per
  predeftool) when the emulator needs them.


- RH-18 (1100), RM-104 (5140i) and RM-4 installers are not InstallShield (no `data1.cab`); find their format.
- The `.dpc` files also carry operator settings (`.pp`, `.mcs`, `.ws2`, ...) that Phoenix writes after
  flashing. Real phones had them; a booted emulator may need some (default profile, colour scheme).

## Catalog

- The forks of the emulators are not synced automatically; GITHUB_TOKEN cannot push to them. Add a PAT secret and a `gh repo sync` step, or rely on the release's source copies.
- `PHONES` in `nokia-catalog/src/lib.rs` (Java phones, DCT3 firmware matching) duplicates part of the inventory. Merge them when games move to outside emulators too.
- ngfxe phones come from its docs at HEAD, but the bundled ngfxe is its latest release, which may lack the newest phones.

- `resources/j2me-full-romset/Photos/` holds 1,366 screenshots named by number (`photo_1000@...jpg`),
  with no link to a game. Match them by upload order or by image, then store the match per game.
- Catalog entries need keywords (genre, publisher, series, phone size) and the backend each one needs.
- Stopping the DCT3 server leaves its browser tab open but broken. Programs this app did not start do not show in the status bar.
- Start opens the emulator's own window, not the chosen phone: ngfxe and the DCT3 browser build each ask for the model and firmware again. Pass the model where they accept it. Phone years are from memory; check them. The 1100, 1600, 2300 and 8310 are filed as `Family::Series40` though they are not.
- CI is Windows-only and runs only the catalog tests and the launcher test. Bring back Linux, macOS, web and the game tests later (`scripts/fetch-games.sh` was never committed).
- 183 Romset games now sit only in `j2me-vault/Games/` (see `resources/DEDUP-LOG.tsv`). Keep their
  Romset membership when building the catalog.

## App

- Menu and form screens do not show what the two soft keys do, so the player must guess. In Marc
  Ströbel's MobileSudoku the left one quits and the right one starts. The engine has no public call for
  the labels yet (`activate_visible_command` only runs them).
- Games without a size in the manifest or file name default to the 6300, so 96 and 128 pixel games fill
  only a corner. Guess the size from the pictures inside the `.jar`.
- Several games share a title (two Minesweepers, three Reversis). The maker's name is the only
  difference in the library.
- Two presses of the same key within one frame count as one. Handle key events in order instead of
  comparing held keys once per frame.
- Only one on-screen key can be held at a time. Read raw touch events.
- At startup the app reads every game file. Add an index when libraries reach thousands.
- MIDI music is silent until the player adds a soundfont, and the app does not say so.
- The OK key is short on small screens (about 25 px). Make it easier to touch.
- The web download is 12 MB before compression. Look for unused features to drop.

## Licensing, before any public release

- The repository stays private for now; the user will split it into a new one before publishing. Until
  then, the J2ME Vault games and Asteroids may be used for testing with unchecked licences. Do not
  ship them.
- Ship the notices of bundled parts: Kilox, its GNU Unifont and DejaVu fonts, the egui fonts and the
  Rust crates. The repository has no third-party notice file yet.
- Decide on a copyright line for RetroPhone itself. There is none yet.

## Development

- A release web build takes about 2.5 minutes. Set up a faster profile for daily work.
- The 98 MIT games in `test-games/` pass `folder_report`, but `starter_games` still lists only the
  first set. Add the MIT pack to an automatic test.
- The 9 extra open-source games (Bomber 2, Bombman x2, jtReversi, MobileBG, Pocket Sudoku, Bomber
  Spectrum, Solitaire4j, MegaBlock) were added by hand. Add them to a fetch script and an automatic
  test.
- README says `scripts/fetch-games.sh`, but the file is `scripts/fetch-test-games.sh`.
