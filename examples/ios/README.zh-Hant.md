# 執行iOS範例

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

[文件目錄](../../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](README.md) · 2026-10-29

需要Apple Silicon、完整Xcode、XcodeGen和包含已驗證XCFramework的產生SPM。調整project.yml的package路徑後產生專案，不假定公開SPM URL。限定arm64，最低iOS17不等於驗證所有版本。

專用模擬器點擊Run encrypted conversation驗證訊息、回覆和竄改拒絕。DemoUITests點擊兩次，確認新session與畫面並保留截圖。不嵌入公司簽章／team，僅模擬器簽章。

## 共用執行範例與圖（原文）

```sh
cd examples/ios
xcodegen generate
xcodebuild -project ChronoProtocolDemo.xcodeproj -scheme ChronoProtocolDemo \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath ../../.cache/examples-ios CODE_SIGNING_ALLOWED=NO build
open ChronoProtocolDemo.xcodeproj
```


## 相關文件

- [套件與散布簽章](../../docs/PACKAGES.zh-Hant.md)
