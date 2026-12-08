# Benchmarks and measurement boundaries

<!-- doc-languages:start -->
**English** | [日本語](BENCHMARKS.ja.md) | [Français](BENCHMARKS.fr.md) | [Español](BENCHMARKS.es.md) | [العربية](BENCHMARKS.ar.md) | [简体中文](BENCHMARKS.zh-Hans.md) | [繁體中文](BENCHMARKS.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

Recorded results, updated 2026-10-29. These are observations, not throughput SLAs.
No benchmark was rerun for this documentation change. MB means 1,000,000 bytes;
MiB means 1,048,576 bytes. RSS is a process lifetime high-water mark, not an
allocation attributed only to cryptography. Footprint is a separate OS metric.

## Performance strengths

**Historical native streaming measurements processed about 100 MB in under a second
for both encryption and decryption.** A host Release trial sealed 100,177,920 bytes
in about 0.590 s and opened them in about 0.558 s, with a seal-process peak RSS of about
4.25 MiB. Exact restoration and tamper rejection also passed. This is an encouraging
result for fast processing with a small memory footprint.

| Demonstrated strength | Evidence and scope |
| --- | --- |
| Fast native stream processing | About 100.2 MB sealed in 0.590 s and opened in 0.558 s; historical single host trial below |
| Small processing memory as input grows | Both 33.1 MB and 100.2 MB conditions recorded seal-process peak RSS 4,456,448 B (4.25 MiB) |
| Improved application export and restore | About 23% shorter export and 29% shorter restore segments versus the preceding run; one physical run per version |
| Validation retained during optimization | Authentication/tamper rejection retained; physical 100k body/attachment comparison and fixed memory guards passed |

The stream trial used the original media path before standalone extraction; it
is not a throughput guarantee for the current candidate. Only the public
[measurement aggregate](benchmarks/host-stream-exploratory-20261025.json) is included,
not the research harness, competitor measurements or binaries.

## Measurement matrix

| Workload | Environment / profile | Size / repetitions | Time | Peak RSS | Evidence / interpretation |
| --- | --- | --- | --- | --- | --- |
| Historical native stream timing | Host / Rust 1.98.1 Release / libsodium 1.0.22 | About 100.2 MB; one trial; no compression | Seal 0.590 s / open 0.558 s | Seal 4.25 MiB | [Aggregate](benchmarks/host-stream-exploratory-20261025.json); not current SDK, iPhone or latency-percentile measurement |
| Native history/roster streaming | macOS arm64, Debug | 100,000 messages + 1,000 rosters; 1 case in its own process | Not recorded as a timing benchmark | 34,734,080 B (33.12 MiB) | [Native receipt](benchmarks/native-memory-20261028.json); no application DB/UI |
| Native authenticated stream seal/open | macOS arm64, Debug | 128 MiB + 17 B public pattern; 1 isolated case | Not recorded as a timing benchmark | 4,653,056 B (4.44 MiB) | Same receipt; bounded IO, not iPhone performance |
| SDK two-phone MLS/media correctness | iPhone 11 Pro + 13 Pro, iOS 26.7.1, isolated Release apps | Dummy peer exchange and 4 MiB full-byte media checks | No latency distribution collected | Not reported | [Physical SDK acceptance](VALIDATION.md); functional evidence only |
| SafeTap create + export | iPhone 13 Pro, iOS 26.7.1, optimized StagingRelease | 100 conversations; 99,998 sent + 2 drafts; one run | 1,150.3 s (19.2 min) phase wall | 706,854,912 B (674.11 MiB) | [Application receipt](benchmarks/application-history-20261029/summary.json); includes app/DB/file processing |
| SafeTap restore + full comparison | Same phone/configuration/run | 10,000 originals + 9,998 previews, all bodies/order/roster compared | 1,011.0 s (16.8 min) phase wall | 930,594,816 B (887.48 MiB) | Fixed 1 GiB RSS and footprint-growth guards passed |
| SafeTap exact-owned cleanup | Same phone/configuration/run | Test-owned metadata/history zero, data directory absent | 543.9 s (9.1 min) phase wall | 980,008,960 B (934.61 MiB) | Existing-owner authorized purge; no full-device DB audit |

The SafeTap run used **original product MLS/media libraries**, not this standalone
SDK candidate. Its archive contains small public one-pixel images and 26,147,306
plaintext archive bytes (about 26.1 MB); it is not a 5 GB media test or 100,000 real
MLS network deliveries. Phase wall includes startup and validation. A single run
has no meaningful p50/p95; do not infer them or call the app time cipher throughput.

[Previous-run aggregate](benchmarks/application-history-20261029/before.json).

## Application stage matrix

These segments use paired monotonic-clock ledger events. Their sum differs from
phase wall because intervening validation/startup is outside the segment.

| Segment | Before optimization, preceding run (s) | Accepted run (s) | Accepted completion peak RSS (MiB) |
| --- | ---: | ---: | ---: |
| Seed data | 566.4 | 607.0 | 410.88 |
| Export/seal | 645.5 | 496.0 | 674.11 |
| Restore | 705.0 | 497.1 | 693.91 |
| Full verification | Incomplete at the old phase deadline | 343.5 | 887.48 |
| Cleanup | 317.4; separate cleanup after interruption | 306.0 | 934.61 |

The earlier run exceeded the unchanged 1 GiB memory limit during verification and
stopped before full attachment verification. The successful run changed
application revision tracking, independent metadata batching and temporary object
lifetimes; cryptographic verification and durability remained enabled. Its phase
stop budgets were fixed beforehand at 1,800/1,800/600 seconds; the old restore/verify
budget was 1,200 seconds. Budget changes are disclosed and are not a speed gain.
The two runs do not establish statistical speed superiority; seeding was slower.

## Comparisons that are not established

| Question | Current answer | Required for a publishable comparison |
| --- | --- | --- |
| MLS send/receive p50/p95, messages/s | Not established by these receipts | Fixed message sizes/peer count, warm-up, sample count, exact artifact hashes and persistence mode |
| Faster than libsignal or LINE | No such claim | Equivalent security, direction changes, state restore, durable DB IO and hardware; research pairwise candidates are not this product |
| Mobile media MiB/s | Not measured here | Fixed media size, seal/open separated, device/storage/thermal conditions and repeated Release runs |
| SDK/package size | No stable distribution size published | Exact target/architecture, static vs dynamic, stripping/LTO, notice payload, archive vs linked app size |
| All devices / multi-GB history | Not established | Representative device/storage matrices and realistic media; do not extrapolate the one-pixel fixture |

## Reproduction

Native memory: follow [host acceptance](REPRODUCE-ACCEPTANCE.md), then run
`python3 scripts/measure_native_memory.py` with the verified sodium library path.
This compiles/selects existing cases, creates a fresh ignored receipt directory
and validates actual case counts and OS RSS units. Do not run it for prose edits.
Physical SDK correctness: [procedure](PHYSICAL-ACCEPTANCE.md).
The application receipt is imported public aggregate evidence, not a runnable
SafeTap application in this repository. The standalone candidate must be tested
in the integrating application before treating those numbers as its performance.
