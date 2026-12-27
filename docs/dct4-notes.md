# DCT4 notes (Nokia 3100 first)

Facts for building a DCT4 emulator. Each line says where it comes from. Update as tasks N3-N8 learn more.

## Files (our own reading, 2026-12-27)

- Firmware ships inside Phoenix installers: `7z` → `data1.cab` → `unshield` → `products/<type>/archive.dpc`
  (`tools/dpc.py`), or use `tools/dct4_unpack.py` for all 45.
- Flash files start with `0xA2`; layout in `tools/dct4_flash.py` (header tags, `0x14` blocks with
  address, length and a header checksum `~sum`). The per-block data checksum is still unknown.
- 3100 (RH-19 v6.11): MCU `0x01000000`-`0x01543664` (338 blocks), PPM `.11a` `0x01550000`-`0x016379E4`.
  The header's flash ranges: `0x01000000`-`0x0100FFFF`, `0x01010000`-`0x0154FFFF`, `0x01680000`-
  `0x017EFFFF`, `0x01EB0000`-`0x01FEFFFF`.
- The MCU data is scrambled: entropy 8.0 bits per byte everywhere, no readable text. PPM data is
  partly readable (`PPM.V 06.11 / 17-05-05 / RH-19`).

## Memory map (PoC||GTFO 0x03, article 7, Nokia 1208 = DCT4+)

| Range | What |
| --- | --- |
| `0x0084_0000`-`0x0090_0000` | secured ROM (mask ROM, not in firmware updates) |
| `0x0100_0000`-`0x01CE_0000` | MCU software and PPM (flash) |
| `0x0218_0000`-`0x02FC_0000` | content image (CNT / IMAGE) |
| `0x0300_0000`-`0x0400_0000` | external RAM |
| `0x0500_0000`-`0x0510_0000` | API RAM |

- Flash after `0x0100_0084` is stored scrambled and **descrambled by hardware on read**. Reading the
  same address plus `0x0800_0000` returns the raw bytes. `0x0100_0000`-`0x0100_0084` is plain.
- The ROM checks the first megabyte of MCU code; if that fails the phone runs but the GSM baseband stays
  off. A 16-bit checksum near the start of the MCU must match or the phone shows "Contact Service".
- The CPU is ARM with ARM and Thumb code (the article shows `CODE32` at `FLASH:01085334`).

## Scrambling (g3gg0, "DCT4 #1: Nokia flash encryption", g3gg0.de, Dec 2026)

- Works on 16-bit words: `plain = D(cipher) XOR H(address) XOR K`.
  `D` is a fixed bit scrambler (two XOR chains rooted at bit 6), `H` a mask from address bits A1-A24,
  `K` a 16-bit key the phone loads into the "flash encryption peripheral" from the FAID at `0x0100002C`
  (behind the `PeaK` marker).
- Tools: g3gg0/DCT4Crypt (C); RobyRew/retro-phone-tools `js/dct4.js` (MIT, browser port);
  aryanazizkhani-new/nokia-recomp `recompiler/dct4decrypt.py` (MIT, Python port). nokia-recomp finds
  `K` without the FAID: the word at `0x0100_0084` descrambles to `0xFFFF`, so `K = D(...) ^ H(...) ^ 0xFFFF`.
  Its 6100 (NPL-2 v5.80) key is `0x026F`. Clones in `resources/tools/` (not in git).
- For the emulator: either descramble the image once when loading (simplest; the CPU then reads plain
  code) or model the peripheral so reads at `+0x0800_0000` stay raw. The firmware may read raw data on
  purpose, so the second is closer to the hardware.

## CPU and platform (nokia-recomp README and `config/6100.toml`)

- UPP ASIC with an ARM7TDMI (ARMv4T, ARM + Thumb) and a Lead DSP. Series 40 first edition, MIDP-1.0,
  128×128 colour LCD. MCU loads at `0x0100_0000`. Reset entry and RAM base are not known yet.
