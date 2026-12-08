<div dir="rtl">

# دمج مكتبات Apple

<!-- doc-languages:start -->
[English](APPLE-CANDIDATE.md) | [日本語](APPLE-CANDIDATE.ja.md) | [Français](APPLE-CANDIDATE.fr.md) | [Español](APPLE-CANDIDATE.es.md) | **العربية** | [简体中文](APPLE-CANDIDATE.zh-Hans.md) | [繁體中文](APPLE-CANDIDATE.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](APPLE-CANDIDATE.md) · 2026-10-29

تتوفر ChronoMLS/ChronoMedia كـXCFramework لجهاز ومحاكي arm64. تمنع مساحات أسماء الترويسات المنفصلة التصادم. طابق بصمات المدخلات وبعد التغليف وأرفق الإشعارات.

توليد SPM واختبار الربط/الوحدة Swift والتجربة الفعلية المصرح بها مراحل منفصلة. حد البناء17.0 لا يثبت تشغيل iOS 17. لا تحفظ الثنائيات أو الشهادات أو الملفات التعريفية أو معرفات الأجهزة في المصدر. Keychain وحماية الملفات وذرية القاعدة ودورة الحياة مسؤولية المضيف.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

طابق الإصدار المتوقع وقائمة الملفات وثبّت المفتاح العام عبر قناة مستقلة عن المنتج. checksum وهوية التوقيع مختلفان. التوقيع المؤقت/ad-hoc ليس رسميًا. لا مفاتيح خاصة أو شهادات أو tokens في المصدر.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
python3 scripts/package_apple_candidate.py --device-libraries "$DEVICE_RELEASE"   --simulator-libraries "$SIMULATOR_RELEASE" --notices "$NOTICE_INVENTORY"
python3 scripts/test_apple_modules.py "$CANDIDATE" --simulator "$SIMULATOR_UUID"
```

</div>


## المراجع

- [الحزم وتوقيع التوزيع](PACKAGES.ar.md)
- [إعادة الاختبارات المحمولة](REPRODUCE-MOBILE.ar.md)
- [التحقق على أجهزة Apple](PHYSICAL-ACCEPTANCE.ar.md)
- [نطاق التحقق](VALIDATION.ar.md)

</div>
