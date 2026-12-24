import contextlib
import importlib.util
import io
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('docs', Path(__file__).with_name('check-docs.py'))
docs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(docs)


class DocumentationTests(unittest.TestCase):
    def test_local_and_cross_file_anchors_and_script_flags(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / 'index.md'
            other = root / 'other.md'
            other.write_text('## Đo CPU\n## Đo CPU\n<a id="manual"></a>\n')
            source.write_text(
                '# Local\n[Here](#local) [There](other.md#%C4%91o-cpu-1) [Manual](other.md#manual)\n'
                '```bash\n# No heading\npython3 -B scripts/example.py\n```\n')
            (root / 'scripts').mkdir()
            script = root / 'scripts/example.py'
            script.touch()
            result = io.StringIO()
            with patch.object(docs, 'ROOT', root), patch.object(docs, 'DOCS', [source]), \
                    contextlib.redirect_stdout(result):
                self.assertEqual(docs.main(), 0)
                script.unlink()
                other.write_text('## Đo CPU\n')
                source.write_text(source.read_text() + '[Missing](#no-heading)\n')
                self.assertEqual(docs.main(), 1)
            for missing in ('#no-heading', 'other.md#%C4%91o-cpu-1', 'other.md#manual', 'scripts/example.py'):
                self.assertIn(missing, result.getvalue())
