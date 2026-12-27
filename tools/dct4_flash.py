#!/usr/bin/env python3
"""Reads Nokia DCT4 flash files (MCU `rh19__06.110`, PPM `.11a`, content `.ucp_*`) into a flat image.

File layout, worked out from RH-19 v6.11 (2026-12-27), matching PoC||GTFO 0x03 "patching DCT4+":

    1 byte    0xA2
    u32 BE    header length H
    H bytes   header: u32 BE field count, then tag/length/value fields (1-byte tag, 1-byte length)
              (0xC8 flash ranges as BE u32 start/end pairs, 0xC2 "DCT4", 0xC3 "DCT4 ALGORITHM", ...)
    blocks    0x14, u32 BE address, 1 byte data checksum (algorithm unknown),
              u24 BE length, 1 byte header checksum = ~sum(address..length) & 0xFF, data

The data is still Nokia-scrambled (see docs/dct4-notes.md); this tool only places it.

usage: dct4_flash.py <file> [out.bin]     prints ranges; writes the flat image from its lowest address
       dct4_flash.py --self-test
"""
import struct, sys


def parse(data):
    """Returns (header_fields, blocks); blocks are (address, bytes)."""
    if data[:1] != b'\xa2':
        raise ValueError('not a DCT4 flash file (first byte is not 0xA2)')
    (hlen,) = struct.unpack_from('>I', data, 1)
    header, o = data[5:5 + hlen], 5 + hlen
    fields, p = [], 4
    for _ in range(int.from_bytes(header[:4], 'big')):
        if p + 2 > len(header):
            break
        tag, n = header[p], header[p + 1]
        fields.append((tag, header[p + 2:p + 2 + n]))
        p += 2 + n
    blocks = []
    while o < len(data):
        if data[o] != 0x14 or o + 10 > len(data):
            raise ValueError(f'no block marker at {o:#x}')
        head = data[o:o + 10]
        addr = int.from_bytes(head[1:5], 'big')
        length = int.from_bytes(head[6:9], 'big')
        if ~sum(head[1:9]) & 0xFF != head[9]:
            raise ValueError(f'bad header checksum at {o:#x}')
        if o + 10 + length > len(data):
            raise ValueError(f'block at {o:#x} runs past the end')
        blocks.append((addr, data[o + 10:o + 10 + length]))
        o += 10 + length
    return fields, blocks


def flat(blocks):
    lo = min(a for a, _ in blocks)
    hi = max(a + len(d) for a, d in blocks)
    img = bytearray(b'\xff' * (hi - lo))
    for a, d in blocks:
        img[a - lo:a - lo + len(d)] = d
    return lo, bytes(img)


def self_test():
    def block(addr, body):
        head = bytes([0x14]) + addr.to_bytes(4, 'big') + b'\0' + len(body).to_bytes(3, 'big')
        return head + bytes([~sum(head[1:9]) & 0xFF]) + body
    hdr = struct.pack('>I', 1) + bytes([0xC2, 5]) + b'DCT4\0'
    data = b'\xa2' + struct.pack('>I', len(hdr)) + hdr + block(0x01000000, b'ab') + block(0x01000004, b'cd')
    fields, blocks = parse(data)
    assert fields == [(0xC2, b'DCT4\0')]
    assert flat(blocks) == (0x01000000, b'ab\xff\xffcd')
    print('self-test ok')


def main(argv):
    if argv[:1] == ['--self-test']:
        return self_test()
    if not argv:
        sys.exit(__doc__)
    fields, blocks = parse(open(argv[0], 'rb').read())
    for tag, value in fields:
        if tag == 0xC8:
            pairs = struct.unpack(f'>{len(value) // 4}I', value)
            print('flash ranges', ' '.join(f'{a:#010x}-{b:#010x}' for a, b in zip(pairs[::2], pairs[1::2])))
        elif tag in (0xC2, 0xC3):
            print(f'tag {tag:#x}', value.rstrip(b'\0').decode('latin-1'))
    lo, img = flat(blocks)
    print(f'{len(blocks)} blocks, {lo:#010x}-{lo + len(img):#010x}')
    if len(argv) > 1:
        open(argv[1], 'wb').write(img)


if __name__ == '__main__':
    main(sys.argv[1:])
