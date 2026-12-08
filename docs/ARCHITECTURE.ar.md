<div dir="rtl">

# المعمارية والملكية

<!-- doc-languages:start -->
[English](ARCHITECTURE.md) | [日本語](ARCHITECTURE.ja.md) | [Français](ARCHITECTURE.fr.md) | [Español](ARCHITECTURE.es.md) | **العربية** | [简体中文](ARCHITECTURE.zh-Hans.md) | [繁體中文](ARCHITECTURE.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](ARCHITECTURE.md) · 2026-12-08

يمتلك التطبيق الواجهة وقاعدة المالك والوسيط الموثّق وحفظ المفاتيح. تستدعي موائمات Swift/Java/Worker نواة Rust المشتركة protocol/MLS/media دون نسخ مصادر التشفير.

أمان تخصيص الذاكرة الأصلية لا يستبدل المصادقة أو التفويض أو التخزين أو حفظ المفاتيح. حافظ على التوقيع وربط السياق ومنع التكرار الدائم وحواجز الأجيال. احتفظ بالتصحيحات والبصمات؛ وجود SDK مستقل لا يعني استبدال مكتبات SafeTap به.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```mermaid
flowchart LR
 A[Application UI and owner-scoped DB] --> B[Swift / Java / Worker adapter]
 B --> C[Rust protocol / MLS / media]
 A --> D[Authenticated relay and transport]
 E[Platform key custody] --> B
 classDef app fill:#dbeafe,color:#111827
 classDef core fill:#dcfce7,color:#111827
 class A,B,D,E app
 class C core
```

</div>


## المراجع

- [الاستخدام والمسؤوليات](USAGE.ar.md)
- [`SOURCE-MANIFEST.json`](../provenance/SOURCE-MANIFEST.json)
- [البنية وحدود النشر](LAYOUT.ar.md)

</div>
