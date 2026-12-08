# 基准测试与测量边界

<!-- doc-languages:start -->
[English](BENCHMARKS.md) | [日本語](BENCHMARKS.ja.md) | [Français](BENCHMARKS.fr.md) | [Español](BENCHMARKS.es.md) | [العربية](BENCHMARKS.ar.md) | **简体中文** | [繁體中文](BENCHMARKS.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](BENCHMARKS.md) · 2026-10-29

过去一次主机Release测量将100,177,920B加密用时0.590s、解密0.558s，加密峰值RSS为4,456,448B（4.25MiB）。条件为Rust1.98.1、libsodium 1.0.22及SDK抽取前路径。结果有前景，但不保证当前候选版性能。

另一个SafeTap实机10万项测试：export区间645.5→496.0s、restore 705.0→497.1s。创建加导出总阶段1150.3s、恢复加全比对1011.0s、清理543.9s，不能与区间时间混淆。使用原产品库与微小虚构图片，明文归档26147306B；不是5GB媒体或10万MLS网络投递。

旧测试超过1GiB上限而停止；最终测试在相同内存上限内通过。阶段预算改为1800/1800/600s，预算变化不是速度提升。RSS是进程生命周期峰值，不等于纯加密分配或OS footprint。单次测试不能推出p50/p95、快于libsignal/LINE或适用于所有设备。

## 必要契约与注意事项

结果仅适用记录的输入、版本、工具和环境。复用相同条件成功证据，仅重测变更、失败或缺失证明的最小范围。不把原失败改写成功，纯文档变更不重测密码／实机／性能。

## 相关文档

- [`host-stream-exploratory-20261025.json`](benchmarks/host-stream-exploratory-20261025.json)
- [`native-memory-20261028.json`](benchmarks/native-memory-20261028.json)
- [验证范围](VALIDATION.zh-Hans.md)
- [`summary.json`](benchmarks/application-history-20261029/summary.json)
- [`before.json`](benchmarks/application-history-20261029/before.json)
- [复现主机验证](REPRODUCE-ACCEPTANCE.zh-Hans.md)
- [Apple实机限定验证](PHYSICAL-ACCEPTANCE.zh-Hans.md)
