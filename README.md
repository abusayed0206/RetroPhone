# RetroPhone

**Classic keypad phone games, preserved and playable everywhere.**

RetroPhone runs J2ME (`.jar`) phone games on Windows, Linux, macOS and in the browser. You get the
phone's screen, a keypad you can click or touch, and a library sorted by Nokia handset. Close the
app and the game continues from the same spot next time.


## Run it

Install [Rust](https://rustup.rs) 1.95 or newer, then:

```sh
cargo run --release -p nokia-app
```

On Linux, first install `libasound2-dev libwayland-dev libxkbcommon-dev pkg-config`.

For the browser version, install [Trunk](https://trunkrs.dev) and run:

```sh
rustup target add wasm32-unknown-unknown
trunk serve --release
```

## Add games

Drop `.jar` files on the window or choose **Add games**. RetroPhone reads the title and icon, then
picks a handset from the screen size named in the game or its file name (`-240x320` or just `-128`). Without either it uses the
Nokia 6300 (240×320). If a game looks wrong, change the handset at the top while playing. Each
handset keeps its own saved position; high scores are shared.

Most games play MIDI music, which needs a soundfont. Drop any `.sf2` file on the window to add one.

| Phone | Keyboard |
| --- | --- |
| Direction keys | Arrows |
| OK | Enter or Space |
| Soft keys | Q and E, or F1 and F2 |
| 0 to 9 | 0 to 9 |
| `*` and `#` | `-` and `=`, or Z and X |

## What works

95 games run in the automated tests, including saving and resuming. These four have clear open licences:

| Game | Author | Licence |
| --- | --- | --- |
| [Lost Keep](https://github.com/EriArk/JavaEmulator/tree/main/archive/games/lost-keep) | J2ME Game Archive contributors | MIT |
| [Shooter](https://github.com/RehanSaeed/Shooter) (2006) | Rehan Saeed | MIT |
| [Picross and Oki](https://github.com/szatkus/js2me/tree/master/jars) | szatkus | MIT |

`scripts/fetch-games.sh` downloads 99 games into `games/`, a good place to start. The
others are mostly hobby games and publishers' demos from the [J2ME Vault](https://huggingface.co/datasets/M5-Dev/j2me-vault)
whose licences are unchecked.

Known gaps:

- [Sudoku J2ME](https://github.com/woodie/Sudoku-J2ME) does not start, because the engine lacks a
  Java library field it needs. Expect some other games to fail in the same way.
- Phone firmware (`.fls`) and Symbian (`.sis`) files do not run yet.
- Only one on-screen key can be held at a time. A keyboard has no such limit.

## Licence

All
