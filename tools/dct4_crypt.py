#!/usr/bin/env python3
"""Descrambles Nokia DCT4 / DCT4+ flash content (MCU and PPM) to plain ARM code and data.

Algorithm: g3gg0's DCT4Crypt (github.com/g3gg0/DCT4Crypt), as ported to Python in
aryanazizkhani-new/nokia-recomp `recompiler/dct4decrypt.py`. That port is MIT-licensed:

    MIT License, Copyright (c) 2026 sp00nznet. Permission is hereby granted, free of charge, to any
    person obtaining a copy of this software ... to deal in the Software without restriction ...
    The above copyright notice and this permission notice shall be included in all copies or
    substantial portions of the Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND.

The tables below come from that port; the code around them is ours (faster mask lookup, used by our
DCT4 tools). Model, per 16-bit big-endian word at byte address A (g3gg0, "DCT4 #1"):
    plain = D(cipher XOR H(A)) XOR K
D is a fixed bit permutation, H a mask from address bits A1-A24, K a 16-bit key. The MCU's first 0x84
bytes are stored plain. K is found from the word at image offset 0x84 (MCU and PPM), which is 0xFFFF
in plain form.

usage: dct4_crypt.py <file.mcusw | rh19__06.110 | .ppm_xx | .11a> <out.plain> [--raw out.raw]
       dct4_crypt.py --self-test
"""
import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dct4_flash  # noqa: E402

MBIT = [0x1221, 0xa91a, 0x52a5, 0x0908, 0xa918, 0x1020, 0xffff, 0x52a1,
        0x0100, 0x1220, 0xad1a, 0x0900, 0x1000, 0x2908, 0x5221, 0xa908]
MADDR = [0x0fae, 0x3e7f, 0xc99f, 0xd6f7, 0xa71b, 0x14c4, 0x52a5, 0xcbb1,
         0x4285, 0xefdf, 0xdff7, 0x5080, 0xee9f, 0x0000, 0x8432, 0x5221,
         0x4084, 0xa91a, 0x56e7, 0xb93a, 0x5b21, 0xa818, 0x0000, 0xefdf]
MADDR_ADJ = [(0x00140, 0x1000), (0x00220, 0x52a1), (0x00480, 0x1221), (0x00600, 0xb928),
             (0x00810, 0x5221), (0x00840, 0x1220), (0x00900, 0x2008), (0x01020, 0x1221),
             (0x01080, 0x0908), (0x01100, 0x52a1), (0x02020, 0x0100), (0x02080, 0xfbbd),
             (0x04010, 0xa91a), (0x04040, 0xa908), (0x08008, 0x2908), (0x09000, 0x1000),
             (0x0a000, 0xbd3a), (0x10010, 0xad1a), (0x10040, 0x5221), (0x10400, 0x0908),
             (0x20200, 0x53a5), (0x40040, 0xa91a), (0x44000, 0x1b20), (0x80100, 0xa918),
             (0x800000, 0xb908)]
FLASH = 0x0100_0000
PLAIN_HEAD = 0x84

# D: inverse of the linear map "plain bit i -> MBIT[i]".
ENC = [0] * 65536
for _p in range(65536):
    _c = 0
    for _i in range(16):
        if _p >> _i & 1:
            _c ^= MBIT[_i]
    ENC[_p] = _c
DEC = [0] * 65536
for _p, _c in enumerate(ENC):
    DEC[_c] = _p

LOW_BITS = 20  # every MADDR_ADJ condition lies wholly below or wholly above bit 20, so H splits


def _mask(addr):
    """H(addr), straight from the definition."""
    m = 0
    for bits, xorv in MADDR_ADJ:
        if addr & bits == bits:
            m ^= xorv
    for i in range(24):
        if addr >> (i + 1) & 1:
            m ^= MADDR[i]
    return m


_LOW = None
_HIGH = [_mask(h << LOW_BITS) for h in range(1 << (25 - LOW_BITS))]


def mask(addr):
    global _LOW
    if _LOW is None:  # built on first use: H for every even address below 1 MB
        _LOW = [_mask(a) if not a & 1 else 0 for a in range(1 << LOW_BITS)]
    return _LOW[addr & ((1 << LOW_BITS) - 1)] ^ _HIGH[(addr >> LOW_BITS) & 0x1F]


def descramble(base, data, mcu):
    """data: scrambled bytes starting at flash address base. Returns (plain bytes, key)."""
    out = bytearray(data)
    start = PLAIN_HEAD if mcu and base == FLASH else 0
    probe = base + PLAIN_HEAD  # nokia-recomp reads the key word at +0x84 for MCU and PPM alike
    o = probe - base
    key = DEC[(data[o] << 8 | data[o + 1]) ^ mask(probe)] ^ 0xFFFF
    for o in range(start, len(data) - 1, 2):
        p = DEC[(data[o] << 8 | data[o + 1]) ^ mask(base + o)] ^ key
        out[o], out[o + 1] = p >> 8, p & 0xFF
    return bytes(out), key


def scramble(base, plain, key, mcu):
    out = bytearray(plain)
    start = PLAIN_HEAD if mcu and base == FLASH else 0
    for o in range(start, len(plain) - 1, 2):
        c = ENC[(plain[o] << 8 | plain[o + 1]) ^ key] ^ mask(base + o)
        out[o], out[o + 1] = c >> 8, c & 0xFF
    return bytes(out)


def self_test():
    import random
    rnd = random.Random(1)
    for addr in [0, 2, 0x84, 0x1000140, 0x1554322, 0x1FFFFFE] + [rnd.randrange(0, 1 << 25) & ~1 for _ in range(2000)]:
        assert mask(addr) == _mask(addr), hex(addr)
    plain = bytearray(rnd.randbytes(0x400))
    plain[PLAIN_HEAD:PLAIN_HEAD + 2] = b'\xff\xff'
    enc = scramble(FLASH, bytes(plain), 0x1234, True)
    dec, key = descramble(FLASH, enc, True)
    assert key == 0x1234 and dec == bytes(plain)
    print('self-test ok')


def main(argv):
    if argv[:1] == ['--self-test']:
        return self_test()
    if len(argv) < 2:
        sys.exit(__doc__)
    _, blocks = dct4_flash.parse(open(argv[0], 'rb').read())
    base, raw = dct4_flash.flat(blocks)
    mcu = base == FLASH
    plain, key = descramble(base, raw, mcu)
    open(argv[1], 'wb').write(plain)
    if '--raw' in argv:
        open(argv[argv.index('--raw') + 1], 'wb').write(raw)
    print(f"{'MCU' if mcu else 'PPM'} {base:#010x}-{base + len(plain):#010x}, key {key:#06x} -> {argv[1]}")


if __name__ == '__main__':
    main(sys.argv[1:])
