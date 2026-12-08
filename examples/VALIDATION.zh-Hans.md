# 示例验证记录

<!-- doc-languages:start -->
[English](VALIDATION.md) | [日本語](VALIDATION.ja.md) | [Français](VALIDATION.fr.md) | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | **简体中文** | [繁體中文](VALIDATION.zh-Hant.md)

[文档目录](../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](VALIDATION.md) · 2026-10-29

2026-10-29通过：iOS 26.5 arm64模拟器UI测试1项无失败；Android API 36专用模拟器实际消费AAR、APK签名／16KiB对齐及两次点击；Chromium两次点击。公开抽取8项测试通过。无实机、真实账户、中继、部署或push。

修复了Java重复helper、x86_64请求、Web包父目录误选、Android系统栏重叠、重试旧成功误判、iOS启动尺寸裁切及未安装应用查询失败。原始失败记录私有，最终日志SHA256保留于英文参考。翻译不是新的实机／密码／性能认证。

2026-11-07：新增安全码／通话密钥／密钥更新／三人群组按钮。Web与iOS（专用iOS26.5模拟器，UI测试2项无失败，并在系统日志确认步骤行）通过。Android构建与APK签名通过，并在专用API31模拟器上两个按钮各按两次、在logcat确认步骤行，通过。新建的API36.1／37模拟器起初启动时卡住，原因是连接共享的netsim；关闭UWB与WiFi数据包转发后可启动，并在API36与API37上也通过。2026-11-08在三个示例中加入第五步“未使用的KeyPackage”（列出、删除；针对已删除KeyPackage的Welcome被拒绝），并在Web、iOS（专用iOS26.5模拟器）与Android（专用API36.1模拟器）上通过。同日加入第六步“密封信封”（隐藏发送者），并在Web、iOS（专用iOS26.5模拟器）与Android（专用API36.1模拟器）上通过。同日，信封密钥的签名改为同时覆盖收件箱和访问密钥（`f7fee8c`），并相应调整了第六步；Web通过。2026-11-11用与HEAD（`5b32289`）代码相同的SDK重新运行三个示例：iOS（专用iOS26.5模拟器，UI测试2个、失败0）与Android（专用API36.1模拟器，`check.py`通过；第2、3次在加密之前因`uiautomator`失败）均通过，补上了未运行的缺口。Web在HEAD上wasm构建失败（`9ce203b`过去epoch变更，E0308），修复（`7fbe152`）后重建，`check.mjs`与`packages/web`测试通过。

## 必要契约与注意事项

结果仅适用记录的输入、版本、工具和环境。复用相同条件成功证据，仅重测变更、失败或缺失证明的最小范围。不把原失败改写成功，纯文档变更不重测密码／实机／性能。
