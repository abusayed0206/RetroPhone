# Improvements

Open items for the inventory and launcher. Items about the halted own work (DCT4 engine, 2600c-2 on ngfxe,
firmware unpacking, Kilox games) are on the `archive/own-work` branch in `docs/IMPROVEMENTS.md`.

## Inventory

- The forks of the emulators are not synced automatically; GITHUB_TOKEN cannot push to them. Add a PAT secret and
  a `gh repo sync` step, or rely on the source copies in each release.
- ngfxe phones come from its docs at HEAD, but the bundled ngfxe is its latest release, which may lack the newest
  phones.
- The generator stops with an error when an upstream README or folder layout changes; the daily run then keeps
  the committed inventory. Check the run's warning when the list stops changing.
- Phone years in `catalog/years.tsv` are from memory; check them against a source.
- The Series 40 phones have no pictures (lori47's repo has none).

## Launcher

- Start opens the emulator's own window, not the chosen phone: ngfxe and the DCT3 browser build each ask for the
  model and firmware again. ngfxe-desktop takes a flash image on its command line; pass it when the user has one.
- Stopping the DCT3 server leaves its browser tab open but broken. Programs this app did not start do not show in
  the status bar.
- Nothing has been tried by hand yet except the first DCT3 and ngfxe starts (docs/TESTING.md).

## Build

- CI is Windows-only and runs only the inventory and launcher tests. Bring back Linux and macOS later.
- Ship the egui font notices with the release, next to the emulators' licences.
