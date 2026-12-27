# dct3-host

Runs one Nokia DCT3 phone with no window and talks over stdin/stdout. RetroPhone starts it as a
child process. It is built from [djr-747/nokia-dct3-emulator](https://github.com/djr-747/nokia-dct3-emulator)
(tested at commit `ae58fee`): `host.c` includes the engine's browser shell `src/web/main.c`
unchanged. A stub `emscripten.h` and the no-op `native_stubs.c` (no serial SIM reader, no Internet
link) let it build natively.

**Licence:** GPL-2.0, like the engine. It ships as a separate program, with its source and the
engine's `third_party/` notices. It is never linked into RetroPhone (GPL-3.0-only Kilox).

## Build (Linux or WSL)

```sh
git clone https://github.com/djr-747/nokia-dct3-emulator ~/dct3/nokia-dct3-emulator
make ENGINE=~/dct3/nokia-dct3-emulator OUT=~/dct3/host-build CFLAGS='-O2 -flto=auto'
```

Needs the engine's build packages (see `docs/ROADMAP.md`, D3). Windows: task D5.

## Protocol

Requests are one line each, fields separated by **tabs** (paths may hold spaces).

| Request | Reply |
| --- | --- |
| (on start) | `dct3-host 1 <engine version>` |
| `boot <model> <file>...` | `ok <model> <lcd width> <lcd height>` or `err <text>` |
| `key <KeyId> <1 or 0>` | `ok` or `err no such key` |
| `run <ARM cycles>` | `frame <w> <h> <buzzer on> <buzzer divider> <buzzer volume> <powered off>` then `w*h` bytes, one per pixel, row by row: 1 = dark, 0 = clear |
| `quit` | (exits) |

- `<model>` is an engine profile name: `3210`, `3310`, `3330`, `3410`, `2100`, `5210`, ...
- `<file>...` is the MCU file first, then the language pack (PPM), then the settings (`.pmm`).
  WinTesla files (first byte `0x0B`) are placed at their own addresses; any other file is treated as
  a flat image from 0x200000.
- The ARM clock is 13 MHz: `run 216667` is one 60 Hz frame.
- `KeyId` follows `src/models/model.h`: 1-10 = keys 0-9, 11 `*`, 12 `#`, 13 up, 14 down,
  15 left soft key, 16 right soft key, 17 send, 18 end, 19 volume up, 20 volume down, 21 power.
  The caller sends the key-up itself (press and hold work like the real phone).
- Engine diagnostics go to stderr.

## Check

```sh
python3 smoke.py ~/dct3/host-build/dct3-host 3410 /tmp <mcu> <ppm> <eeprom>
```

Boots, runs 40 emulated seconds, presses the left soft key, saves `/tmp/3410-standby.png` and
`/tmp/3410-menu.png`, and exits 0 when the key changed the screen.
