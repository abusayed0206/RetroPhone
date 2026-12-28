# Architecture

RetroPhone does not emulate phones. It lists the phones that other people's emulators run and opens them.

| Part | Job |
| --- | --- |
| `tools/update_inventory.py` | Reads the emulators' repos and writes `catalog/phones.tsv`, `catalog/images/` and the README's phone table |
| `catalog/` | The inventory: one row per phone (name, type code, year, emulator, status, picture) |
| `crates/nokia-core` | `FirmwareEngine`: the emulators RetroPhone knows |
| `crates/nokia-catalog` | Reads the inventory and gives the steps the user takes in each emulator |
| `crates/nokia-backends` | Starts, tracks and stops the emulators: ngfxe's desktop app, the Series 40 emulator, and the DCT3 browser build on a local web server |
| `crates/nokia-app` | The Windows app: a card per phone, the steps window, the emulator status bar |
| `.github/workflows/ci.yml` | Daily and on push: refresh the inventory, build Windows, bundle the emulators, publish the `windows-latest` release with their sources |

## Decisions

**The inventory is data from upstream, not code.** The emulators' owners add phones often, so the list is
generated from their repos every day. Only release years are kept by hand.

**Emulators run as their own programs.** RetroPhone starts them and keeps their data in `%USERPROFILE%\RetroPhone`,
outside any git repository, because ngfxe refuses to store firmware inside one.

**The DCT3 emulator runs in the browser.** Its repo commits a WebAssembly build; RetroPhone serves it on
`127.0.0.1` with cross-origin isolation, after making the `asset-manifest.json` their build would make.
