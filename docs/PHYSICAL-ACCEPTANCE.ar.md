<div dir="rtl">

# التحقق على أجهزة Apple

<!-- doc-languages:start -->
[English](PHYSICAL-ACCEPTANCE.md) | [日本語](PHYSICAL-ACCEPTANCE.ja.md) | [Français](PHYSICAL-ACCEPTANCE.fr.md) | [Español](PHYSICAL-ACCEPTANCE.es.md) | **العربية** | [简体中文](PHYSICAL-ACCEPTANCE.zh-Hans.md) | [繁體中文](PHYSICAL-ACCEPTANCE.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](PHYSICAL-ACCEPTANCE.md) · 2026-10-29

يُستخدم هاتفان iPhone مصرح بهما صراحة وتوقيع خارجي لتطبيق تجريبي معزول. التحضير لا يثبت شيئًا، وقد يسجل xcodebuild معرف اختبار في حساب المطوّر. لا يغيّر SafeTap أو حساباته.

يفحص `smoke` واجهات C/Swift والملفات وKeychain أثناء فتح القفل؛ و`conversation` طرفين بكل هاتف؛ و`cross` تبادل KeyPackage/Welcome والنص المشفر العام فقط. لا تُنقل الحالة الخاصة أو النصوص الواضحة. حماية الملف المثبتة تخص مدخلًا ضبطه المستدعي، لا كل المخرجات. القفل وPush وFiles والأداء الكبير اختبارات منفصلة.

## العقود والاحتياطات

تخص النتائج المدخلات والإصدارات والأدوات والظروف المسجلة. أعد استخدام الدليل المطابق واختبر الحد المتأثر بتغيير أو فشل أو نقص. لا تستبدل الفشل بنجاح ولا تعد اختبارات التشفير أو الأجهزة أو الأداء لتغيير نصي فقط.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```mermaid
flowchart LR
 A[Candidate device slice] --> B[Cross-compile only]
 B --> C[Physical execution unverified]
 classDef pending fill:#fee2e2,color:#111827
 class A,B,C pending
```

</div>

<div dir="ltr">

```mermaid
flowchart LR
 A[Verify candidate hashes] --> B[Build isolated signed dummy app]
 B --> C[Explicit physical device]
 C --> D[MLS ABI and private file rejection checks]
 D --> E[Exact result and owned cleanup]
 classDef target fill:#dbeafe,color:#111827
 class A,B,C,D,E target
```

</div>

<div dir="ltr">

```sh
python3 scripts/prepare_apple_device_probe.py --candidate "$CANDIDATE" --team "$TEAM"
```

</div>

<div dir="ltr">

```sh
xcodebuild -project "$PREPARED/ChronoDeviceProbe.xcodeproj" \
  -scheme ChronoDeviceProbe -configuration Release \
  -destination "platform=iOS,id=$PHONE_A" \
  -derivedDataPath "$PREPARED/DerivedData" -allowProvisioningUpdates build
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode smoke
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode conversation
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode cross
```

</div>


## المراجع

- [نطاق التحقق](VALIDATION.ar.md)

</div>
