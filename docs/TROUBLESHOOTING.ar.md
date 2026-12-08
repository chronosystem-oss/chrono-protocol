<div dir="rtl">

# الأسئلة واستكشاف الأخطاء

<!-- doc-languages:start -->
[English](TROUBLESHOOTING.md) | [日本語](TROUBLESHOOTING.ja.md) | [Français](TROUBLESHOOTING.fr.md) | [Español](TROUBLESHOOTING.es.md) | **العربية** | [简体中文](TROUBLESHOOTING.zh-Hans.md) | [繁體中文](TROUBLESHOOTING.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](TROUBLESHOOTING.md) · 2026-10-29

غياب Artifacts فيSPM: جهز الحزمة المحلية المولدة. خطأ رابط x86_64: استخدم محاكي arm64. بصمة AAR خاطئة: توقف ولا تستبدل المتوقع بقيمة تنزيل غير موثوق. غياب `/sdk/src/index.js`: اختر package/. رفض window: استخدم Worker.

الحالة الفارغة لا تعني الحذف. فشل commit: لا إرسال أو نشر نص واضح أو ACK؛ أعد التقييم. فقد IndexedDB/المفتاح يستلزم استعادة موثّقة أو تسجيلًا جديدًا لا عودة صامتة لهوية قديمة. لا ضبط تلقائي لـKeychain/Keystore. نسخ100k ليس قياس تسليم MLS. احتفظ بالإخفاقات ونظف المملوك المتحقق فقط.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

## المراجع

- [أول محادثة مشفرة](GETTING-STARTED.ar.md)
- [واجهة Web/WASM والتخزين المشفر](../packages/web/README.ar.md)
- [الحزم وتوقيع التوزيع](PACKAGES.ar.md)
- [سياسة الأمن](../SECURITY.ar.md)

</div>
