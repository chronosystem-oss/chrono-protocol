#!/usr/bin/env python3
#
# chrono-protocol
# test_mobile_c_abi.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Link and run external C callers against final mobile static/shared libraries."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import uuid


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=("ios-sim", "android"))
    parser.add_argument("libraries", type=Path)
    parser.add_argument("--device", required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    libraries = args.libraries.resolve(strict=True)
    output = root / ".cache/mobile-c" / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    names = ("chrono_protocol_mls_ffi", "chrono_protocol_media")
    env = os.environ.copy()
    if args.platform == "ios-sim":
        uuid.UUID(args.device)
        devices = json.loads(subprocess.check_output(["xcrun", "simctl", "list", "devices", "--json"]))
        matches = [d for group in devices["devices"].values() for d in group if d["udid"] == args.device]
        if len(matches) != 1 or not matches[0]["name"].startswith("chrono-protocol-native-"):
            raise ValueError("dedicated chrono simulator required")
        cc = subprocess.check_output(["xcrun", "--sdk", "iphonesimulator", "--find", "clang"], text=True).strip()
        sdk = subprocess.check_output(["xcrun", "--sdk", "iphonesimulator", "--show-sdk-path"], text=True).strip()
        target_flags = ["-target", "arm64-apple-ios17.0-simulator", "-isysroot", sdk]
        system_flags = ["-framework", "Security", "-framework", "CoreFoundation", "-liconv", "-lresolv"]
        extension = "dylib"
    else:
        if not re.fullmatch(r"emulator-[0-9]+", args.device):
            raise ValueError("physical Android devices excluded")
        adb = env.get("ADB", "adb")
        adb_cmd = [adb, "-s", args.device]
        name = subprocess.check_output(adb_cmd + ["emu", "avd", "name"], text=True)
        if not name.splitlines()[0].startswith("Chrono_Protocol_Native_"):
            raise ValueError("dedicated Chrono AVD required")
        host = "darwin-x86_64" if os.uname().sysname == "Darwin" else "linux-x86_64"
        cc = str(Path(env["ANDROID_NDK_HOME"]) / "toolchains/llvm/prebuilt" / host / "bin/aarch64-linux-android26-clang")
        target_flags = ["-Wl,-z,max-page-size=16384"]
        system_flags = ["-ldl", "-lm", "-llog"]
        extension = "so"
        remote = "/data/local/tmp/chrono-protocol-c-" + output.name
        subprocess.run(adb_cmd + ["shell", "mkdir", "-m", "700", remote], check=True)
    inputs = [libraries / ("lib" + name + "." + ext) for name in names for ext in ("a", extension)]
    inputs += [root / "tests/c_abi_smoke.c", root / "core/e2ee-mls/ffi/include/safetap_mls.h",
               root / "core/e2ee-media/include/safetap_e2ee_media.h"]
    before = {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in inputs}
    results = []
    for mode in ("static", "shared"):
        executable = output / ("c-" + mode)
        linkage = ([str(libraries / ("lib" + name + ".a")) for name in names] if mode == "static"
                   else ["-L", str(libraries), "-Wl,-rpath," + str(libraries)] + ["-l" + name for name in names])
        command = [cc] + target_flags + ["-std=c11", "-Wall", "-Wextra", "-Werror", "-O2",
                   "-I", str(root / "core/e2ee-mls/ffi/include"),
                   "-I", str(root / "core/e2ee-media/include"), str(root / "tests/c_abi_smoke.c")]
        built = subprocess.run(command + linkage + system_flags + ["-o", str(executable)],
                               text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (output / (mode + "-build.log")).write_text(built.stdout)
        built.check_returncode()
        if "warning:" in built.stdout:
            raise ValueError("linker warnings require review")
        if args.platform == "ios-sim":
            command = ["xcrun", "simctl", "spawn", args.device, str(executable)]
        else:
            for path in [executable] + ([libraries / ("lib" + n + ".so") for n in names] if mode == "shared" else []):
                subprocess.run(adb_cmd + ["push", str(path), remote + "/" + path.name], check=True,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            subprocess.run(adb_cmd + ["shell", "chmod", "700", remote + "/" + executable.name], check=True)
            command = adb_cmd + ["shell", "env", "LD_LIBRARY_PATH=" + remote, remote + "/" + executable.name]
        run = subprocess.run(command, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60)
        (output / (mode + "-run.log")).write_text(run.stdout)
        run.check_returncode()
        if run.stdout.strip() != "chrono-protocol C ABI smoke: passed":
            raise ValueError("one successful external C consumer required")
        results.append({"mode": mode, "passed": True, "warnings": 0,
                        "executableSHA256": hashlib.sha256(executable.read_bytes()).hexdigest(),
                        "buildLogSHA256": hashlib.sha256(built.stdout.encode()).hexdigest(),
                        "runLogSHA256": hashlib.sha256(run.stdout.encode()).hexdigest()})
        print(mode + ": passed", flush=True)
    if before != {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in inputs}:
        raise ValueError("inputs changed during acceptance")
    if args.platform == "android":
        subprocess.run(adb_cmd + ["shell", "rm", "-r", remote], check=True)
    (output / "receipt.json").write_text(json.dumps({
        "executedAtUTC": datetime.now(timezone.utc).isoformat(), "platform": args.platform, "results": results,
        "inputSHA256": {Path(path).name: value for path, value in before.items()},
        "physicalDeviceUsed": False, "scope": "external C ABI linkage smoke, not app integration",
    }, indent=2) + "\n")
    print("receipt: " + str(output / "receipt.json"))


if __name__ == "__main__":
    main()
