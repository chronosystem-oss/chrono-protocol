#
# chrono-protocol
# test_android_binding_guards.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Public fake bytes and mocked subprocesses only; no SDK build or device IO."""
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import zipfile

SCRIPTS = Path(__file__).resolve().parents[1]


def load(name):
    spec = importlib.util.spec_from_file_location(name, SCRIPTS / (name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


build = load("build_android_binding")
runner = load("test_android_binding")


class AndroidBindingGuardTests(unittest.TestCase):
    def test_candidate_manifest_requires_exact_scope_and_both_hashes(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "input.json"
            valid = {"schemaVersion": 1, "kind": "android-native-candidate", "abi": "arm64-v8a",
                     "libraries": {name: "a" * 64 for name in build.NATIVE_INPUT_NAMES}}
            path.write_text(json.dumps(valid))
            self.assertEqual(build.load_input_manifest(path)[0], valid["libraries"])
            for change in ({"kind": "admitted"}, {"schemaVersion": True}, {"abi": "x86_64"},
                           {"libraries": {"../other.so": "a" * 64}}):
                path.write_text(json.dumps(dict(valid, **change)))
                with self.assertRaises(ValueError):
                    build.load_input_manifest(path)

    def test_input_copy_and_archive_tamper_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "source"; source.mkdir()
            target = root / "target"; target.mkdir()
            expected = {}
            for name in build.NATIVE_INPUT_NAMES:
                data = ("public-dummy-" + name).encode()
                (source / name).write_bytes(data)
                expected[name] = hashlib.sha256(data).hexdigest()
            build.copy_inputs(source, target, expected)
            (source / build.NATIVE_INPUT_NAMES[0]).write_bytes(b"changed")
            with self.assertRaises(ValueError):
                build.verify_inputs(source, expected)
            archive = root / "dummy.zip"
            with zipfile.ZipFile(archive, "w") as output:
                for name in expected:
                    output.writestr("jni/" + name, b"changed")
            with self.assertRaises(ValueError):
                build.verify_archive_native(archive, "jni/", expected)

    def test_symlink_library_and_nonregular_input_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); (root / "file").write_bytes(b"public")
            (root / "link").symlink_to(root / "file")
            with self.assertRaises(OSError):
                build.hash_regular(root / "link")
            with self.assertRaises(ValueError):
                build.hash_regular(root)

    def test_strict_result_accepts_numeric_diagnostic_not_a_success_gate(self):
        result = {"passed": True, "phase": "complete", "failureKind": "none",
                  "appPrivateStorage": True, "physicalDeviceUsed": False, "rawNamespaceIOStatus": 4020}
        self.assertTrue(runner.valid_app_result(result))
        for change in ({"rawNamespaceIOStatus": True}, {"rawNamespaceIOStatus": -1},
                       {"passed": False}, {"phase": "seal-0-status-3"}, {"extra": 1}):
            self.assertFalse(runner.valid_app_result(dict(result, **change)))

    def fixture(self, root):
        apk = root / "public.apk"; apk.write_bytes(b"public-dummy-apk")
        receipt = root / "candidate.json"
        receipt.write_text(json.dumps({"package": "jp.co.chrono.protocol.probe.p0123456789ab",
                                      "apk": str(apk), "apkSHA256": hashlib.sha256(apk.read_bytes()).hexdigest()}))
        return receipt

    def saved(self, root):
        paths = list((root / ".cache/android-binding-tests").glob("*/receipt.json"))
        self.assertEqual(len(paths), 1)
        return json.loads(paths[0].read_text())

    def test_existing_package_failure_has_receipt_and_never_installs_or_deletes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); receipt = self.fixture(root)
            with patch.object(runner.subprocess, "check_output", return_value="Chrono_Protocol_Native_owned\nOK\n"), \
                    patch.object(runner.subprocess, "run", return_value=subprocess.CompletedProcess([], 0, "package:/existing.apk\n", "")) as call:
                with self.assertRaises(ValueError):
                    runner.run_probe(receipt, "emulator-5584", root)
            state = self.saved(root)
            self.assertFalse(state["passed"])
            self.assertFalse(state["installAttempted"])
            self.assertFalse(state["retainedForDiagnosis"])
            self.assertEqual(call.call_count, 1)
            self.assertNotIn("uninstall", str(call.call_args_list))

    def test_partial_install_failure_preserves_owned_receipt_without_deletion(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); receipt = self.fixture(root)
            outcomes = [subprocess.CompletedProcess([], 0, "", ""), subprocess.CalledProcessError(1, ["dummy-install"])]
            with patch.object(runner.subprocess, "check_output", return_value="Chrono_Protocol_Native_owned\n"), \
                    patch.object(runner.subprocess, "run", side_effect=outcomes) as call:
                with self.assertRaises(subprocess.CalledProcessError):
                    runner.run_probe(receipt, "emulator-5584", root)
            state = self.saved(root)
            self.assertTrue(state["confirmedAbsentBeforeInstall"])
            self.assertTrue(state["installAttempted"])
            self.assertTrue(state["retainedForDiagnosis"])
            self.assertFalse(state["installedHashVerified"])
            self.assertIn("No automatic deletion", state["cleanupInstructions"]["preconditions"])
            self.assertNotIn("uninstall", str(call.call_args_list))

    def test_success_verifies_hash_then_cleans_exact_owned_package(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); receipt = self.fixture(root)
            expected = json.loads(receipt.read_text())["apkSHA256"]
            result = {"passed": True, "phase": "complete", "failureKind": "none",
                      "appPrivateStorage": True, "physicalDeviceUsed": False, "rawNamespaceIOStatus": 4020}
            empty = subprocess.CompletedProcess([], 0, "", "")
            outcomes = [empty, empty, empty, subprocess.CompletedProcess([], 0, json.dumps(result), ""), empty, empty]
            with patch.object(runner.subprocess, "check_output", side_effect=["Chrono_Protocol_Native_owned\n", "package:/owned.apk\n", expected + " /owned.apk\n"]), \
                    patch.object(runner.subprocess, "run", side_effect=outcomes) as call:
                state = runner.run_probe(receipt, "emulator-5584", root)
            self.assertTrue(state["passed"])
            self.assertTrue(state["installedHashVerified"])
            self.assertTrue(state["cleanedNewDummyPackage"])
            self.assertFalse(state["retainedForDiagnosis"])
            deletions = [entry.args[0] for entry in call.call_args_list if "uninstall" in entry.args[0]]
            self.assertEqual(deletions, [["adb", "-s", "emulator-5584", "uninstall", "jp.co.chrono.protocol.probe.p0123456789ab"]])
            self.assertTrue(self.saved(root)["passed"])

    def test_physical_selector_is_rejected_before_any_subprocess_and_receipt_is_saved(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with patch.object(runner.subprocess, "run") as call:
                with self.assertRaises(ValueError):
                    runner.run_probe(root / "not-read", "physical-device", root)
                call.assert_not_called()
            self.assertFalse(self.saved(root)["installAttempted"])


class AndroidNoticeArchiveGuardTests(unittest.TestCase):
    PREFIX = "assets/chrono-protocol-notices/"
    ORIGINAL = b"public dummy upstream notice"

    def archive(self, directory, entries):
        path = Path(directory) / "candidate.aar"
        with zipfile.ZipFile(path, "x") as archive:
            for name, content in entries:
                archive.writestr(name, content)
        return path

    def expected(self):
        return {"LICENSE": hashlib.sha256(self.ORIGINAL).hexdigest()}

    def test_valid_notice_tree_is_accepted_without_consuming_other_assets(self):
        with tempfile.TemporaryDirectory() as directory:
            path = self.archive(directory, [(self.PREFIX + "LICENSE", self.ORIGINAL),
                                            ("classes.jar", b"unrelated public dummy bytes")])
            build.verify_archive_notices(path, self.PREFIX, self.expected())

    def test_missing_notice_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            path = self.archive(directory, [("classes.jar", b"public dummy bytes")])
            with self.assertRaisesRegex(ValueError, "membership mismatch"):
                build.verify_archive_notices(path, self.PREFIX, self.expected())

    def test_tampered_notice_bytes_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            path = self.archive(directory, [(self.PREFIX + "LICENSE", b"changed notice")])
            with self.assertRaisesRegex(ValueError, "hash mismatch"):
                build.verify_archive_notices(path, self.PREFIX, self.expected())

    def test_uninventoried_notice_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            path = self.archive(directory, [(self.PREFIX + "LICENSE", self.ORIGINAL),
                                            (self.PREFIX + "extra", b"uninventoried notice")])
            with self.assertRaisesRegex(ValueError, "membership mismatch"):
                build.verify_archive_notices(path, self.PREFIX, self.expected())

    def test_duplicate_notice_entry_is_rejected_even_with_identical_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertWarnsRegex(UserWarning, "Duplicate name"):
                path = self.archive(directory, [(self.PREFIX + "LICENSE", self.ORIGINAL),
                                                (self.PREFIX + "LICENSE", self.ORIGINAL)])
            with self.assertRaisesRegex(ValueError, "membership mismatch"):
                build.verify_archive_notices(path, self.PREFIX, self.expected())
