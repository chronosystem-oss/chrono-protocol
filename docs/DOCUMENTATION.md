# Documentation inventory and maintenance

<!-- doc-languages:start -->
**English** | [日本語](DOCUMENTATION.ja.md) | [Français](DOCUMENTATION.fr.md) | [Español](DOCUMENTATION.es.md) | [العربية](DOCUMENTATION.ar.md) | [简体中文](DOCUMENTATION.zh-Hans.md) | [繁體中文](DOCUMENTATION.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

Updated 2026-10-29. English is the detailed technical reference. Supported locales
match SafeTap's six languages/seven locales: `en`, `ja`, `fr`, `es`, `ar`,
`zh-Hans`, `zh-Hant`. Chinese scripts are kept distinct; Arabic prose uses RTL
with LTR code blocks. Language is not a time zone or a country setting.

## Before and after

| Area | Before inventory | Current policy |
| --- | --- | --- |
| Entry | Long root README; platform recipes and release notes scattered | Root README → seven-language document index → first conversation → usage/packages → scoped verification/release |
| Locales | English plus selected Japanese guides, sometimes stale | Every owned guide has seven-language navigation and an explicit locale edition |
| Repeated text | Ownership/safety obligations repeated inconsistently | Reviewed shared concepts plus topic-specific text in `docs/i18n/catalog.json` |
| Drift | No complete locale/source mapping | Source SHA256 and edition type recorded; generation/check command detects drift |
| Evidence | Old scan/compiler/repository observations could look current | Date and scope retained; old measurements stay immutable; current corrections in narrative |
| Legal | English/upstream originals mixed with guide prose | LICENSE and upstream legal bytes stay authoritative and unchanged; localized guides are not new license grants |

## Reading path

```mermaid
flowchart LR
 A[README] --> B[Locale index]
 B --> C[First conversation / examples]
 C --> D[Usage / platform contracts]
 D --> E[Scoped verification]
 E --> F[Security / licenses / release gates]
 classDef entry fill:#dbeafe,color:#111827
 classDef contract fill:#dcfce7,color:#111827
 class A,B,C entry
 class D,E,F contract
```

Blue: learning entry. Green: integration/verification requirements. This diagram
is navigation, not a product release certification.

## Translation scope

Existing full Japanese README/usage/packages/benchmarks/layout/examples guides
are retained and corrected. Newly added locale editions are **concise semantic
guides, not line-by-line translations of every historical table**. They preserve
the required security/ownership rules and include the exact executable code,
commands and diagrams from English. Exhaustive historical tables, log digests
and technical context remain linked in English. No independent native-language
editorial review is claimed. Do not label this as complete verbatim translation.

Shared executable recipes retain original identifiers, flags, environment names,
URLs and English comments. No package version or signing identity is invented.
Do not translate or regenerate LICENSE, upstream license/copyright files, Cargo
locks, fixture bytes or dated machine evidence. LICENSE.ja.md remains a reference
translation only. AGENTS.md and other assistant configurations are local-only, ignored and untracked.
Public extraction rejects these paths even if accidentally allowlisted. Attribution
lines are checked for assistant names; ordinary identifiers such as IO Cursor and
upstream license originals are preserved.

## Inventory decisions

- Retain architecture, platform SDK contracts, reproduction recipes, physical
  acceptance and license instructions: they have different responsibilities.
- Add first-conversation and troubleshooting guides instead of placing another
  copy of detailed platform setup in the root README.
- Correct Japanese Web feature coverage, current Java/Worker adapter naming,
  old mobile probe-name descriptions and missing private-record reference.
- Replace obsolete anonymous 404/repository-not-created statements with the
  owner's creation report; do not claim authenticated remote security validation.
- Keep old compiler/performance/security snapshots unchanged as historical evidence.
- Keep internal logs/history, generated artifacts, private keys and credentials out
  of the public export. Documentation work does not authorize push/publication.

## Maintenance and checks

```sh
python3 scripts/localize_docs.py
python3 scripts/localize_docs.py --check
python3 scripts/check_docs.py
python3 scripts/check_source_hygiene.py
python3 -m unittest discover -s scripts/tests -p 'test_documentation.py' -v
python3 -m unittest discover -s scripts/tests -p 'test_public_source_export.py' -v
python3 scripts/verify_extraction.py
python3 scripts/export_public_source.py
```

Edit English references and topic/shared locale text together. Regenerate,
review semantic changes, and check links, source hashes, code-block parity,
locale membership and public export. Rendering/checks are local and perform no
network requests. Mechanical parity is not proof of translation correctness or
an independent security audit. A translation-only change does not justify
rebuilding native libraries or rerunning physical/performance suites.

For generated concise editions, edit catalog text, not the rendered files.
Existing full Japanese guides are maintained directly. Source changes must be
reviewed in all editions even when regenerated recipes match automatically.
Only after that review, update the catalog's `reviewedSourceSHA256` to the SHA256
of English text with the managed language-navigation block removed. The renderer
refuses an unreviewed source change; do not refresh this field blindly.
