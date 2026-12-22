"""Lower the scalar port, screen and frame subset of Rattle 3237c149 .rtm files to LLVM."""
import re
import struct
import sys
from pathlib import Path


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def checksum(data):
    # compiler/encoding/src/checksum.rt includes a final padded block even
    # when the payload length is a multiple of 32.
    mask = (1 << 64) - 1
    factor = 0x8f3ad52c69e41b7d

    def mix(state, word):
        x = state ^ ((word * 0xd6b14c937e25a8f7) & mask)
        return (((x << 29) | (x >> 35)) * factor) & mask

    lanes = [factor] * 4
    for words in struct.iter_unpack('<4Q', data + bytes(32 - len(data) % 32)):
        lanes = list(map(mix, lanes, words))
    result = len(data)
    for lane in lanes:
        result = mix(result, lane)
    return result.to_bytes(8, 'little')


def checked(data):
    require(len(data) >= 8 and checksum(data[:-8]) == data[-8:], 'bad MIR checksum')
    return data[:-8]


class Reader:
    def __init__(self, data):
        self.data = data
        self.pos = 0

    def take(self, n):
        start = self.pos
        self.pos += n
        require(self.pos <= len(self.data), 'truncated MIR')
        return self.data[start:self.pos]

    def num(self, size=1):
        return int.from_bytes(self.take(size), 'little')

    def done(self):
        require(self.pos == len(self.data), 'trailing MIR bytes')

    def items(self):
        # Packed lists have a count plus one and a byte length, except [].
        count = self.num()
        if count == 0:
            return
        require(1 < count < 255, 'unsupported list length')
        sub = Reader(self.take(self.num(4)))
        for _ in range(count - 1):
            yield sub
        sub.done()

    def ty(self, local=False):
        tag = self.num()
        # The compiler reserves unused Unit, usize, raw and non-null slots.
        # Do not allow those types in signatures, operands or assignments.
        if local and tag in (0, 2, 4, 5):
            return None
        if tag == 1:
            return 'i1'
        require(tag == 6, f'unsupported MIR type {tag}')
        width = self.num()
        require(width in (1, 2, 3), 'expected u16, u32 or u64')
        return {1: 'i16', 2: 'i32', 3: 'i64'}[width]


# Only emit known C entry points with exact signatures.
PIXELS = b'hub_frame::frame_pixels'
FITS = b'hub_frame::frame_fits'
SIGNATURES = {
    PIXELS: ('hub_frame_pixels', ['i32', 'i32'], 'i64'),
    FITS: ('hub_frame_fits', ['i32', 'i32', 'i64', 'i64'], 'i1'),
    b'hub_port::valid_port': ('hub_valid_port', ['i16'], 'i1'),
    b'hub_screen::is_tablet': ('hub_is_tablet', ['i32', 'i32'], 'i1'),
    b'hub_screen::display_density': ('hub_display_density', ['i32', 'i32'], 'i32'),
}


def unpack(data):
    header, sep, rest = data.partition(b'\n')
    require(sep and re.fullmatch(rb'rattle [0-9a-f]{16} mir', header), 'invalid MIR header')
    file = Reader(rest)
    require(checked(file.take(file.num(8))) == bytes(2), 'unexpected versions')
    require(checked(file.take(12)) == struct.pack('<I', 128), 'unexpected type depth')
    unit = Reader(checked(rest[file.pos:]))
    count = unit.num()
    require(count in (1, 2), 'unexpected function count')
    functions = {}
    ids = {}
    for _ in range(count):
        item = unit.num(8)
        require(item not in ids, "duplicate MIR item ID")
        name = unit.take(unit.num())
        if name == b'valid_port':
            name = b'hub_port::valid_port'
        require(name in SIGNATURES and name not in functions, f'unexpected name {name!r}')
        ids[item] = name
        functions[name] = Reader(unit.take(unit.num(4)))
    require(set(functions) in ({b'hub_port::valid_port'}, {PIXELS, FITS},
                               {b'hub_screen::display_density', b'hub_screen::is_tablet'}),
            'mixed or incomplete modules')
    require(unit.take(2) == bytes(2), 'unexpected declarations or foreign functions')
    unit.done()
    return functions, ids


# Tags follow the order in compiler/mir/src/operator.rt.
OPS = {10: 'and', 11: 'or', 12: 'xor', 21: 'icmp eq', 22: 'icmp ne',
       23: 'icmp ult', 24: 'icmp ule', 25: 'icmp ugt', 26: 'icmp uge'}


class Lower:
    def __init__(self, fn, params, result, name, ids):
        self.name = name
        self.ids = ids
        require(fn.take(2) == bytes(2), 'generic functions unsupported')
        require([r.ty() for r in fn.items()] == params and fn.ty() == result,
                'MIR signature does not match the C entry point')
        self.return_type = result
        self.types = params + [r.ty(local=True) for r in fn.items()]
        require(fn.num() == 0, 'expected Start entry')
        self.lines = ['entry:']
        self.label = 'entry'
        self.counter = 0
        self.blocks = []
        self.result = None
        self.body(fn, {i: argument(i) for i in range(len(params))}, 0)
        fn.done()
        require(self.result is not None, 'missing return')

    def emit(self, expression):
        value = f'%v{len(self.lines)}'
        self.lines.append(f'  {value} = {expression}')
        return value

    def operand(self, r, env, ty):
        tag = r.num()
        if tag == 0:
            local = r.num()
            require(local in env and self.types[local] == ty, f'invalid local {local} for {ty}')
            return env[local]
        require(tag == 1 and r.ty() == ty, 'expected typed scalar constant')
        bits = r.num(8)
        require(bits < (1 << int(ty[1:])), 'constant overflow')
        return str(bits)

    def assign(self, r, env):
        dest = r.num()
        require(dest < len(self.types), f'unknown destination {dest}')
        ty = self.types[dest]
        require(ty is not None, 'non-scalar assignment')
        kind = r.num()
        if kind == 0:
            env[dest] = self.operand(r, env, ty)
            return
        if kind == 4:  # Cast
            source, target = r.ty(), r.ty()
            require((source, target, ty) == ('i32', 'i64', 'i64'), 'unsupported cast')
            value = self.operand(r, env, source)
            env[dest] = self.emit(f'zext i32 {value} to i64')
            return
        require(kind == 2, f'unsupported rvalue {kind}')
        op = r.num()
        if op == 2:  # BinaryOp::Mul(Mode)
            mode = r.num()
            require(self.name in (PIXELS, FITS) and mode in (0, 1) and r.ty() == ty == 'i64', 'unsupported multiplication')
            a = self.operand(r, env, ty)
            b = self.operand(r, env, ty)
            if mode == 1:
                env[dest] = self.emit(f'mul i64 {a}, {b}')
            else:
                pair = self.emit(f'call {{ i64, i1 }} @llvm.umul.with.overflow.i64(i64 {a}, i64 {b})')
                overflow = self.emit(f'extractvalue {{ i64, i1 }} {pair}, 1')
                trap, ok = self.target()[0], self.target()[0]
                self.lines.extend([f'  br i1 {overflow}, label %{trap}, label %{ok}',
                                   trap + ':', '  call void @llvm.trap()', '  unreachable', ok + ':'])
                self.label = ok
                env[dest] = self.emit(f'extractvalue {{ i64, i1 }} {pair}, 0')
            return
        require(op in OPS, f'unsupported binary operation {op}')
        source = r.ty()
        require(ty == ('i1' if op >= 21 else source), 'wrong result type')
        a = self.operand(r, env, source)
        b = self.operand(r, env, source)
        env[dest] = self.emit(f'{OPS[op]} {source} {a}, {b}')

    def target(self):
        self.counter += 1
        return f'bb{self.counter}', []

    def jump(self, target, env):
        label, incoming = target
        incoming.append((self.label, env.copy()))
        self.lines.append(f'  br label %{label}')
        self.label = None

    def join(self, target, env):
        label, incoming = target
        if not incoming:
            return
        self.label = label
        self.lines.append(label + ':')
        # A local must have a value on every incoming path.
        env.clear()
        for i in sorted(set.intersection(*(set(e) for _, e in incoming))):
            first = incoming[0][1][i]
            if all(e[i] == first for _, e in incoming):
                env[i] = first
            else:
                args = ', '.join(f'[ {e[i]}, %{src} ]' for src, e in incoming)
                env[i] = self.emit(f'phi {self.types[i]} {args}')

    def body(self, reader, env, depth):
        require(depth <= 32, 'nested too deeply')
        for r in reader.items():
            require(self.result is None and self.label is not None, 'statement after terminator')
            tag = r.num()
            if tag == 0:
                self.assign(r, env)
            elif tag == 4:  # Call, direct and non-generic
                dest = r.num()
                require(dest < len(self.types) and self.types[dest] == 'i64', 'bad call result')
                require(r.num() == 0, 'indirect call unsupported')
                callee = self.ids.get(r.num(8))
                require(self.name == FITS and callee == PIXELS and r.num() == 0,
                        'unsupported call target or type arguments')
                args = [self.operand(arg, env, 'i32') for arg in r.items()]
                require(len(args) == 2, 'bad call arity')
                env[dest] = self.emit(f'call i64 @hub_frame_pixels(i32 {args[0]}, i32 {args[1]})')
            elif tag == 8:  # Cond
                test = self.operand(r, env, 'i1')
                yes, no, end = self.target(), self.target(), self.target()
                self.lines.append(f'  br i1 {test}, label %{yes[0]}, label %{no[0]}')
                for label in (yes[0], no[0]):
                    self.label = label
                    self.lines.append(label + ':')
                    arm = env.copy()
                    self.body(r, arm, depth + 1)
                    if self.label is not None:
                        self.jump(end, arm)
                self.join(end, env)
            elif tag == 10:  # Block
                end = self.target()
                self.blocks.append(end)
                self.body(r, env, depth + 1)
                self.blocks.pop()
                if self.label is not None:
                    self.jump(end, env)
                self.join(end, env)
            elif tag == 12:  # Exit counts enclosing blocks, excluding Cond.
                level = r.num()
                require(level < len(self.blocks), 'invalid exit depth')
                self.jump(self.blocks[-1 - level], env)
            elif tag == 13 and depth == 0:
                self.result = self.operand(r, env, self.return_type)
            else:
                raise ValueError(f'unsupported statement {tag} at depth {depth}')


def argument(i):
    return '%arg' if i == 0 else f'%arg{i}'


def lower(data):
    lines = ['target triple = "arm64-apple-macosx15.0.0"']
    functions, ids = unpack(data)
    if PIXELS in functions:
        lines.extend(['declare { i64, i1 } @llvm.umul.with.overflow.i64(i64, i64)',
                      'declare void @llvm.trap()'])
    for name, fn in functions.items():
        symbol, params, result = SIGNATURES[name]
        code = Lower(fn, params, result, name, ids)
        ret = 'zeroext i1' if result == 'i1' else result
        args = ', '.join(f"{ty}{' zeroext' if ty == 'i16' else ''} {argument(i)}"
                         for i, ty in enumerate(params))
        lines.extend([f'define {ret} @{symbol}({args}) {{', *code.lines,
                      f'  ret {result} {code.result}', '}'])
    return '\n'.join(lines) + '\n'


if __name__ == '__main__':
    print(lower(Path(sys.argv[1]).read_bytes()), end='')
