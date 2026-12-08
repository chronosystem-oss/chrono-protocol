#!/usr/bin/env python3
#
# chrono-protocol
# test_storage_features.py
#
# Created by Kimiharu Miyakoshi on 2026/10/30.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Execute the exact feature-gated storage compatibility fixtures; zero is failure."""
import json
from pathlib import Path
import subprocess
import uuid
from test_dalek import checked_cases
CASES = [
    'safetap_binary_tests::old_binary_serialization_roundtrips_shared_values',
    'safetap_cow_tests::clone_shares_unchanged_values_and_write_never_mutates_base',
    'safetap_cow_tests::malformed_append_fails_without_publishing_or_mutating_shared_value',
    'safetap_cow_tests::append_remove_and_delete_replace_only_overlay_values',
    'safetap_persistence_tests::old_base64_persistence_roundtrips_shared_values',
]

def main():
    root=Path(__file__).resolve().parents[1]
    output=root/'.cache/storage-checks'/uuid.uuid4().hex
    output.mkdir(parents=True)
    run=subprocess.run(['cargo','test','--locked','--manifest-path','core/e2ee-mls/Cargo.toml',
        '-p','openmls_memory_storage','--lib','--features','test-utils,persistence','safetap_'],
        cwd=root,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (output/'storage.log').write_text(run.stdout)
    if run.returncode:print(run.stdout)
    run.check_returncode()
    checked_cases(run.stdout,CASES)
    print(json.dumps({'casesPassed':len(CASES),'log':str(output/'storage.log')}))

if __name__=='__main__':main()
