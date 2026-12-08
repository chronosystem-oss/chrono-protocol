# SafeTap limited patch

Candidate `ST-MLS-PQ-SUITE-20261105-01`, 2026-11-05. Not a released upstream crate.

Base: crates.io `openmls_traits 0.6.0` (archive SHA-256
`ac13edad8698eb1917cbc1dab99591fa1594d84320904fe3fc5121854f95831c`, equal to the
Cargo.lock checksum). The published archive was extracted unchanged except for the
removal of `.cargo_vcs_info.json` and the packaged `Cargo.lock`. `LICENSE` is the
OpenMLS MIT license from the same upstream repository (the published archive does
not include it).

Single source change in `src/types.rs`: the MLS cipher suite code point of
`MLS_128_MLKEM768X25519_AES128GCM_SHA256_Ed25519` is `0x0010` (enum value and
`TryFrom<u16>`) instead of the provisional `0x004F`, matching Table 1 of
draft-ietf-mls-pq-ciphersuites-07 (2026-11-01, submitted to the IESG). The HPKE KEM,
KDF, AEAD, hash and signature mapping of that suite are unchanged; with the vendored
`openmls_rust_crypto` they already resolve to the draft-ietf-hpke-pq-05
`MLKEM768-X25519` KEM (0x647a), HKDF-SHA256, AES-128-GCM, SHA-256 and Ed25519.
No primitive algorithm or constant-time code is modified.
