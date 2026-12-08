#!/usr/bin/env python3
#
# chrono-protocol
# test_android_binding.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Run a fresh dummy APK on a dedicated emulator; retain failed-owned apps with a receipt."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time
import uuid


def require_absent(adb, package):
    result = subprocess.run(adb + ["shell", "pm", "path", package], text=True, capture_output=True, timeout=30)
    if result.returncode not in (0, 1) or result.stdout.strip() or result.stderr.strip():
        raise ValueError("dummy package is present or package query failed")


def valid_app_result(value):
    return (isinstance(value, dict)
            and set(value) == {"passed", "phase", "failureKind", "appPrivateStorage", "physicalDeviceUsed", "rawNamespaceIOStatus"}
            and value["passed"] is True and value["phase"] == "complete"
            and value["failureKind"] == "none" and value["appPrivateStorage"] is True
            and value["physicalDeviceUsed"] is False
            and type(value["rawNamespaceIOStatus"]) is int and value["rawNamespaceIOStatus"] >= 0)


def safe_app_result(value):
    if not isinstance(value, dict):
        return None
    # Preserve fixed diagnostic fields only; never copy arbitrary exception/body strings.
    result = {}
    for key in ("passed", "appPrivateStorage", "physicalDeviceUsed"):
        if type(value.get(key)) is bool:
            result[key] = value[key]
    for key in ("phase", "failureKind"):
        item = value.get(key)
        if isinstance(item, str) and re.fullmatch(r"[A-Za-z0-9_-]{1,80}", item):
            result[key] = item
    if type(value.get("rawNamespaceIOStatus")) is int and value["rawNamespaceIOStatus"] >= 0:
        result["rawNamespaceIOStatus"] = value["rawNamespaceIOStatus"]
    return result


def write_receipt(output, state):
    with (output / "receipt.json").open("x") as receipt:
        json.dump(state, receipt, indent=2)
        receipt.write("\n")
        receipt.flush()
        os.fsync(receipt.fileno())


def run_probe(receipt_path, emulator, root):
    output = root / ".cache/android-binding-tests" / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    state = {"passed": False, "phase": "preflight", "failureKind": None,
             "emulator": emulator, "physicalDeviceUsed": False,
             "package": None, "confirmedAbsentBeforeInstall": False, "installAttempted": False,
             "installedAPK_SHA256": None, "installedHashVerified": False,
             "uninstallAttempted": False, "cleanedNewDummyPackage": False,
             "appResult": None, "retainedForDiagnosis": False}
    adb = None
    try:
        if not re.fullmatch(r"emulator-[0-9]+", emulator):
            raise ValueError("physical devices excluded")
        data = receipt_path.read_bytes()
        state["sourceReceiptSHA256"] = hashlib.sha256(data).hexdigest()
        value = json.loads(data)
        package = value["package"]
        if not isinstance(package, str) or not re.fullmatch(r"jp\.co\.chrono\.protocol\.probe\.p[a-f0-9]{12}", package):
            raise ValueError("wrong dummy package namespace")
        state["package"] = package
        if not isinstance(value["apkSHA256"], str) or not re.fullmatch(r"[0-9a-f]{64}", value["apkSHA256"]):
            raise ValueError("invalid candidate APK hash")
        state["expectedAPK_SHA256"] = value["apkSHA256"]
        apk = Path(value["apk"])
        if hashlib.sha256(apk.read_bytes()).hexdigest() != value["apkSHA256"]:
            raise ValueError("APK differs from candidate")
        adb = [os.environ.get("ADB", "adb"), "-s", emulator]
        name = subprocess.check_output(adb + ["emu", "avd", "name"], text=True, timeout=30)
        if not name.splitlines() or not name.splitlines()[0].startswith("Chrono_Protocol_Native_"):
            raise ValueError("dedicated Chrono AVD required")
        state["avdName"] = name.splitlines()[0]
        require_absent(adb, package)
        state["confirmedAbsentBeforeInstall"] = True
        state["phase"] = "install"
        state["installAttempted"] = True
        with (output / "install.log").open("xb") as log:
            subprocess.run(adb + ["install", "--no-incremental", "-t", str(apk)], stdout=log, stderr=subprocess.STDOUT, check=True, timeout=120)
        state["phase"] = "installed-hash"
        path = subprocess.check_output(adb + ["shell", "pm", "path", package], text=True, timeout=30).strip()
        if not path.startswith("package:") or "\n" in path:
            raise ValueError("expected one installed base APK")
        installed = subprocess.check_output(adb + ["shell", "sha256sum", path[len("package:"):]], text=True, timeout=30).split()[0]
        state["installedAPK_SHA256"] = installed
        if installed != value["apkSHA256"]:
            raise ValueError("installed APK hash mismatch")
        state["installedHashVerified"] = True
        state["phase"] = "launch"
        with (output / "launch.log").open("xb") as log:
            subprocess.run(adb + ["shell", "am", "start", "-W", "-n", package + "/jp.co.chrono.protocol.ProbeActivity"],
                           stdout=log, stderr=subprocess.STDOUT, check=True, timeout=60)
        state["phase"] = "app-result"
        deadline = time.monotonic() + 120
        result = None
        while time.monotonic() < deadline:
            read = subprocess.run(adb + ["shell", "run-as", package, "cat", "files/probe-result.json"],
                                  text=True, capture_output=True, timeout=10)
            if read.returncode == 0:
                result = json.loads(read.stdout)
                break
            time.sleep(1)
        state["appResult"] = safe_app_result(result)
        if not valid_app_result(result):
            raise ValueError("JNI app probe incomplete/failed; retained dummy app for diagnosis")
        state["phase"] = "cleanup"
        # Delete only the package proven absent before this invocation and verified
        # against the candidate hash. No cleanup is attempted on an error path.
        state["uninstallAttempted"] = True
        with (output / "cleanup.log").open("xb") as log:
            subprocess.run(adb + ["uninstall", package], stdout=log, stderr=subprocess.STDOUT, check=True, timeout=60)
        require_absent(adb, package)
        state["cleanedNewDummyPackage"] = True
        state["phase"] = "complete"
        state["passed"] = True
    except BaseException as error:
        state["failureKind"] = type(error).__name__
        raise
    finally:
        state["retainedForDiagnosis"] = state["installAttempted"] and not state["cleanedNewDummyPackage"]
        if state["retainedForDiagnosis"] and state["installedHashVerified"]:
            state["cleanupInstructions"] = {
                "preconditions": "Reconfirm exact emulator AVD, package path and installed SHA equals expectedAPK_SHA256 before explicit cleanup; never delete by namespace prefix.",
                "candidateCommandAfterReverification": adb + ["uninstall", state["package"]],
                "verifyAbsenceAfter": adb + ["shell", "pm", "path", state["package"]]}
        elif state["retainedForDiagnosis"]:
            state["cleanupInstructions"] = {"preconditions": "Possible partial install; ownership/hash not fully verified. Inspect only exact package and verify expected APK hash before any explicit deletion. No automatic deletion authorized."}
        else:
            state["cleanupInstructions"] = {"action": "none; never delete a package that was present before this run"}
        write_receipt(output, state)
        print("receipt: " + str(output / "receipt.json"))
    return state


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("receipt", type=Path)
    parser.add_argument("--emulator", required=True)
    args = parser.parse_args()
    run_probe(args.receipt, args.emulator, Path(__file__).resolve().parents[1])


if __name__ == "__main__":
    main()
