# MLS C ABI

<!-- doc-languages:start -->
**English** | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../../docs/README.md)
<!-- doc-languages:end -->

Read the repository [usage and ownership guide](../../../docs/USAGE.md),
[architecture](../../../docs/ARCHITECTURE.md) and [validation scope](../../../docs/VALIDATION.md).
The normative declarations and byte bounds are in [safetap_mls.h](include/safetap_mls.h).

- `st_mls_evaluate`: synchronous UTF-8 JSON request/response boundary.
- `st_mls_evaluate_separate`: metadata without state, plus a separately owned secret snapshot.
- `st_mls_evaluate_message` (1.4.0) accepts binary state and a separate body or wire buffer.
  Pass only operation, binding and group_id as required in JSON. The supported operations are
  `send`, `receive`, `send_bound`, `receive_bound`, `group_send_bound` and `group_receive_bound`.
  An empty wire or plaintext array in the response marks which field the payload buffer
  supplies. A control-only result can omit both. Check status before using any result.
- `st_mls_free` / `st_mls_free_separate` / `st_mls_free_message`: free each original complete returned allocation exactly once;
  never free a child and then its parent result. Caller copies are not guaranteed erased.
- All evaluators return provisional results. The application must atomically commit next state,
  outbox/history and expected revision before network send, ACK or UI publication.
- The caller supplies authenticated identity/device binding, secure key custody and rollback protection.
  Do not call native crypto on the UI thread or log request/response state, keys or plaintext.

Test examples: [C consumer](../../../tests/c_abi_smoke.c),
[C++ consumer](../../../tests/cpp_abi_smoke.cpp),
[bounded corpus](bounded_corpus.py). These use public dummy inputs; they are not
production enrollment or arbitrary signing APIs. Bound payloads are defined by
Rust operation types and their tests, not by a removed application specification.

Native `merge`/`clear` decisions must follow the authenticated protocol and durable
application reconciliation; a successful ABI return alone does not authorize adoption.
