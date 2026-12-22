"""Lower the closed Vec<String> operation to the Darwin runtime ABI."""
import sys
from pathlib import Path
from mir import Reader, checked, require

# IDs in the pinned MIR, in little-endian order.
STR = bytes.fromhex('509f3a8a189aaef9')
TEXT = bytes.fromhex('371030176a94c475')
GLOBAL = bytes.fromhex('6b824c6f98a0f1f6')
ALLOCATOR = bytes.fromhex('68114b29ba9bbe14')
VEC = bytes.fromhex('b7fe3cb7efab7de0')
NEW = bytes.fromhex('3d0a0ddb30393889')
APPEND = bytes.fromhex('5f3c39186613b51c')
PUSH = bytes.fromhex('345a929069dc88c7')
LEN = bytes.fromhex('963e9b718959f7ee')

PRELUDE = '''target triple = "arm64-apple-macosx15.0.0"
%Text = type { ptr, i64, i64 }
declare void @hub_text_init(ptr)
declare void @hub_text_drop(ptr)
declare zeroext i1 @hub_text_push_str(ptr, ptr, i64)
declare zeroext i1 @hub_vec_push(ptr, ptr)
declare i64 @hub_devices_count(ptr)
define i64 @hub_remember(ptr %list, ptr %bytes, i64 %length) {
entry:'''


def read_function(data):
    header, _, raw = data.partition(b'\n')
    require(header == b'rattle 178810e5606b0129 mir', 'unexpected records compiler')
    file = Reader(raw)
    require(checked(file.take(file.num(8))) == bytes(2), 'unexpected versions')
    require(checked(file.take(12)) == (128).to_bytes(4, 'little'), 'unexpected limits')
    unit = Reader(checked(raw[file.pos:]))
    require(unit.num() == 1 and unit.take(8) == bytes.fromhex('5e61d5997af47491'), 'unexpected function ID')
    require(unit.take(unit.num()) == b'hub_records::remember', 'unexpected function')
    fn = Reader(unit.take(unit.num(4)))
    require(unit.take(2) == bytes(2), 'unexpected declarations')
    unit.done()
    return fn


def ty(r):
    tag = r.num()
    if tag in (9, 6):
        return (tag, r.num())
    require(tag in (0, 2, 4, 5), 'unknown local type')
    return tag


class Records:
    def __init__(self, fn):
        require(fn.num() == 0, 'generic records entry')
        terms = [(r.num(), r.take(8), [a.num() for a in r.items()]) for r in fn.items()]
        require(terms == [(4, STR, []), (4, TEXT, []), (4, GLOBAL, []),
                          (8, ALLOCATOR, []), (4, VEC, [1, 2, 3])], 'unexpected Vec<String> layout')
        require([ty(r) for r in fn.items()] == [5, (9, 0)] and ty(fn) == 2, 'bad parameters')
        self.types = [5, (9, 0)] + [ty(r) for r in fn.items()]
        require(fn.num() == 0, 'expected start')
        self.env = {0: 'vec-ref', 1: 'slice'}
        self.lines = [PRELUDE]
        self.slot = self.owner = self.result = None
        self.calls = []
        self.body(fn, False)
        fn.done()
        require(self.calls == [NEW, APPEND, PUSH, LEN] and self.result == 'size'
                and self.owner is None, 'unexpected string lifetime')
        self.lines.extend(['  ret i64 %size', 'fail:', '  call void @hub_text_drop(ptr %text)',
                           '  ret i64 0', '}', ''])

    def bind(self, dest, expected, value):
        require(dest < len(self.types) and self.types[dest] == expected
                and dest not in self.env, 'invalid destination')
        self.env[dest] = value

    def local(self, r):
        require(r.num() == 0, 'expected local')
        i = r.num()
        require(i in self.env, 'uninitialized value')
        return i

    def place(self, r):
        ptr = self.env[self.local(r)]
        expected = {'vec-ref': (9, 4), 'text-ref': (9, 1)}
        require(ptr in expected and ty(r) == expected[ptr] and r.num() == 0, 'unexpected projection')
        return ptr

    def call(self, r):
        dest = r.num()
        require(r.num() == 0, 'indirect library call')
        item = r.take(8)
        params = [(arg.num(), arg.num()) for arg in r.items()]
        require(params == ([(0, 1), (0, 2), (0, 3)] if item in (PUSH, LEN) else []),
                'unsupported generic instantiation')
        args = [self.local(a) for a in r.items()]
        values = [self.env[a] for a in args]
        self.calls.append(item)
        if item == NEW:
            require(not args and self.owner is None, 'new requires fresh storage')
            self.bind(dest, (9, 1), 'text')
            self.owner = dest
            self.lines.append('  call void @hub_text_init(ptr %text)')
        elif item == APPEND:
            require(values == ['text-ref', 'slice'] and self.owner == self.slot, 'invalid append')
            self.bind(dest, 0, 'unit')
            self.lines.extend(['  %copied = call zeroext i1 @hub_text_push_str(ptr %text, ptr %bytes, i64 %length)',
                               '  br i1 %copied, label %append, label %fail', 'append:'])
        elif item == PUSH:
            require(values == ['vec-ref', 'text'] and self.owner == args[1], 'invalid move')
            self.bind(dest, 0, 'unit')
            self.owner = None
            self.lines.extend(['  %moved = call zeroext i1 @hub_vec_push(ptr %list, ptr %text)',
                               '  br i1 %moved, label %count, label %fail', 'count:'])
        elif item == LEN:
            require(values == ['vec-ref'], 'bad length receiver')
            self.bind(dest, 2, 'size')
            self.lines.append('  %size = call i64 @hub_devices_count(ptr %list)')
        else:
            raise ValueError('unknown library method')

    def body(self, reader, inside):
        for r in reader.items():
            tag = r.num()
            require(self.result is None, 'statement after return')
            if tag == 6 and not inside and self.slot is None:
                self.slot = r.num()
                require(ty(r) == (9, 1), 'expected string storage')
                self.bind(self.slot, 5, 'text-ref')
                self.lines.append('  %text = alloca %Text, align 8')
                self.body(r, True)
            elif tag == 4 and inside:
                self.call(r)
            elif tag == 1 and inside:
                require(self.place(r) == 'text-ref' and self.local(r) == self.owner, 'bad string store')
                self.owner = self.slot
            elif tag == 0 and inside:
                dest, kind = r.num(), r.num()
                ptr = self.place(r)
                if kind == 14:
                    self.bind(dest, 5, ptr)
                elif kind == 13 and ptr == 'text-ref' and self.owner == self.slot:
                    self.bind(dest, (9, 1), 'text')
                    self.owner = dest
                else:
                    raise ValueError('unsupported string access')
            elif tag == 13 and not inside:
                self.result = self.env[self.local(r)]
            else:
                raise ValueError(f'unsupported records statement {tag}')


def lower(data):
    return '\n'.join(Records(read_function(data)).lines)


if __name__ == '__main__':
    print(lower(Path(sys.argv[1]).read_bytes()), end='')
