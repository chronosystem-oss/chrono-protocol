#!/usr/bin/env python3
#
# chrono-protocol
# check_source_hygiene.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Check tracked/public paths and attribution lines without modifying upstream material."""
import argparse
import importlib.util
import json
from pathlib import Path
import subprocess

ROOT=Path(__file__).resolve().parents[1]

def check(root):
    root=root.resolve()
    spec=importlib.util.spec_from_file_location('chrono_public_export',root/'scripts/export_public_source.py')
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    publication=json.loads((root/'PUBLICATION.json').read_text())
    tracked=[]
    if (root/'.git').exists():
        tracked=[p for p in subprocess.check_output(['git','ls-files','-z'],cwd=root).decode().split('\0') if p]
    names=set(tracked)|set(publication['files'])
    findings=[]; scanned=0
    for name in sorted(names):
        relative=Path(name)
        if not name or relative.is_absolute() or name!=relative.as_posix() or '..' in relative.parts:
            raise ValueError('invalid source path: '+name)
        path=root/relative
        cursor=path
        while cursor!=root:
            if cursor.is_symlink():raise ValueError('source symlink refused: '+name)
            cursor=cursor.parent
        if not path.resolve().is_relative_to(root):raise ValueError('escaping source path: '+name)
        if not path.is_file():raise ValueError('missing source file: '+name)
        if module.is_ai_config_path(name):
            findings.append({'path':name,'kind':'assistant-configuration'})
            continue
        scanned+=1
        for line in module.ai_attribution_lines(path.read_bytes()):
            findings.append({'path':name,'line':line,'kind':'assistant-attribution'})
    result={'filesScanned':scanned,'trackedFiles':len(tracked),'findings':findings,
            'modifiesSourceFiles':False,'fullSecurityAudit':False,'published':False}
    if findings:raise ValueError(json.dumps(result,ensure_ascii=False))
    return result

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--root',type=Path,default=ROOT)
    print(json.dumps(check(parser.parse_args().root),ensure_ascii=False,indent=2))
