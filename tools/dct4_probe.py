#!/usr/bin/env python3
"""dct4-probe: runs a descrambled DCT4 MCU image on an ARM core and logs every hardware access.

Research tool (roadmap task N4). Uses Unicorn (GPL-2.0), so it is never shipped with the app.
Set up: `python -m venv .venv && .venv/Scripts/pip install unicorn`.

usage: .venv/Scripts/python tools/dct4_probe.py <mcu.plain> [options]
  --raw FILE        scrambled flat image (tools/dct4_flash.py) mapped at flash + 0x08000000
  --start ADDR      entry (default 0x01000100, the start of the ROM-checked megabyte)
  --max N           instruction budget (default 20,000,000)
  --set ADDR=MASK   hardware register: reads always have these bits set (repeatable)
  --value ADDR=V    hardware register: reads always return V (repeatable)
  --ram ADDR=SIZE   map extra RAM (repeatable)
  --break ADDR      stop when execution reaches ADDR (repeatable) and report the registers
  --dump FILE       at the stop, write internal RAM (0x0-0xFFFFF) to FILE
  --strict-rom      stop at a ROM function that has no stand-in (default: return 0 and go on)
  --trace           print every hardware access, not only the first of each

Hardware registers (default 0x06000000-0x060FFFFF) remember the last value written and return it
on read unless a --set/--value rule applies. The run stops at an unmapped access, an invalid
instruction, a tight loop polling one register, or the budget, and prints where and why.
"""
import argparse, collections, struct, sys

from unicorn import (Uc, UcError, UC_ARCH_ARM, UC_MODE_ARM, UC_MODE_BIG_ENDIAN, UC_HOOK_MEM_READ,
                     UC_HOOK_MEM_WRITE, UC_HOOK_MEM_UNMAPPED, UC_HOOK_CODE, UC_HOOK_INTR, UC_MEM_READ_UNMAPPED,
                     UC_MEM_WRITE_UNMAPPED, UC_MEM_FETCH_UNMAPPED)
from unicorn.arm_const import (UC_ARM_REG_CP_REG, UC_ARM_REG_SPSR, UC_ARM_REG_PC, UC_ARM_REG_LR, UC_ARM_REG_SP, UC_ARM_REG_CPSR,
                               UC_CPU_ARM_926, UC_ARM_REG_R0)

FLASH, FLASH_SIZE = 0x0100_0000, 0x0100_0000
RAW_ALIAS = 0x0800_0000
REGIONS = [  # base, size, name (PoC||GTFO 0x03 memory map; internal RAM from the 3100 reset code)
    (0x0000_0000, 0x0010_0000, 'internal RAM'),
    (0x0084_0000, 0x000C_0000, 'secured ROM (empty: not in firmware)'),
    (FLASH, FLASH_SIZE, 'flash'),
    (0x0300_0000, 0x0100_0000, 'external RAM'),
    (0x0500_0000, 0x0010_0000, 'API RAM'),
]
MMIO, MMIO_SIZE = 0x0600_0000, 0x0100_0000
# Further register windows found with this probe: (base, size).
MMIO_EXTRA = [(0x0510_0000, 0x0010_0000)]  # read-modify-write of 0x05100002 bit 0 (DSP interface?)
# Debug trace port: firmware printf writes bytes to 0x0400_0000 + channel << 16 (found 2026-12-27).
TRACE, TRACE_SIZE = 0x0400_0000, 0x0100_0000
POLL_LIMIT = 200_000
ROM, ROM_SIZE = 0x0084_0000, 0x000C_0000  # secured ROM; its code is not in any firmware file
# Status bits the firmware waits for, always reported as set (addr -> bits). Found with this probe.
BUILTIN_SETS = {
    0x0600_8000: 0x0001,  # clock/PLL control: waits for bit 0 after each write (RAM code at 0x078E)
    0x0600_9000: 0x0001,  # second clock/PLL block, same routine (also the reset-code wait)
}
CTSI = 0x0601_0000   # reset/clock control block (hw_reset_generate writes +0; clock mode in +2 bits 3-6)
TIMER_STEP = 256     # counter ticks per read; bigger -> smaller calibrated delay scale
TIMER = 0x0601_0100  # timer block; +0x12 is a 16-bit down-counter (delay calibration at 0x0129C7B8)
CBUS = 0x0601_0400  # CBUS controller (serial bus to UEM); layout from hw_cbus.c at 0x0129BD90 in 3100 v6.11  # same register read this many times from the same PC: stuck polling


def num(text):
    return int(text, 0)


def rule(text):
    addr, value = text.split('=')
    return num(addr), num(value)


class Probe:
    def __init__(self, args):
        self.args = args
        self.regs = {}                 # register address -> last written value
        self.sets = {**BUILTIN_SETS, **dict(args.set)}  # address -> bits forced on in reads
        self.values = dict(args.value) # address -> fixed read value
        self.seen = collections.OrderedDict()  # (kind, addr) -> [count, first pc, first value]
        self.polls = collections.Counter()
        self.timer_count = 0  # multiples of TIMER_STEP, so it can equal a compare value of 0
        self.cbus_cmd = 0                    # last value written to CBUS + 0x22
        self.cbus_regs = collections.defaultdict(int)  # (device, register) -> value on the far side
        self.cbus_log = []
        self.stop_reason = None
        self.steps = 0

        uc = self.uc = Uc(UC_ARCH_ARM, UC_MODE_ARM | UC_MODE_BIG_ENDIAN)
        uc.ctl_set_cpu_model(UC_CPU_ARM_926)  # ARMv5 superset of the ARM7TDMI's ARMv4T
        # Big-endian ARMv4 code and data in Unicorn need SCTLR.B (bit 7) and the CPSR E bit; with B
        # alone, data loads come out byte-reversed (tested 2026-12-27). SCTLR.EE (bit 25) keeps E set
        # on exception entry.
        sctlr = uc.reg_read(UC_ARM_REG_CP_REG, (15, 0, 0, 1, 0, 0, 0))
        uc.reg_write(UC_ARM_REG_CP_REG, (15, 0, 0, 1, 0, 0, 0, sctlr | 0x80 | 1 << 25))
        for base, size, _ in REGIONS + [(b, n, 'extra RAM') for b, n in args.ram]:
            uc.mem_map(base, size)
        uc.mem_map(MMIO, MMIO_SIZE)
        for base, size in MMIO_EXTRA:
            uc.mem_map(base, size)
            uc.hook_add(UC_HOOK_MEM_READ, self.on_read, begin=base, end=base + size - 1)
            uc.hook_add(UC_HOOK_MEM_WRITE, self.on_write, begin=base, end=base + size - 1)
        uc.mem_map(TRACE, TRACE_SIZE)
        self.trace = collections.defaultdict(bytearray)  # channel -> bytes written
        flash = open(args.mcu, 'rb').read()[:FLASH_SIZE]
        uc.mem_write(FLASH, b'\xff' * FLASH_SIZE)
        uc.mem_write(FLASH, flash)
        # Raw (not descrambled) view of flash at +0x0800_0000 (PoC||GTFO 0x03). Unknown bytes stay erased.
        uc.mem_map(FLASH + RAW_ALIAS, FLASH_SIZE)
        uc.mem_write(FLASH + RAW_ALIAS, b'\xff' * FLASH_SIZE)
        if args.raw:
            uc.mem_write(FLASH + RAW_ALIAS, open(args.raw, 'rb').read()[:FLASH_SIZE])
        uc.hook_add(UC_HOOK_MEM_READ, self.on_read, begin=MMIO, end=MMIO + MMIO_SIZE - 1)
        uc.hook_add(UC_HOOK_MEM_WRITE, self.on_write, begin=MMIO, end=MMIO + MMIO_SIZE - 1)
        uc.hook_add(UC_HOOK_MEM_WRITE, self.on_trace, begin=TRACE, end=TRACE + TRACE_SIZE - 1)
        uc.hook_add(UC_HOOK_MEM_UNMAPPED, self.on_unmapped)
        uc.hook_add(UC_HOOK_INTR, self.on_interrupt)
        uc.hook_add(UC_HOOK_CODE, self.on_rom, begin=ROM, end=ROM + ROM_SIZE - 1)
        for bp in args.brk:
            uc.hook_add(UC_HOOK_CODE, self.on_break, begin=bp & ~1, end=bp & ~1)
        self.rom_calls = collections.Counter()
        self.swis = collections.Counter()

    def pc(self):
        return self.uc.reg_read(UC_ARM_REG_PC)

    def note(self, kind, addr, size, value):
        key = (kind, addr)
        entry = self.seen.get(key)
        if entry is None:
            self.seen[key] = [1, self.pc(), value, size]
            first = True
        else:
            entry[0] += 1
            first = False
        if first or self.args.trace:
            print(f'  {kind:5} {addr:#010x} size {size} value {value:#x} pc {self.pc():#010x}')

    def on_write(self, uc, access, addr, size, value, user):
        if addr == CTSI + 2 and not value & 0x78:
            # shortcut: bits 3-6 hold the clock mode (setter 0x0129C6A2 writes them read-modify-write);
            # a plain control write such as 0x2 (0x0129D98E) must not clear them. Real semantics unknown.
            value |= self.regs.get(addr, 0) & 0x78
        self.regs[addr] = value
        self.note('write', addr, size, value)
        if addr == CBUS + 0x22:
            self.cbus_cmd = value
            if value & 0x100:  # read: the answer appears in +0x24 (high) and +0x26 (low)
                dev_reg = ((value >> 5) & 7, value & 0x1F)
                v = self.cbus_regs[dev_reg]
                self.regs[CBUS + 0x24], self.regs[CBUS + 0x26] = v >> 16, v & 0xFFFF
                self.cbus_log.append(('read', *dev_reg, v, self.pc()))
        elif addr == CBUS + 0x26 and self.cbus_cmd & 0x200:  # write completes with the low data word
            dev_reg = ((self.cbus_cmd >> 5) & 7, self.cbus_cmd & 0x1F)
            v = self.regs.get(CBUS + 0x24, 0) << 16 | value
            self.cbus_regs[dev_reg] = v
            self.cbus_log.append(('write', *dev_reg, v, self.pc()))

    def on_trace(self, uc, access, addr, size, value, user):
        self.trace[(addr - TRACE) >> 16] += (value & ((1 << 8 * size) - 1)).to_bytes(size, 'big')

    def on_read(self, uc, access, addr, size, value, user):
        v = self.values.get(addr, self.regs.get(addr, 0) | self.sets.get(addr, 0))
        if addr == TIMER + 0x12:
            # shortcut: ticks once per read, not with elapsed time; replace with a cycle-based timer in N6
            self.timer_count = (self.timer_count - TIMER_STEP) & 0xFFFF
            v = self.timer_count
        if addr == CBUS + 0x22:
            v |= 0x400  # bit 10: transfer finished (the firmware polls it before every transfer)
        v &= (1 << (8 * size)) - 1
        uc.mem_write(addr, v.to_bytes(size, 'big'))
        self.note('read', addr, size, v)
        key = (self.pc(), addr)
        self.polls[key] += 1
        if self.polls[key] == POLL_LIMIT:
            self.stop_reason = f'polling {addr:#010x} at pc {self.pc():#010x} (last value {v:#x})'
            uc.emu_stop()

    def on_interrupt(self, uc, intno, user):
        cpsr = uc.reg_read(UC_ARM_REG_CPSR)
        pc = self.pc()  # Unicorn reports the address after the SWI
        thumb = bool(cpsr & 0x20)
        if intno != 2:
            self.stop_reason = f'CPU exception {intno} at pc {pc:#010x}'
            uc.emu_stop()
            return
        if thumb:
            number = int.from_bytes(uc.mem_read(pc - 2, 2), 'big') & 0xFF
        else:
            number = int.from_bytes(uc.mem_read(pc - 4, 4), 'big') & 0xFFFFFF
        self.swis[(number, thumb)] += 1
        if (thumb and number == 0xAB) or (not thumb and number == 0x123456):
            # ARM semihosting (debugger I/O). No debugger is attached: the call fails.
            uc.reg_write(UC_ARM_REG_R0, 0xFFFFFFFF)
            return
        # Real exception entry: SVC mode, ARM state, IRQs off, LR = return address, jump to vector 0x08.
        uc.reg_write(UC_ARM_REG_SPSR, cpsr)
        uc.reg_write(UC_ARM_REG_CPSR, (cpsr & ~0x3F) | 0x93 | 0x200)
        uc.reg_write(UC_ARM_REG_LR, pc)
        uc.reg_write(UC_ARM_REG_PC, 0x08)

    def on_break(self, uc, addr, size, user):
        sp = uc.reg_read(UC_ARM_REG_SP)
        stack = ' '.join(f'{int.from_bytes(uc.mem_read(sp + 4 * i, 4), "big"):08x}' for i in range(12))
        self.stop_reason = f'breakpoint {addr:#010x}; stack: {stack}'
        uc.emu_stop()

    def on_rom(self, uc, addr, size, user):
        r = [uc.reg_read(UC_ARM_REG_R0 + i) for i in range(4)]
        lr = uc.reg_read(UC_ARM_REG_LR)
        self.rom_calls[addr] += 1
        if self.rom_calls[addr] <= 3:
            print(f'  ROM call {addr:#010x} r0 {r[0]:#x} r1 {r[1]:#x} r2 {r[2]:#x} r3 {r[3]:#x} from {lr:#010x}')
        if addr == ROM:
            # shortcut: guessed from the only caller seen (0x01353B8E: dst, src, 0x28): a copy. Confirm in N5.
            uc.mem_write(r[0], bytes(uc.mem_read(r[1], r[2])))
        elif addr == ROM + 0x0E:
            # In-place block decryption (data, length multiple of 8, buffer, mode 0x20): the "Claudia"
            # SAFER K-64 with the chip's own key (g3gg0, DCT4 #1). The key is unknown, so leave the data;
            # the caller (0x01353B28) then treats the security block as invalid and carries on.
            pass
        elif self.args.strict_rom:
            self.stop_reason = f'ROM call to {addr:#010x} (no stand-in) from {lr:#010x}'
            uc.emu_stop()
            return
        else:
            # shortcut: unknown ROM function returns 0 and does nothing; every call is listed in the report.
            # Seen: 0x840016(r0-r3 = header region bases 0x01550000, 0x02000000, 0x02600000, 0x02800000).
            uc.reg_write(UC_ARM_REG_R0, 0)
        uc.reg_write(UC_ARM_REG_PC, lr)  # return like `bx lr`; Unicorn takes bit 0 as the Thumb flag

    def on_unmapped(self, uc, access, addr, size, value, user):
        kind = {UC_MEM_READ_UNMAPPED: 'read', UC_MEM_WRITE_UNMAPPED: 'write',
                UC_MEM_FETCH_UNMAPPED: 'fetch'}.get(access, str(access))
        self.stop_reason = f'unmapped {kind} at {addr:#010x} (size {size}, value {value:#x}) pc {self.pc():#010x}'
        return False

    def run(self):
        uc, start = self.uc, self.args.start
        uc.reg_write(UC_ARM_REG_CPSR, 0x2D3)  # supervisor, IRQ/FIQ off, ARM state, E (big-endian data)
        chunk = 1_000_000
        while self.steps < self.args.max and not self.stop_reason:
            try:
                uc.emu_start(start, -1 & 0xffffffff, count=chunk)
            except UcError as e:
                if not self.stop_reason:
                    self.stop_reason = f'{e} at pc {self.pc():#010x}'
                break
            self.steps += chunk
            start = self.pc() | (1 if uc.reg_read(UC_ARM_REG_CPSR) & 0x20 else 0)
        self.report()

    def report(self):
        uc = self.uc
        if getattr(self.args, 'dump', None):
            open(self.args.dump, 'wb').write(uc.mem_read(0, 0x100000))
        print(f'\nstopped: {self.stop_reason or "budget reached"} after about {self.steps:,} instructions')
        print(f'pc {self.pc():#010x} lr {uc.reg_read(UC_ARM_REG_LR):#010x} sp {uc.reg_read(UC_ARM_REG_SP):#010x}'
              f' cpsr {uc.reg_read(UC_ARM_REG_CPSR):#x}')
        print(' '.join(f'r{i} {uc.reg_read(UC_ARM_REG_R0 + i):#x}' for i in range(13)))
        for channel, data in sorted(self.trace.items()):
            text = data.decode('latin-1')
            print(f'trace channel {channel:#x} ({len(data)} bytes): {text[:600]!r}')
        if self.rom_calls:
            print('ROM calls:', ', '.join(f'{a:#x} x{c}' for a, c in self.rom_calls.items()))
        if self.cbus_log:
            print(f'CBUS transfers ({len(self.cbus_log)}): ' + ', '.join(
                f'{k} dev{d} reg{r:#x}={v:#x}' for k, d, r, v, _ in self.cbus_log[:60]))
        if self.swis:
            print('SWIs:', ', '.join(f"{n:#x}{' (Thumb)' if t else ''} x{c}" for (n, t), c in self.swis.items()))
        print(f'\n{len(self.seen)} distinct hardware accesses (first pc, count):')
        for (kind, addr), (count, pc, value, size) in self.seen.items():
            print(f'  {kind:5} {addr:#010x} x{count:<8} first pc {pc:#010x} value {value:#x}')


def self_test():
    """Runs a tiny big-endian ARM program: write 0x111 to a register, poll bit 0 (forced on), stop."""
    import os, tempfile
    code = struct.pack('>6I',
                       0xE3A00406,  # mov r0, #0x06000000
                       0xE3A01F44,  # mov r1, #0x110
                       0xE2811001,  # add r1, r1, #1      -> 0x111
                       0xE5801000,  # str r1, [r0]
                       0xE5902000,  # ldr r2, [r0]
                       0xEAFFFFFE)  # b .  (stay here)
    with tempfile.NamedTemporaryFile(delete=False) as f:
        f.write(b'\xff' * 0x100 + code)
    args = argparse.Namespace(mcu=f.name, raw=None, ram=[], strict_rom=False, brk=[], start=FLASH + 0x100, max=1000, set=[], value=[], trace=False)
    p = Probe(args)
    p.run()
    os.unlink(f.name)
    assert p.regs.get(MMIO) == 0x111, p.regs
    assert ('read', MMIO) in p.seen
    # Data must read big-endian too: ldr of a literal word.
    uc = p.uc
    uc.mem_write(0x1000, bytes.fromhex('01020304'))
    uc.mem_write(FLASH + 0x200, struct.pack('>2I', 0xE3A00A01, 0xE5901000))  # mov r0,#0x1000; ldr r1,[r0]
    uc.reg_write(UC_ARM_REG_CPSR, 0x2D3)
    uc.emu_start(FLASH + 0x200, FLASH + 0x208)
    from unicorn.arm_const import UC_ARM_REG_R1
    assert uc.reg_read(UC_ARM_REG_R1) == 0x01020304, hex(uc.reg_read(UC_ARM_REG_R1))
    print('self-test ok')


def main():
    if sys.argv[1:] == ['--self-test']:
        return self_test()
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument('mcu')
    ap.add_argument('--raw')
    ap.add_argument('--start', type=num, default=FLASH + 0x100)
    ap.add_argument('--max', type=num, default=20_000_000)
    ap.add_argument('--set', type=rule, action='append', default=[])
    ap.add_argument('--value', type=rule, action='append', default=[])
    ap.add_argument('--ram', type=rule, action='append', default=[])
    ap.add_argument('--dump')
    ap.add_argument('--break', dest='brk', type=num, action='append', default=[])
    ap.add_argument('--strict-rom', action='store_true')
    ap.add_argument('--trace', action='store_true')
    Probe(ap.parse_args()).run()


if __name__ == '__main__':
    main()
