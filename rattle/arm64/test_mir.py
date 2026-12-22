"""Real and synthetic packed MIR for testing without a Linux toolchain."""
import struct
import sys
import unittest
from pathlib import Path

from mir import checksum, lower

BOOL = b'\x01'
U16 = b'\x06\x01'
U32 = b'\x06\x02'


def counted(data):
    return struct.pack('<I', len(data)) + data


def items(*parts):
    return bytes([len(parts) + 1]) + counted(b''.join(parts)) if parts else bytes(1)


def encoded(payload):
    return payload + checksum(payload)


def const(ty, value):
    return b'\x01' + ty + struct.pack('<Q', value)


def binary(dest, op, local, value):
    return bytes([0, dest, 2, op]) + U16 + bytes([0, local]) + const(U16, value)


def fixture(minimum=5580, op=26, ret=3, tail=b''):
    reject = items(bytes([0, 3, 0]) + const(BOOL, 0))
    even = items(binary(2, 10, 0, 1), binary(3, 21, 2, 0))
    upper = items(binary(1, 24, 0, 5680), bytes([8, 0, 1]) + even + reject)
    body = items(binary(1, op, 0, minimum), bytes([8, 0, 1]) + upper + reject,
                 bytes([13, 0, ret]))
    fn = bytes(2) + items(U16) + BOOL + items(BOOL, U16, BOOL) + bytes(1) + body
    name = b'hub_port::valid_port'
    unit = b'\x01' + bytes(8) + bytes([len(name)]) + name + counted(fn) + bytes(2)
    return wrap(unit + tail)


def wrap(unit):
    versions = encoded(bytes(2))
    return (b'rattle 0123456789abcdef mir\n' + struct.pack('<Q', len(versions)) +
            versions + encoded(struct.pack('<I', 128)) + encoded(unit))


def screen_fixture(duplicate=False, wrong_type=False):
    def equal(dest, arg, value):
        return bytes([0, dest, 2, 21]) + U32 + bytes([0, arg]) + const(U32, value)

    def boolean(dest, op, a, b):
        return bytes([0, dest, 2, op]) + BOOL + bytes([0, a, 0, b])

    def entry(index, name, result, locals_, body):
        fn = (bytes(2) + items(U32, U16 if wrong_type else U32) + result +
              items(*locals_) + bytes(1) + body)
        return struct.pack('<Q', index) + bytes([len(name)]) + name + counted(fn)

    small = [equal(2, 0, 800), equal(3, 1, 1280), boolean(4, 10, 2, 3)]
    tablet = items(*small, equal(5, 0, 1600), equal(6, 1, 2560),
                   boolean(7, 10, 5, 6), boolean(8, 11, 4, 7), bytes([13, 0, 8]))
    low = items(bytes([0, 5, 0]) + const(U32, 160))
    high = items(bytes([0, 5, 0]) + const(U32, 320))
    density = items(*small, bytes([8, 0, 4]) + low + high, bytes([13, 0, 5]))
    name = b'hub_screen::is_tablet'
    return wrap(bytes([2]) + entry(0, name, BOOL, [BOOL] * 7, tablet) +
                entry(1, name if duplicate else b'hub_screen::display_density',
                      U32, [BOOL] * 3 + [U32], density) + bytes(2))


def frame_fixture(target=9, mode=0, duplicate=False):
    u64 = bytes([6, 3])

    def entry(index, name, params, result, locals_, body):
        fn = bytes(2) + items(*params) + result + items(*locals_) + bytes(1) + body
        return struct.pack('<Q', index) + bytes([len(name)]) + name + counted(fn)

    def copy(i):
        return bytes([0, i])

    def cast(dest, src):
        return bytes([0, dest, 4]) + U32 + u64 + copy(src)

    def mul(dest, src, rhs):
        return bytes([0, dest, 2, 2, mode]) + u64 + copy(src) + rhs

    def compare(op, src, rhs):
        return bytes([0, 5, 2, op]) + u64 + copy(src) + rhs

    pixels = items(cast(2, 0), cast(3, 1), mul(4, 2, copy(3)), bytes([13, 0, 4]))
    call = bytes([4, 4, 0]) + struct.pack('<Q', target) + bytes(1) + items(copy(0), copy(1))
    tail = [mul(6, 4, const(u64, 4)), compare(21, 6, copy(3))]
    for check in (compare(24, 4, const(u64, (1 << 62) - 1)),
                  compare(24, 4, copy(2)), compare(25, 4, const(u64, 0))):
        tail = [check, bytes([8, 0, 5]) + items(*tail) + items()]
    fits = items(call, *tail, bytes([13, 0, 5]))
    # Put the caller first so that resolving the callee requires both headers.
    return wrap(bytes([2]) +
                entry(8, b'hub_frame::frame_fits', [U32, U32, u64, u64], BOOL,
                      [u64, BOOL, u64], fits) +
                entry(8 if duplicate else 9, b'hub_frame::frame_pixels', [U32, U32],
                      u64, [u64] * 3, pixels) + bytes(2))


class MirTests(unittest.TestCase):
    def test_frame_calls(self):
        ir = lower(frame_fixture())
        self.assertIn('call i64 @hub_frame_pixels(i32 %arg, i32 %arg1)', ir)
        self.assertIn('zext i32 %arg to i64', ir)
        self.assertIn('call void @llvm.trap()', ir)
        self.assertIn('mul i64', lower(frame_fixture(mode=1)))

    def test_bad_frame_references(self):
        for options in (dict(target=8), dict(target=7), dict(duplicate=True), dict(mode=2)):
            with self.subTest(options=options), self.assertRaises(ValueError):
                lower(frame_fixture(**options))

    def test_screen_functions(self):
        ir = lower(screen_fixture())
        self.assertIn('define zeroext i1 @hub_is_tablet(i32 %arg, i32 %arg1)', ir)
        self.assertIn('define i32 @hub_display_density(i32 %arg, i32 %arg1)', ir)
        self.assertIn('phi i32', ir)

    def test_screen_signature(self):
        for data in (screen_fixture(duplicate=True), screen_fixture(wrong_type=True)):
            with self.assertRaises(ValueError):
                lower(data)

    def test_compiler_output(self):
        # port.rtm from Rattle Linux run 51018385156, compiler 178810e5606b0129.
        data = bytes.fromhex("""
            726174746c652031373838313065353630366230313239206d69720a0a00000000000000
            000054b1246ffbbd6d1a80000000def405dec1872bc50178f366fc288f05c9146875625f
            706f72743a3a76616c69645f706f7274bc000000000002020000000601010e0f00000001
            01010106010505020602000405050003980000000a038f0000000a0a7c0000000002021a
            06010000010601cc150000000000000800020002020000000c0000030218060100000106
            0130160000000000000800030002020000000c000005020a060100000106010100000000
            000000000402150601000501060100000000000000000800040002020000000c00000100
            010101000000000000000c01000100010100000000000000000d00010000e1b1ea1809a8
            9805
        """)
        ir = lower(data)
        self.assertEqual(ir.count('br i1'), 3)
        self.assertIn('phi i1', ir)
        self.assertIn('icmp uge i16 %arg, 5580', ir)
        self.assertIn('icmp ule i16 %arg, 5680', ir)

    def test_conditional(self):
        ir = lower(fixture())
        self.assertIn('phi i1', ir)
        self.assertIn('and i16 %arg, 1', ir)
        self.assertIn('icmp ule i16 %arg, 5680', ir)

    def test_constant_comes_from_mir(self):
        self.assertIn('icmp uge i16 %arg, 37', lower(fixture(minimum=37)))

    def test_invalid_input(self):
        data = fixture()
        for invalid in (data[:-1], data.replace(b' mir', b' obj'), fixture(tail=b'x'),
                        fixture(op=99), fixture(ret=2), fixture(minimum=65536),
                        data.replace(b'valid_port', b'other_port')):
            with self.subTest(size=len(invalid)), self.assertRaises(ValueError):
                lower(invalid)


if __name__ == '__main__':
    if len(sys.argv) == 3 and sys.argv[1] == '--fixture':
        Path(sys.argv[2]).write_bytes(fixture())
    else:
        unittest.main()
