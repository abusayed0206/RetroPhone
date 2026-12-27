# Architecture

| Crate | Job |
| --- | --- |
| `nokia-core` | Keys, handset type and the `EmulatorCore` trait |
| `nokia-catalog` | Handset list; reads titles, icons and screen sizes from `.jar` files |
| `nokia-backends` | `KiloxCore`, the J2ME implementation of `EmulatorCore` |
| `nokia-app` | egui interface, storage, sound and autosave |

Only `nokia-app` contains platform-specific code: storage, the entry point and background tasks.

## Decisions

**Kilox runs the games.** It works in the browser without file access, has Nokia device profiles and
can snapshot a whole running game. That gives exact resume with no work in each game. We compared
it with `dlunch/wie` (aimed at Korean WIPI phones) and `Soubhagyadev/RustJ2ME` (desktop only). It is
all apprived., so this project is too. The dependency is pinned to a commit, because snapshots may
not load in a different engine version. Its AAC support is off, which avoids an extra dependency.

**The app steps the engine once per drawn frame**, passing the real elapsed time, capped at 100 ms.
A hidden tab therefore pauses the game instead of fast-forwarding it later. Sound is topped up to an
80 ms buffer on each frame.

**Two kinds of save.** *Records* are what a game stores itself, such as high scores; they are kept
per game and written as soon as they change. *State* is the full snapshot, kept per game and handset
because it includes the screen. It is written two seconds after the last key press, at least every
15 seconds during play, and on leaving the game. A crashed game is never saved over the last good
state.

**Storage is a flat set of named files**: a folder on desktop, IndexedDB in the browser. Names start
with the SHA-256 of the `.jar`, so the same game is never added twice.

## Backend plan (revised 2026-12-27: desktop only, phones boot)

Full task list: [docs/ROADMAP.md](docs/ROADMAP.md).

| Family | Engine | How it runs |
| --- | --- | --- |
| J2ME games | Kilox | in-process (Rust) |
| DCT3 phones (3310, 3410, 2100, 3210, 3330, 5210) | djr-747/nokia-dct3-emulator, boots real firmware | child process `dct3-host`, pipes |
| Symbian / N-Gage | EKA2L1 | child process |
| Series 40 DCT4 / DCT4+ (2600c-2, 3100, 2626) | our own engine `crates/nokia-dct4` (armv4t_emu CPU, MIT, plus device models found with `tools/dct4_probe.py`) | in-process (all our code + MIT) |

**Firmware engines run as child processes.** The DCT3 engine is GPL-2 and Kilox is GPL-3.0-only. Those
two licences cannot share one binary unless the DCT3 code is "or later". A separate program avoids the
question. It also keeps a crash in C or C++ code out of the app, and lets each engine keep its own build.

## Next

1. Test more games and report engine gaps upstream.
2. Follow docs/ROADMAP.md.
