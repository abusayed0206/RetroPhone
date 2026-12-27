#!/usr/bin/env python3
"""Unpacks Nokia DCT4 service installers and keeps the phone firmware images.

For each installer: `7z x` -> Disk1/data1.cab -> `unshield x` -> products/<type>/archive.dpc (read
with dpc.py) or loose files. Keeps files that start with the DCT4 flash header byte 0xA2: the MCU
image (name ends in a digit, e.g. rh19__06.110) and language packs (ends in letters, e.g. .11a).
Content images (`ucp`) are skipped unless --ucp is given. No program from the installer is run.

usage: dct4_unpack.py <installer-dir> <out-dir> <7z.exe> <unshield.exe> [--ucp] [name-filter]
Writes <out-dir>/<installer name>/<files> and prints one summary line per installer.
"""
import os, re, shutil, subprocess, sys, tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dpc  # noqa: E402

VERSION = re.compile(r'\.(\d\d)([0-9a-z_]*)$', re.I)


def kind(name, body):
    if body[:1] != b'\xa2':
        return None
    low = name.lower()
    if 'ucp' in low or '.image' in low:
        return 'ucp'
    m = VERSION.search(name)
    if not m:
        return 'other'
    # rh19__06.110: a digit after the version is the MCU; a letter is a language pack (.11a).
    return 'mcu' if m.group(2)[:1].isdigit() else 'ppm'


def files_of(installer, work, sevenzip, unshield):
    subprocess.run([sevenzip, 'x', '-y', '-bd', f'-o{work}', installer], capture_output=True)
    cabs = [os.path.join(d, f) for d, _, fs in os.walk(work) for f in fs if f.lower() == 'data1.cab']
    if not cabs:
        raise RuntimeError('no data1.cab (not an InstallShield installer)')
    out = os.path.join(work, 'out')
    r = subprocess.run([unshield, '-d', out, 'x', os.path.basename(cabs[0])],
                       cwd=os.path.dirname(cabs[0]), capture_output=True, text=True)
    if not os.path.isdir(out):
        raise RuntimeError('unshield failed: ' + (r.stderr or r.stdout).strip()[-120:])
    for d, _, fs in os.walk(out):
        for f in fs:
            path = os.path.join(d, f)
            if f.lower().endswith('.dpc'):
                try:
                    yield from dpc.unpack(dpc.read(path))
                except Exception as e:  # keep going with the other files
                    print(f'    {f}: {e}', file=sys.stderr)
            elif os.path.getsize(path) > 4096:
                with open(path, 'rb') as fh:
                    if fh.read(1) == b'\xa2':
                        fh.seek(0)
                        yield f, fh.read()


def main(argv):
    src, dst, sevenzip, unshield, *rest = argv
    keep = {'mcu', 'ppm'} | ({'ucp'} if '--ucp' in rest else set())
    pattern = next((r for r in rest if not r.startswith('--')), '')
    for name in sorted(os.listdir(src)):
        if not name.lower().endswith('.exe') or pattern.lower() not in name.lower():
            continue
        work = tempfile.mkdtemp(prefix='dct4-')
        target = os.path.join(dst, name[:-4])
        found = {'mcu': [], 'ppm': [], 'ucp': [], 'other': []}
        try:
            for fname, body in files_of(os.path.join(src, name), work, sevenzip, unshield):
                k = kind(fname, body)
                if not k:
                    continue
                found[k].append((len(body), fname))
                if k in keep:
                    os.makedirs(target, exist_ok=True)
                    with open(os.path.join(target, dpc.safe_name(fname)), 'wb') as f:
                        f.write(body)
            # Several small digit-ending files can exist (rh-9 cp_pa_05.350); the MCU is the largest.
            mcu = max(found['mcu'])[1] if found['mcu'] else '-'
            print(f"{name}\tmcu={mcu}\tppm={len(found['ppm'])}"
                  f"\tucp={len(found['ucp'])}\tother={len(found['other'])}", flush=True)
        except Exception as e:
            print(f'{name}\tFAIL\t{e}', flush=True)
        finally:
            shutil.rmtree(work, ignore_errors=True)


if __name__ == '__main__':
    main(sys.argv[1:])
