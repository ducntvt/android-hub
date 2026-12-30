#!/usr/bin/env python3
"""Build and package Android Hub for Windows x64 using Python 3.11+ and NSIS."""
import argparse
import hashlib
import json
import struct
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = 'x86_64-pc-windows-gnu'
VERSION = tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
NAME = f'Android-Hub-v{VERSION}-windows-x64'
ASSETS = ROOT / 'crates/desktop/assets'
DIST = ROOT / 'dist/windows'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def package_checks(env):
    build = subprocess.run(
        ['cargo', 'test', '--locked', '--release', '--target', TARGET,
         '-p', 'android-hub-infrastructure', '--test', 'windows', '--no-run',
         '--message-format=json-render-diagnostics'],
        env=env, cwd=ROOT, check=True, stdout=subprocess.PIPE)
    messages = map(json.loads, build.stdout.splitlines())
    exe, = [Path(m['executable']) for m in messages
            if m.get('executable') and m['target']['name'] == 'windows']
    dest = DIST / f'{NAME}-Checks.zip'
    with zipfile.ZipFile(dest, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as out:
        out.write(exe, 'AndroidHubCheck.exe')
        out.write(ROOT / 'scripts/windows/CHECKS.txt', 'CHECKS.txt')
        for name in ['THIRD-PARTY-NOTICES.txt', 'WINDOWS-NOTICES.txt']:
            out.write(ASSETS / name, name)
    with zipfile.ZipFile(dest) as archive:
        if archive.testzip() or archive.read('AndroidHubCheck.exe') != exe.read_bytes():
            raise SystemExit('Checks ZIP verification failed')
    dest.with_suffix('.sha256').write_text(f'{sha(dest)}  {dest.name}\n', encoding='ascii')
    print(dest)


def verify_gui(exe, arm):
    data = exe.read_bytes()
    offset = struct.unpack_from('<I', data, 60)[0]
    machine = struct.unpack_from('<H', data, offset + 4)[0]
    subsystem = struct.unpack_from('<H', data, offset + 24 + 68)[0]
    if (data[offset:offset+4] != b'PE\0\0' or subsystem != 2
            or machine != (0xaa64 if arm else 0x8664)):
        raise SystemExit('Unexpected Windows architecture or GUI subsystem')
    objdump = ('aarch64-w64-mingw32-objdump' if arm else
               'objdump' if os.name == 'nt' else 'x86_64-w64-mingw32-objdump')
    pe = subprocess.check_output([objdump, '-p', exe], text=True, errors='replace')
    if 'dll name:' not in pe.lower() or 'dll name: lib' in pe.lower():
        raise SystemExit('Check executable imports for dynamic compiler runtimes')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--checks-only', action='store_true',
                        help='Only build the standalone Windows QA package')
    parser.add_argument('--arm64', action='store_true', help='Build Windows on Arm installer')
    args = parser.parse_args()
    if args.arm64 and args.checks_only:
        parser.error('The emulator checks require Windows x64')
    triple = 'aarch64-pc-windows-gnullvm' if args.arm64 else TARGET
    env = os.environ.copy()
    if args.arm64:
        env.setdefault('CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_LINKER', 'aarch64-w64-mingw32-clang')
        for key, value in [('CC', 'aarch64-w64-mingw32-clang'),
                           ('CXX', 'aarch64-w64-mingw32-clang++'),
                           ('AR', 'aarch64-w64-mingw32-ar'), ('CXXSTDLIB', 'c++')]:
            env.setdefault(key + '_' + triple.replace('-', '_'), value)
    elif os.name != 'nt':
        env.setdefault('CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER', 'x86_64-w64-mingw32-gcc')
    DIST.mkdir(parents=True, exist_ok=True)
    for name in ['THIRD-PARTY-NOTICES.txt', 'WINDOWS-NOTICES.txt']:
        if 'Cargo.lock SHA-256: ' + sha(ROOT / 'Cargo.lock') not in (ASSETS / name).read_text(encoding='utf8').splitlines()[:3]:
            raise SystemExit('Review dependency notices before packaging')
    if args.checks_only:
        return package_checks(env)
    subprocess.run(['cargo', 'build', '--locked', '--release', '-p', 'android-hub',
                    '--target', triple], env=env, cwd=ROOT, check=True)
    target = ROOT / env.get('CARGO_TARGET_DIR', 'target')
    exe = target / triple / 'release/android-hub.exe'
    verify_gui(exe, args.arm64)
    base = f'Android-Hub-v{VERSION}-windows'
    standard = DIST / f'{base}.exe'
    arm = DIST / f'{base}-arm64.exe'
    setup = arm if args.arm64 else standard
    portable = DIST / f'{NAME}-Portable.zip'
    with tempfile.TemporaryDirectory(prefix='hub-package-') as tmp:
        stage = Path(tmp)
        shutil.copyfile(exe, stage / 'AndroidHub.exe')
        readme = 'README-arm64.txt' if args.arm64 else 'README.txt'
        shutil.copyfile(ROOT / 'scripts/windows' / readme, stage / 'README.txt')
        for name in ['THIRD-PARTY-NOTICES.txt', 'WINDOWS-NOTICES.txt']:
            shutil.copyfile(ASSETS / name, stage / name)
        if args.arm64:
            compiler = Path(shutil.which('aarch64-w64-mingw32-clang')).absolute()
            license_file = compiler.parents[1] / 'LICENSE.TXT'
            with (stage / 'WINDOWS-NOTICES.txt').open('a', encoding='utf8') as notices:
                notices.write('\nLLVM-MinGW runtime\n' + license_file.read_text(encoding='utf8'))
        else:
            with zipfile.ZipFile(portable, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as out:
                for item in sorted(stage.iterdir()):
                    out.write(item, item.name)
            with zipfile.ZipFile(portable) as archive:
                if archive.testzip() or archive.read('AndroidHub.exe') != exe.read_bytes():
                    raise SystemExit('Portable ZIP verification failed')
        prefix = '/' if os.name == 'nt' else '-'
        subprocess.run(['makensis', prefix+'V2', prefix+'DVERSION='+VERSION,
                        *([prefix+'DARM64'] if args.arm64 else []),
                        prefix+'DSTAGE='+str(stage), prefix+'DOUTPUT='+str(setup),
                        'setup.nsi'], cwd=ROOT / 'scripts/windows', check=True)
        (DIST / 'SHA256SUMS.txt').write_text(
            ''.join(f'{sha(p)}  {p.name}\n' for p in (standard, arm, portable) if p.is_file()), encoding='ascii')
        print(DIST)


if __name__ == '__main__':
    main()
