# MLS C ABI

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

[文档目录](../../../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](README.md) · 2026-10-29

`st_mls_evaluate`是同步UTF-8 JSON；`st_mls_evaluate_separate`分离不含state的metadata与秘密快照。原始完整分配只用`st_mls_free`／`st_mls_free_separate`释放一次，不单独先释放子缓冲。精确上限／状态以safetap_mls.h为准。

成功不代表获准采用结果。merge／clear服从认证协议和持久协调策略。C/C++及有界语料是公开虚构样例，不是任意签名或生产注册API。

1.4.0 的 `st_mls_evaluate_message` 通过单独的缓冲区接收正文或密文。成功时，wire 或 plaintext 空数组标明 payload 对应的字段。使用 `st_mls_free_message` 一次释放整个结果。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

同步返回前保持输入缓冲，只释放原始完整result一次，不单独释放子缓冲。Swift／JVM／JS／GC管理副本不保证彻底清除。

## 相关文档

- [使用与责任划分](../../../docs/USAGE.zh-Hans.md)
- [架构与所有权](../../../docs/ARCHITECTURE.zh-Hans.md)
- [验证范围](../../../docs/VALIDATION.zh-Hans.md)
- [`safetap_mls.h`](include/safetap_mls.h)
- [`c_abi_smoke.c`](../../../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../../../tests/cpp_abi_smoke.cpp)
- [`bounded_corpus.py`](bounded_corpus.py)
