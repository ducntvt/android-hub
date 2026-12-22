"""Check ownership and signature rejection against actual records MIR."""
from pathlib import Path
import sys
from mir import checksum
from records import lower, APPEND, PUSH, LEN, TEXT

data = Path(sys.argv[1]).read_bytes()
lower(data)
file = data.index(b'\n') + 1
start = file + 8 + int.from_bytes(data[file:file + 8], 'little') + 12
payload = data[start:-8]
for old, replacement in ((APPEND, LEN), (PUSH, bytes(8)), (TEXT, bytes(8)),
                         (bytes.fromhex('00070009'), bytes.fromhex('00070004'))):
    if old not in payload:
        raise ValueError('unexpected input layout')
    changed = payload.replace(old, replacement)
    try:
        lower(data[:start] + changed + checksum(changed))
    except ValueError:
        continue
    raise ValueError('accepted unsupported library operation or stale string owner')
print('Records MIR rejects wrong types, calls and use after move')
