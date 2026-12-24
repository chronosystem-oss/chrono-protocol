# SafeTap SDK23 candidate patch

Pinned upstream curve25519-dalek 5.1.0, including the upstream fix for RUSTSEC-2026-0620. Upstream licenses, README and build files are retained. SDK22's dedicated NAF5 public-point type and original public genericMSM API remain available. SDK23 adds typed ProjectiveEdwardsPrecomputation5 and fixed FourWayProjective5Precomputation using existing Projective NAF5 lookup/from and existing mature Add/Sub operators only.

The generic Straus arithmetic loop is shared once between existing Affine8 and new Projective5 storage. Only leading-zero identity rounds are skipped by scanning actual full NAF digits (including 65-bit carry). Dynamic Add/Sub explicitly names the original ProjectiveNielsPoint operators to resolve generic Rust inference. No field/curve/scalar arithmetic is reimplemented. Width and lookup type are privately bound; arbitrary user-selected windows are not accepted.

Four-way integer coefficients use existing Scalar::from(u64); shifted public points use existing mul_by_pow_2. This preserves mixed-order integer action without reducing shifts moduloL. All original strict checks remain in Dalek. Prepared values contain public data only and are immutable Send+Sync. Retained heap bytes use actual Vec capacity * actual table type size.

Only alloc+aarch64 serial is enabled for the candidate integration; other backends use original strict verification. The local precomputation changes were reapplied to 5.1.0. Full tests/source/license/limited patch evidence, kept in the maintainers' private verification records (not published), distinguishes candidate from upstream. Adoption requires root full regression/platform/performance, not a warm-only microbenchmark.

## Chrono Protocol 1.4.0

The variable-time non-adjacent form conversion in src/scalar.rs stops at
bit 64 inclusive when the upper three limbs are zero. This covers the public
64-bit coefficients of the prepared verifier, including a final carry.
The 256-digit output stays zero-filled above the last possible digit. Wider
scalars retain the full scan. The test compares both scans at widths 2 through
8 on boundary and deterministic sample inputs. No constant-time signing code,
field operations, point operations or strict verification checks were changed.

## Chrono Protocol 1.37.1

The vendored 5.0.0 AVX-512 backend is disabled due to
[RustSec advisory RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html).
x86-64 defaults to the existing SIMD backend, which can select AVX2 or fall back
to serial. The build rejects an explicit AVX-512 backend. The existing serial,
Fiat and AVX2 arithmetic is unchanged.
