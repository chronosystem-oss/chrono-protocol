# MLS C ABI

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

[文件目錄](../../../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](README.md) · 2026-10-29

`st_mls_evaluate`是同步UTF-8 JSON；`st_mls_evaluate_separate`分離不含state的metadata與秘密快照。原始完整配置只用`st_mls_free`／`st_mls_free_separate`釋放一次，不先單獨釋放子緩衝。精確上限／狀態以safetap_mls.h為準。

成功不代表獲准採用結果。merge／clear服從驗證協定和持久協調策略。C/C++及有界語料是公開虛構範例，不是任意簽章或正式註冊API。

1.4.0 的 `st_mls_evaluate_message` 使用獨立緩衝區接收本文或密文。成功時，wire 或 plaintext 空陣列標明 payload 對應的欄位。使用 `st_mls_free_message` 一次釋放整個結果。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

同步回傳前保持輸入緩衝，只釋放原始完整result一次，不單獨釋放子緩衝。Swift／JVM／JS／GC管理副本不保證徹底清除。

## 相關文件

- [使用與責任劃分](../../../docs/USAGE.zh-Hant.md)
- [架構與所有權](../../../docs/ARCHITECTURE.zh-Hant.md)
- [驗證範圍](../../../docs/VALIDATION.zh-Hant.md)
- [`safetap_mls.h`](include/safetap_mls.h)
- [`c_abi_smoke.c`](../../../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../../../tests/cpp_abi_smoke.cpp)
- [`bounded_corpus.py`](bounded_corpus.py)
