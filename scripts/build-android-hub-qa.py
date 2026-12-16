#!/usr/bin/env python3
"""Package the existing Hub binary for isolated QA; never builds or starts a VM."""
import argparse
import hashlib
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys


_HEADER = '''#!/bin/sh
set -eu
unset ANDROID_SDK_ROOT ANDROID_HUB_JAVA_HOME P0_JAVA_HOME ANDROID_HUB_WINDOW_SIZE
bundle_bin_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
'''
_TEMP_ROOT = '''qa_root="$(CDPATH= cd -- "$bundle_bin_dir/../../.." && pwd)"
export ANDROID_HUB_ROOT="$qa_root/data"
'''
_P2_ROOT = 'export ANDROID_HUB_ROOT="$HOME/Library/Application Support/Android Hub QA P2"\n'
_EXEC = 'exec "$bundle_bin_dir/android-hub" "$@"\n'
LAUNCHER = _HEADER + _TEMP_ROOT + _EXEC


PRESENT_MODES = ('vsync', 'no_vsync')
P2_FEATURES = ('ADAPTIVE_RENDERING', 'SUSPEND_STREAM', 'COALESCE_DRAG', 'DIRECT_TEXTURE')


def render_launcher(window_size=None, *, present_mode=None, p2=False):
    exports = []
    if p2:
        exports.append('export ANDROID_HUB_MMAP="${ANDROID_HUB_MMAP:-1}"\n')
        exports.extend(f'export ANDROID_HUB_{feature}=1\n' for feature in P2_FEATURES)
    if window_size is not None:
        if not re.fullmatch(r'[0-9]{4}x[0-9]{3,4}', window_size):
            raise ValueError('Expected WIDTHxHEIGHT, e.g. 1000x640')
        width, height = map(int, window_size.split('x'))
        if not (1000 <= width <= 7680 and 640 <= height <= 4320):
            raise ValueError('Window size outside supported bounds')
        exports.append(f'export ANDROID_HUB_WINDOW_SIZE={window_size}\n')
    if present_mode is not None:
        if present_mode not in PRESENT_MODES:
            raise ValueError('Expected vsync or no_vsync')
        exports.append(f'export ICED_PRESENT_MODE={present_mode}\n')
    return _HEADER + (_P2_ROOT if p2 else _TEMP_ROOT) + ''.join(exports) + _EXEC


def package(destination, source, window_size=None, *, present_mode=None, p2=False):
    launcher_text = render_launcher(window_size, present_mode=present_mode, p2=p2)
    destination = Path(destination).resolve()
    source = Path(source).resolve(strict=True)
    if not source.is_file():
        raise ValueError('Expected a built Hub executable')
    # Never replace an existing QA bundle or its guest data.
    destination.mkdir(parents=True, exist_ok=False)
    name = 'Android Hub QA P2' if p2 else 'Android Hub QA'
    app = destination / f'{name}.app'
    binary_dir = app / 'Contents/MacOS'
    binary_dir.mkdir(parents=True)
    if not p2:
        (destination / 'data').mkdir()
    shutil.copy2(source, binary_dir / 'android-hub')
    launcher = binary_dir / 'qa'
    launcher.write_text(launcher_text)
    launcher.chmod(0o755)
    identifier = hashlib.sha256(str(destination).encode()).hexdigest()[:16]
    info = {
        'CFBundleIdentifier': f'local.androidhub.qa{identifier}',
        'CFBundleExecutable': 'qa',
        'CFBundleName': name,
        'CFBundlePackageType': 'APPL',
        'CFBundleVersion': '1',
        'CFBundleShortVersionString': '0.1.0',
        'NSHighResolutionCapable': True,
    }
    if p2:
        root = Path(__file__).resolve().parents[1]
        version = subprocess.check_output(
            [sys.executable, root / 'scripts/release.py', 'bundle-version'], text=True, cwd=root
        ).strip()
        base = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
        resources = app / 'Contents/Resources'
        resources.mkdir()
        icon = root / 'Android Hub.app/Contents/Resources/AndroidHub.icns'
        if icon.is_file():
            shutil.copy2(icon, resources)
            info['CFBundleIconFile'] = 'AndroidHub'
        shutil.copy2(root / 'crates/desktop/assets/THIRD-PARTY-NOTICES.txt', resources)
        info.update(CFBundleIdentifier='local.androidhub.qa.p2', CFBundleDisplayName=name,
                    CFBundleVersion=version, CFBundleShortVersionString=version,
                    AndroidHubBaseCommit=base)
    (app / 'Contents/Info.plist').write_bytes(plistlib.dumps(info))
    subprocess.run(['codesign', '--force', '--deep', '--sign', '-', str(app)], check=True)
    subprocess.run(['codesign', '--verify', '--deep', '--strict', str(app)], check=True)
    return app


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination', type=Path, help='New directory for the QA app and data')
    parser.add_argument("--window-size", help="Initial content size, e.g. 1000x640")
    parser.add_argument("--present-mode", choices=PRESENT_MODES, help="Override Iced presentation for this QA bundle")
    parser.add_argument("--p2", action="store_true", help="Package the branch debug binary with all P2 QA features and persistent P2 data")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    target = Path(os.environ.get('CARGO_TARGET_DIR', root / 'target'))
    source = target / 'debug/android-hub' if args.p2 else root / 'Android Hub.app/Contents/MacOS/android-hub'
    print(package(args.destination, source, args.window_size, present_mode=args.present_mode, p2=args.p2))
