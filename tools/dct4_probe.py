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
  --flash-id M:D[:W2[:W3]]  flash ID words in hex (default 0089:8808); e.g. 2626: 0020:8804
  --uem REG=VALUE   UEM register value at power-on (repeatable; default 0x1F=0x2: power key held)
  --adc VALUE       UEM ADC result for every channel (default 0x200)
  --code-end ADDR   end of the MCU code (dct4_prepare.py prints it); flash above is the data device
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

FLASH, FLASH_SIZE = 0x0100_0000, 0x0200_0000  # 32 MB: TIKU phones (2600c-2) use up to 0x02FFFFFF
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
FLASH_DATA = 0x0168_0000  # default code/data boundary (3100); --code-end moves it to the end of the MCU
# CFI answers (word address -> value): 'QRY', P = 0x39 at word 0x15, then Intel 'PRI' at P and the word the
# firmware keeps as flash configuration at P + 0x3D. 0x701E matches hw_conf.c table entry 12 (0x01535AD0).
FLASH_CFI = {0x10: 0x51, 0x11: 0x52, 0x12: 0x59, 0x15: 0x39, 0x39: 0x50, 0x3A: 0x52, 0x3B: 0x49,
             0x39 + 0x3D: 0x701E}
FLASH_ID = (0x0089, 0x8808)  # Intel; hw_pmm.c (0x0129CEC8) accepts 89:8808/8809/8874/8876, EC:22F0.., 20:88BE..
ROM, ROM_SIZE = 0x0084_0000, 0x000C_0000  # secured ROM; its code is not in any firmware file
# Status bits the firmware waits for, always reported as set (addr -> bits). Found with this probe.
BUILTIN_SETS = {
    0x0600_8000: 0x0001,  # clock/PLL control: waits for bit 0 after each write (RAM code at 0x078E)
    0x0600_9000: 0x0001,  # second clock/PLL block, same routine (also the reset-code wait)
    0x0601_042A: 0x0003,  # serial (I2C?) status next to CBUS: bits 1 then 0 waited for (2600c-2 0x011E6976)
}
CTSI = 0x0601_0000   # reset/clock control block (hw_reset_generate writes +0; clock mode in +2 bits 3-6)
TIMER_STEP = 256     # counter ticks per read; bigger -> smaller calibrated delay scale
TIMER = 0x0601_0100  # timer block; +0x12 is a 16-bit down-counter (delay calibration at 0x0129C7B8)
# UEM registers at power-on (CBUS device 1). Reg 0x1F bit 1 is the power key line: it decides the
# power-on reason (2626 0x01220C3C via field 0x1F0002) and without it the firmware powers off (0x0109A26A).
UEM_START = {0x1F: 0x0002}
# UEM ADC: the firmware writes channel + start to reg 0x19 and reads the result in reg 0x1A. 0xFFFF read
# as "no battery" (battery check 0x0129D99C returns 2 -> power off). shortcut: one mid-scale value for
# every channel until the channels are decoded.
UEM_ADC_REG, UEM_ADC_VALUE = 0x1A, 0x0200
CBUS = 0x0601_0400  # CBUS controller (serial bus to UEM); layout from hw_cbus.c at 0x0129BD90 in 3100 v6.11  # same register read this many times from the same PC: stuck polling


def num(text):
    return int(text, 0)


def rule(text):
    addr, value = text.split('=')
    return num(addr), num(value)


class FlashChip:
    """Intel-style flash for the data part (file system, settings), seen through the plain and raw views.

    Commands: 0xFF/0xF0 read array; 0x90 ID (word 0 maker, 1 device); 0x98 CFI (FLASH_CFI); 0x70 status;
    0x50 clear status; 0x40/0x10 + data: program one word; 0xE8 + count + data + 0xD0: buffered
    program; 0x20 + 0xD0: erase a 64 KB block; 0x60 + 0x01/0xD0/0x2F: lock bits (accepted, ignored).
    Status reads give 0x80 (ready, no error). Programmed and erased data is kept and visible in both
    views (shortcut: assumes the data part is not scrambled; both views start erased there)."""

    BLOCK = 0x1_0000

    def __init__(self, plain, raw):
        self.data = (plain, raw)
        self.mode = 'array'
        self.state = None      # multi-write sequences: 'program', 'erase', 'lock', 'bcount', 'bdata', 'bconfirm'
        self.left = 0
        self.log = collections.Counter()

    @staticmethod
    def swap(value, size):
        # Unicorn's mmio callbacks pass values in host (little-endian) order on this big-endian guest.
        return int.from_bytes((value & ((1 << 8 * size) - 1)).to_bytes(size, 'little'), 'big')

    def program(self, offset, size, value):
        b = value.to_bytes(size, 'big')
        for d in self.data:  # flash can only clear bits
            d[offset:offset + size] = bytes(x & y for x, y in zip(d[offset:offset + size], b))
        self.log['words programmed'] += 1

    def reader(self, view):
        def read(uc, offset, size, user):
            if self.mode == 'id':
                word = (offset >> 1) & 0xFF
                v = FLASH_ID[word] if word < len(FLASH_ID) else 0
            elif self.mode == 'cfi':
                v = FLASH_CFI.get((offset >> 1) & 0xFF, 0)
            elif self.mode == 'status':
                v = 0x0080
            else:
                v = int.from_bytes(self.data[view][offset:offset + size], 'big')
            return self.swap(v, size)
        return read

    def writer(self, view):
        def write(uc, offset, size, value, user):
            value = self.swap(value, size)
            cmd = value & 0xFF
            st = self.state
            if st == 'program':
                self.program(offset, size, value)
                self.state, self.mode = None, 'status'
            elif st == 'bcount':
                self.left, self.state = (value & 0xFFFF) + 1, 'bdata'
            elif st == 'bdata':
                self.program(offset, size, value)
                self.left -= 1
                if self.left == 0:
                    self.state = 'bconfirm'
            elif st == 'bconfirm':
                self.state, self.mode = None, 'status'
            elif st == 'erase':
                if cmd == 0xD0:
                    start = offset & ~(self.BLOCK - 1)
                    for d in self.data:
                        d[start:start + self.BLOCK] = b'\xff' * self.BLOCK
                    self.log['blocks erased'] += 1
                self.state, self.mode = None, 'status'
            elif st == 'lock':
                self.state, self.mode = None, 'status'
            else:
                self.log[f'cmd {cmd:#04x}'] += 1
                if cmd in (0x40, 0x10):
                    self.state, self.mode = 'program', 'status'
                elif cmd == 0xE8:
                    self.state, self.mode = 'bcount', 'status'
                elif cmd == 0x20:
                    self.state, self.mode = 'erase', 'status'
                elif cmd == 0x60:
                    self.state, self.mode = 'lock', 'status'
                elif cmd == 0x90:
                    self.mode = 'id'
                elif cmd == 0x98:
                    self.mode = 'cfi'
                elif cmd == 0x70:
                    self.mode = 'status'
                elif cmd in (0xFF, 0xF0):
                    self.mode = 'array'
        return write

class Probe:
    def __init__(self, args):
        self.args = args
        self.regs = {}                 # register address -> last written value
        self.sets = {**BUILTIN_SETS, **dict(args.set)}  # address -> bits forced on in reads
        self.values = dict(args.value) # address -> fixed read value
        self.seen = collections.OrderedDict()  # (kind, addr) -> [count, first pc, first value]
        self.poll_key, self.poll_run = None, 0
        self.timer_reads = 0
        self.timer_count = 0  # multiples of TIMER_STEP, so it can equal a compare value of 0
        self.cbus_cmd = 0                    # last value written to CBUS + 0x22
        self.cbus_regs = collections.defaultdict(int)  # (device, register) -> value on the far side
        for reg, value in {**UEM_START, **dict(args.uem)}.items():
            self.cbus_regs[(1, reg)] = value
        self.cbus_log = []
        self.cbus_reads = collections.Counter()
        self.stop_reason = None
        self.steps = 0

        global FLASH_DATA, FLASH_ID
        if getattr(args, 'flash_id', None):
            FLASH_ID = tuple(int(x, 16) for x in args.flash_id.split(':'))
        if getattr(args, 'code_end', None):
            FLASH_DATA = (args.code_end + 0xFFFF) & ~0xFFFF  # data part starts after the MCU code
        uc = self.uc = Uc(UC_ARCH_ARM, UC_MODE_ARM | UC_MODE_BIG_ENDIAN)
        uc.ctl_set_cpu_model(UC_CPU_ARM_926)  # ARMv5 superset of the ARM7TDMI's ARMv4T
        # Big-endian ARMv4 code and data in Unicorn need SCTLR.B (bit 7) and the CPSR E bit; with B
        # alone, data loads come out byte-reversed (tested 2026-12-27). SCTLR.EE (bit 25) keeps E set
        # on exception entry.
        sctlr = uc.reg_read(UC_ARM_REG_CP_REG, (15, 0, 0, 1, 0, 0, 0))
        uc.reg_write(UC_ARM_REG_CP_REG, (15, 0, 0, 1, 0, 0, 0, sctlr | 0x80 | 1 << 25))
        for base, size, _ in REGIONS + [(b, n, 'extra RAM') for b, n in args.ram]:
            if base != FLASH:
                uc.mem_map(base, size)
        uc.mem_map(FLASH, FLASH_DATA - FLASH)            # code part: plain memory (fast)
        uc.mem_map(MMIO, MMIO_SIZE)
        for base, size in MMIO_EXTRA:
            uc.mem_map(base, size)
            uc.hook_add(UC_HOOK_MEM_READ, self.on_read, begin=base, end=base + size - 1)
            uc.hook_add(UC_HOOK_MEM_WRITE, self.on_write, begin=base, end=base + size - 1)
        uc.mem_map(TRACE, TRACE_SIZE)
        self.trace = collections.defaultdict(bytearray)  # channel -> bytes written
        plain = bytearray(b'\xff' * FLASH_SIZE)
        img = open(args.mcu, 'rb').read()[:FLASH_SIZE]
        plain[:len(img)] = img
        raw = bytearray(b'\xff' * FLASH_SIZE)
        if args.raw:
            img = open(args.raw, 'rb').read()[:FLASH_SIZE]
            raw[:len(img)] = img
        uc.mem_write(FLASH, bytes(plain[:FLASH_DATA - FLASH]))
        # Raw (not descrambled) view at +0x0800_0000 (PoC||GTFO 0x03); unknown bytes stay erased.
        uc.mem_map(FLASH + RAW_ALIAS, FLASH_DATA - FLASH)
        uc.mem_write(FLASH + RAW_ALIAS, bytes(raw[:FLASH_DATA - FLASH]))
        # Data part (file system, settings): no code runs there, so it is a callback device with
        # the flash command set, in both views.
        self.flash = FlashChip(plain[FLASH_DATA - FLASH:], raw[FLASH_DATA - FLASH:])
        for view in (0, 1):
            uc.mmio_map(FLASH_DATA + view * RAW_ALIAS, FLASH + FLASH_SIZE - FLASH_DATA,
                        self.flash.reader(view), None, self.flash.writer(view), None)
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
        self.poll_key = None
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
                if dev_reg == (1, UEM_ADC_REG):
                    v = self.args.adc if getattr(self.args, 'adc', None) is not None else UEM_ADC_VALUE
                self.regs[CBUS + 0x24], self.regs[CBUS + 0x26] = v >> 16, v & 0xFFFF
                self.cbus_log.append(('read', *dev_reg, v, self.pc()))
                self.cbus_reads[dev_reg] += 1
                if self.cbus_reads[dev_reg] == 1000:
                    # The read function (0x0129BE04) pushed {r3-r7, lr}: its caller is at sp + 20.
                    sp = uc.reg_read(UC_ARM_REG_SP)
                    caller = int.from_bytes(uc.mem_read(sp + 20, 4), 'big')
                    stack = ' '.join(f'{int.from_bytes(uc.mem_read(sp + 4 * i, 4), "big"):08x}' for i in range(20))
                    self.stop_reason = (f'CBUS dev{dev_reg[0]} reg{dev_reg[1]:#x} read 1000 times '
                                        f'(value {v:#x}); read called from {caller:#010x}; stack {stack}')
                    uc.emu_stop()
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
            # Ticks on every third read: firmware reads it twice and needs both reads to agree (2626, 0x010992CE).
            self.timer_reads += 1
            if self.timer_reads % 3 == 0:
                self.timer_count = (self.timer_count - TIMER_STEP) & 0xFFFF
            v = self.timer_count
        if addr == CBUS + 0x22:
            v |= 0x400  # bit 10: transfer finished (the firmware polls it before every transfer)
        v &= (1 << (8 * size)) - 1
        uc.mem_write(addr, v.to_bytes(size, 'big'))
        self.note('read', addr, size, v)
        key = (self.pc(), addr)
        # Only an unbroken run of the same read counts as polling (any other access resets it).
        self.poll_run = self.poll_run + 1 if key == self.poll_key else 1
        self.poll_key = key
        if self.poll_run == POLL_LIMIT:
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
            print(f'trace channel {channel:#x} ({len(data)} bytes): {text[:4000]!r}')
        if self.flash.log:
            print('flash:', ', '.join(f'{k} x{c}' for k, c in self.flash.log.items()), '| mode', self.flash.mode)
        if self.rom_calls:
            print('ROM calls:', ', '.join(f'{a:#x} x{c}' for a, c in self.rom_calls.items()))
        if self.cbus_log:
            fmt = lambda items: ', '.join(f'{k} dev{d} reg{r:#x}={v:#x}' for k, d, r, v, _ in items)
            print(f'CBUS transfers ({len(self.cbus_log)}), first: {fmt(self.cbus_log[:30])}')
            print(f'CBUS last: {fmt(self.cbus_log[-12:])} (last pc {self.cbus_log[-1][4]:#010x})')
            print('CBUS registers:', ', '.join(f'dev{d} reg{r:#x}={v:#x}' for (d, r), v in sorted(self.cbus_regs.items())))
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
    args = argparse.Namespace(mcu=f.name, raw=None, ram=[], strict_rom=False, brk=[], uem=[], start=FLASH + 0x100, max=1000, set=[], value=[], trace=False)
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
    ap.add_argument('--code-end', type=num)
    ap.add_argument('--flash-id')
    ap.add_argument('--uem', type=rule, action='append', default=[])
    ap.add_argument('--adc', type=num)
    ap.add_argument('--break', dest='brk', type=num, action='append', default=[])
    ap.add_argument('--strict-rom', action='store_true')
    ap.add_argument('--trace', action='store_true')
    Probe(ap.parse_args()).run()


if __name__ == '__main__':
    main()
