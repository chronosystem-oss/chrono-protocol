<div dir="rtl">

# تشغيل مثال iOS

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | **العربية** | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[الوثائق](../../docs/README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](README.md) · 2026-10-29

يتطلب Apple Silicon وXcode كاملًا وXcodeGen وحزمة SPM محلية مولدة بإطارات موثّقة. اضبط مسار الحزمة في project.yml ثم ولّد المشروع. لا يفترض URL عامة لـSPM. arm64 فقط والحد iOS 17 لا يضمن كل الإصدارات.

على محاكي مخصص اضغط Run encrypted conversation للتحقق من الرسالة والرد ورفض العبث. يضغط DemoUITests مرتين ويفحص جلسات جديدة ويحفظ لقطة شاشة. لا هوية شركة أو team مضمنة؛ توقيع محاكي فقط.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
cd examples/ios
xcodegen generate
xcodebuild -project ChronoProtocolDemo.xcodeproj -scheme ChronoProtocolDemo \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath ../../.cache/examples-ios CODE_SIGNING_ALLOWED=NO build
open ChronoProtocolDemo.xcodeproj
```

</div>


## المراجع

- [الحزم وتوقيع التوزيع](../../docs/PACKAGES.ar.md)

</div>
