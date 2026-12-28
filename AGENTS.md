# Autonomous Engineering Brief: Cross-Platform Nokia Game & Firmware Preservation Suite

## 1. Mission & Product Vision
Build an open-source, cross-platform Nokia preservation and emulation application in **pure Rust** targeting **Windows, Linux, macOS, and WebAssembly (`wasm32-unknown-unknown`)**.

The user experience should not mirror a digital museum and interactive handheld simulator:

- **Model-Centric Catalog:** Games and firmware are organized and browsed by iconic Nokia phone models (e.g., *Nokia 3310*, *Nokia 6300*, *Nokia N70*, *Nokia N95*) alongside their extracted titles, icons, resolutions, and eras.
- **Interactive Hardware Feel:** When running a title, render the live LCD framebuffer inside a clean UI featuring an interactive, clickable/touch-friendly Nokia keypad skin (matching physical keyboard mappings as well).
- **Seamless Persistence:** Automatically serialize and restore emulator save states / memory snapshots across sessions (using disk storage on Native and browser storage/IndexedDB on WebAssembly) so closing the app or browser tab resumes where the user left off.

---

## 2. Core Architectural Principles (Hard Guardrails)
1. **Unified Codebase (Desktop + WASM):** Use `eframe` / `egui` (or an equivalent pure-Rust GUI crate that compiles cleanly to both native targets and `wasm32-unknown-unknown` without heavy platform glue). Avoid platform-specific lock-in in the core logic.
2. **Strict Trait-Based Backend Abstraction (`nokia-core`):**
   - Decouple the UI and catalog completely from emulator implementations.
   - Define a clean `EmulatorCore` trait (`load_media`, `step_frame`, `framebuffer_rgba`, `send_key_event`, `save_state`, `load_state`, `metadata`).
   - Use conditional compilation (`#[cfg(target_arch = "wasm32")]` vs `#[cfg(not(target_arch = "wasm32"))]`) only at the backend adapter layer so the rest of the workspace remains target-agnostic.


---

## 3. Suggested Workspace Layout (Adapt as Needed)
Organize as a Cargo workspace so components can be tested and compiled independently:
- `crates/nokia-core`: Core traits, input mapping (ITU-T keypad `0-9`, `*`, `#`, softkeys, D-pad), display scaling, and state serialization interfaces.
- `crates/nokia-catalog`: Metadata ingestion and indexing.
  - Parses `.jar` archives (`zip` crate) to extract `META-INF/MANIFEST.MF` (`MIDlet-Name`, `MIDlet-Vendor`, `MIDlet-Icon`, `MIDlet-Version`) and embedded PNG icons.
  - Identifies DCT3 `.fls` firmware images and Symbian `.sis`/`.sisx` headers.
  - Maps titles to curated Nokia phone device profiles (screen resolution, color depth, era, and recommended backend).
- `crates/nokia-backends`: Pluggable emulation engines:
  - **Tier 1 (Native + WASM):** Pure-Rust or WASM-compilable cores—investigate existing open-source J2ME Rust implementations (e.g., `dlunch/wie` / `RustJava` concepts) for `.jar` execution, and C-to-WASM / pure-Rust MAD2/DCT3 CPU emulation for Nokia 3310/3210 `.fls` firmware.
  - **Tier 2 (Native Desktop Fallback/Enhancement):** Where a format cannot yet run in pure WASM (such as heavy 3D M3G J2ME titles via `FreeJ2ME-Plus` or Symbian/N-Gage via `EKA2L1`), implement a clean process-spawning adapter behind `#[cfg(not(target_arch = "wasm32"))]` that passes the device profile's exact screen resolution and key layout via CLI/config.
- `crates/nokia-app`: The `eframe` frontend, asset/ROM importer, device catalog grid, virtual Nokia keypad renderer, audio output bridge (`cpal` / WebAudio), and auto-save scheduler.

---

## 4. Autonomous Execution Strategy
You have full freedom to choose exact crate versions, refine module boundaries, and decide the most effective technical path forward. Work iteratively and verify compilation across both native and `wasm32-unknown-unknown` targets at every milestone:

1. **Research & Prototype First:** Before committing to a backend architecture, inspect available open-source Rust/C emulator repositories and crates (`zip`, `eframe`, `image`, `serde`, `rusqlite`/in-memory indexing for WASM) to verify what compiles cleanly to `wasm32`.
2. **Vertical Slice (End-to-End Proof of Concept):**
   - Scaffold the Cargo workspace and verify `cargo check` and `cargo check --target wasm32-unknown-unknown`.
   - Build the `.jar` manifest & icon parser + Nokia device profile database first so users can immediately import `.jar` files and browse a rich visual catalog.
   - Wire up a working display framebuffer + interactive Nokia keypad in `eframe` with a dummy/test pattern generator first, then connect the first real emulator backend.
3. **Iterate & Expand Capabilities:**
   - Add real J2ME execution (embedded Rust/WASM core and/or native runner fallback).
   - Add DCT3 monochrome firmware emulation (3310/3210) with authentic pixel rendering and buzzer audio.
   - Implement debounced auto-save state persistence (e.g., saving state a few seconds after the last keypress) and drag-and-drop file ingestion in both browser and desktop builds.
4. **Self-Directed Polish:** Improve UX, add keyboard shortcut overlays, responsive layout scaling for desktop and mobile/handheld viewports, and clear documentation explaining how users can supply and verify their own firmware/game files.

---

## 5. Autonomy Clause
**Treat this document as a compass, not a rigid specification.** If you discover a superior architectural pattern, a better-maintained Rust crate, or a cleaner way to unify Desktop and WebAssembly execution, take the initiative to adopt it, document your architectural decisions in `ARCHITECTURE.md`, and push the implementation as far toward a complete, polished release as possible.




## 6. For sources use this or other sources you prefer

The Nokia and J2ME preservation ecosystem spans four main layers: raw device firmware archives, preinstalled content extractors, curated .jar game datasets, and hash-searchable metadata indexes. Below is the complete map of the major datasets, tools, and community archives documented across GitHub, Reddit, and preservation wikis.

1. Phone Firmware & ROM Archives

• DCT4 Official Firmware Archive (nbpfan): Hosted at nbpfan.bs0dd.net, this repository hosts original Nokia service installer .exe firmware packages for DCT4 models (such as the 1100, 3100, 3200, 5140, 6100, 6230, 6310, 6610, 7250i, and 8800). [1] (http://nbpfan.bs0dd.net/index.php?lang=eng&page=cfil&dir=intres/firm/OFP_DCT4)
• ROMphonix (predefrepo): Referenced by gtrxAC/predeftool on GitHub and the Legacy Portable Computing Wiki, ROMphonix maintains predefrepo, a structured archive of preinstalled games, apps, ringtones, and themes extracted from Nokia Series 40 (DCT4 and BB5) firmware packages. [1] (https://github.com/gtrxAC/predeftool), [2] (https://lpcwiki.miraheze.org/wiki/Nokia_2700_classic)
• mwiacek.com Phone & Firmware Database: An exhaustive reference database (mwiacek.com) listing Nokia hardware model numbers, codenames, and firmware release versions. [1] (https://mwiacek.com/www/sites/default/files/165/phonedb3.htm)
• DCT3 Memory Maps & Firmware Dumps: For monochrome phones like the Nokia 3310, firmware images are documented by memory region (0x200000–0x340000 MCU firmware, 0x340000–0x3D0000 PPM language/bitmap/ringtone pack, and 0x3D0000–0x400000 EEPROM) on hardware hacking logs like Hackaday.io. [1] (https://hackaday.io/project/3472-1337-3310-tool/log/11603-nokia-firmware-reverse-engineering)

2. Preserved J2ME (`.jar`) & Symbian Game Datasets

• Kahvibreak (BlueMaxima / Flashpoint): A curated collection of Java mobile games bundled with metadata (publisher, developer, logo, screenshot) and pre-configured emulator profiles for KEmulator and FreeJ2ME. A full title list is documented on the Flashpoint Datahub, and the archive itself is available on BlueMaxima's Kahvibreak site. [1] (https://www.youtube.com/watch?v=EXaZH4BoKvo), [2] (https://bluemaxima.org/kahvibreak/), [3] (https://flashpointarchive.org/datahub/Kahvibreak_Game_List)
• M5 Nostalgia Archive Datasets (Shared on Reddit):
	• J2ME Vault (7,543 Games): Shared on Reddit's r/Roms and hosted on HuggingFace (M5-Dev/j2me-vault), this dataset splits the Kahvibreak collection into 7,543 individually downloadable .jar/.jad files (~3.4 GB total) alongside a single Games.zip (1.68 GB).
	• J2ME Full Romset (456 Rare Games): Shared on Reddit's r/DataHoarder and HuggingFace (M5-Dev/j2me-full-romset), containing 456 delisted .jar titles (~303 MB) plus 1,381 screenshots (~153 MB). [1] (https://www.reddit.com/r/Roms/comments/1utxlcu/preservation_j2me_full_romset_456_rare_java/), [2] (https://www.reddit.com/r/DataHoarder/comments/1utxsyq/preservation_456_rare_j2me_java_mobile_games_now/), [3] (https://www.reddit.com/r/Roms/comments/1uxzbnp/preservation_j2me_vault_7543_java_mobile_games/)
• Internet Archive & Emulation General Wiki Packs: The Emulation General Wiki catalogs major bulk preservation dumps, including:
	• The J2ME Archives (5,000+ early 2002–2005 .jar games, including B&W titles for phones like the Nokia 3410).
	• Huge Java Mobile Game Dump (67,000+ files scraped from early WAP FTP servers).
	• Nokia Hry & TOC Mobile (packs of Nokia J2ME and Symbian titles).
	• Phoneky & DownloadWAP Scrape (archive.org/details/phoneky_dump), noted by users on Reddit's r/J2MEgaming.
	• Forum Nokia Software Catalogs (Internet Archive), containing official historical catalogs of J2ME and Symbian software. [1] (https://archive.org/details/forum-nokia-catalogs), [2] (https://www.reddit.com/r/J2MEgaming/comments/1i2j2cq/is_there_any_j2me_pack_archive_for_most_known/), [3] (https://emulation.gametechwiki.com/index.php/Cellphone_games_preservation)

3. Metadata Indexes, Extractors & Preservation Hubs

• J2ME Archive Search: Highlighted by TechTactician, this community index covers over 620,000 unique J2ME files searchable by title, vendor, filename, or CRC32/SHA hash—ideal for matching user-supplied .jar files against known clean dumps.
• predeftool: Available at gtrxAC/predeftool on GitHub, this Python/shell toolset (extract.py, index.py, sort.py, and resolutions.json) unpacks Nokia S40 firmware installers and generates structured index.json catalogs.
• j2me-preservation GitHub Hub: A central repository (j2me-preservation/j2me-preservation on GitHub) tracking tools, documentation, and links for long-term J2ME preservation. [1] (https://github.com/gtrxAC/predeftool), [2] (https://github.com/j2me-preservation/j2me-preservation), [3] (https://techtactician.com/j2me-game-archives-find-play-online/)
If you'd like to put this data directly into your Rust project, I can help you:
• Design a Rust ingestion script that reads resolutions.json and index.json schemas (like predeftool uses) plus CRC32/SHA-256 hashes to auto-identify any .jar or .fls file a user drops into your app
• Update your CLAUDE.md plan to reference these exact metadata structures


## 7. Working Rules (always follow)

0. **Start every session with [HANDOVER.md](HANDOVER.md).** Read it before anything else and continue from its "Next steps". Update it before the session ends.
1. **Commit after each small, working step** (user, 2026-12-27). Never push unless asked.
2. **Keep [docs/IMPROVEMENTS.md](docs/IMPROVEMENTS.md) current.** Read it before starting work. Whenever you find a bug, engine gap, missing check, slow path or better approach, write it there in the same session. Remove an item once it is done and tested.
3. **Keep [docs/TESTING.md](docs/TESTING.md) current.** After any test, automated or manual, record the date, platform, backend and version, phone model, game or file, and result. Never delete old results: add a new row, because results vary by backend, system, game and file. List the new tests each change needs. Record failures and untested areas as plainly as passes.
4. **Improve these rules.** When work or the user's feedback teaches something that will matter again, update this section or the two files above.
5. **Keep runs and builds short.** The user dislikes waiting. Run builds and emulator runs over a minute in the
   background, start with short runs, then record, commit and report. For the 2600c-2 on ngfxe, follow
   "Rules for ngfxe work" in HANDOVER.md.
6. **Stop for manual testing.** After each major fix or feature, run the automated checks, start or link the build, give the user a short list of steps with the expected result, and wait for their feedback before starting the next feature. Record their result in `docs/TESTING.md` as tested by the user.
7. **Use other people's emulators; do not build from scratch** (user, 2026-12-28). RetroPhone is a launcher and
   inventory: it lists phones with a picture and the outside emulator that runs them (djr-747's DCT3 emulator,
   defteame/ngfxe for DCT4, lori47's Series 40 emulator, later more). Clicking a phone opens that emulator directly
   or first shows the steps the user must take. The list follows upstream as its owners add phones (often daily),
   so it is data generated from their repos, not code. Keep forks and a release copy of each emulator. Our own
   engines (`nokia-dct4`, the 2600c-2 work) are parked. Games get the same treatment later.
8. **Scope: inventory, launcher and README only** (user, 2026-12-28). The project is the phone inventory
   (`catalog/`, generated by `tools/update_inventory.py`), the app that opens each phone in its emulator, and the
   README that lists the working phones and how to run or check them. Our own engines and tools are halted (README
   "Our own work (halted)"); do not restart them unless the user asks. Sections 1-6 of this brief describe the old
   from-scratch plan and are history. New emulators found go in the README table "Other emulators found" first; the
   user decides which join the app. Wait for the user's instructions before starting new work.
9. **Windows build only for now** (user, 2026-12-28). CI makes one Windows build on GitHub; do not build locally.
   Fix and polish later. Do not build or run builds unless the user asks.
