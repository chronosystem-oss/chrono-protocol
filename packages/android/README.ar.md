<div dir="rtl">

# واجهة Android AAR/Java

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | **العربية** | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[الوثائق](../../docs/README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](README.md) · 2026-10-29

JNI/Java لـarm64-v8a وminSdk26 وJava17، دون ABI أخرى أو غلاف Kotlin coroutine. يستخدم Gradle إضافات Java/Maven؛ AGP مسؤولية التطبيق. يفحص SHA256 وZIP وJNI والإشعارات ويجمع classes.jar الحالي.

الإحداثي المحلي `jp.co.chrono:chrono-protocol-android:1.0.0-rc.1` غير منشور في Central. تأتي PGP من `CHRONO_MAVEN_SIGNING_KEY` و`CHRONO_MAVEN_SIGNING_PASSWORD` الخارجيين. الاختبار بلا توقيع يتطلب flag صريحًا، وغياب المفتاح الحقيقي يفشل. استدعِ NativeBridge خارج UI؛ sidecar الفارغ يحتفظ بالحالة. لا يوقّع AAR كتطبيق APK.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

احتفظ بالمدخلات حتى عودة الاستدعاء المتزامن وحرر النتيجة الأصلية الكاملة مرة واحدة لا أبناءها منفصلين. لا يضمن مسح نسخ Swift/JVM/JS/GC بالكامل.

طابق الإصدار المتوقع وقائمة الملفات وثبّت المفتاح العام عبر قناة مستقلة عن المنتج. checksum وهوية التوقيع مختلفان. التوقيع المؤقت/ad-hoc ليس رسميًا. لا مفاتيح خاصة أو شهادات أو tokens في المصدر.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar=/absolute/path/to/verified-candidate.aar \
  -PchronoCandidateSHA256=EXPECTED_SHA256 \
  -PchronoUnsignedLocalCandidate=true
```

</div>


</div>
