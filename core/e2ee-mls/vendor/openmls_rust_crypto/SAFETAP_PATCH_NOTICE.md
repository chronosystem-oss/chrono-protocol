# SafeTap limited upstream backport

Candidate `ST-MLS-PROVIDER-20261024-01`, 2026-10-24. Not a released upstream crate.

Upstream package version `0.6.0` is retained as the base version, not as a claim
that this path source equals crates.io. Cargo.lock path source and candidate
source/diff hashes identify this modified implementation. MIT copyright/license
are preserved in LICENSE. Original published archive, checksum and package
metadata are retained in the maintainers' private verification records (not published).
Packaged Cargo.lock was removed: only the experiment workspace lock is used.

Source changes are restricted to the relevant source diff from OpenMLS commit
`055a2b4b06b595585783ee488e28eebd62212e2a`. Dependency migration follows that
commit and published hpke 0.8 migration commit
`e0b21a70a55a9014b8de2772b36bf3d638adad51`. Manifests expand workspace inheritance
into exact registry traits/storage, preserve the initial profile with draft
features disabled, and keep existing upstream draft modules outside the selected
feature graph. No primitive algorithm or constant-time arithmetic is modified.

The independent SafeTap profile wrapper lives in the experiment core and limits
crypto dispatch. It is not an upstream library change. Adoption is blocked until
full candidate gates and independent security review pass. MPL obligations of
transitive hpke crates remain separately tracked in the dependency inventory.
