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

## Backend plan (2026-12-27)

One `EmulatorCore` per media family. The catalog stores which backend each title needs.

| Media | Backend | Native | Web | Status |
| --- | --- | --- | --- | --- |
| J2ME 2D (MIDP 1/2, Nokia UI) | **Kilox** (Rust, in-process) | yes | yes | works, ~95 games pass |
| J2ME 3D (M3G/JSR-184, Mascot Capsule) | **FreeJ2ME-Plus** as a child process; Kilox when it gains M3G | yes | no | to do |
| DCT3 firmware (3310/3210/3330/3410/5210/2100) | **Nokia DCT3 Emulator** (C, GPLv2: MAD2 + C54x DSP + PCD8544 + CCONT), built to WASM and native through `cc` | yes | yes | to verify the repo, then wrap |
| DCT4 / S40 preinstalled games | extract the `.jar` (predeftool) and run in Kilox | yes | yes | 133 files extracted |
| Symbian S60 / N-Gage `.sis`, `.sisx` | **EKA2L1** as a child process | yes | no | no media yet |

Why: Kilox already handles most games, including on the web. The weak spots are 3D titles and
firmware. Writing new J2ME or Symbian engines would take years, so we only write our own code
where nothing open exists. For DCT3 that fallback is an ARM7TDMI core (`armv4t_emu`) plus MAD2
peripherals. Each title records the backend that runs it best: the catalog checks the manifest
for `javax.microedition.m3g` / `com.mascotcapsule` classes and sends those games to FreeJ2ME-Plus.

## Next

1. Test more games and report engine gaps upstream.
2. DCT3 firmware (Nokia 3310) as a second `EmulatorCore`.
