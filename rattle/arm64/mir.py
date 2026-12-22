"""Lower the scalar valid_port subset of Rattle 3237c149 .rtm files to LLVM."""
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
        if local and width == 2:  # Unused u32 slot
            return None
        require(width == 1, 'expected u16')
        return 'i16'


def unpack(data):
    header, sep, rest = data.partition(b'\n')
    require(sep and re.fullmatch(rb'rattle [0-9a-f]{16} mir', header), 'invalid MIR header')
    file = Reader(rest)
    require(checked(file.take(file.num(8))) == bytes(2), 'unexpected versions')
    require(checked(file.take(12)) == struct.pack('<I', 128), 'unexpected type depth')
    unit = Reader(checked(rest[file.pos:]))
    require(unit.num() == 1, 'expected one function')
    unit.take(8)  # ItemId
    name = unit.take(unit.num())
    require(name in (b'valid_port', b'hub_port::valid_port'), f'unexpected name {name!r}')
    fn = Reader(unit.take(unit.num(4)))
    require(unit.take(2) == bytes(2), 'unexpected declarations or foreign functions')
    unit.done()
    return fn


# Tags follow the order in compiler/mir/src/operator.rt.
OPS = {10: 'and', 11: 'or', 12: 'xor', 21: 'icmp eq', 22: 'icmp ne',
       23: 'icmp ult', 24: 'icmp ule', 25: 'icmp ugt', 26: 'icmp uge'}


class Lower:
    def __init__(self, fn):
        require(fn.take(2) == bytes(2), 'generic functions unsupported')
        params = [r.ty() for r in fn.items()]
        require(params == ['i16'] and fn.ty() == 'i1', 'expected (u16) -> bool')
        self.types = params + [r.ty(local=True) for r in fn.items()]
        require(fn.num() == 0, 'expected Start entry')
        self.lines = ['entry:']
        self.label = 'entry'
        self.counter = 0
        self.blocks = []
        self.result = None
        self.body(fn, {0: '%arg'}, 0)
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
        require(bits < (2 if ty == 'i1' else 65536), 'constant overflow')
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
        require(kind == 2, f'unsupported rvalue {kind}')
        op = r.num()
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
                self.result = self.operand(r, env, 'i1')
            else:
                raise ValueError(f'unsupported statement {tag} at depth {depth}')


def lower(data):
    code = Lower(unpack(data))
    return '\n'.join(['target triple = "arm64-apple-macosx15.0.0"',
                      'define zeroext i1 @hub_valid_port(i16 zeroext %arg) {',
                      *code.lines, f'  ret i1 {code.result}', '}', ''])


if __name__ == '__main__':
    print(lower(Path(sys.argv[1]).read_bytes()), end='')
