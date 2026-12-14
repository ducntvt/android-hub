"""Exercise the release gates without contacting GitHub or tagging the checkout."""
import hashlib
import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import local_release as local
import release


class LocalReleaseTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name) / 'checkout'
        self.root.mkdir()
        root_patch = patch.object(local, 'ROOT', self.root)
        root_patch.start()
        self.addCleanup(root_patch.stop)
        self.write('Cargo.toml', '[workspace.package]\nversion = "0.1.0"\n')
        lock = ''.join(f'[[package]]\nname = "{name}"\nversion = "0.1.0"\n'
                       for name in ('android-hub', 'android-hub-domain',
                                    'android-hub-infrastructure', 'some-dep'))
        self.write('Cargo.lock', lock)
        self.write(local.NOTICES, 'Cargo.lock SHA-256: ' + hashlib.sha256(lock.encode()).hexdigest() + '\n')
        self.write('CHANGELOG.md', '# Log\n\n## Unreleased\n\n- Update.\n\n## [0.1.0] - 2025-01-01\n\n- Initial.\n')

    def write(self, path, contents):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(contents)

    def test_preview_is_read_only_and_limits_version_edits(self):
        changes, notes = local.prepare('0.2.0-beta.2', self.root)
        self.assertEqual(notes, '- Update.\n')
        self.assertEqual(release.product_version(self.root), '0.1.0')
        self.assertEqual(changes['Cargo.lock'].count('0.2.0-beta.2'), 3)
        self.assertIn('name = "some-dep"\nversion = "0.1.0"', changes['Cargo.lock'])
        self.assertIn(hashlib.sha256(changes['Cargo.lock'].encode()).hexdigest(), changes[local.NOTICES])
        for path, contents in changes.items():
            self.write(path, contents)
        self.assertEqual(local.prepare('0.2.0-beta.2', self.root), ({}, notes))
        with self.assertRaises(ValueError):
            local.prepare('0.2.0', self.root)

    def test_stale_notices_block_bump(self):
        self.write('Cargo.lock', 'changed')
        with self.assertRaisesRegex(ValueError, 'stale'):
            local.prepare('0.2.0', self.root)

    def test_pr_requires_both_pr_checks_and_unchanged_refs(self):
        checks = [dict(name=name, workflow='CI', event='pull_request', bucket='pass')
                  for name in ('macOS ARM64 checks and build', 'Android helper reproducibility')]
        checks.append(dict(name='Select main macOS checks', workflow='CI',
                           event='pull_request', bucket='skipping'))
        with patch.object(local.subprocess, 'run') as command, patch.object(local, 'gh') as gh:
            command.return_value = subprocess.CompletedProcess([], 0, json.dumps(checks))
            gh.return_value = json.dumps(dict(headRefOid='head', baseRefOid='base'))
            local.wait_for_pr('pr', 'head', 'base')
            with self.assertRaisesRegex(ValueError, 'changed'):
                local.wait_for_pr('pr', 'other', 'base')
            checks[0]['bucket'] = 'skipping'
            command.return_value = subprocess.CompletedProcess([], 0, json.dumps(checks))
            with self.assertRaisesRegex(ValueError, 'failed'):
                local.wait_for_pr('pr', 'head', 'base')
            checks[0]['bucket'] = 'fail'
            command.return_value = subprocess.CompletedProcess([], 1, json.dumps(checks))
            with self.assertRaisesRegex(ValueError, 'failed'):
                local.wait_for_pr('pr', 'head', 'base')

    def fixture(self):
        self.write('.github/workflows/release.yml', '[local-release]')
        self.write('scripts/package-release.sh', '''set -eu
cd "$(dirname "$0")/.."
mkdir -p dist/v0.1.0-macos-arm64
cd dist/v0.1.0-macos-arm64
touch Android-Hub-v0.1.0-macos-arm64.{app.zip,dmg} INSTALL.txt
shasum -a 256 * > SHA256SUMS
''')
        local.git('init', '-q', '-b', 'main')
        local.git('add', '.')
        local.git('-c', 'user.name=Test', '-c', 'user.email=test@example.invalid',
                  '-c', 'commit.gpgsign=false', 'commit', '-qm', 'fixture')
        local.git('config', 'user.name', 'Test')
        local.git('config', 'user.email', 'test@example.invalid')
        local.git('config', 'tag.gpgsign', 'false')
        remote = str(self.root.parent / 'origin.git')
        local.git('clone', '-q', '--bare', '.', remote)
        local.git('remote', 'add', 'origin', remote)
        return local.git('rev-parse', 'HEAD')

    def test_failed_parallel_mac_checks_block_tag_and_upload(self):
        sha = self.fixture()
        with patch.object(local.hybrid_ci, 'release_checks', side_effect=ValueError('mac failed')) as mac, \
                patch.object(local, 'gh') as gh:
            with self.assertRaisesRegex(ValueError, 'mac failed'):
                local.publish('0.1.0', sha, '- Initial.\n', local_checks=True)
            mac.assert_called_once_with(sha)
            gh.assert_not_called()
        self.assertFalse(local.git('tag', '--list'))

    def test_failed_upload_does_not_publish(self):
        sha = self.fixture()
        with patch.object(local, 'gh') as gh:
            gh.side_effect = [json.dumps([dict(headSha=sha, status='completed',
                                               conclusion='success', url='ci')]),
                              subprocess.CalledProcessError(1, 'gh release create')]
            with self.assertRaises(subprocess.CalledProcessError):
                local.publish('0.1.0', sha, '- Initial.\n')
            self.assertEqual(gh.call_args.args[:2], ('release', 'create'))
            self.assertEqual(gh.call_count, 2)

    def test_promotion_merges_only_checked_head(self):
        sha = self.fixture()
        local.git('fetch', '-q', 'origin', 'main')
        with patch.object(local, 'gh') as gh, patch.object(local, 'wait_for_pr') as wait:
            gh.side_effect = ['pr-url', '', json.dumps(dict(state='MERGED', mergeCommit=dict(oid='merged')))]
            self.assertEqual(local.promote('v0.1.0', 'notes'), 'merged')
            wait.assert_called_once_with('pr-url', sha, sha)
            self.assertEqual(gh.call_args_list[1].args[-2:], ('--match-head-commit', sha))

    def test_publish_uses_exact_commit_and_draft(self):
        sha = self.fixture()
        with patch.object(local, 'gh') as gh:
            for actual, conclusion in [('wrong', 'success'), (sha, 'failure')]:
                gh.return_value = json.dumps([dict(headSha=actual, status='completed',
                                                   conclusion=conclusion, url='ci')])
                with self.assertRaises(ValueError):
                    local.publish('0.1.0', sha, '- Initial.\n')
                self.assertFalse(local.git('tag', '--list'))
            gh.side_effect = [json.dumps([dict(headSha=sha, status='completed',
                                               conclusion='success', url='ci')]), 'draft', 'published']
            local.publish('0.1.0', sha, '- Initial.\n')
            self.assertIn('--draft', gh.call_args_list[-2].args)
            self.assertIn('--draft=false', gh.call_args_list[-1].args)
        self.assertEqual(local.git('rev-parse', 'v0.1.0^{commit}'), sha)
        self.assertEqual(local.git('for-each-ref', '--format=%(contents:subject)', 'refs/tags/v0.1.0'),
                         'Android Hub v0.1.0 [local-release]')
        self.assertFalse((self.root / 'dist').exists())


if __name__ == '__main__':
    unittest.main()
