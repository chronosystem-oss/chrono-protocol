<div dir="rtl">

# الحزم وتوقيع التوزيع

<!-- doc-languages:start -->
[English](PACKAGES.md) | [日本語](PACKAGES.ja.md) | [Français](PACKAGES.fr.md) | [Español](PACKAGES.es.md) | **العربية** | [简体中文](PACKAGES.zh-Hans.md) | [繁體中文](PACKAGES.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](PACKAGES.md) · 2026-12-12

يستخدم Apple حزمة SPM محلية مولّدة تضم actor في Swift وإطاري XCFramework. يصدر Android ملف AAR موثّقًا وPOM إلى Maven محلي. تضم حزمة npm للويب ESM والأنواع وWASM واعتماديات sodium المثبتة. لم تُنشر حزم في أي سجل.

أعيد بناء iOS للجهاز والمحاكي وAndroid باستخدام Rust 1.99.1. نجحت أربعة اختبارات SPM وAPK يستخدم AAR من Maven فعليًا والتبادل ثنائي الاتجاه للرسائل والوسائط على بيئات افتراضية مخصصة. تحقق Node/Chromium Worker من المرفقات المتوافقة وقاعدة مشفرة دون شبكة، بما يشمل CAS والإلغاء والتراجع والإبطال. هذا لا يثبت أقدم نظام أو أداء الأجهزة الفعلية.

يوقّع minisign الإصدار وقائمة الملفات الدقيقة وبصماتها. ثبّت المفتاح العام عبر قناة مستقلة وتحقق من الإصدار المتوقع. تختلف أدوار checksum في SwiftPM وتوقيع Apple وPGP في Maven وإثبات المصدر npm/OIDC. لا تستخدم مفاتيح تجريبية أو ad-hoc للإصدار الحقيقي. أكمل التغليف ثم وقّع وأعد إنشاء ZIP وبصماته النهائية.

أصلحت المراجعة المحدودة النهائية تبديل manifest أثناء التوقيع وتسرب الملفات المحلية للحزم وفشل القراءة والعودة لصفحة Web وحدود مدخلات وتنظيف Android. اختُبرت الانحدارات المتأثرة دون إعادة التشفير أو أداء الأجهزة غير المتغير. تضم الحزم سبعة README؛ تشير الروابط المشتركة إلى وسم المصدر للإصدار نفسه وتعمل بعد دفع ذلك الوسم.

النسخة هي `1.38.0`. يستخدم تحضير SwiftPM وسم Git للمصدر `v1.38.0`؛ لا يحتوي Package.swift على حقل إصدار للحزمة. تحتوي إصدارات GitHub على المصدر فقط، ولم تُنشر أي حزمة في سجل حزم.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

طابق الإصدار المتوقع وقائمة الملفات وثبّت المفتاح العام عبر قناة مستقلة عن المنتج. checksum وهوية التوقيع مختلفان. التوقيع المؤقت/ad-hoc ليس رسميًا. لا مفاتيح خاصة أو شهادات أو tokens في المصدر.

نسخة أولية دون توصية إنتاجية. التدقيق الخارجي اختياري وغير منفذ؛ تبقى المراجعة والإصلاح والتحقق والتراخيص والإبلاغ الخاص لازمة. نشر المصدر والتوزيع الرسمي منفصلان.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
# Collect complete legal materials, after the native sodium setup in existing guides.
python3 scripts/collect_notices.py --fetch-missing
# Keep NOTICE_INVENTORY as the inventory.json path printed above.

# Apple: native candidate assembly remains in package_apple_candidate.py.
python3 scripts/prepare_apple_package.py "$APPLE_CANDIDATE" \
  --unsigned-test-input --codesign-identity -
# Use the generated package path with SwiftPM/Xcode, not the source directory
# whose ignored Artifacts/ inputs have not been prepared.

# Android: native input is the exact candidate AAR from build_android_binding.py.
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar="$ANDROID_CANDIDATE_AAR" \
  -PchronoCandidateSHA256="$ANDROID_CANDIDATE_SHA256" \
  -PchronoUnsignedLocalCandidate=true

# Web: wasm32 target + exact wasm-bindgen CLI must be installed first.
python3 scripts/build_web_package.py --notices "$NOTICE_INVENTORY"
```

</div>

<div dir="ltr">

```sh
# Secret key file comes from external local/CI secret storage. Never commit it.
CHRONO_SIGNING_KEY_FILE="$EXTERNAL_SECRET_KEY" \
  python3 scripts/sign_package.py sign "$PAYLOAD_DIRECTORY" --version 1.38.0
python3 scripts/sign_package.py verify "$PAYLOAD_DIRECTORY" --version 1.38.0 \
  --public-key "$PINNED_PUBLIC_KEY"
```

</div>

<div dir="ltr">

```sh
python3 -m unittest discover -s scripts/tests -p test_package_signatures.py -v
# Real local payloads, disposable signing key only:
python3 scripts/test_signed_packages.py --apple "$GENERATED_SPM_PACKAGE" \
  --android "$LOCAL_MAVEN_REPOSITORY" --web "$NPM_TARBALL"
```

</div>


## المراجع

- [واجهة Swift/SPM](../packages/apple/README.ar.md)
- [واجهة Android AAR/Java](../packages/android/README.ar.md)
- [واجهة Web/WASM والتخزين المشفر](../packages/web/README.ar.md)
- [`PACKAGE-VALIDATION-20261029.json`](../provenance/PACKAGE-VALIDATION-20261029.json)
- [شروط النشر والإنتاج](RELEASE-GATES.ar.md)
- [`TOOLCHAIN-1.99.1-VALIDATION-20261029.json`](../provenance/TOOLCHAIN-1.99.1-VALIDATION-20261029.json)
- [`SDK-CONTINUATION-20261029.json`](../provenance/SDK-CONTINUATION-20261029.json)
- [إعداد النشر](../release/SETUP.ar.md)
- [نطاق التحقق](VALIDATION.ar.md)

</div>
