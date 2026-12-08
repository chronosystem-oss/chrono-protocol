<div dir="rtl">

# عقود JNI على Android

<!-- doc-languages:start -->
[English](ANDROID-BINDING.md) | [日本語](ANDROID-BINDING.ja.md) | [Français](ANDROID-BINDING.fr.md) | [Español](ANDROID-BINDING.es.md) | **العربية** | [简体中文](ANDROID-BINDING.zh-Hans.md) | [繁體中文](ANDROID-BINDING.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](ANDROID-BINDING.md) · 2026-10-29

موائم محدود arm64-v8a/API 26 ببايت كود Java 17. الحدود: metadata 128MiB وحالة32MiB ومفتاح أرشيف32B ومفتاح ملف32B وربط65B وبصمة32B ومدخل history06 حتى256KiB. الإلغاء بفحص AtomicBoolean متزامن؛ null يعطله. تُمسح نسخ JNI ولا يضمن مسح JVM/GC.

يُحل فقط السلف الثابت لاسم Android البديل `/data/user/<current-user>`، وتبقى اللواحق غير الموثوقة خاضعة لـFD/no-follow. يُفتح FIFO دون حجب ثم يُشترط ملف عادي. يثبّت manifest ملفي .so وبصماتهما ومحاذاة ELF LOAD 16KiB. ثبّت APK جديدًا فقط ونظف عناصره الدقيقة بعد النجاح.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

احتفظ بالمدخلات حتى عودة الاستدعاء المتزامن وحرر النتيجة الأصلية الكاملة مرة واحدة لا أبناءها منفصلين. لا يضمن مسح نسخ Swift/JVM/JS/GC بالكامل.

قد يترك التوقف غير الطبيعي نصاً واضحاً في `.st-e2ee-<32 hex lowercase>.partial` داخل المجلد الأب الخاص للوجهة. الاسم العشوائي داخلي ولا يعاد إلى المضيف، فلا يمكن ربط كل ملف بصف في سجل العمليات. قبل التنظيف امنع العمليات الجديدة وتأكد من عدم وجود أي عملية حية تستخدم المجلد الفيزيائي كله عبر جميع المالكين والعمليات والامتدادات وworkers، واحتفظ بالإقصاء حتى النهاية؛ وإلا أجّل التنظيف. لا تفحص مجلدات مشتركة ولا تحذف بالاسم وحده. طابق الوجهات النهائية واعتماد DB مع السجل بشكل منفصل. معرفات archive/roster مبهمة ولا تدمج مباشرة في المسارات. لا توفر Web Blob تنظيف ملفات native. احذف الرابط باستخدام unlink فقط؛ لا تكتب فوق الملف ولا تختصره ولا تستخدم shred، فقد يشارك رابط صلب inode مع وجهة منشورة. تحقق من أنه ملف عادي دون تتبع الروابط الرمزية، واستخدم unlinkat نسبة إلى FD المحتفظ به للمجلد الأب، ولا تحذف بشكل تكراري.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```mermaid
flowchart LR
    A[Native executable tests] --> B[Shell-owned private paths]
    B --> C[App sandbox unverified]
    classDef known fill:#d7f0de,color:#102a15
    classDef gap fill:#ffe1d5,color:#512512
    class A,B known
    class C gap
```

</div>

<div dir="ltr">

```mermaid
flowchart LR
    A[Hash-pinned two native libraries] --> B[Private AAR]
    B --> C[Fresh test-only APK consumes AAR]
    C --> D[Actual ART / JNI / app-private storage]
    D --> E[Result and exact-owned cleanup receipt]
    classDef measured fill:#d7f0de,color:#102a15
    class A,B,C,D,E measured
```

</div>


## المراجع

- [الحزم وتوقيع التوزيع](PACKAGES.ar.md)
- [الاستخدام والمسؤوليات](USAGE.ar.md)

</div>
