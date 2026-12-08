#!/usr/bin/env python3
#
# chrono-protocol
# build_sodium_mobile.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Cross-build pinned signed sodium; no device execution or global installs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile

from build_sodium_host import VERSION, SHA256, PUBLIC_KEY


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=("ios-sim", "ios-device", "android"))
    args = parser.parse_args()
    os.umask(0o077)
    root = Path(__file__).resolve().parents[1]
    archive = root / ".cache/libsodium" / ("libsodium-" + VERSION + ".tar.gz")
    if archive.is_symlink() or not archive.is_file() or hashlib.sha256(archive.read_bytes()).hexdigest() != SHA256:
        raise SystemExit("build/verify the pinned host source first; invalid source archive")
    subprocess.run(["minisign", "-P", PUBLIC_KEY, "-Vm", str(archive)], check=True)
    output = root / ".cache/sodium-mobile" / args.target
    output.parent.mkdir(parents=True, exist_ok=True)
    output.mkdir(mode=0o700)  # Refuse to overwrite an earlier success or failure.
    with tarfile.open(archive) as source:
        members = source.getmembers()
        for member in members:
            path = (output / member.name).resolve()
            if not (member.isfile() or member.isdir()) or not path.is_relative_to(output.resolve()):
                raise SystemExit("unsafe archive member")
        source.extractall(output, members=members)
    env = os.environ.copy()
    prefix = output / "install"
    if args.target in ("ios-sim", "ios-device"):
        if not env.get("DEVELOPER_DIR"):
            raise SystemExit("select a full Xcode installation via DEVELOPER_DIR")
        sdk_name = "iphonesimulator" if args.target == "ios-sim" else "iphoneos"
        triple = "arm64-apple-ios17.0-simulator" if args.target == "ios-sim" else "arm64-apple-ios17.0"
        sdk = subprocess.check_output(["xcrun", "--sdk", sdk_name, "--show-sdk-path"], env=env, text=True).strip()
        env["CC"] = subprocess.check_output(["xcrun", "--sdk", sdk_name, "--find", "clang"], env=env, text=True).strip()
        env["CFLAGS"] = f"-O2 -fPIC -target {triple} -isysroot {sdk}"
        env["LDFLAGS"] = f"-target {triple} -isysroot {sdk}"
        host = "aarch64-apple-darwin"
    else:
        ndk = Path(env["ANDROID_NDK_HOME"]).resolve()
        host_os = "darwin-x86_64" if os.uname().sysname == "Darwin" else "linux-x86_64"
        tool = ndk / "toolchains/llvm/prebuilt" / host_os / "bin"
        env.update(CC=str(tool / "aarch64-linux-android26-clang"),
                   AR=str(tool / "llvm-ar"), RANLIB=str(tool / "llvm-ranlib"),
                   CFLAGS="-O2 -fPIC -march=armv8-a+crypto",
                   LDFLAGS="-Wl,-z,max-page-size=16384")
        host = "aarch64-linux-android"
    if not shutil.which(env["CC"]):
        raise SystemExit("target compiler missing")
    commands = [["./configure", "--host=" + host, "--prefix=" + str(prefix),
                 "--disable-shared", "--enable-static", "--with-pic"],
                ["make", "-j2"], ["make", "install"]]
    for index, command in enumerate(commands):
        with (output / f"{index}-build.log").open("xb") as log:
            subprocess.run(command, cwd=output / ("libsodium-" + VERSION), env=env,
                           stdout=log, stderr=subprocess.STDOUT, check=True)
    library = prefix / "lib/libsodium.a"
    (output / "receipt.json").write_text(json.dumps({
        "version": VERSION, "target": args.target, "sourceSHA256": SHA256,
        "signatureVerified": True, "upstreamTargetTestsExecuted": False,
        "librarySHA256": hashlib.sha256(library.read_bytes()).hexdigest(),
        "flags": {key: env[key] for key in ("CFLAGS", "LDFLAGS")},
    }, indent=2) + "\n")
    print("cross-build passed; target runtime tests remain separate")


if __name__ == "__main__":
    main()
