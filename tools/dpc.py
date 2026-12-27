#!/usr/bin/env python3
"""Lists and extracts Nokia `.dpc` data packages (from Phoenix / DCT4 service installers).

Layout, worked out from RH-19 v9.00 `archive.dpc` (2026-12-27):

    5 bytes   LZMA1 properties: props byte (lc/lp/pb) + u32 LE dictionary size
    u32 LE    entry count
    entries   u32 LE name length, name bytes, u32 0, u32 LE size, u32 0
    rest      one raw LZMA1 stream holding every file, back to back, in table order

usage:
    dpc.py list    <archive.dpc>
    dpc.py extract <archive.dpc> <out-dir> [pattern ...]   (fnmatch patterns, default all)
    dpc.py --self-test
"""
import fnmatch, lzma, os, struct, sys


def read(path):
    with open(path, 'rb') as f:
        return f.read()


def parse(data):
    """Returns (entries, stream_offset, filters); entries are (name, size)."""
    props, dict_size, count = data[0], *struct.unpack_from('<II', data, 1)
    if props >= 9 * 5 * 5:
        raise ValueError('not a .dpc file: bad LZMA properties')
    offset, entries = 9, []
    for _ in range(count):
        (length,) = struct.unpack_from('<I', data, offset)
        if length == 0 or length > 255:
            raise ValueError(f'bad name length {length} at {offset}')
        name = data[offset + 4:offset + 4 + length].decode('latin-1')
        _, size, _ = struct.unpack_from('<III', data, offset + 4 + length)
        entries.append((name, size))
        offset += 4 + length + 12
    filters = [{'id': lzma.FILTER_LZMA1, 'dict_size': dict_size,
                'lc': props % 9, 'lp': props // 9 % 5, 'pb': props // 45}]
    return entries, offset, filters


def unpack(data):
    """Yields (name, bytes) for every file."""
    entries, offset, filters = parse(data)
    total = sum(size for _, size in entries)
    blob = lzma.LZMADecompressor(lzma.FORMAT_RAW, filters=filters).decompress(data[offset:], max_length=total)
    if len(blob) != total:
        raise ValueError(f'stream gave {len(blob)} bytes, table says {total}')
    at = 0
    for name, size in entries:
        yield name, blob[at:at + size]
        at += size


def safe_name(name):
    # Names come from a downloaded file: never let one leave the output folder.
    base = os.path.basename(name.replace('\\', '/'))
    if base in ('', '.', '..'):
        raise ValueError(f'unsafe entry name {name!r}')
    return base


def self_test():
    files = [('a.pp', b'[Product Profile]\r\n'), ('rh19__06.110', bytes(range(256)) * 40)]
    stream = lzma.compress(b''.join(body for _, body in files), format=lzma.FORMAT_RAW,
                           filters=[{'id': lzma.FILTER_LZMA1, 'dict_size': 1 << 16, 'lc': 3, 'lp': 0, 'pb': 2}])
    head = bytes([93]) + struct.pack('<II', 1 << 16, len(files))
    for name, body in files:
        head += struct.pack('<I', len(name)) + name.encode() + struct.pack('<III', 0, len(body), 0)
    assert list(unpack(head + stream)) == files
    assert safe_name('..\\..\\evil.ini') == 'evil.ini'
    print('self-test ok')


def main(argv):
    if argv[:1] == ['--self-test']:
        return self_test()
    if len(argv) >= 2 and argv[0] == 'list':
        entries, _, _ = parse(read(argv[1]))
        for name, size in entries:
            print(f'{size:10} {name}')
        print(f'{len(entries)} files, {sum(s for _, s in entries)} bytes')
        return
    if len(argv) >= 3 and argv[0] == 'extract':
        patterns = argv[3:] or ['*']
        os.makedirs(argv[2], exist_ok=True)
        count = 0
        for name, body in unpack(read(argv[1])):
            if any(fnmatch.fnmatch(name, p) for p in patterns):
                with open(os.path.join(argv[2], safe_name(name)), 'wb') as f:
                    f.write(body)
                count += 1
        print(f'extracted {count} files to {argv[2]}')
        return
    sys.exit(__doc__)


if __name__ == '__main__':
    main(sys.argv[1:])
