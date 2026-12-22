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
    from records import NEW, APPEND, PUSH, LEN
    names = {}
    for path in sys.argv[1:]:
        names.update(index(Path(path).read_bytes()))
    result = {}
    for item, prefix, method in ((NEW, 'std::string::', 'new'), (APPEND, 'std::string::', 'push_str'),
                                 (PUSH, 'alloc::vec::', 'push'), (LEN, 'alloc::vec::', 'len')):
        name = names.get(int.from_bytes(item, 'little'), '')
        require(name.startswith(prefix) and name.endswith('::' + method), f'unresolved {method}: {name}')
        result[item.hex()] = name
    print(json.dumps(result, sort_keys=True))
