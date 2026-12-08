#!/usr/bin/env python3
#
# chrono-protocol
# runtime_notices.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Validate and copy upstream notice bytes; never provides legal approval."""
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat

MPL_SHA256 = "3f3d9e0024b1921b067d6f7f88deb4a60cbe7a78e76c64e3f1d7fc3b779b9d04"


def relative_name(value):
    if not isinstance(value, str) or not value or "\\" in value or "\0" in value:
        raise ValueError("invalid notice name")
    path = PurePosixPath(value)
    if path.is_absolute() or ".." in path.parts or str(path) != value or value == ".":
        raise ValueError("noncanonical notice name")
    return value


def read_regular(root, name):
    relative_name(name)
    if root.is_symlink() or not root.is_dir():
        raise ValueError("unsafe notice root")
    path = root
    for part in PurePosixPath(name).parts:
        path = path / part
        if path.is_symlink():
            raise ValueError("symlink notice path")
    descriptor = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(descriptor, "rb") as stream:
        if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
            raise ValueError("notice is not regular")
        return stream.read()


def tree_files(folder):
    if folder.is_symlink() or not folder.is_dir():
        raise ValueError("unsafe notice tree")
    result = set()
    for path in folder.rglob("*"):
        if path.is_symlink() or not (path.is_dir() or path.is_file()):
            raise ValueError("unsafe notice tree member")
        if path.is_file():
            result.add(relative_name(path.relative_to(folder).as_posix()))
    return result


def verify_notice_tree(folder, files):
    if not isinstance(files, dict) or not files or tree_files(folder) != set(files):
        raise ValueError("notice membership mismatch")
    for name, expected in files.items():
        if not isinstance(expected, str) or not re.fullmatch("[a-f0-9]{64}", expected):
            raise ValueError("invalid notice digest")
        if hashlib.sha256(read_regular(folder, name)).hexdigest() != expected:
            raise ValueError("notice digest mismatch")


def copy_distribution_notices(root, inventory_path, destination):
    """Return proof with files mapping, inventorySHA256 and runtimeManifestSHA256."""
    inventory_bytes = read_regular(inventory_path.parent, inventory_path.name)
    inventory = json.loads(inventory_bytes)
    if inventory.get("missingThirdPartyNoticeFiles") != [] or inventory.get("upstreamRetrievalFailures") != []:
        raise ValueError("incomplete Cargo notice inventory")
    expected = {}
    for package in inventory["packages"]:
        if not package["thirdParty"]:
            continue
        component = package["name"] + "-" + package["version"]
        if not re.fullmatch("[A-Za-z0-9_.+-]+", component) or not package["files"]:
            raise ValueError("invalid Cargo notice package")
        for item in package["files"]:
            name = "files/" + component + "/" + relative_name(item["path"])
            if name in expected:
                raise ValueError("duplicate notice declaration")
            expected[name] = item["sha256"]
    expected["files/libsodium-1.0.22/LICENSE"] = inventory["sodium"]["licenseSHA256"]
    # Only the inventoried files may enter a candidate, including upstream supplements.
    verify_notice_tree(inventory_path.parent / "files", {name[len("files/"):]: digest for name, digest in expected.items()})
    runtime = root / "notices/runtime"
    runtime_bytes = read_regular(runtime, "manifest.json")
    capsule = json.loads(runtime_bytes)
    if capsule.get("schemaVersion") != 1 or "manifest.json" in capsule["files"]:
        raise ValueError("wrong runtime notice manifest")
    runtime_files = dict(capsule["files"])
    runtime_files["manifest.json"] = hashlib.sha256(runtime_bytes).hexdigest()
    verify_notice_tree(runtime, runtime_files)
    contents = {name: read_regular(inventory_path.parent, name) for name in expected}
    if any(hashlib.sha256(data).hexdigest() != expected[name] for name, data in contents.items()):
        raise ValueError("Cargo notice changed during copy")
    contents["inventory.json"] = inventory_bytes
    mpl = read_regular(root / "notices", "MPL-2.0.txt")
    if hashlib.sha256(mpl).hexdigest() != MPL_SHA256:
        raise ValueError("official MPL text changed")
    contents["MPL-2.0.txt"] = mpl
    for name, expected_digest in runtime_files.items():
        data = read_regular(runtime, name)
        if hashlib.sha256(data).hexdigest() != expected_digest:
            raise ValueError("runtime notice changed during copy")
        contents["runtime/" + name] = data
    if destination.exists() or destination.is_symlink():
        raise ValueError("notice destination must be new")
    destination.mkdir(parents=True)
    files = {}
    for name, data in sorted(contents.items()):
        target = destination / name
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as stream:
            stream.write(data)
        files[name] = hashlib.sha256(data).hexdigest()
    verify_notice_tree(destination, files)
    return {"files": files, "inventorySHA256": hashlib.sha256(inventory_bytes).hexdigest(),
            "runtimeManifestSHA256": hashlib.sha256(runtime_bytes).hexdigest(), "legalApproval": False}
