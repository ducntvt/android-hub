"""Coordinate trusted main CI from the release Mac. Never give a public workflow runner credentials."""
import argparse
import json
import re
from pathlib import Path
import subprocess
import sys
import time

PUBLIC = 'ducntvt/android-hub'
CONTEXT = 'android-hub/trusted-mac'


def api(path, *args):
    data = subprocess.check_output(['gh', 'api', '--hostname', 'github.com', 'repos/' + path, *args],
                                   text=True, timeout=30)
    return json.loads(data) if data else {}


def status(sha, state):
    api(f'{PUBLIC}/statuses/{sha}', '-f', f'context={CONTEXT}', '-f', f'state={state}',
        '-f', 'description=Trusted macOS checks for this main commit')


def release_checks(sha):
    """Report only a locally initiated check of the exact public main tip."""
    if not re.fullmatch('[0-9a-f]{40}', sha):
        raise ValueError('Expected a full commit SHA.')
    try:
        tip = api(PUBLIC + '/git/ref/heads/main')['object']['sha']
        if tip != sha:
            raise ValueError('main changed before macOS checks started.')
        status(sha, 'pending')
    except (OSError, subprocess.SubprocessError) as error:
        print(f'Cannot signal local checks ({error}). Using GitHub-hosted CI.', file=sys.stderr)
        return
    try:
        subprocess.run(['bash', 'scripts/mac-ci.sh', sha], cwd=Path(__file__).resolve().parents[1],
                       check=True, timeout=45 * 60)
    except (OSError, subprocess.SubprocessError, KeyboardInterrupt):
        status(sha, 'failure')
        raise
    status(sha, 'success')


def route(sha):
    # Runs on GitHub Linux with read-only statuses permission. No access to the Mac.
    for attempt in range(300):
        try:
            entries = api(f'{PUBLIC}/commits/{sha}/statuses?per_page=100')
        except (OSError, subprocess.SubprocessError, json.JSONDecodeError):
            return 'hosted'
        state = next((s['state'] for s in entries if s['context'] == CONTEXT
                      and s['creator']['login'] == 'ducntvt'), None)
        if state == 'success':
            return 'trusted'
        if state == 'failure':
            raise ValueError('Trusted macOS checks failed.')
        if state == 'error' or (state is None and attempt >= 4):
            return 'hosted'
        time.sleep(5 if state is None else 10)
    return 'hosted'


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('sha')
    args = parser.parse_args()
    print('mac=' + route(args.sha))
