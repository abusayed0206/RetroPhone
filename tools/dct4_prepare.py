#!/usr/bin/env python3
"""Prepares a DCT4 / DCT4+ firmware folder for dct4_probe.py in one step.

Accepts Care Suite files (rm340__07.60.mcusw, .ppm_xx, .image_xx) or Phoenix files (rh19__06.110,
.11a, ...). Every file starting with 0xA2 is read with dct4_flash.py; the MCU (base 0x01000000) and
each language pack are descrambled with dct4_crypt.py. Content images (.image_*, .ucp_*) are copied
through as raw flat images for now.

usage: dct4_prepare.py <firmware-dir> <out-dir> [variant]   (variant: ppm/image suffix such as ej)
Writes <out-dir>/mcu.plain, mcu.raw, ppm_<name>.plain, and flash.plain / flash.raw: one image from
0x01000000 with the MCU, one language pack (the first by name) and the content image at their own
addresses. Prints the probe command.
"""
import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dct4_crypt, dct4_flash  # noqa: E402


def main(argv):
    if len(argv) not in (2, 3):
        sys.exit(__doc__)
    src, out = argv[:2]
    variant = argv[2].lower() if len(argv) == 3 else None
    os.makedirs(out, exist_ok=True)
    mcu = None
    parts = []  # (base, plain, raw, kind) for the combined image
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
        if variant and ('ppm' in low or 'image' in low) and not low.endswith('_' + variant):
            continue  # another language variant
        if 'image' in low or 'ucp' in low:
            open(os.path.join(out, f'content_{name}.raw'), 'wb').write(raw)
            parts.append((base, raw, raw, 'content'))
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
            parts.append((base, plain, raw, 'mcu'))
        else:
            open(os.path.join(out, f'ppm_{name}.plain'), 'wb').write(plain)
            if not any(k == 'ppm' for *_, k in parts):
                parts.append((base, plain, raw, 'ppm'))
        print(f"{'MCU' if is_mcu else 'PPM'} {name}: {base:#010x}-{base + len(plain):#010x}, key {key:#06x}")
    if not mcu:
        sys.exit('no MCU image (file starting 0xA2 at 0x01000000) found')
    end = max(b + len(p) for b, p, _, _ in parts)
    flat_plain = bytearray(b'\xff' * (end - dct4_crypt.FLASH))
    flat_raw = bytearray(flat_plain)
    for b, p, r, _ in parts:
        flat_plain[b - dct4_crypt.FLASH:b - dct4_crypt.FLASH + len(p)] = p
        flat_raw[b - dct4_crypt.FLASH:b - dct4_crypt.FLASH + len(r)] = r
    open(os.path.join(out, 'flash.plain'), 'wb').write(flat_plain)
    open(os.path.join(out, 'flash.raw'), 'wb').write(flat_raw)
    mcu_end = next(b + len(p) for b, p, _, k in parts if k == 'mcu')
    open(os.path.join(out, 'mcu_end.txt'), 'w').write(f'{mcu_end:#x}\n')
    print(f'flash image 0x01000000-{end:#010x} ({", ".join(k for *_, k in parts)}); MCU ends {mcu_end:#010x}')
    print(f'\nnext: .venv/Scripts/python tools/dct4_probe.py {out}/flash.plain --raw {out}/flash.raw --code-end {mcu_end:#x} '
          f'--ram 0x07000000=0x100000 --ram 0x00700000=0x100000')


if __name__ == '__main__':
    main(sys.argv[1:])
