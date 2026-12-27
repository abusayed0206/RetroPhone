#!/usr/bin/env python3
"""Boots a phone through dct3-host, presses keys, and saves the screens as PNG.

usage: smoke.py <dct3-host> <model> <out-dir> <mcu> [ppm] [eeprom]
Exit code 0 when the phone drew a screen and answered a key press with a new screen.
"""
import struct, subprocess, sys, time, zlib

CLOCK = 13_000_000  # MAD2 ARM clock, cycles per emulated second
KK_SOFT1 = 15       # KeyId order in the engine's src/models/model.h


def png(path, w, h, px, scale=4):
    rows = []
    for y in range(h):
        row = b''.join((b'\x2b\x3a\x1e' if px[y * w + x] else b'\x9b\xbc\x8a') * scale for x in range(w))
        rows += [b'\x00' + row] * scale
    chunk = lambda t, b: struct.pack('>I', len(b)) + t + b + struct.pack('>I', zlib.crc32(t + b))
    with open(path, 'wb') as f:
        f.write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w * scale, h * scale, 8, 2, 0, 0, 0))
                + chunk(b'IDAT', zlib.compress(b''.join(rows))) + chunk(b'IEND', b''))


def main():
    host, model, out, *files = sys.argv[1:]
    p = subprocess.Popen([host], stdin=subprocess.PIPE, stdout=subprocess.PIPE)

    def send(*args):
        p.stdin.write(('\t'.join(map(str, args)) + '\n').encode())
        p.stdin.flush()

    def reply():
        return p.stdout.readline().decode().strip()

    def run(seconds):
        send('run', int(CLOCK * seconds))
        head = reply().split()
        assert head[0] == 'frame', head
        w, h = int(head[1]), int(head[2])
        return w, h, p.stdout.read(w * h)

    print(reply())
    send('boot', model, *files)
    print(reply())
    start = time.time()
    frame = None
    for _ in range(40):  # 40 emulated seconds, 1 s at a time
        frame = run(1.0)
    took = time.time() - start
    print(f'40 s emulated in {took:.1f} s ({40 / took:.2f}x real time)')
    png(f'{out}/{model}-standby.png', *frame)

    send('key', KK_SOFT1, 1); print('key down', reply())
    run(0.2)
    send('key', KK_SOFT1, 0); print('key up', reply())
    after = run(2.0)
    png(f'{out}/{model}-menu.png', *after)
    send('quit')
    p.wait(5)
    drew = any(frame[2])
    changed = after[2] != frame[2]
    print('drew screen:', drew, '| key changed screen:', changed)
    sys.exit(0 if drew and changed else 1)


if __name__ == '__main__':
    main()
