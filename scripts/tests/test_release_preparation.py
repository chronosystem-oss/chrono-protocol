#
# chrono-protocol
# test_release_preparation.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

import json
import tempfile
from pathlib import Path
import sys
import unittest
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from prepare_release import validate_targets,blockers,source_blockers,package_blockers,copy_review_tree,reviewed_bytes
from sign_package import inventory

ROOT=Path(__file__).resolve().parents[2]
class ReleasePreparationTests(unittest.TestCase):
    def config(self):return json.loads((ROOT/'release/targets.json').read_text())
    def unresolved(self):
        # The live targets change as the owner approves steps; these tests need
        # every prerequisite unresolved regardless of the current release state.
        value=self.config()
        value['repository']['ownershipVerified']=False
        value['npm']['ownershipVerified']=False
        value['maven']['namespaceVerified']=False
        value['security']={'privateVulnerabilityReportingVerified':False,'responsePolicyApproved':False}
        value['signing']={'artifactPublicKey':None,'appleIdentityApproved':False,'mavenPGPIdentityApproved':False}
        value['sourceLicenseReviewApproved']=False
        value['distributionLicenseReviewApproved']=False
        value['publicationAuthorized']=False
        return value
    def test_draft_retains_real_unresolved_requirements(self):
        value=validate_targets(self.unresolved())
        self.assertIn('owner publication decision',blockers(value))
        self.assertIn('pinned independent artifact verification key',blockers(value))
        self.assertFalse(value['publicationAuthorized'])
    def test_source_and_package_prerequisites_are_separate(self):
        value=validate_targets(self.unresolved())
        source=source_blockers(value);package=package_blockers(value)
        self.assertEqual(blockers(value),source+package)
        self.assertIn('source license review',source)
        self.assertIn('owner publication decision',source)
        self.assertNotIn('Apple release identity',source)
        self.assertIn('Apple release identity',package)
        self.assertNotIn('owner publication decision',package)
    def test_source_publication_does_not_wait_for_package_identities(self):
        value=self.config()
        value['repository']['ownershipVerified']=True
        value['security']={'privateVulnerabilityReportingVerified':True,'responsePolicyApproved':True}
        value['sourceLicenseReviewApproved']=True;value['publicationAuthorized']=True
        value=validate_targets(value)
        self.assertEqual(source_blockers(value),[])
        self.assertIn('Maven PGP identity',package_blockers(value))
    def test_distribution_review_alone_does_not_clear_source_review(self):
        value=self.unresolved();value['distributionLicenseReviewApproved']=True
        self.assertIn('source license review',source_blockers(validate_targets(value)))
    def test_each_source_approval_clears_only_its_own_prerequisite(self):
        flags=[(('repository','ownershipVerified'),'GitHub owner/repository ownership'),
               (('security','privateVulnerabilityReportingVerified'),'verified private vulnerability reporting'),
               (('security','responsePolicyApproved'),'maintainer response policy'),
               (('sourceLicenseReviewApproved',),'source license review'),
               (('publicationAuthorized',),'owner publication decision')]
        everything=source_blockers(validate_targets(self.unresolved()))
        for path,label in flags:
            value=self.unresolved();target=value
            for key in path[:-1]:target=target[key]
            target[path[-1]]=True
            remaining=source_blockers(validate_targets(value))
            self.assertNotIn(label,remaining)
            self.assertEqual(remaining,[x for x in everything if x!=label])
    def test_version_path_or_shell_injection_is_rejected(self):
        for version in ['../escape','1.0.0;echo bad','$(bad)','v1.0.0','1.0.0/next']:
            value=self.config();value['version']=version
            with self.assertRaises(ValueError):validate_targets(value)
    def test_repository_escape_and_npm_scope_mismatch_are_rejected(self):
        value=self.config();value['repository']['name']='../escape'
        with self.assertRaises(ValueError):validate_targets(value)
        value=self.config();value['npm']['name']='@other/chrono-protocol'
        with self.assertRaises(ValueError):validate_targets(value)


class ReviewTreeCopyTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name);self.source=self.root/'source';self.source.mkdir()
        (self.source/'Sources').mkdir()
        (self.source/'Sources/main.swift').write_bytes(b'public dummy Swift source')
        (self.source/'Package.swift').write_bytes(b'public dummy package')
        self.destination=self.root/'copied'
    def test_exact_subtree_copies_only_inventoried_regular_bytes(self):
        files=inventory(self.source)
        copy_review_tree(self.source,files,self.destination,'Sources')
        self.assertEqual((self.destination/'main.swift').read_bytes(),b'public dummy Swift source')
        self.assertFalse((self.destination/'Package.swift').exists())
    def test_changed_inventoried_input_is_rejected(self):
        files=inventory(self.source)
        (self.source/'Sources/main.swift').write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError,'changed during copy'):
            copy_review_tree(self.source,files,self.destination,'Sources')
    def test_unlisted_input_and_extra_member_are_rejected(self):
        files=inventory(self.source)
        with self.assertRaisesRegex(ValueError,'unlisted review input'):
            reviewed_bytes(self.source,files,'not-in-manifest')
        (self.source/'Sources/extra.swift').write_bytes(b'added')
        with self.assertRaisesRegex(ValueError,'tree changed during copy'):
            copy_review_tree(self.source,files,self.destination,'Sources')
    def test_symlink_private_and_assistant_tree_preflight_is_rejected(self):
        for name in ['Sources/AGENTS.md','.env','private.key']:
            path=self.source/name;path.write_bytes(b'local-only')
            try:
                with self.assertRaises(ValueError):inventory(self.source)
            finally:path.unlink()
        link=self.source/'Sources/link.swift';link.symlink_to(self.source/'Package.swift')
        with self.assertRaisesRegex(ValueError,'unsafe notice tree member'):
            inventory(self.source)
    def test_missing_subtree_and_existing_destination_are_rejected(self):
        files=inventory(self.source)
        with self.assertRaisesRegex(ValueError,'missing review input subtree'):
            copy_review_tree(self.source,files,self.destination,'Tests')
        self.destination.mkdir()
        with self.assertRaisesRegex(ValueError,'destination must be fresh'):
            copy_review_tree(self.source,files,self.destination,'Sources')
