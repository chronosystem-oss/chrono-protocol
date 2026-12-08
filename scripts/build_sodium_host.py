#!/usr/bin/env python3
#
# chrono-protocol
# build_sodium_host.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Build signed, pinned libsodium for the host into an ignored private cache."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import urllib.request

VERSION = "1.0.22"
SHA256 = "adbdd8f16149e81ac6078a03aca6fc03b592b89ef7b5ed83841c086191be3349"
PUBLIC_KEY = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3"


def main():
    os.umask(0o077)
    if shutil.which("minisign") is None:
        raise SystemExit("minisign is required; no global tools will be installed")
    root = Path(__file__).resolve().parents[1] / ".cache/libsodium"
    if root.is_symlink() or (root / "build").exists() or (root / "install").exists():
        raise SystemExit("refusing a symlink or existing build/install output")
    root.mkdir(parents=True, exist_ok=True)
    archive = root / ("libsodium-" + VERSION + ".tar.gz")
    for suffix in ("", ".minisig"):
        path = Path(str(archive) + suffix)
        if not path.exists():
            urllib.request.urlretrieve("https://download.libsodium.org/libsodium/releases/" + path.name, path)
        if path.is_symlink() or not path.is_file():
            raise SystemExit("unsafe source download")
    if hashlib.sha256(archive.read_bytes()).hexdigest() != SHA256:
        raise SystemExit("source checksum mismatch")
    subprocess.run(["minisign", "-P", PUBLIC_KEY, "-Vm", str(archive)], check=True)
    build = root / "build"
    build.mkdir(mode=0o700)
    with tarfile.open(archive) as source:
        members = source.getmembers()
        for member in members:
            target = (build / member.name).resolve()
            if not (member.isfile() or member.isdir()) or not target.is_relative_to(build.resolve()):
                raise SystemExit("unsafe source archive member")
        source.extractall(build, members=members)
    work = build / ("libsodium-" + VERSION)
    prefix = root / "install"
    configure = ["./configure", "--prefix=" + str(prefix), "--disable-shared", "--enable-static"]
    # Linux cdylib linking needs PIC objects from the static dependency.
    # Darwin's already-tested configure arguments remain unchanged.
    if sys.platform.startswith("linux"):
        configure.append("--with-pic")
    commands = [configure,
                ["make", "-j2"], ["make", "check", "-j2"], ["make", "install"]]
    for index, command in enumerate(commands):
        with (root / (str(index) + "-build.log")).open("xb") as log:
            subprocess.run(command, cwd=work, stdout=log, stderr=subprocess.STDOUT, check=True)
    library = prefix / "lib/libsodium.a"
    (root / "receipt.json").write_text(json.dumps({"version": VERSION, "sourceSHA256": SHA256,
        "signatureVerified": True, "upstreamHostTestsExecuted": True,
        "librarySHA256": hashlib.sha256(library.read_bytes()).hexdigest()}, indent=2) + "\n")
    print("Set SAFETAP_SODIUM_LIB_DIR=" + str(prefix / "lib"))


if __name__ == "__main__":
    main()
