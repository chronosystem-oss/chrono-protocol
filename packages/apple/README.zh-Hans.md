# Swift/SPM接口

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

[文档目录](../../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](README.md) · 2026-12-12

支持arm64 iOS 17+及arm64模拟器；不声明macOS、Intel或公开URL支持。使用`prepare_apple_package.py`生成的包，不假定源码含被忽略的Artifacts二进制。

`ChronoProtocol` actor串行调用MLS C ABI，公开`evaluate(metadata:state:)`及archive key派生。其他媒体／归档转换使用原生ChronoMedia，完整高层封装尚未提供。请求遵守绑定上下文的JSON契约。空state表示不替换。不自动操作Keychain、网络或恢复。

版本为`1.38.1`。SwiftPM发布准备使用源代码的Git标签`v1.38.1`；Package.swift没有包版本字段。GitHub release仅包含源代码，尚未向注册表发布软件包。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

同步返回前保持输入缓冲，只释放原始完整result一次，不单独释放子缓冲。Swift／JVM／JS／GC管理副本不保证彻底清除。

校验预期版本与精确文件清单，通过独立于产物的可信渠道固定公钥。checksum与发布者签名不同；一次性／ad-hoc签名不是正式签名。不把私钥、证书或token加入源码。

native异常终止可能在目标的私有父目录留下含明文的`.st-e2ee-<32位小写hex>.partial`。随机stage名是SDK内部信息，不向宿主返回，不能逐文件对应journal行。清理必须对整个物理目录加排他屏障，阻止新操作，并确认所有owner、进程、扩展与worker在该目录的活跃操作均为0，保持排他直至清理完成；无法确认则推迟。不得扫描共享目录或仅凭文件名删除。最终目标与DB采纳的journal核对应单独执行。archive/roster ID是不透明逻辑标识，不可直接拼接为路径。Web Blob API不提供native清理接口。清理仅用unlink；禁止覆盖、截断或shred，因为stage可能通过硬链接与已发布目标共享inode。不跟随符号链接地确认普通文件类型，使用相对于持有的父目录FD的unlinkat，禁止递归删除。

## 共用运行示例与图（原文）

```swift
import ChronoProtocol
let engine = ChronoProtocol()
let output = try await engine.evaluate(metadata: requestJSON, state: currentState)
```


## 相关文档

- [使用与责任划分](../../docs/USAGE.zh-Hans.md)
