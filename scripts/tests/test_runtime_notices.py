#!/usr/bin/env python3
#
# chrono-protocol
# test_runtime_notices.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("runtime_notices", Path(__file__).parents[1] / "runtime_notices.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class RuntimeNoticeTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.runtime = self.root / "notices/runtime"
        self.runtime.mkdir(parents=True)
        (self.root / "notices/MPL-2.0.txt").write_bytes(
            (Path(__file__).parents[2] / "notices/MPL-2.0.txt").read_bytes())
        (self.runtime / "COPYRIGHT").write_bytes(b"unchanged upstream runtime terms")
        self.runtime_manifest = {"schemaVersion": 1, "files": {"COPYRIGHT": self.sha(self.runtime / "COPYRIGHT")}}
        (self.runtime / "manifest.json").write_text(json.dumps(self.runtime_manifest))
        self.cargo = self.root / "cargo"
        for name in ["example-1.0/LICENSE", "libsodium-1.0.22/LICENSE"]:
            p = self.cargo / "files" / name
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(b"unmodified " + name.encode())
        self.inventory = {"packages": [{"name": "example", "version": "1.0", "thirdParty": True,
            "files": [{"path": "LICENSE", "sha256": self.sha(self.cargo / "files/example-1.0/LICENSE")}]}],
            "sodium": {"licenseSHA256": self.sha(self.cargo / "files/libsodium-1.0.22/LICENSE")},
            "missingThirdPartyNoticeFiles": [], "upstreamRetrievalFailures": []}
        self.path = self.cargo / "inventory.json"
        self.path.write_text(json.dumps(self.inventory))

    @staticmethod
    def sha(path):
        return hashlib.sha256(path.read_bytes()).hexdigest()

    def copy(self):
        return MODULE.copy_distribution_notices(self.root, self.path, self.root / "output")

    def test_copy_preserves_all_bytes_and_exposes_hashes_not_approval(self):
        result = self.copy()
        MODULE.verify_notice_tree(self.root / "output", result["files"])
        self.assertEqual(len(result["files"]), 6)
        self.assertEqual(result["inventorySHA256"], self.sha(self.path))
        self.assertEqual(result["runtimeManifestSHA256"], self.sha(self.runtime / "manifest.json"))
        self.assertFalse(result["legalApproval"])

    def test_changed_missing_and_extra_runtime_files_refuse_before_output(self):
        for kind in ["changed", "missing", "extra"]:
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as output:
                path = self.runtime / "COPYRIGHT"
                original = path.read_bytes()
                if kind == "changed": path.write_bytes(b"changed")
                elif kind == "missing": path.unlink()
                else: (self.runtime / "EXTRA").write_bytes(b"extra")
                with self.assertRaises(ValueError): self.copy()
                self.assertFalse((self.root / "output").exists())
                path.write_bytes(original)
                (self.runtime / "EXTRA").unlink(missing_ok=True)

    def test_cargo_digest_and_incomplete_inventory_fail_closed(self):
        (self.cargo / "files/example-1.0/LICENSE").write_bytes(b"changed")
        with self.assertRaises(ValueError): self.copy()
        self.inventory["missingThirdPartyNoticeFiles"] = ["missing"]
        self.path.write_text(json.dumps(self.inventory))
        with self.assertRaises(ValueError): self.copy()

    def test_traversal_and_duplicate_declarations_are_refused(self):
        self.inventory["packages"][0]["files"][0]["path"] = "../outside"
        self.path.write_text(json.dumps(self.inventory))
        with self.assertRaises(ValueError): self.copy()
        self.inventory["packages"][0]["files"][0]["path"] = "LICENSE"
        self.inventory["packages"][0]["files"] *= 2
        self.path.write_text(json.dumps(self.inventory))
        with self.assertRaises(ValueError): self.copy()

    def test_symlink_ancestor_and_fifo_are_not_read(self):
        p = self.runtime / "COPYRIGHT"
        p.unlink()
        p.symlink_to(self.path)
        with self.assertRaises(ValueError): self.copy()
        p.unlink()
        import os
        os.mkfifo(p)
        with self.assertRaises(ValueError): self.copy()

    def test_copied_tree_changes_and_existing_destination_are_rejected(self):
        proof = self.copy()
        (self.root / "output/inventory.json").write_bytes(b"tampered")
        with self.assertRaises(ValueError): MODULE.verify_notice_tree(self.root / "output", proof["files"])
        with self.assertRaises(ValueError): self.copy()

    def test_official_mpl_text_cannot_be_replaced(self):
        (self.root / "notices/MPL-2.0.txt").write_bytes(b"substituted terms")
        with self.assertRaises(ValueError): self.copy()


if __name__ == "__main__":
    unittest.main()
