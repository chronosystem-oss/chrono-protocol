# 运行Web示例

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

[文档目录](../../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](README.md) · 2026-10-29

需要Node22+及本地构建Web包。传给serve.mjs的是含src/、wasm/、node_modules/的package/子目录，不是父目录。在Chromium打开localhost并点击，无需npm发布、CDN或中继账户。

每次新建短生命周期Worker，验证加密／回复及篡改、重放、错路由拒绝。不把明文或私有state发送页面。仍会通过HTTP读取本地资源。server仅限loopback开发，生产使用bundler／HTTPS。check.mjs点击两次。

最终限定检查修复了签名期间manifest差替、打包混入本地配置、Web读取失败／页面恢复、Android测试输入与清理边界。针对改动做复现与回归，不重跑未变的密码／实机性能测试。分发包含7种locale的README，跨文档链接指向同一版本的源码标签，推送该标签后即可访问。

## 共用运行示例与图（原文）

```sh
node examples/web/serve.mjs /path/to/verified-web-package
# Open http://127.0.0.1:8787 in Chromium
```


## 相关文档

- [`build_web_package.py`](../../scripts/build_web_package.py)
