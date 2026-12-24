# 執行Android範例

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

[文件目錄](../../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](README.md) · 2026-10-29

使用JDK17+、Python 3.9+、Android 36／build-tools36.1.0及API26+ arm64模擬器。將獨立驗證簽章的AAR與預期SHA256傳給build.py。builder檢查邊界／通知，以2天有效的一次性debug身分簽章並驗證16KiB對齊，不安裝或發布。

明確指定serial手動安裝至專用模擬器後點擊按鈕。無網路權限。check.py拒絕實機與既有範例資料，僅新安裝、點擊兩次並刪除自己的應用。

最終限定檢查修正了簽章期間manifest替換、封裝混入本機設定、Web讀取失敗／頁面復原、Android測試輸入與清理界限。針對改動做重現與回歸，不重跑未變的密碼／實機效能測試。散布包含7種locale的README，跨文件連結指向同一版本的原始碼標籤，推送該標籤後即可存取。

## 共用執行範例與圖（原文）

```sh
export JAVA_HOME=/path/to/jdk
export ANDROID_HOME=/path/to/android-sdk
python3 examples/android/build.py --aar /path/to/verified-sdk.aar --sha256 VERIFIED_SHA256
# Only when ready to use a dedicated emulator; substitute its serial and printed APK:
adb -s EMULATOR_SERIAL install -t /path/to/example.apk
adb -s EMULATOR_SERIAL shell am start -n jp.co.chrono.examples.protocol/jp.co.chrono.examples.DemoActivity
# After inspection, remove only this example:
adb -s EMULATOR_SERIAL uninstall jp.co.chrono.examples.protocol
```

```sh
python3 examples/android/check.py --serial EMULATOR_SERIAL --apk /path/to/example.apk
```


## 相關文件

- [套件與散布簽章](../../docs/PACKAGES.zh-Hant.md)
