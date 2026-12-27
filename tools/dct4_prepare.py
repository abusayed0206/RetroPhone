#!/usr/bin/env python3
"""Prepares a DCT4 / DCT4+ firmware folder for dct4_probe.py in one step.

Accepts Care Suite files (rm340__07.60.mcusw, .ppm_xx, .image_xx) or Phoenix files (rh19__06.110,
.11a, ...). Every file starting with 0xA2 is read with dct4_flash.py; the MCU (base 0x01000000) and
each language pack are descrambled with dct4_crypt.py. Content images (.image_*, .ucp_*) are copied
through as raw flat images for now.

usage: dct4_prepare.py <firmware-dir> <out-dir>
Writes <out-dir>/mcu.plain, mcu.raw, ppm_<name>.plain and prints the probe command.
"""
import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dct4_crypt, dct4_flash  # noqa: E402


def main(argv):
    if len(argv) != 2:
        sys.exit(__doc__)
    src, out = argv
    os.makedirs(out, exist_ok=True)
    mcu = None
    for name in sorted(os.listdir(src)):
        path = os.path.join(src, name)
        if not os.path.isfile(path):
            continue
        with open(path, 'rb') as f:
            if f.read(1) != b'\xa2':
                continue
        try:
            _, blocks = dct4_flash.parse(open(path, 'rb').read())
        except ValueError as e:
            print(f'skip {name}: {e}')
            continue
        base, raw = dct4_flash.flat(blocks)
        low = name.lower()
        if 'image' in low or 'ucp' in low:
            open(os.path.join(out, f'content_{name}.raw'), 'wb').write(raw)
            print(f'content {name}: {base:#010x}, {len(raw)} bytes (kept raw)')
            continue
        is_mcu = base == dct4_crypt.FLASH
        plain, key = dct4_crypt.descramble(base, raw, is_mcu)
        if is_mcu:
            if mcu:
                print(f'note: second MCU image {name} ignored (using {mcu})')
                continue
            mcu = name
            open(os.path.join(out, 'mcu.plain'), 'wb').write(plain)
            open(os.path.join(out, 'mcu.raw'), 'wb').write(raw)
        else:
            open(os.path.join(out, f'ppm_{name}.plain'), 'wb').write(plain)
        print(f"{'MCU' if is_mcu else 'PPM'} {name}: {base:#010x}-{base + len(plain):#010x}, key {key:#06x}")
    if not mcu:
        sys.exit('no MCU image (file starting 0xA2 at 0x01000000) found')
    print(f'\nnext: .venv/Scripts/python tools/dct4_probe.py {out}/mcu.plain --raw {out}/mcu.raw '
          f'--ram 0x07000000=0x100000 --ram 0x00700000=0x100000')


if __name__ == '__main__':
    main(sys.argv[1:])
