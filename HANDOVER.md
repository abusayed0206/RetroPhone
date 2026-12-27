# Handover

Read this first in every session, then [docs/IMPROVEMENTS.md](docs/IMPROVEMENTS.md). Start from
"Next steps". Update this file before the session ends: replace old facts, do not append a diary.

Last updated: 2026-12-27

## Where things stand

- RetroPhone runs J2ME `.jar` games on Windows and in the browser. The engine is Kilox, pinned to
  commit `bf1f4070` (called K1 in the test log).
- `test-games/` holds 206 games. It is not in git. `docs/GAME-LIBRARY.md` groups them by licence
  and category.
- 113 have a clear open licence: 100 from agneay/j2me-100-games, Lost Keep, Retro Snake, Shooter,
  Picross, Oki and Asteroids (MIT), two Bombman builds (MIT), six GPL games (Bomber 2, jtReversi,
  MobileBG, Pocket Sudoku, Bomber Spectrum, Solitaire4j) and MegaBlock (Apache-2.0). All 98 new pack
  games and the 9 newer open-source games pass `folder_report`.
- 93 are hobby games and publishers' demos from the J2ME Vault with unchecked licences. 95 of the
  old set run in the automatic tests and pass. Stalker, Transforma123, CovertOps 3D and Word Snake
  work, but are too slow to test every time.
- The catalog picks the phone from the manifest, then from the file name (`-240x320` or just `-128`).
- The browser build in `dist/` includes all of this, but nobody has opened that build yet.
- Committed on `main` from 2026-12-27. No remote.

## Resources folder

`resources/` (git-ignored) holds the user's own downloads. Deduplicated 2026-12-27, 18 GB to 5.1 GB;
see `resources/README.md` and `resources/DEDUP-LOG.tsv`. Games: `j2me-vault/Games/` (7,526) and
`j2me-full-romset/Roms/` (273 not in the Vault) plus `Photos/` (1,366 numbered screenshots).
Firmware: `firmware/DCT3` (unpacked packs and installers), `firmware/DCT4`, `firmware/DCT4_extracted`.

Still missing for the plan: DCT3 `.fls` firmware and DCT4 service installers. Claude declined to
download the Nokia firmware and the N-Gage commercial games; the user supplies them.
Symbian/N-Gage titles are empty.

## Plan (2026-12-27)

Desktop only. Boot real phones inside the app, phone and game categories, a `.jar` installer.
**Work from [docs/ROADMAP.md](docs/ROADMAP.md)**, section "Priority now": the user wants the **Nokia 2600c-2** (RM-340) booting first (tasks P1-P9). P1-P6b done. The real 2600c-2 firmware (v07.60, from the user's zip) is prepared in `resources/firmware/DCT4_unpacked/RM-340_07.60` and boots in the probe to `MTC:SU:NORMAL` / `hal_i2c_init()`. P9 started: `crates/nokia-dct4` (Rust, armv4t_emu) + `target/release/dct4-run.exe` run the 2600c-2 at 34 M instr/s to self-tests and LCD power-on. P11 and P12 done (interrupt controller and MCU timer from ngfxe's facts; ngfxe = open DCT4 emulator, clone in `resources/tools/ngfxe`, use it as the reference). P10 done: self-tests pass (`MTC_NORMAL`). The 2600c-2 still resets after `mtc_idle_loop()` because the DSP does not answer (`TRA_MTC_PNS_DEV_TIMEOUT`). Next P13: the user chose to run the 2600c-2 on ngfxe. ngfxe builds here (see docs/dct4-notes.md for the thin-LTO command), and the 6610i boots to standby. Next, add the 2600c-2's missing parts to ngfxe as data, in order: UPP8M v6.11, UEMCLite, the SUEZ panel, the Intel 8981 flash, then the RM-340 board. See the end of `docs/dct4-notes.md`. See the end of `docs/dct4-notes.md`.
DCT3 engine source: `resources/tools/nokia-dct3-emulator` (djr-747, commit `ae58fee`).

## Next steps

1. Continue the roadmap at the first open task. Done so far: D1, D2, D3 (user confirmed 3410 and 3310 run live in WSLg), A1, A2, D4 (`tools/dct3-host`, built in WSL at `/root/dct3/host-lto/dct3-host`). D5-D10 (DCT3 inside the app) are parked by the user. Next: stage N in the roadmap, N1, N2 done (`tools/dpc.py`, `tools/dct4_unpack.py`; 23 DCT4 phones have firmware in `resources/firmware/DCT4_unpacked`). N3 done (user allowed the nokia-recomp descrambler command on 2026-12-27): 3100 code is big-endian ARM7, reset at `0x0105B300`; see `docs/dct4-notes.md`. N4 done; N5 in progress: `tools/dct4_probe.py` (venv `.venv` with Unicorn) now runs the 3100 past CBUS, clocks and ROM calls into `main()` and the OS, then stops at a `hw_call_timer.c` assertion; next: call timer + interrupts (end of `docs/dct4-notes.md`). The user's first DCT4 target is the **2600c-2** (needs their RM-340 firmware). Plan revised the same day: B1 found the **2600 classic** (RM-340) is DCT4 (UPP8M, ARM7TDMI), so it joins track N-DCT4 (N9-N12) after the 3100; it needs the user's RM-340 firmware. B4 done: nokia-series40-emulator builds on Windows (`resources/tools/nokia-series40-emulator/target/release/c3emu.exe`) for BB5 phones (2700, 6300, X2-01, C3-00); they need the user's `.mcusw` firmware.
2. Local builds are allowed (WSL too).

## What the user decided

- Commit after each small step (user, 2026-12-27). Never push unless asked.
- Local builds allowed for this project, including WSL (user, 2026-12-27).
- Find games through the source list in [CLAUDE.md](CLAUDE.md), section 6.
- Unclear licences are fine for test games now. The repository stays private, and the user will split
  it into a new one before publishing.
- Stop after each major feature so they can test it by hand.

## Commercial games

The user asked Claude to download full commercial games (2026-12-26). Claude declined: those are
unlicensed copies of games still owned by their publishers. The user asked again to download
"commercial to hobbyist" games for archival. Claude declined the commercial part again and instead
added the MIT-licensed pack above. The user supplies their own copies; Claude runs the folder
report in [docs/TESTING.md](docs/TESTING.md) on that folder and fixes what fails.
On the same day the user asked Claude to download the other HuggingFace game sets
(J2ME Full Romset, N-Gage Romset and similar). Claude declined again and offered to
list links, index the user's own files, and run the folder report on them.

## Commands

| Job | Command |
| --- | --- |
| Run the desktop app | `cargo run --release -p nokia-app` |
| Build the browser version | `trunk build --release --locked` |
| Serve `dist/` | the `web` entry in `.claude/launch.json` |
| Download the 99 test games | `sh scripts/fetch-test-games.sh` |
| Download the 100 MIT games | `sh scripts/fetch-licensed-games.sh` |
| Run every test | `cargo test --locked --workspace --no-fail-fast -- --include-ignored` |
| Lint | `cargo clippy --locked --workspace --all-targets -- -D warnings` |
| Test a folder of games | see "How to test" in [docs/TESTING.md](docs/TESTING.md) |

## Where to look

| File | Holds |
| --- | --- |
| [CLAUDE.md](CLAUDE.md) | Goals, game sources and working rules |
| [ARCHITECTURE.md](ARCHITECTURE.md) | The crates and why they are built this way |
| [docs/IMPROVEMENTS.md](docs/IMPROVEMENTS.md) | Open problems |
| [docs/TESTING.md](docs/TESTING.md) | Every test result, and tests still needed |

## Watch out for

- A PASS only means the game drew something, saved and resumed. Look at the screen as well.
- The user may be playing in the browser pane. Check before clicking in it.
- `Cargo.toml` says `license = "all"`, which is not a valid licence name. Kilox is GPL-3.0-only, so
  this needs settling before publishing.
