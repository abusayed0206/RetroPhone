# BB5 Series 40 notes (2600 classic first)

Facts for running newer Series 40 phones. Each line names its source. Update during tasks B1-B9.

## Engines (cloned 2026-12-27 into `resources/tools/`, not in git)

- `nokia-series40-emulator` (lori47, commit `28c494b`, GPL-3.0-or-later): fork of androettop/c3emu.
  Rust ARM926 interpreter + JIT. C3-00 (RM-614) and X2-01 (RM-709), Broadcom BCM21351, boot to the home
  screen. 2700 classic (RM-561, RAPGSM) reaches the date/time screen in a Python/Unicorn harness;
  6300 (RM-217, RAPGSM) stops at an I2C hardware-ID check. Firmware: `.mcusw` + `.ppm_*` + `.image_*`.
  Optional Unicorn feature is GPL-2.0-only; default builds leave it out.
- `Taurus` (thorstenduval, commit `e5adaa1`, GPL-3.0): C++ full-system emulator for the X3-00 (RM-540),
  ARM926EJ-S + MMU, HLE patches for modem/SIM/DSP/secure services. Boots to the S40 UI; preinstalled Java
  games start. Tools: `tools/mcusw.py` (extract/merge), `tools/cnt_image.py`.
- `unpacker` (saur0n, commit `a9fd294`, GPL-3.0): C++ unpacker for FPSX and ROFS Nokia firmware.

## 2600 classic (RM-340 / RM-341)

- 2008, Series 40 5th Edition Lite (Wikipedia, "Nokia 2600 classic"). RM-340 EU/Asia GSM 900/1800,
  RM-341 AT&T 850/1900 (search summary of ManualsLib service manual listing). Chip: **unknown**, B1.
- RAPGSM relatives (nokia-series40-emulator `docs/reports/rm217-boot-attempt.md`, `rm561-soc-diff.md`):
  6300 = BB5 RAPGSM ARM9, S40 3rd Ed FP2, 16 MB SDRAM; 2700 = RAPGSM, S40 5th FP1, 32 MB, RETU/TAHVO
  power chips on CBUS, MCUSW at `0x80130000`.
