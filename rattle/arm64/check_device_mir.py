"""Verify the actual device aggregate layouts exported by the pinned compiler."""
import sys
from pathlib import Path

from mir import checksum, lower

data = Path(sys.argv[1]).read_bytes()
ir = lower(data)
for instruction in ('insertvalue { i32, i32 }', 'extractvalue { i32, i32 }',
                    'insertvalue [2 x i32]', 'extractvalue [2 x i32]', 'phi i8', 'switch i32'):
    if instruction not in ir:
        raise ValueError(f'missing aggregate operation: {instruction}')

# Corrupt a single field in the payload while preserving the outer checksum.
header = data.index(b'\n') + 1
start = header + 8 + int.from_bytes(data[header:header + 8], 'little') + 12
payload = data[start:-8]
for old, new in [
    (b'hub_device::Panel', b'hub_device::Other'),
    (bytes.fromhex('050200000000000000060203'), bytes.fromhex('050300000000000000060203')),
    (bytes.fromhex('000d0001020000000000000000'), bytes.fromhex('000d0001020200000000000000')),
]:
    if old not in payload:
        raise ValueError('unexpected device fixture layout')
    changed = payload.replace(old, new)
    try:
        lower(data[:start] + changed + checksum(changed))
    except ValueError:
        continue
    raise ValueError('accepted an unsupported layout or out-of-range index')
print('Device MIR type and bounds checks passed')
