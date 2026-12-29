#!/usr/bin/env python3
"""Package the root main app for isolated QA. Develop and performance modes use the debug build."""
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
unset ANDROID_SDK_ROOT ANDROID_HUB_JAVA_HOME ANDROID_HUB_WINDOW_SIZE
bundle_bin_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
'''
_TEMP_ROOT = '''qa_root="$(CDPATH= cd -- "$bundle_bin_dir/../../.." && pwd)"
export ANDROID_HUB_ROOT="$qa_root/data"
'''
_DEVELOP_ROOT = 'export ANDROID_HUB_ROOT="$HOME/Library/Application Support/Android Hub Develop"\n'
# Existing installations rely on this data directory and bundle identifier.
_PERFORMANCE_ROOT = 'export ANDROID_HUB_ROOT="$HOME/Library/Application Support/Android Hub QA P2"\n'
_EXEC = 'exec "$bundle_bin_dir/android-hub" "$@"\n'
LAUNCHER = _HEADER + _TEMP_ROOT + _EXEC


PRESENT_MODES = ('vsync', 'no_vsync')
RENDERING_FEATURES = ('ADAPTIVE_RENDERING', 'SUSPEND_STREAM', 'COALESCE_DRAG', 'DIRECT_TEXTURE')


def render_launcher(window_size=None, *, present_mode=None, performance=False, develop=False):
    if develop and performance:
        raise ValueError('Choose either Develop or performance QA')
    data_root = _DEVELOP_ROOT if develop else (_PERFORMANCE_ROOT if performance else _TEMP_ROOT)
    exports = []
    if develop or performance:
        exports.append('export ANDROID_HUB_MMAP="${ANDROID_HUB_MMAP:-1}"\n')
        exports.extend(f'export ANDROID_HUB_{feature}=1\n' for feature in RENDERING_FEATURES)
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
    return _HEADER + data_root + ''.join(exports) + _EXEC


def package(destination, source, window_size=None, *, present_mode=None, performance=False, develop=False):
    launcher_text = render_launcher(window_size, present_mode=present_mode, performance=performance, develop=develop)
    destination = Path(destination).resolve()
    source = Path(source).resolve(strict=True)
    if not source.is_file():
        raise ValueError('Expected a built Hub executable')
    # Never replace an existing QA bundle or its guest data.
    destination.mkdir(parents=True, exist_ok=False)
    name = 'Android Hub Develop' if develop else ('Android Hub Performance QA' if performance else 'Android Hub QA')
    app = destination / f'{name}.app'
    binary_dir = app / 'Contents/MacOS'
    binary_dir.mkdir(parents=True)
    if not (performance or develop):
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
    if performance or develop:
        root = Path(__file__).resolve().parents[1]
        version = subprocess.check_output(
            [sys.executable, root / 'scripts/release.py', 'bundle-version'], text=True, cwd=root
        ).strip()
        base = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
        resources = app / 'Contents/Resources'
        resources.mkdir()
        subprocess.run(
            ['bash', root / 'scripts/build-android-hub-icon.sh', resources / 'AndroidHub.icns'],
            check=True,
        )
        info['CFBundleIconFile'] = 'AndroidHub'
        shutil.copy2(root / 'crates/desktop/assets/THIRD-PARTY-NOTICES.txt', resources)
        info['CFBundleIdentifier'] = 'local.androidhub.develop' if develop else 'local.androidhub.qa.p2'
        info['AndroidHubCommit' if develop else 'AndroidHubBaseCommit'] = base
        info.update(CFBundleDisplayName=name,
                    CFBundleVersion=version, CFBundleShortVersionString=version)
    (app / 'Contents/Info.plist').write_bytes(plistlib.dumps(info))
    subprocess.run(['codesign', '--force', '--deep', '--sign', '-', str(app)], check=True)
    subprocess.run(['codesign', '--verify', '--deep', '--strict', str(app)], check=True)
    return app


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination', type=Path, help='New directory for the QA app and data')
    parser.add_argument("--window-size", help="Initial content size, e.g. 1000x640")
    parser.add_argument("--present-mode", choices=PRESENT_MODES, help="Override Iced presentation for this QA bundle")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--develop", action="store_true", help="Package Develop with rendering optimizations and MMAP enabled")
    mode.add_argument("--performance", action="store_true", help="Package the branch debug binary with all performance QA features and persistent QA data")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    target = Path(os.environ.get('CARGO_TARGET_DIR', root / 'target'))
    source = target / 'debug/android-hub' if (args.performance or args.develop) else root / 'Android Hub.app/Contents/MacOS/android-hub'
    print(package(args.destination, source, args.window_size, present_mode=args.present_mode, performance=args.performance, develop=args.develop))
