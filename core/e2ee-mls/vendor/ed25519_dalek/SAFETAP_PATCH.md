# SafeTap SDK23 candidate patch

Pinned upstream ed25519-dalek3.0.0; original licenses/README/build files retained. PreparedVerifyingKey keeps its existing new/unprepared/verify_strict/preparation_enabled API and adds retained_bytes. new chooses fixed PUBLIC P5 four-way preparation only for alloc+aarch64+serial and nonweak public keys. Weak, no-alloc, other backend/target, and explicit unprepared values use the original strict path. No authentication verdict, signing key, serialization, Clone or Debug cache is added.

Original InternalSignature/canonical S,R/A weak checks,RCompute SHA512 input/reduction,integer group equation,compressed R equality and error mapping remain shared/unchanged. The non-alloc original body is preserved. Signing/serde/wire/signature counts are unchanged. Retained accounting uses actual Self size plus actual lookup Vec capacity/type size; it is not allocator/index/Arc metadata or a process RSS cap.

SDK22 artifacts/source were preserved separately. SDK23 is a candidate awaiting root whole regression/mobile/performance acceptance. Exact source/limited patches/licenses/features and 11096 reference differential evidence are kept in the maintainers' private verification records (not published). Version remains 3.0.0; source/artifact hashes identify this candidate.
