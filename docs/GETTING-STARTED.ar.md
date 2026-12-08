<div dir="rtl">

# أول محادثة مشفرة

<!-- doc-languages:start -->
[English](GETTING-STARTED.md) | [日本語](GETTING-STARTED.ja.md) | [Français](GETTING-STARTED.fr.md) | [Español](GETTING-STARTED.es.md) | **العربية** | [简体中文](GETTING-STARTED.zh-Hans.md) | [繁體中文](GETTING-STARTED.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](GETTING-STARTED.md) · 2026-10-29

اختر iOS أوAndroid أوWeb من examples وجهز SDK محليًا موثّقًا. يحتاج iOS إلى Apple Silicon/Xcode/XcodeGen، وAndroid إلى JDK 17+/Python 3.9+/SDK، وWeb إلى Node 22+/WASM مولد. لا حساب حقيقي أو وسيط أو نشر.

ثبّت مفاتيح طرفين جديدين مباشرة ثم KeyPackage وWelcome والنص المشفر وفك التشفير والرد ورفض العبث. لا تنقل اعتماد الحالة بالذاكرة إلى منتج؛ نفّذ معاملة ذرية لـDB/outbox/السجل. HTTPS/WSS والتفويض والمفاتيح والاستعادة والاحتفاظ وخصوصية الإشعارات مسؤولية التطبيق.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```mermaid
sequenceDiagram
 participant A as Alice (local)
 participant B as Bob (local)
 A->>B: Directly verify public identity pins
 B->>A: Public KeyPackage
 A->>B: Welcome
 A->>A: Prepare next state and encrypted message
 A->>B: Copy ciphertext only (in-memory relay)
 B->>B: Verify binding, decrypt, adopt ephemeral state
 B->>A: Encrypted reply
 A->>A: Verify reply; reject altered ciphertext
```

</div>


## المراجع

- [تشغيل مثال iOS](../examples/ios/README.ar.md)
- [تشغيل مثال Android](../examples/android/README.ar.md)
- [تشغيل مثال Web](../examples/web/README.ar.md)
- [الاستخدام والمسؤوليات](USAGE.ar.md)
- [الحزم وتوقيع التوزيع](PACKAGES.ar.md)
- [سياسة الأمن](../SECURITY.ar.md)
- [نطاق التراخيص](../LICENSE-SCOPE.ar.md)
- [نطاق التحقق](VALIDATION.ar.md)
- [شروط النشر والإنتاج](RELEASE-GATES.ar.md)

</div>
