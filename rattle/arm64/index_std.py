"""Index the names of std functions for resolving external MIR calls."""
import json
import sys
from pathlib import Path

from mir import Reader, checked, require


def index(data):
    header, _, raw = data.partition(b'\n')
    require(header.endswith(b' mir'), 'expected MIR')
    file = Reader(raw)
    checked(file.take(file.num(8)))
    checked(file.take(12))
    unit = Reader(checked(raw[file.pos:]))
    names = {}
    for _ in range(compact(unit)):
        key = unit.num(8)
        name = unit.take(compact(unit)).decode()
        if name.endswith(('::new', '::push', '::push_str', '::len')):
            names[key] = name
        unit.take(unit.num(4))
    return names


def compact(reader):
    first = reader.num()
    return reader.num(4) if first == 255 else first


if __name__ == '__main__':
    print(json.dumps(index(Path(sys.argv[1]).read_bytes()), sort_keys=True))
