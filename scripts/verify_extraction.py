#!/usr/bin/env python3
#
# chrono-protocol
# verify_extraction.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Check recorded extracted bytes/follow-up changes and fixture boundaries.

This is a packaging guard, not a full secret scanner or a security audit.
"""
import hashlib
import json
from pathlib import Path
import re


def contained(root, relative):
    path = Path(relative)
    if path.is_absolute() or ".." in path.parts:
        raise ValueError("non-local manifest path")
    target = root / path
    if target.is_symlink() or not target.resolve().is_relative_to(root.resolve()):
        raise ValueError("symlink or escaping path")
    return target


def verify(root):
    manifest = json.loads((root / "provenance/SOURCE-MANIFEST.json").read_text())
    records = manifest["files"]
    if len(records) < 200:
        raise ValueError("incomplete extraction")
    names = [record["destination"] for record in records]
    if len(names) != len(set(names)):
        raise ValueError("duplicate manifest paths")
    changed = set()
    for record in records:
        path = contained(root, record["destination"])
        if not path.is_file():
            raise ValueError("missing extracted file: " + record["destination"])
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if digest != record["destinationSHA256"]:
            raise ValueError("extracted bytes changed: " + record["destination"])
        if digest != record["sourceSHA256"]:
            changed.add(record["destination"])
    if changed != set(manifest["modifiedFiles"]):
        raise ValueError("unrecorded source changes")
    includes = 0
    for path in (root / "core").rglob("*.rs"):
        if "target" in path.parts:
            continue
        for value in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"', path.read_text()):
            target = (path.parent / value).resolve()
            if not target.is_relative_to(root.resolve()) or not target.is_file():
                raise ValueError("non-local/missing literal fixture: " + str(path.relative_to(root)))
            includes += 1
    return {"files": len(records), "modifiedFiles": len(changed),
            "relocatedRustFiles": sum(name.endswith(".rs") for name in changed),
            "literalIncludesChecked": includes, "packagingVerified": True,
            "fullSecretScanOrSecurityAudit": False}


if __name__ == "__main__":
    print(json.dumps(verify(Path(__file__).resolve().parents[1]), indent=2))
