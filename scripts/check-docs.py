#!/usr/bin/env python3
"""Check maintained docs' local links, script references and bash example syntax.

Never execute examples, call the network, or validate historical runtime artifacts.
Run from any directory; exit nonzero on broken maintained documentation.
"""
from functools import cache
import re
import subprocess
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
DOCS = [
    *ROOT.glob('*.md'),
    *ROOT.joinpath('docs').rglob('*.md'),
    ROOT / 'tools/metrics/README.md',
    ROOT / 'tests/android-input/README.md',
    ROOT / 'crates/desktop/assets/README.md',
    ROOT / 'crates/infrastructure/resources/README.md',
]


def prose_only(source):
    return re.sub(r'^[ \t]*`{3}[^\n]*\n.*?^[ \t]*`{3}[ \t]*$', '\n', source, flags=re.M | re.S)


@cache
def anchors(path):
    """ATX headings and explicit HTML anchors used by the repository."""
    prose = prose_only(path.read_text())
    ids = set(re.findall(r'<a\b[^>]*\b(?:id|name)=["\']([^"\']+)', prose))
    counts = {}
    for heading in re.findall(r'^#{1,6}[ \t]+(.+)$', prose, re.M):
        text = re.sub(r'\[([^]]+)\]\([^)]+\)', r'\1', heading)
        slug = re.sub(r'[^\w -]', '', text.strip().lower()).replace(' ', '-')
        index = counts.get(slug, 0)
        anchor = slug
        while anchor in ids:
            index += 1
            anchor = f'{slug}-{index}'
        counts[slug] = index
        ids.add(anchor)
    return ids


def script_paths(source):
    return re.findall(r'\b(?:bash|python3)(?:[ \t]+-[\w-]+)*[ \t]+(scripts/[\w.-]+)', source)


def main():
    anchors.cache_clear()
    errors = []
    for path in sorted(set(DOCS)):
        label = str(path.relative_to(ROOT))
        source = path.read_text()
        prose = prose_only(source)
        links = re.findall(r'\]\(([^)]+)\)', prose)
        links += re.findall(r'<img\b[^>]*\bsrc=[\'"]([^\'"]+)', prose)
        for target in links:
            target = target.strip().strip('<>')
            parsed = urlsplit(target)
            if parsed.scheme or parsed.netloc:
                continue
            local = path.parent / unquote(parsed.path) if parsed.path else path
            if not local.exists():
                errors.append(f'{label}: missing local link {target}')
            elif parsed.fragment and local.suffix == '.md' and unquote(parsed.fragment) not in anchors(local.resolve()):
                errors.append(f'{label}: missing anchor {target}')
        for script in script_paths(source):
            if not (ROOT / script).is_file():
                errors.append(f'{label}: missing script {script}')
        for index, example in enumerate(re.findall(r'```(?:bash|sh)\n(.*?)```', source, re.S), 1):
            result = subprocess.run(['bash', '-n'], input=example, text=True, capture_output=True)
            if result.returncode:
                errors.append(f'{label}: shell example {index}: {result.stderr.strip()}')
    if errors:
        print('\n'.join(errors))
        return 1
    print(f'Documentation checks passed ({len(set(DOCS))} files; no examples executed).')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
