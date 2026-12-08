#!/usr/bin/env python3
#
# chrono-protocol
# package_docs.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Prepare seven local README editions with future versioned source-reference links.

All input bytes come from one guarded public_inputs snapshot. No remote resource
is read, created or claimed live. Fenced examples are not rewritten.
"""
import hashlib
import json
from pathlib import Path, PurePosixPath
import posixpath
import re
import tempfile
from urllib.parse import quote, unquote, urlsplit

from export_public_source import public_inputs

LOCALES = ('en', 'ja', 'fr', 'es', 'ar', 'zh-Hans', 'zh-Hant')
PREFIXES = {'packages/web', 'packages/apple'}
INLINE = re.compile(
    r'(?P<open>!?\[[^\]\n]*\]\()'
    r'(?P<url><[^>\n]+>|(?:[^\s()\\]|\\.|\([^()\n]*\))+)'
    r'(?P<close>(?:[ \t]+(?:"[^"\n]*"|\'[^\'\n]*\'|\([^()\n]*\)))?[ \t]*\))')
REFERENCE = re.compile(r'(?m)^(?P<open> {0,3}\[[^\]\n]+\]:[ \t]*)(?P<url><[^>\n]+>|[^\s]+)')
FENCE = re.compile(r'^ {0,3}(`{3,}|~{3,})([^\r\n]*)(?:\r?\n)?$')


def _sha(data):
    return hashlib.sha256(data).hexdigest()


def _url_basis(inputs, version):
    if not isinstance(version, str) or not re.fullmatch(r'\d+\.\d+\.\d+(?:-[A-Za-z0-9]+(?:[.-][A-Za-z0-9]+)*)?', version):
        raise ValueError('invalid package documentation version')
    try:
        config = json.loads(inputs['release/targets.json'])
        owner, name = config['repository']['owner'], config['repository']['name']
        if config['schemaVersion'] != 1 or config['version'] != version:
            raise ValueError('documentation version must match reviewed targets')
        if not isinstance(owner, str) or not re.fullmatch(r'[A-Za-z0-9](?:[A-Za-z0-9-]{0,37}[A-Za-z0-9])?', owner):
            raise ValueError('invalid documentation repository owner')
        if not isinstance(name, str) or not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,99}', name):
            raise ValueError('invalid documentation repository name')
    except (KeyError, TypeError, json.JSONDecodeError) as error:
        raise ValueError('invalid reviewed documentation targets') from error
    return owner, name, 'https://github.com/' + owner + '/' + name + '/blob/v' + version + '/'


def _rewrite_url(url, source, readmes, inputs, basis):
    angled = url.startswith('<') and url.endswith('>')
    value = url[1:-1] if angled else url
    parts = urlsplit(value)
    # Existing external links and same-page anchors remain byte-for-byte unchanged.
    if parts.scheme or parts.netloc or value.startswith('#') or not parts.path:
        return url
    path = unquote(parts.path)
    if '\\' in path or any(ord(char) < 32 for char in path) or path.startswith('/'):
        raise ValueError('unsafe package documentation link: ' + source)
    resolved = posixpath.normpath(posixpath.join(posixpath.dirname(source), path))
    if resolved == '..' or resolved.startswith('../') or resolved.startswith('/'):
        raise ValueError('escaping package documentation link: ' + source)
    if resolved not in inputs:
        raise ValueError('missing or unallowlisted package documentation target: ' + resolved)
    suffix = ('?' + parts.query if parts.query else '') + ('#' + parts.fragment if parts.fragment else '')
    rewritten = PurePosixPath(resolved).name + suffix if resolved in readmes else basis + quote(resolved, safe='/') + suffix
    return '<' + rewritten + '>' if angled else rewritten


def _rewrite(text, source, readmes, inputs, basis):
    result = []
    pending = []
    fence = None
    def flush():
        if not pending:
            return
        prose = ''.join(pending)
        def replace(match):
            return match['open'] + _rewrite_url(match['url'], source, readmes, inputs, basis) + match['close']
        prose = INLINE.sub(replace, prose)
        prose = REFERENCE.sub(lambda m: m['open'] + _rewrite_url(m['url'], source, readmes, inputs, basis), prose)
        result.append(prose); pending.clear()
    for line in text.splitlines(keepends=True):
        marker = FENCE.match(line)
        if fence is not None:
            result.append(line)
            if re.fullmatch(r' {0,3}' + re.escape(fence[0]) + '{' + str(fence[1]) + r',}[ \t]*(?:\r?\n)?', line):
                fence = None
        elif marker:
            flush(); result.append(line); fence = (marker[1][0], len(marker[1]))
        else:
            pending.append(line)
    flush()
    return ''.join(result)


def _owned_destination(root, destination):
    destination = Path(destination)
    if '..' in destination.parts:
        raise ValueError('escaping package documentation destination refused')
    destination = destination.absolute()
    # Do not replace source-tree files. Builders use fresh UUID-owned .cache dirs.
    if destination.is_relative_to(root) and not destination.is_relative_to(root / '.cache'):
        raise ValueError('documentation output must not replace repository source')
    for path in (destination, *destination.parents):
        if path.is_symlink():
            raise ValueError('symlink package documentation destination refused')
    if destination.exists() and not destination.is_dir():
        raise ValueError('package documentation destination must be a directory')
    return destination


def prepare_package_docs(root, prefix, destination, version):
    """Copy/render only the seven approved package READMEs into an owned output.

    Existing README files are accepted only when identical to the snapshot source
    or expected rendering, allowing builders to refine a previously copied tree.
    This function does not certify repository/tag availability or publication.
    """
    root = Path(root).resolve(strict=True)
    if prefix not in PREFIXES:
        raise ValueError('unsupported package documentation prefix')
    inputs = public_inputs(root)
    owner, name, basis = _url_basis(inputs, version)
    readmes = {prefix + '/README' + ('' if locale == 'en' else '.' + locale) + '.md' for locale in LOCALES}
    selected = {path for path in inputs if posixpath.dirname(path) == prefix and PurePosixPath(path).name.startswith('README') and path.endswith('.md')}
    if selected != readmes:
        raise ValueError('exact seven-locale package README membership required')
    destination = _owned_destination(root, destination)
    rendered = {}
    receipt = {}
    for source in sorted(readmes):
        data = inputs[source]
        output = _rewrite(data.decode('utf-8'), source, readmes, inputs, basis).encode('utf-8')
        basename = PurePosixPath(source).name
        target = destination / basename
        if target.is_symlink() or (target.exists() and (not target.is_file() or target.read_bytes() not in (data, output))):
            raise ValueError('unowned package README output refused: ' + basename)
        rendered[basename] = output
        receipt[basename] = {'source': source, 'sourceSHA256': _sha(data), 'renderSHA256': _sha(output)}
    # Validate every page/target before creating or changing any README output.
    destination.mkdir(parents=True, exist_ok=True)
    for basename, data in rendered.items():
        temporary = None
        try:
            with tempfile.NamedTemporaryFile(prefix='.readme-', dir=destination, delete=False) as stream:
                stream.write(data); temporary = Path(stream.name)
            temporary.replace(destination / basename)
        finally:
            if temporary is not None and temporary.exists():
                temporary.unlink()
    return {'schemaVersion': 1, 'sourcePrefix': prefix, 'locales': list(LOCALES),
            'version': version, 'repository': {'owner': owner, 'name': name},
            'urlBasis': basis, 'files': receipt, 'sourceTagLinksAreFutureReferences': True,
            'remoteLinksVerified': False, 'networkRequests': 0, 'published': False}
