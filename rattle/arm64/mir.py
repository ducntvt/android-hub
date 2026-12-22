"""Lower the scalar Android Hub subset of Rattle 3237c149 .rtm files to LLVM."""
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
        self.terms = []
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
        sub.terms = self.terms
        for _ in range(count - 1):
            yield sub
        sub.done()

    def ty(self, local=False):
        tag = self.num()
        # The compiler reserves unused Unit, usize, raw and non-null slots.
        # Do not allow those types in signatures, operands or assignments.
        if tag == 9:
            i = self.num()
            require(i < len(self.terms) and isinstance(self.terms[i], str), 'invalid term')
            return self.terms[i]
        if tag == 2:
            return 'i64'
        if tag == 5 and local:
            return 'ptr'
        if local and tag in (0, 4):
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
DEVICE = b'hub_device::device_state'
PANEL = b'hub_device::Panel'
STATE = b'hub_device::State'
PAIR = '{ i32, i32 }'
ARRAY = '[2 x i32]'
ENUM = 'i8'
SIGNATURES = {
    DEVICE: ('hub_device_state', ['i1', 'i1', 'i32', 'i32'], 'i32'),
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
    require(count in (1, 2, 3), 'unexpected function count')
    functions = {}
    ids = {}
    for _ in range(count):
        item = unit.num(8)
        require(item not in ids, "duplicate MIR item ID")
        name = unit.take(unit.num())
        if name == b'valid_port':
            name = b'hub_port::valid_port'
        if name in (PANEL + b'::impl-Drop::drop', STATE + b'::impl-Drop::drop'):
            # These private drop bodies are never callable from the scalar entry.
            require(name not in ids.values(), 'duplicate drop')
            ids[item] = name
            unit.take(unit.num(4))
            continue
        require(name in SIGNATURES and name not in functions, f'unexpected name {name!r}')
        ids[item] = name
        functions[name] = Reader(unit.take(unit.num(4)))
    require(set(functions) in ({DEVICE}, {b'hub_port::valid_port'}, {PIXELS, FITS},
                               {b'hub_screen::display_density', b'hub_screen::is_tablet'}),
            'mixed or incomplete modules')
    if DEVICE in functions:
        require(count == 3 and unit.num() == 4, 'unexpected device declarations')
        declarations = set()
        for _ in range(4):
            key, name = unit.num(8), unit.take(unit.num())
            require(key not in ids and name not in declarations, 'duplicate declaration')
            ids[key] = name
            declarations.add(name)
            decl = Reader(unit.take(unit.num(4)))
            if name in (PANEL + b'::impl-Drop', STATE + b'::impl-Drop'):
                require(decl.num() == 1, 'expected Drop impl')
                continue
            require(name in (PANEL, STATE) and decl.take(3) == bytes(3), 'bad device type')
            variants = [[field.ty() for field in variant.items()] for variant in decl.items()]
            expected = [['i32', 'i32']] if name == PANEL else [[], [], []]
            require(variants == expected, 'unsupported layout')
            require(decl.take(13) == bytes(3) + struct.pack('<Q', 1) + bytes(2), 'non-default layout')
            decl.done()
    else:
        require(count == len(functions) and unit.num() == 0, 'unexpected declarations')
    require(unit.num() == 0, 'unexpected foreign functions')
    unit.done()
    return functions, ids


# Tags follow the order in compiler/mir/src/operator.rt.
OPS = {10: 'and', 11: 'or', 12: 'xor', 21: 'icmp eq', 22: 'icmp ne',
       23: 'icmp ult', 24: 'icmp ule', 25: 'icmp ugt', 26: 'icmp uge'}


class Lower:
    def __init__(self, fn, params, result, name, ids):
        self.name = name
        self.ids = ids
        require(fn.num() == 0, 'generic functions unsupported')
        for term in fn.items():
            require(name == DEVICE, 'unexpected type terms')
            tag = term.num()
            if tag == 4:
                target = ids.get(term.num(8))
                require(target in (PANEL, STATE) and term.num() == 0, 'unsupported named type')
                fn.terms.append(PAIR if target == PANEL else ENUM)
            elif tag == 0:
                fn.terms.append(term.ty())
            elif tag == 5:
                fn.terms.append(term.num(8))
            elif tag == 6:
                a, b = term.num(), term.num()
                require(max(a, b) < len(fn.terms) and fn.terms[a] == 'i32' and fn.terms[b] == 2,
                        'unsupported array')
                fn.terms.append(ARRAY)
            else:
                raise ValueError(f'unknown type term {tag}')
        self.storage = {}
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
        require(ty in ('i1', 'i16', 'i32', 'i64') and tag == 1 and r.ty() == ty, 'expected typed scalar constant')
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
        if kind == 10:  # Construct
            require(r.ty() == ty, 'aggregate type mismatch')
            variant = r.num()
            if ty == ENUM:
                require(variant < 3 and r.num() == 0, 'unsupported enum variant')
                env[dest] = str(variant)
                return
            require(ty in (PAIR, ARRAY) and variant == 0, 'unknown aggregate')
            fields = [self.operand(field, env, 'i32') for field in r.items()]
            require(len(fields) == 2, 'invalid field count')
            first = self.emit(f'insertvalue {ty} poison, i32 {fields[0]}, 0')
            env[dest] = self.emit(f'insertvalue {ty} {first}, i32 {fields[1]}, 1')
            return
        if kind == 11:  # Extract
            value = self.operand(r, env, PAIR)
            variant, index = r.num(), r.num()
            require(ty == 'i32' and variant == 0 and index < 2, 'invalid field')
            env[dest] = self.emit(f'extractvalue {PAIR} {value}, {index}')
            return
        if kind == 12:  # VariantOf
            require(ty == 'i32', f'invalid discriminant type {ty}')
            value = self.operand(r, env, ENUM)
            env[dest] = self.emit(f'zext i8 {value} to i32')
            return
        if kind == 14:  # AddressOf an element of a local array
            slot = self.slot(r)
            require(ty == 'ptr' and slot in env and slot in self.storage, 'uninitialized storage')
            indices = []
            for projection in r.items():
                require(projection.num() == 1, 'expected array element')
                index = self.operand(projection, env, 'i64')
                require(index in ('0', '1'), 'index outside fixed array')
                indices.append(index)
            require(len(indices) == 1, 'invalid projection')
            # Promote this immutable slot to SSA. No raw pointer escapes the scope.
            env[dest] = (slot, indices[0])
            return
        if kind == 13:  # Load
            address = self.operand(r, env, 'ptr')
            require(isinstance(address, tuple) and address[0] in self.storage and
                    ty == r.ty() == 'i32' and r.num() == 0, 'invalid array load')
            env[dest] = self.emit(f'extractvalue {ARRAY} {env[address[0]]}, {address[1]}')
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

    def slot(self, r):
        require(r.num() == 0, 'expected local pointer')
        slot = r.num()
        require(slot in self.storage and r.ty() == ARRAY, 'invalid storage place')
        return slot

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
            elif tag == 6:  # WithStorage
                slot = r.num()
                require(slot < len(self.types) and self.types[slot] == 'ptr' and
                        slot not in self.storage and r.ty() == ARRAY, 'invalid array storage')
                self.storage[slot] = depth + 1
                self.body(r, env, depth + 1)
                del self.storage[slot]
                env.pop(slot, None)
                for var in list(env):
                    if isinstance(env[var], tuple) and env[var][0] == slot:
                        del env[var]
            elif tag == 1:  # Store
                slot = self.slot(r)
                require(self.storage[slot] == depth and slot not in env and r.num() == 0,
                        'only an initial array store is supported')
                env[slot] = self.operand(r, env, ARRAY)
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
            elif tag == 9:  # Switch over State
                value = self.operand(r, env, 'i32')
                end, default = self.target(), self.target()[0]
                cases = {}
                pos = len(self.lines)
                for arm in r.items():
                    label = self.target()[0]
                    for key in arm.items():
                        require(key.num() == 0, 'unsupported switch key')
                        index = key.num()
                        require(index < 3 and index not in cases, 'bad switch index')
                        cases[index] = label
                    self.label = label
                    self.lines.append(label + ':')
                    branch = env.copy()
                    self.body(arm, branch, depth + 1)
                    if self.label is not None:
                        self.jump(end, branch)
                require(len(cases) == 3, 'missing device state')
                targets = ' '.join(f'i32 {k}, label %{v}' for k, v in cases.items())
                self.lines.insert(pos, f'  switch i32 {value}, label %{default} [ {targets} ]')
                self.lines.append(default + ':')
                self.label = default
                self.body(r, env.copy(), depth + 1)
                require(self.label is None, 'expected unreachable default')
                self.join(end, env)
            elif tag == 16:
                self.lines.append('  unreachable')
                self.label = None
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
        args = ', '.join(f"{ty}{' zeroext' if ty in ('i1', 'i16') else ''} {argument(i)}"
                         for i, ty in enumerate(params))
        lines.extend([f'define {ret} @{symbol}({args}) {{', *code.lines,
                      f'  ret {result} {code.result}', '}'])
    return '\n'.join(lines) + '\n'


if __name__ == '__main__':
    print(lower(Path(sys.argv[1]).read_bytes()), end='')
