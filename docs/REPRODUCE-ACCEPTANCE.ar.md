<div dir="rtl">

# إعادة الاختبار على المضيف

<!-- doc-languages:start -->
[English](REPRODUCE-ACCEPTANCE.md) | [日本語](REPRODUCE-ACCEPTANCE.ja.md) | [Français](REPRODUCE-ACCEPTANCE.fr.md) | [Español](REPRODUCE-ACCEPTANCE.es.md) | **العربية** | [简体中文](REPRODUCE-ACCEPTANCE.zh-Hans.md) | [繁體中文](REPRODUCE-ACCEPTANCE.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](REPRODUCE-ACCEPTANCE.md) · 2026-10-29

استخدم libsodium موثّقًا وملفات lock مثبتة ومجلد إخراج جديدًا مملوكًا للاختبار. على macOS حدد Xcode كاملًا و`MACOSX_DEPLOYMENT_TARGET` متسقًا؛27.0 شرط المضيف المسجل لا ضمان لنظام قديم. أبقِ `strip=none` لوضع Release والماكرو الإجرائي.

اختبر الحد المتأثر فقط. بعد استبدال المكتبات ثبّت البصمات النهائية وأعد فحص مستهلكات C الثابتة والديناميكية. اختبار الذاكرة حالة واحدة لكل عملية ويتحقق من العدد والوحدات: byte على Darwin وkbyte على Linux. لا تعد قياس الأداء لتغيير نصي فقط.

## العقود والاحتياطات

تخص النتائج المدخلات والإصدارات والأدوات والظروف المسجلة. أعد استخدام الدليل المطابق واختبر الحد المتأثر بتغيير أو فشل أو نقص. لا تستبدل الفشل بنجاح ولا تعد اختبارات التشفير أو الأجهزة أو الأداء لتغيير نصي فقط.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-mls/Cargo.toml -p chrono-protocol-mls-ffi --test product_protocol
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-media/Cargo.toml --test history06_contract
```

</div>

<div dir="ltr">

```sh
sh scripts/build_mls_mobile.sh ios-sim
sh scripts/build_mls_mobile.sh android
```

</div>


## المراجع

- [إعادة الاختبارات المحمولة](REPRODUCE-MOBILE.ar.md)
- [نطاق التحقق](VALIDATION.ar.md)

</div>
