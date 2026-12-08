#!/usr/bin/env python3
#
# chrono-protocol
# build_mobile_probes.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Build isolated dummy probes plus native libraries; no device execution."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import uuid


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=("ios-sim", "ios-device", "android"))
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    env = os.environ.copy()
    if not env.get("SAFETAP_SODIUM_LIB_DIR") or not env.get("CARGO_TARGET_DIR"):
        raise SystemExit("explicit verified target sodium and build output directory required")
    if os.uname().sysname == "Darwin":
        if not env.get("DEVELOPER_DIR") or not env.get("MACOSX_DEPLOYMENT_TARGET"):
            raise SystemExit("explicit full Xcode and host deployment target required")
        env["CARGO_PROFILE_RELEASE_STRIP"] = "none"
    target_config = []
    if args.target in ("ios-sim", "ios-device"):
        target = "aarch64-apple-ios-sim" if args.target == "ios-sim" else "aarch64-apple-ios"
        env["IPHONEOS_DEPLOYMENT_TARGET"] = "17.0"
        sdk_name = "iphonesimulator" if args.target == "ios-sim" else "iphoneos"
        sdk = subprocess.check_output(["xcrun", "--sdk", sdk_name, "--show-sdk-path"], env=env, text=True).strip()
        clang = subprocess.check_output(["xcrun", "--sdk", sdk_name, "--find", "clang"], env=env, text=True).strip()
        target_key = target.upper().replace("-", "_")
        linker_key = "CARGO_TARGET_" + target_key + "_LINKER"
        if env.get(linker_key, clang) != clang or env.get("CARGO_TARGET_" + target_key + "_RUSTFLAGS"):
            raise SystemExit("review conflicting Apple target linker/flags")
        env[linker_key] = clang
        # Array-valued CLI configuration preserves SDK paths containing spaces.
        # Rust1.99's final dylib link must not inherit the host CLT sysroot.
        target_config = ["--config", "target." + target + ".rustflags=" + json.dumps(
            ["-C", "link-arg=-isysroot", "-C", "link-arg=" + sdk])]
    else:
        target = "aarch64-linux-android"
        host = "darwin-x86_64" if os.uname().sysname == "Darwin" else "linux-x86_64"
        ndk = Path(env["ANDROID_NDK_HOME"]) / "toolchains/llvm/prebuilt" / host / "bin"
        env["CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"] = str(ndk / "aarch64-linux-android26-clang")
        env["CC_aarch64_linux_android"] = env["CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"]
        env["AR_aarch64_linux_android"] = str(ndk / "llvm-ar")
        flags = "-C link-arg=-Wl,-z,max-page-size=16384"
        if env.get("CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS", flags) != flags:
            raise SystemExit("review conflicting Android linker flags")
        env["CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS"] = flags
    output = root / ".cache/mobile-probes" / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    artifacts = []
    for component, manifest, package, example in [
        ("mls", "core/e2ee-mls/Cargo.toml", "chrono-protocol-mls-ffi", "chrono_mls_interop"),
        ("media", "core/e2ee-media/Cargo.toml", "chrono-protocol-media", "chrono_media_interop"),
    ]:
        command = ["cargo", "build", "--release", "--locked", "--target", target,
                   "--manifest-path", str(root / manifest), "-p", package] + target_config
        built = subprocess.run(command + ["--example", example, "--message-format=json"],
                               cwd=root, env=env, text=True, capture_output=True)
        (output / (component + "-example-build.jsonl")).write_text(built.stdout)
        (output / (component + "-example-build.log")).write_text(built.stderr)
        built.check_returncode()
        values = [json.loads(line) for line in built.stdout.splitlines()]
        matches = [value["executable"] for value in values
                   if value.get("reason") == "compiler-artifact" and value.get("executable")
                   and value.get("target", {}).get("name") == example
                   and value["target"].get("kind") == ["example"]]
        if len(matches) != 1:
            raise ValueError("one exact probe executable required")
        probe = output / (component + "-probe")
        shutil.copyfile(matches[0], probe)
        probe.chmod(0o700)
        artifacts.append({"component": component, "executable": str(probe),
                          "sha256": hashlib.sha256(probe.read_bytes()).hexdigest()})
        # Seal separate library outputs after examples, with the same target flags.
        with (output / (component + "-library-build.log")).open("xb") as log:
            subprocess.run(command + ["--lib"], cwd=root, env=env,
                           stdout=log, stderr=subprocess.STDOUT, check=True)
    (output / "receipt.json").write_text(json.dumps({"target": target, "probes": artifacts}, indent=2) + "\n")
    print("receipt: " + str(output / "receipt.json"))


if __name__ == "__main__":
    main()
