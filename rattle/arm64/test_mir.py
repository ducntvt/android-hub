"""Synthetic packed MIR for testing the reader without a Linux toolchain."""
import struct
import sys
import unittest
from pathlib import Path

from mir import checksum, lower

BOOL = b'\x01'
U16 = b'\x06\x01'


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
    versions = encoded(bytes(2))
    return (b'rattle 0123456789abcdef mir\n' + struct.pack('<Q', len(versions)) +
            versions + encoded(struct.pack('<I', 128)) + encoded(unit + tail))


class MirTests(unittest.TestCase):
    def test_conditional(self):
        ir = lower(fixture())
        self.assertIn('select i1 %v0, i1 %v4, i1 0', ir)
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
