# Handover

Read this first in every session, then [docs/IMPROVEMENTS.md](docs/IMPROVEMENTS.md). Start from
"Next steps". Update this file before the session ends: replace old facts, do not append a diary.

Last updated: 2026-12-27

## Where things stand

Direction since 2026-12-28 (AGENTS.md rule 7): RetroPhone is a launcher and inventory over other people's
emulators. Our own engines (`nokia-dct4`, the 2600c-2 on ngfxe) are parked.

- Inventory: `catalog/phones.tsv` + `catalog/images/`, made by `tools/update_inventory.py` from djr-747's DCT3
  emulator (models in `src/models`, pictures `web/shells/*/body.png`), ngfxe (`docs/reference/phones.md`, pictures
  from defteame/ngfxe-assets skins) and lori47's Series 40 emulator (README status table). Only
  `catalog/years.tsv` is hand-kept: add a year when the script reports "no year for".
- App: Phones tab (default) shows a card per phone; clicking shows the steps, then opens the emulator
  (`crates/nokia-app/src/phones.rs`, launcher `crates/nokia-backends/src/external.rs`). Games tab = the old library.
- GitHub: public repo abusayed0206/RetroPhone. `.github/workflows/ci.yml` runs daily and on push: refreshes the
  inventory (commits it), builds Windows, publishes the rolling release `windows-latest` (zip + emulator sources
  + ngfxe binary). Forks kept: abusayed0206/nokia-dct3-emulator, ngfxe, ngfxe-assets, nokia-series40-emulator.
- Do not build locally; use the workflow. On 2026-12-28 the user said: no builds now; wait for instructions.
- README: working-phone table between `<!-- inventory:* -->` markers is written by the generator; the
  "Other emulators found" table (EKA2L1, ngage-emu, bialasik 3310, c3emu, FreeJ2ME, J2ME-Loader, WIE) is by hand.
  Hosted versions: retro-phone.com (DCT3, by djr-747, 3310 firmware built in), ngfxe.com, androettop.github.io/c3emu.
- Halted (own work): `crates/nokia-dct4`, `tools/dct4_*.py`, `patches/ngfxe` (2600c-2), `tools/dct3-host`, the
  Kilox Games tab, `docs/ROADMAP.md`. The sections below about them are history.

## Resources folder

`resources/` (git-ignored) holds the user's own downloads. Deduplicated 2026-12-27, 18 GB to 5.1 GB;
see `resources/README.md` and `resources/DEDUP-LOG.tsv`. Games: `j2me-vault/Games/` (7,526) and
`j2me-full-romset/Roms/` (273 not in the Vault) plus `Photos/` (1,366 numbered screenshots).
Firmware: `firmware/DCT3`, `firmware/DCT4` (installers; `RM-340/` = 2600c-2), `firmware/DCT4_unpacked` (prepared), `firmware/INDEX.md`. Tools: `tools/ngfxe` (P13), `tools/nokia-dct3-emulator`, `tools/nokia-series40-emulator`.

DCT4 installers for many phones are in `firmware/DCT4` (the 6610i RM-37 04.20 one is ngfxe-tested). The user
supplies firmware; Claude does not download Nokia firmware or commercial games.
Symbian/N-Gage titles are empty.

## Halted: the Nokia 2600c-2 (RM-340) on ngfxe (history)

The user wants the 2600c-2 to "work perfectly", inside the app. On 2026-12-27 the user chose to run it on
**ngfxe** (djr-747/ngfxe, MPL-2.0, an open Rust DCT4 emulator with DSP, sound, network, keys and Java), not on our
own engine. Task **P13** in [docs/ROADMAP.md](docs/ROADMAP.md) is split into P13a-P13j; do them in order.

State on 2026-12-27:

- ngfxe is cloned at `resources/tools/ngfxe` (commit `e9b41ea`, branch `main`, clean; git-ignored by our repo).
  Its assets submodule is fetched. `target/release/ngfxe.exe` is built.
- The 6610i boots to standby on ngfxe from our installer (proof the toolchain works):
  `docs/screenshots/ngfxe-6610i-idle.png`.
- The 2600c-2: `ngfxe identify` reads our image; `ngfxe run` refuses it ("no board is registered for product
  RM-340"). `cargo xtask new-product RM-340 --dry-run` says the missing parts are UPP8M v6.11 and UEMCLite v3.0.
  The SUEZ serial panel and the Intel 0089:8981 flash are missing too.
- The 2600c-2 firmware (v07.60, the user's zip) is in `resources/firmware/DCT4/RM-340/`, prepared in
  `resources/firmware/DCT4_unpacked/RM-340_07.60/` (`flash.plain` is what ngfxe reads).
- Our own engine `crates/nokia-dct4` (+ `dct4-run.exe`) boots the 2600c-2 through self-tests to `mtc_idle_loop()`,
  then resets because the DSP does not answer. It stays as the fast research tool: every 2600c-2 hardware fact
  ngfxe needs (addresses, panel commands, flash ID, loop tests) was found with it and is in
  [docs/dct4-notes.md](docs/dct4-notes.md).

Rules for ngfxe work:

- After each ngfxe commit, refresh the patch copy in our repo:
  `git format-patch defteame/main -o D:/RetroPhone/patches/ngfxe` (from the ngfxe clone), then commit it here.

- Changes to ngfxe go on a branch `retrophone-2600c2` in its clone, committed there after each step (our repo
  does not track that folder). Record each step in our docs and commit those too.
- Follow ngfxe's own guide, `resources/tools/ngfxe/docs/guide/adding-a-phone.md`: a phone is data (parts in
  `ngfxe-parts`, a product folder in `ngfxe-products-upp/src/products/rm340/`); every value is a `Fact` with
  its evidence; no firmware bytes in the repository.
- Build ngfxe with thin LTO, otherwise linking runs out of memory on this PC:
  `CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 cargo build --release -p ngfxe-cli`
  (7 min from clean, from `resources/tools/ngfxe`). Run long builds in the background.
- The user dislikes long runs. Keep runs short (`--steps 100M` first), record, commit, report.

## Other tracks (parked)

- J2ME: RetroPhone runs `.jar` games on Windows and in the browser with Kilox (pinned `bf1f4070`, "K1").
  `test-games/` (206 games, not in git); see `docs/GAME-LIBRARY.md`. 95 pass the automatic tests.
- DCT3 (3310, 3410): run in `tools/dct3-host` (djr-747/nokia-dct3-emulator, GPL-2, separate process), built in
  WSL at `/root/dct3/host-lto/dct3-host`. App integration D5-D10 parked by the user.
- BB5 (2700, 6300, X2-01, C3-00): `resources/tools/nokia-series40-emulator` builds (`c3emu.exe`); needs firmware.
- Stage N (other DCT4 phones, 3100 etc.) and the app backend for DCT4 (P9's second half, A3/A6) come after P13.

## Next steps

State 2026-12-27 (session ended at the user's request; research stopped): branch `retrophone-2600c2-up` on
`defteame/main` in `resources/tools/ngfxe`, 11 commits, copies in `patches/ngfxe/`. P13a-g are written: die, power chip
(`uemclite`), skeleton, flash, SUEZ panel, DMA test, board `rm340-r1` (pinned). The board borrows its keypad (22-key
set), UEMCLite setup, battery (BL-5C) and two GenIO lines [S].

First runs (`ngfxe.exe run <flash.plain> --steps 100M`, the MCU image as a plain argument, not `--flash`):
1. The firmware boots, traces, and reads the flash ID 0089:8981.
2. At step 1,517,355 it took a data abort writing `0x06010132` (CTSI past the UPP's `0x12E`: TIKU's wider CTSI).
3. Fixed by a v6-only store `ctsi-v6-ext` at `0x0601012E`. The run then refused to start ("the RHEA bus:
   'ctsi-v6-ext' is not a device"); the last commit skips that store in `lle/rhea.rs`. **Not built or run since.**

Next:
1. Rebuild (`CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 cargo build --release -p ngfxe-cli`,
   about 8 min) and rerun 100M steps; fix the next stop. If the CTSI store is not enough, use TIKU's `TikuCtsi` part.
2. Then 1.5G steps with `--screenshot` (P13h); stop for the user to test. Then P13i-j.

## What the user decided

- Auto mode blocks `cargo` in ngfxe until the user allows it; the user allowed it for P13b (2026-12-27). Ask
  again if it is blocked.

- Commit after each small step (user, 2026-12-27). Never push unless asked.
- Local builds allowed for this project, including WSL (user, 2026-12-27). A GitHub runner is fine if a local
  build fails (user, 2026-12-27); there is no remote yet, so ask before creating one.
- The 2600c-2 runs on ngfxe, not our own engine (user, 2026-12-27).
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
| Prepare DCT4 firmware | `python tools/dct4_prepare.py <installer dir> <out dir>` |
| Our DCT4 engine on the 2600c-2 | `target/release/dct4-run.exe <out>/flash.plain <out>/flash.raw 1ab4d30 --max 300000000 --png x.png` |
| ngfxe: build a supported phone's image | `ngfxe.exe factory build --installer <installer.exe>` (image goes to `%LOCALAPPDATA%\ngfxe\dies\`) |
| ngfxe: run headless | `ngfxe.exe run --flash <image> --steps 1.5G --screenshot idle.png` (26M steps = 1 s) |
| ngfxe: what a phone lacks | `cargo xtask new-product RM-340 --dry-run` (in `resources/tools/ngfxe`) |
| Test a folder of games | see "How to test" in [docs/TESTING.md](docs/TESTING.md) |

## Where to look

| File | Holds |
| --- | --- |
| [CLAUDE.md](CLAUDE.md) | Goals, game sources and working rules |
| [ARCHITECTURE.md](ARCHITECTURE.md) | The crates and why they are built this way |
| [docs/IMPROVEMENTS.md](docs/IMPROVEMENTS.md) | Open problems |
| [docs/TESTING.md](docs/TESTING.md) | Every test result, and tests still needed |
| [docs/ROADMAP.md](docs/ROADMAP.md) | All tasks; "Priority now" is the 2600c-2 |
| [docs/dct4-notes.md](docs/dct4-notes.md) | Every DCT4 / 2600c-2 hardware fact found, and the ngfxe plan (at the end) |

## Watch out for

- A PASS only means the game drew something, saved and resumed. Look at the screen as well.
- The user may be playing in the browser pane. Check before clicking in it.
- `Cargo.toml` says `license = "all"`, which is not a valid licence name. Kilox is GPL-3.0-only, so
  this needs settling before publishing.
