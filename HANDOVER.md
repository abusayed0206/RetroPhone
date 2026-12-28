# Handover

Read this first in every session, then [docs/IMPROVEMENTS.md](docs/IMPROVEMENTS.md). Start from
"Next steps". Update this file before the session ends: replace old facts, do not append a diary.

Last updated: 2026-12-28

## Where things stand

Direction since 2026-12-28 (AGENTS.md rule 7): RetroPhone is a launcher and inventory over other people's
emulators. Our own engines are halted and off `main`.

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
- Halted own work is on the branch `archive/own-work` (see Cleanup below).

## Cleanup (2026-12-28)

`main` holds only the inventory and the launcher. Everything else (our DCT4 engine, DCT4 tools, dct3-host, the
2600c-2 patches for ngfxe, the Kilox Games tab, the web build, ROADMAP and the engine notes) is on the branch
`archive/own-work` on GitHub, at the commit before the cleanup. `resources/` (git-ignored) still holds the
user's firmware and games on this PC.

## Next steps

Wait for the user's instructions. Open items are in docs/IMPROVEMENTS.md. A draft comment offering the 2600c-2
work to ngfxe (issue #36) was given to the user to post themself.
