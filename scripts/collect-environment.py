#!/usr/bin/env python3
"""Record host and toolchain versions in a new JSON file without starting Android."""
import argparse
import json
import platform
import subprocess
from pathlib import Path

def capture(args):
    try:
        p = subprocess.run(args, capture_output=True, text=True, timeout=30)
        return {'exit_code': p.returncode, 'stdout': p.stdout.strip(), 'stderr': p.stderr.strip()}
    except (OSError, subprocess.TimeoutExpired) as e:
        return {'error': str(e)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='New JSON file')
    out = parser.parse_args().output
    try:
        out.parent.mkdir(parents=True, exist_ok=True)
        with out.open('x', encoding='utf-8') as handle:
            result = {
                'platform': platform.system(), 'architecture': platform.machine(),
                'macos': capture(['sw_vers', '-productVersion']),
                'memory_bytes': capture(['sysctl', '-n', 'hw.memsize']),
                'rustc': capture(['rustc', '--version']), 'cargo': capture(['cargo', '--version']),
                'xcode': capture(['xcodebuild', '-version']),
                'cmake': capture(['cmake', '--version']), 'ninja': capture(['ninja', '--version']),
            }
            handle.write(json.dumps(result, indent=2) + '\n')
    except OSError as error:
        parser.exit(1, f'{error}\n')
    print(out)


if __name__ == '__main__':
    main()
