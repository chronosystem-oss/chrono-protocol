#!/usr/bin/env python3
#
# chrono-protocol
# export_public_source.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Create a new allowlisted source snapshot without private Git history or caches.

Pattern guards are bounded checks, not a complete secret/security audit.
"""
import argparse
import hashlib
import fnmatch
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import uuid

PATTERNS = {
    'private-key-marker': rb'-----BEGIN (?:RSA |EC |OPENSSH |DSA |ENCRYPTED )?PRIVATE KEY-----',
    'aws-access-key': rb'\b(?:AKIA|ASIA)[A-Z0-9]{16}\b',
    'github-token': rb'\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,})\b',
    'google-key': rb'\bAIza[0-9A-Za-z_-]{30,}\b',
    'slack-token': rb'\bxox[baprs]-[0-9A-Za-z-]{20,}\b',
    'developer-home': rb'/(?:Users|home)/[^/\s]+/',
}
RESTRICTED_SUFFIXES = {
    '.pem', '.key', '.p8', '.p12', '.pfx', '.jks', '.keystore', '.mobileprovision',
    '.provisionprofile', '.cer', '.der', '.ipa', '.apk', '.aar', '.a', '.so', '.dylib',
}
# The export's own receipt. The public repository tracks it, but it is never
# an input: every export writes a fresh one.
RECEIPT = 'EXPORT-MANIFEST.json'
RESTRICTED_PARTS = {'.git', '.cache', 'target', '.claude', '.idea', '.vscode', 'node_modules', '.build', '.swiftpm', '.gradle'}


AI_CONFIG_NAMES = {
    'agents.md', 'agents.override.md', 'agent.md', 'skill.md', 'claude.md', 'claude.local.md', 'gemini.md',
    'opencode.json', 'opencode.jsonc',
    'copilot-instructions.md', '.cursorrules', '.cursorignore', '.windsurfrules', '.mcp.json',
}
AI_CONFIG_DIRS = {'.agents', '.skills', '.claude', '.codex', '.cursor', '.windsurf', '.continue',
                  '.roo', '.kilocode', '.opencode', '.gemini'}
AI_CONFIG_SUFFIXES = ('.instructions.md', '.prompt.md', '.agent.md', '.chatmode.md')
AI_NAMES = re.compile(r'(?i)\b(?:copilot|claude|codex|chatgpt|openai|anthropic|gemini|cursor|windsurf|aider)\b')
ATTRIBUTION = re.compile(
    r"(?i)^\s*(?:(?://|#|\*|<!--|-)\s*)*[\"']?"
    r"(?:created\s+by|generated\s+(?:by|with)|co-authored-by|signed-off-by|authors?|copyright|作成者|作者|生成者)"
    r"(?:\b|(?=[：:]))")


def is_ai_config_path(name):
    parts = tuple(p.lower() for p in Path(name).parts)
    if not parts:
        return False
    if parts[-1] in AI_CONFIG_NAMES or parts[-1].endswith(AI_CONFIG_SUFFIXES):
        return True
    if any(p in AI_CONFIG_DIRS or fnmatch.fnmatchcase(p, '.aider*') for p in parts):
        return True
    return any(parts[i] == '.github' and parts[i+1] in {'agents', 'instructions', 'prompts', 'chatmodes', 'skills', 'copilot'}
               for i in range(len(parts)-1))


def ai_attribution_lines(data):
    # Check attribution/author lines, not ordinary identifiers such as IO Cursor.
    return [i for i, line in enumerate(data.decode('utf-8', errors='replace').splitlines(), 1)
            if ATTRIBUTION.search(line) and AI_NAMES.search(line)]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def checked_file(root, name, fixture_hashes):
    path = Path(name)
    if not name or name != path.as_posix() or path.is_absolute() or any(p in ('.', '..') for p in path.parts):
        raise ValueError('invalid public path')
    if is_ai_config_path(name):
        raise ValueError('assistant configuration refused: ' + name)
    if Path(name).parts[:2] == ('.github', 'workflows'):
        # CI runs locally (scripts/ci_linux.sh); hosted workflows are never published.
        raise ValueError('hosted CI workflow refused: ' + name)
    if any(p in RESTRICTED_PARTS or p.startswith('.env') for p in path.parts):
        raise ValueError('private/cache path refused: ' + name)
    target = root / path
    cursor = target
    while cursor != root:
        if cursor.is_symlink():
            raise ValueError('symlink refused: ' + name)
        cursor = cursor.parent
    if not target.is_file() or not target.resolve().is_relative_to(root):
        raise ValueError('missing or escaping public input: ' + name)
    data = target.read_bytes()
    if ai_attribution_lines(data):
        raise ValueError('assistant attribution refused: ' + name)
    exception = fixture_hashes.get(name)
    if exception is not None and sha(data) != exception:
        raise ValueError('public upstream fixture changed: ' + name)
    if path.suffix.lower() in RESTRICTED_SUFFIXES and exception is None:
        raise ValueError('key/binary artifact refused: ' + name)
    for category, pattern in PATTERNS.items():
        if re.search(pattern, data) and exception is None:
            raise ValueError('public input rejected (' + category + '): ' + name)
    return data


def public_inputs(root):
    root = root.resolve(strict=True)
    manifest = json.loads((root / 'PUBLICATION.json').read_text())
    names = manifest['files']
    if manifest['schemaVersion'] != 1 or not names or len(names) != len(set(names)):
        raise ValueError('invalid publication membership')
    private_names = set(manifest.get('repositoryOnlyFiles', []))
    if set(names) & private_names:
        raise ValueError('repository-only file selected')
    if (root / '.git').exists():
        tracked = subprocess.check_output(['git', 'ls-files', '-z'], cwd=root).decode().split('\0')
        unknown = {n for n in tracked if n and (root / n).is_file()} - set(names) - private_names - {RECEIPT}
        if unknown:
            raise ValueError('tracked files require explicit classification: ' + ', '.join(sorted(unknown)))
    return {name: checked_file(root, name, manifest.get('publicFixtureSHA256', {})) for name in names}


def copy_public_subtree(root, prefix, destination):
    """Copy only verified source membership, never local ignored files, into a fresh directory."""
    relative = Path(prefix)
    if relative.is_absolute() or prefix != relative.as_posix() or '..' in relative.parts:
        raise ValueError('invalid source prefix')
    inputs = public_inputs(root)
    selected = {name[len(prefix)+1:]: data for name, data in inputs.items() if name.startswith(prefix + '/')}
    if not selected:
        raise ValueError('empty public source subtree')
    if destination.exists() or destination.is_symlink():
        raise ValueError('source subtree output must be fresh')
    destination.mkdir(parents=True)
    for name, data in selected.items():
        target = destination / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    return {name: sha(data) for name, data in sorted(selected.items())}


def export(root, destination):
    root = root.resolve(strict=True)
    destination = destination.absolute()
    if destination.exists() or destination.is_symlink():
        raise ValueError('output must be fresh')
    if destination.is_relative_to(root) and not destination.is_relative_to(root / '.cache/public-source'):
        raise ValueError('in-repository output must use ignored .cache/public-source')
    inputs = public_inputs(root)
    destination.parent.mkdir(parents=True, exist_ok=True)
    staging = Path(tempfile.mkdtemp(prefix='.public-source-', dir=destination.parent))
    try:
        for name, data in inputs.items():
            target = staging / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
        receipt = {
            'schemaVersion': 1, 'files': {name: sha(data) for name, data in sorted(inputs.items())},
            'containsGitHistory': False, 'containsBuildArtifacts': False,
            'patternGuardsPassed': True, 'fullSecretScanOrSecurityAudit': False, 'published': False,
        }
        (staging / RECEIPT).write_text(json.dumps(receipt, indent=2) + '\n')
        staging.rename(destination)
    finally:
        if staging.exists():
            shutil.rmtree(staging)
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    output = args.output or args.root / '.cache/public-source' / uuid.uuid4().hex
    receipt = export(args.root, output)
    print(json.dumps({'output': str(output), 'files': len(receipt['files']), 'published': False}))


if __name__ == '__main__':
    main()
