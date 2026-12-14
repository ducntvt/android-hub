"""Prepare or publish Android Hub from an Apple Silicon Mac. Default is a preview."""
import argparse
import concurrent.futures
import datetime
import hashlib
import json
import os
import platform
import subprocess
import tempfile
import time
from pathlib import Path

import release
import hybrid_ci

ROOT = release.ROOT
REPO = 'ducntvt/android-hub'
NOTICES = 'crates/desktop/assets/THIRD-PARTY-NOTICES.txt'


def require(condition, message):
    if not condition:
        raise ValueError(message)


def run(*args, cwd=None, **kwargs):
    subprocess.run(args, cwd=cwd or ROOT, check=True, **kwargs)


def git(*args):
    return release.git(ROOT, *args)


def gh(*args):
    return subprocess.check_output(['gh', *args, '--repo', f'github.com/{REPO}'],
                                   cwd=ROOT, text=True).strip()


def prepare(version, root):
    """Return the exact metadata edits. Never resolve or upgrade dependencies."""
    current = release.product_version(root)
    manifest = (root / 'Cargo.toml').read_text()
    lock = (root / 'Cargo.lock').read_text()
    notices = (root / NOTICES).read_text()
    log = (root / 'CHANGELOG.md').read_text()
    digest = 'Cargo.lock SHA-256: ' + hashlib.sha256(lock.encode()).hexdigest()
    require(digest in notices.splitlines()[:3], 'Review stale third-party notices before release.')
    if current == version:
        return {}, release.release_notes(log, version)
    release.validate_version(version)
    old = f'version = "{current}"'
    new = f'version = "{version}"'
    require(manifest.count(old) == 1, 'Unexpected workspace version layout.')
    for name in ('android-hub', 'android-hub-domain', 'android-hub-infrastructure'):
        entry = f'name = "{name}"\n'
        require(lock.count(entry + old) == 1, f'Unexpected lock entry for {name}.')
        lock = lock.replace(entry + old, entry + new)
    require(log.count('\n## Unreleased\n') == 1, 'Expected one Unreleased section.')
    require(f'\n## [{version}]' not in log, 'Changelog already contains the requested version.')
    date = min(datetime.date.today(), datetime.datetime.now(datetime.timezone.utc).date())
    log = log.replace('\n## Unreleased\n', f'\n## Unreleased\n\n## [{version}] - {date}\n')
    changes = {
        'Cargo.toml': manifest.replace(old, new),
        'Cargo.lock': lock,
        NOTICES: notices.replace(digest, 'Cargo.lock SHA-256: ' + hashlib.sha256(lock.encode()).hexdigest(), 1),
        'CHANGELOG.md': log,
    }
    return changes, release.release_notes(log, version)


def wait_for_pr(pr, head, base):
    required = {'macOS ARM64 checks and build', 'Android helper reproducibility'}
    for _ in range(360):
        result = subprocess.run(
            ['gh', 'pr', 'checks', pr, '--repo', f'github.com/{REPO}',
             '--json', 'workflow,name,bucket,event'], cwd=ROOT, capture_output=True, text=True)
        if result.returncode not in (0, 1, 8) or not result.stdout.strip():
            if 'no checks reported' in result.stderr:
                time.sleep(10)
                continue
            raise ValueError(result.stderr or 'Cannot read PR checks.')
        checks = [item for item in json.loads(result.stdout)
                  if item['event'] == 'pull_request' and item['workflow'] == 'CI'
                  and not (item['name'] == 'Select main macOS checks' and item['bucket'] == 'skipping')]
        require(all(item['bucket'] in ('pass', 'pending') for item in checks), f'Check failed: {pr}')
        if required <= {item['name'] for item in checks} and all(item['bucket'] == 'pass' for item in checks):
            refs = json.loads(gh('pr', 'view', pr, '--json', 'headRefOid,baseRefOid'))
            require(refs == {'headRefOid': head, 'baseRefOid': base}, 'PR changed during CI.')
            return
        time.sleep(10)
    raise ValueError('PR checks timed out.')


def wait_for_main(sha):
    print(f'Waiting for main CI at {sha} ...', flush=True)
    for _ in range(360):
        runs = json.loads(gh('run', 'list', '--workflow', 'ci.yml', '--commit', sha,
                             '--branch', 'main', '--event', 'push', '--limit', '1',
                             '--json', 'status,conclusion,url,headSha'))
        if runs:
            job = runs[0]
            require(job['headSha'] == sha, 'Unexpected CI commit.')
            if job['status'] == 'completed':
                require(job['conclusion'] == 'success', f"CI failed: {job['url']}")
                print(job['url'])
                return
        time.sleep(10)
    raise ValueError('CI did not complete within one hour. Check GitHub Actions.')


def check_remote(tag):
    for options in [(), ('--push',)]:
        url = git('remote', 'get-url', '--all', *options, 'origin')
        require(url.removesuffix('.git') in (f'https://github.com/{REPO}', f'git@github.com:{REPO}'),
                'Unexpected origin URL.')
    require(not git('ls-remote', 'origin', f'refs/tags/{tag}'), f'{tag} already exists remotely.')
    require(not json.loads(gh('release', 'list', '--limit', '100', '--json', 'tagName',
                              '--jq', f'[.[] | select(.tagName == "{tag}")]')),
            'Release or draft already exists.')
    run('git', 'fetch', '--no-tags', 'origin', 'main', 'develop')


def promote(tag, notes):
    head = git('rev-parse', 'HEAD')
    base = git('rev-parse', 'origin/main')
    run('git', 'push', '--no-follow-tags', 'origin', f'{head}:refs/heads/develop')
    pr = gh('pr', 'create', '--base', 'main', '--head', 'develop', '--title',
            f'Android Hub {tag}', '--body', notes)
    print(pr, flush=True)
    wait_for_pr(pr, head, base)
    require(git('ls-remote', 'origin', 'refs/heads/main').split()[0] == base,
            'main advanced. Review the PR again.')
    gh('pr', 'merge', pr, '--merge', '--match-head-commit', head)
    merged = json.loads(gh('pr', 'view', pr, '--json', 'state,mergeCommit'))
    require(merged['state'] == 'MERGED', 'Merge pending. Resume on main with --publish.')
    return merged['mergeCommit']['oid']


def publish(version, sha, notes, *, local_checks=False):
    tag = f'v{version}'
    run('git', 'fetch', '--no-tags', 'origin', 'main')
    require(git('rev-parse', 'origin/main') == sha, 'Unexpected main tip.')
    require(git('rev-parse', f'{sha}^{{tree}}') == git('rev-parse', 'HEAD^{tree}'),
            'Merge changed the release tree. Review main before publishing.')
    with tempfile.TemporaryDirectory(prefix='android-hub-release-') as tmp:
        # Use committed files only. Keep compiled dependencies between releases.
        source = Path(tmp, 'source')
        run('git', 'clone', '--quiet', '--local', '--no-hardlinks', '--no-checkout', str(ROOT), str(source))
        run('git', 'checkout', '--quiet', '--detach', sha, cwd=source)
        require(release.product_version(source) == version and
                release.release_notes((source / 'CHANGELOG.md').read_text(), version) == notes,
                'Release metadata changed.')
        require('[local-release]' in (source / '.github/workflows/release.yml').read_text(),
                'Merge the local release workflow before publishing.')
        with concurrent.futures.ThreadPoolExecutor(max_workers=1) as pool:
            checks = pool.submit(hybrid_ci.release_checks, sha) if local_checks else None
            run('bash', 'scripts/package-release.sh', cwd=source,
                env={**os.environ, 'CARGO_TARGET_DIR': str(ROOT / 'target'), 'CARGO_BUILD_JOBS': '2'})
            if checks:
                checks.result()
        assets = source / 'dist' / f'{tag}-macos-arm64'
        wait_for_main(sha)
        run('shasum', '-a', '256', '-c', 'SHA256SUMS', cwd=assets)
        require(git('ls-remote', 'origin', 'refs/heads/main').split()[0] == sha,
                'main advanced during packaging.')
        ref = f'refs/tags/{tag}'
        subject = f'Android Hub {tag} [local-release]'
        run('git', 'tag', '-a', tag, sha, '-m', subject)
        require(git('for-each-ref', '--format=%(contents:subject)', ref) == subject,
                'Unexpected tag message. Refusing to trigger a second publisher.')
        run('git', 'push', '--no-follow-tags', 'origin', f'{ref}:{ref}')
        name = f'Android-Hub-{tag}-macos-arm64'
        files = [assets / f'{name}.app.zip', assets / f'{name}.dmg',
                 assets / 'INSTALL.txt', assets / 'SHA256SUMS']
        flags = ['--prerelease', '--latest=false'] if '-' in version else []
        gh('release', 'create', tag, '--verify-tag', '--draft', '--title',
           f'Android Hub {tag}', '--notes', notes, *flags, *files)
        print(gh('release', 'edit', tag, '--draft=false', *flags))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('version', help='Cargo version without v')
    parser.add_argument('--hosted', action='store_true', help='use only hosted CI for main')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--prepare', action='store_true', help='write metadata only')
    mode.add_argument('--ship', action='store_true',
                      help='commit metadata on develop, push, open and merge PR, publish')
    mode.add_argument('--publish', action='store_true', help='publish already prepared main')
    args = parser.parse_args()
    version = args.version
    tag = f'v{version}'
    try:
        release.validate_version(version)
        require(not git('tag', '--list', tag), f'{tag} already exists locally.')
        changes, notes = prepare(version, ROOT)
        print(f'{tag} — {", ".join(changes) or "metadata ready"}\n{notes}', flush=True)
        if args.prepare:
            for path, contents in changes.items():
                (ROOT / path).write_text(contents)
            return
        if not (args.ship or args.publish):
            print('Preview only. No files, Git refs or GitHub releases changed.')
            return
        branch = 'develop' if args.ship else 'main'
        require(platform.system() == 'Darwin' and platform.machine() == 'arm64', 'Requires Apple Silicon.')
        require(git('branch', '--show-current') == branch and not git('status', '--porcelain'),
                f'Requires a clean {branch} checkout.')
        require(args.ship or not changes, 'Prepare the version on develop first.')
        require('[local-release]' in (ROOT / '.github/workflows/release.yml').read_text(),
                'Missing local release workflow.')
        check_remote(tag)
        require(git('rev-parse', 'HEAD') == git('rev-parse', f'origin/{branch}'),
                f'Synchronize {branch} with origin first.')
        if args.ship:
            run('git', 'merge-base', '--is-ancestor', 'origin/main', 'HEAD')
            if changes:
                for path, contents in changes.items():
                    (ROOT / path).write_text(contents)
                run('cargo', 'metadata', '--locked', '--filter-platform', 'aarch64-apple-darwin',
                    '--format-version', '1',
                    stdout=subprocess.DEVNULL)
                run('git', 'commit', '-m', f'chore: prepare {tag}', '--', *changes)
            sha = promote(tag, notes)
        else:
            sha = git('rev-parse', 'HEAD')
        publish(version, sha, notes, local_checks=args.ship and not args.hosted)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f'Release stopped: {error}\nInspect branch, PR, tag and draft before retrying.\n')


if __name__ == '__main__':
    main()
