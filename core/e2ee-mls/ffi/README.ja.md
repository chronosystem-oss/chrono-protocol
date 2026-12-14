# MLS C ABI

<!-- doc-languages:start -->
[English](README.md) | **日本語** | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[文書一覧](../../../docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](README.md) · 2026-10-29

`st_mls_evaluate`は同期UTF-8 JSON、`st_mls_evaluate_separate`はstateを含まないmetadataと秘密stateを分けます。返却された元の完全なallocationを`st_mls_free`／`st_mls_free_separate`で一度だけ解放し、子bufferを先にfreeしません。正確な上限・statusはsafetap_mls.hが規範です。

成功は採用許可ではありません。merge／clearは認証済みprotocolと永続調整の方針に従います。C/C++とbounded corpusは公開ダミーで、任意署名や製品登録のAPIではありません。

1.4.0の`st_mls_evaluate_message`では、本文または暗号文をstateとは別のバッファで渡します。成功時のJSONで空配列になっているwireまたはplaintextの中身はpayloadにあります。結果全体を`st_mls_free_message`で一度だけ解放します。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

同期呼出しが返るまで入力bufferを保持し、返却元の完全なresultを一度だけ解放します。子bufferを別途freeしません。Swift・JVM・JS・GC管理コピーの完全消去は保証できません。

## 関連資料

- [使い方と責任分担](../../../docs/USAGE.ja.md)
- [アーキテクチャと所有権](../../../docs/ARCHITECTURE.ja.md)
- [検証範囲と未確認事項](../../../docs/VALIDATION.ja.md)
- [`safetap_mls.h`](include/safetap_mls.h)
- [`c_abi_smoke.c`](../../../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../../../tests/cpp_abi_smoke.cpp)
- [`bounded_corpus.py`](bounded_corpus.py)
