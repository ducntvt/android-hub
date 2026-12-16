"""Exercise the local Mac hook without running Cargo or contacting a remote."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class PrePushTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name) / 'test clone'
        self.root.mkdir()
        self.run_cmd('git', 'init', '--quiet')
        scripts = self.root / 'scripts'
        scripts.mkdir()
        shutil.copyfile(Path(__file__).with_name('pre-push.sh'), scripts / 'pre-push.sh')
        (scripts / 'mac-ci.sh').write_text(
            'echo "$1" >> checked\n'
            'if read -r line; then exit 2; fi\n'
            'test ! -e fail\n'
        )

    def run_cmd(self, *args, **kwargs):
        return subprocess.run(args, cwd=self.root, text=True, capture_output=True,
                              check=kwargs.pop('check', True), **kwargs)

    def test_distinct_branch_tips_and_skips(self):
        a, b, c, zero = 'a' * 40, 'b' * 40, 'c' * 40, '0' * 40
        refs = [
            f'HEAD {a} refs/heads/feature/logs {zero}',
            f'HEAD {a} refs/heads/other {zero}',
            f'{b} {b} refs/heads/develop {a}',
            f'HEAD {c} refs/heads/main {zero}',
            f'refs/tags/v1 {c} refs/tags/v1 {zero}',
            f'(delete) {zero} refs/heads/old {b}',
        ]
        self.run_cmd('bash', 'scripts/pre-push.sh', input='\n'.join(refs) + '\n')
        self.assertEqual((self.root / 'checked').read_text().splitlines(), [a, b])

    def test_failure_blocks_push(self):
        (self.root / 'fail').touch()
        result = self.run_cmd('bash', 'scripts/pre-push.sh', check=False,
                              input=f"HEAD {'a'*40} refs/heads/develop {'0'*40}\n")
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue((self.root / 'checked').exists())
