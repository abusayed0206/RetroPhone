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

## Waiting for the user

- Results of the last manual test: import all 99 games on desktop; Push Box fills a Nokia 6610; Frog
  Escape and Tank Ace 1944 speed and controls; Turbo Jet Ski 3D draws; Stalker speed.
- Their plan for the underlying architecture. Avoid large structural changes until they share it.
- Their next instruction. They said they would give it after the last report.

## Next steps

These are proposals; the user's next instruction comes first.

1. Show what the two soft keys do on menu screens. Kilox has no public call for the labels, so this
   needs an engine change or another way to read them.
2. Find out why Stalker, Transforma123 and CovertOps 3D are slow.
3. Fix the games that fail: Dark Woods and Mobile Sand (blank), Motorola Billiards, RollerBot and
   Sudoku J2ME (do not start).

## What the user decided

- Commit after each small step (user, 2026-12-27). Never push unless asked.
- Local builds and installing build tools are allowed for this project.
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
