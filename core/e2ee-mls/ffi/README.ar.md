<div dir="rtl">

# واجهة MLS C ABI

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | **العربية** | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[الوثائق](../../../docs/README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](README.md) · 2026-10-29

`st_mls_evaluate` استدعاء JSON UTF-8 متزامن؛ يفصل `st_mls_evaluate_separate` metadata بلا حالة عن اللقطة السرية. حرر التخصيص الأصلي الكامل مرة واحدة بـ`st_mls_free`/`st_mls_free_separate` ولا تحرر أبناءه منفصلين. يحدد safetap_mls.h الحدود والحالات.

النجاح ليس إذن اعتماد. تتبع merge/clear البروتوكول الموثّق والتسوية الدائمة. أمثلة C/C++ والمتن المحدود fixtures عامة، لا API توقيع عشوائي أو تسجيل إنتاجي.

في الإصدار 1.4.0 تستقبل `st_mls_evaluate_message` النص أو البيانات المشفرة في مخزن منفصل. عند النجاح تشير المصفوفة الفارغة wire أو plaintext إلى محتوى payload. حرر النتيجة كاملة مرة واحدة باستخدام `st_mls_free_message`.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

احتفظ بالمدخلات حتى عودة الاستدعاء المتزامن وحرر النتيجة الأصلية الكاملة مرة واحدة لا أبناءها منفصلين. لا يضمن مسح نسخ Swift/JVM/JS/GC بالكامل.

## المراجع

- [الاستخدام والمسؤوليات](../../../docs/USAGE.ar.md)
- [المعمارية والملكية](../../../docs/ARCHITECTURE.ar.md)
- [نطاق التحقق](../../../docs/VALIDATION.ar.md)
- [`safetap_mls.h`](include/safetap_mls.h)
- [`c_abi_smoke.c`](../../../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../../../tests/cpp_abi_smoke.cpp)
- [`bounded_corpus.py`](bounded_corpus.py)

</div>
