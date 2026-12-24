# Web/WASM与加密存储接口

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

[文档目录](../../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](README.md) · 2026-10-29

先`initialize`再在专用Worker调用`evaluateSeparate`，拒绝window运行。`sealMedia`／`openMedia`使用原生兼容STMEDIA1：XChaCha20-Poly1305 secretstream、1MiB块、最大10MiB。从认证manifest取得key32B、binding 65B、长度和SHA256；验证所有MAC、FINAL、长度、EOF前不返回明文Blob。无Web archive／backup API。

BrowserVault按owner／generation使用AES-256-GCM和IndexedDB。默认存储不可导出CryptoKey；externalKey模式不存该钥，用键验证记录拒绝误钥。须AES256、encrypt/decrypt、不可导出。owner来自认证注册。先读revision再读state、计算、单次CAS事务保存state/outbox/history后投递；ACK后原子删除outbox。

取消、存储失败、冲突保留旧状态。revoke删除旧钥和记录并保留世代tombstone，是破坏操作而非历史迁移；close使handle失效。上限record32MiB、commit 64MiB／256项、listIDs 1000项（字典序）、每钥1000000条加密记录。配额、驱逐、恢复、密钥迁移、全DB回滚检测锚点由宿主负责。

这不是抵御XSS、同源恶意代码或整个profile失窃的硬件隔离。不保证JS／Blob／GC／上游wrapper副本彻底清除。已用Playwright验证Chromium、Firefox与WebKit引擎，Safari／Firefox正式版与移动浏览器待验证。固定sodium JS 0.8.4／runtime 1.0.22，保留ISC原文。

最终限定检查修复了签名期间manifest差替、打包混入本地配置、Web读取失败／页面恢复、Android测试输入与清理边界。针对改动做复现与回归，不重跑未变的密码／实机性能测试。分发包含7种locale的README，跨文档链接指向同一版本的源码标签，推送该标签后即可访问。

写入、建钥、撤销和ACK删除必须使用IndexedDB strict耐久性，否则以durability_unavailable拒绝；这不保证防止整个数据库回滚或设备丢失。VaultError.code区分revision_conflict、stale_generation/closed、quota_exceeded、storage_error/aborted等。成功取消使用cancelled（名称AbortError）；开始提交后的迟到取消以实际保存结果为准，不泄漏全局异常。认证ACK后，acknowledgeOutbox({expectedRevision, ids, signal})可原子删除1至256个不重复ID，保持状态密文、revision、历史和密钥使用计数不变，再加密次数为0。与新状态提交冲突时须重新读取并核对；保留commit的deleteOutbox。取消Task或中断线程不会停止同步MLS，宿主须用代际和CAS阻止采纳过期结果。

当前Rust源码清除bridge输入输出、它拥有的发送Operation（Send / SendBound / SendBoundAttachments / SendBoundControl）正文，以及最后一个引用释放时的共享存储字节。media wrapper清除sodium状态。存活的snapshot仍保留字节，不保证清除所有上游MLS或序列化中间副本，也不假设旧同梱WASM已包含这些修正。MLS拒绝用MlsError.status区分，JS参数形状错误为TypeError。外部versionchange或连接关闭后读写返回closed，不会隐式重建DB。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

附件预期digest、key、binding与长度来自认证manifest，不取自不可信文件。完整认证、FINAL、长度、EOF检查前不公开明文，取消／失败不输出部分结果。

native异常终止可能在目标的私有父目录留下含明文的`.st-e2ee-<32位小写hex>.partial`。随机stage名是SDK内部信息，不向宿主返回，不能逐文件对应journal行。清理必须对整个物理目录加排他屏障，阻止新操作，并确认所有owner、进程、扩展与worker在该目录的活跃操作均为0，保持排他直至清理完成；无法确认则推迟。不得扫描共享目录或仅凭文件名删除。最终目标与DB采纳的journal核对应单独执行。archive/roster ID是不透明逻辑标识，不可直接拼接为路径。Web Blob API不提供native清理接口。清理仅用unlink；禁止覆盖、截断或shred，因为stage可能通过硬链接与已发布目标共享inode。不跟随符号链接地确认普通文件类型，使用相对于持有的父目录FD的unlinkat，禁止递归删除。

## 共用运行示例与图（原文）

```js
import {initialize,evaluateSeparate,BrowserVault} from '@chronosystem-oss/chrono-protocol';
await initialize();
// Authenticate the owner first. unlockedKey is an app-supplied non-extractable
// AES-256-GCM CryptoKey; its unlock/recovery mechanism belongs to the app.
const vault = await BrowserVault.open({owner:'env1.account.device',generation:1,
  externalKey:unlockedKey});
const revision = await vault.revision(); // Capture BEFORE reading/evaluating.
const current = await vault.read('state');
const prepared = evaluateSeparate(requestJSONBytes,current ?? new Uint8Array());
// For a state-transition operation only (read-only operations return empty state):
await vault.commit({expectedRevision:revision,state:prepared.state,
  outbox:[{id:logicalMessageID,bytes:prepared.metadata}],history:[]});
// Only now may the host send the staged outbox data.
```

```sh
wasm-bindgen .cache/package-target/wasm32-unknown-unknown/release/chrono_protocol_web.wasm \
  --target web --out-dir packages/web/wasm
cd packages/web
npm ci --ignore-scripts
npm test
npm run test:types
npm run test:browser
CHRONO_NATIVE_INTEROP=/absolute/path/to/chrono_mls_interop npm run test:native
CHRONO_NATIVE_MEDIA=/absolute/path/to/chrono_media_interop npm run test:media-native
```


## 相关文档

- [使用与责任划分](../../docs/USAGE.zh-Hans.md)
