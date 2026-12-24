<div dir="rtl">

# Chrono Protocol

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | **العربية** | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[الوثائق](docs/README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](README.md) · 2026-12-23

مكونات تشفير طرفي متعددة المنصات مكتوبة بلغة Rust. تستخدم الرسائل بروتوكول MLS (RFC 9420) عبر OpenMLS بمجموعة تشفير واحدة يكون فيها تبادل المفاتيح هجينًا ML-KEM-768 + X25519، وتحمي libsodium المرفقات والسجلات المحمولة. لا تُخترع بدائيات تشفير جديدة. تشمل الواجهات C ABI وSwift/SPM وAndroid JNI/Java AAR وWeb Worker/WASM. تحمل حزم Rust الاسم `chrono-protocol-*`، وتحتفظ ترويسات C والدوال `st_mls_*` بأسمائها السابقة.

إصدار تجريبي دون توصية للإنتاج. لم يُجرَ تدقيق تشفيري خارجي مستقل؛ وهو اختياري، ونجاح الاختبارات ليس تدقيقًا. الشيفرة الخاصة بنا مرخصة بـ MIT مع الحفاظ على تراخيص المصادر الأصلية. تُستبعد مقارنات libsignal وتطبيقات ratchet الثنائية. ابدأ بمحادثة وهمية دون حسابات أو مفاتيح حقيقية.

الخصائص والحدود: يوفر MLS السرية الأمامية والأمان بعد الاختراق عندما يجدد الأعضاء مفاتيحهم. مع المغلفات المختومة (`seal_envelope`) يسلّم الخادم الوسيط الرسائل دون معرفة المرسل، ودونها يراه. يهدف تبادل المفاتيح الهجين إلى منع فك تشفير الحركة المسجلة اليوم بواسطة حاسوب كمي مستقبلي، وتستخدم المغلفات المختومة آلية KEM الهجينة نفسها. تبقى التواقيع تقليدية (Ed25519)، ويستخدم تشفير الرسائل AES-128-GCM (مفاتيح 128 بت، الفئة 1 لدى NIST)، وتستخدم رموز Privacy Pass خوارزمية RSA العمياء التقليدية (للتفويض فقط). يأتي رمز المجموعة 0x0010 من تصحيح مضمّن لـ OpenMLS؛ وإذا خصصت المسودة رمزًا آخر فلن يتوافق هذا الإصدار مع التطبيقات التي تتبعها.

إصدار البناء Rust 1.100.1 والحد الأدنى المعلن1.91. سجل قياس تاريخي واحد على الحاسوب المضيف تشفير نحو100MB خلال0.590s وفكّه خلال0.558s، مع ذروة RSS مقدارها4.25MiB للتشفير. ليست هذه ضمانات لأداء SDK الحالي ولا مقارنة تفوق على منتجات أخرى.

في 2026-10-30 يستخدم SafeTap iOS Staging مرشح SPM المحلي: نجح 32 اختباراً محدداً دون تخطي على iOS 26.5 Simulator. نجح اختبار SDK المختصر والترحيل المشفر بالحزمة نفسها على جهازي iPhone. نجحت أيضاً الدردشة العادية عبر خادم Staging في الاتجاهين: أربعة اختبارات UI، وعرض الرسالة لدى المستلم، وفحص محدد للنص المشفر وACK. لا يشمل ذلك تغطية UI/Push/Files كاملة أو اعتماد الإنتاج.

في 2026-12-23: نجحت 14 حالة من متجهات الاختبار الرسمية لمجموعة عمل MLS (16 ملفًا، الحزم 0x0001 إلى 0x0003)، والتشغيل البيني مع OpenMLS 0.10.0 دون تعديل ومع mls-rs 0.58.2 على الحزمة 0x0010. كما فُحصت مجموعة roster من 10,000 عضو على جهاز مضيف بحدود مرفوعة، وانضم جميع الأعضاء المدعوين البالغ عددهم 9,999 وفكوا التشفير وحصلوا على المفاتيح نفسها. لا توجد متجهات رسمية للحزمة 0x0010؛ وليس هذا إثباتًا أمنيًا ولا تدقيقًا. تسمح المكتبة والحزم بما يصل إلى 1,000 عضو.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

نسخة أولية دون توصية إنتاجية. التدقيق الخارجي اختياري وغير منفذ؛ تبقى المراجعة والإصلاح والتحقق والتراخيص والإبلاغ الخاص لازمة. نشر المصدر والتوزيع الرسمي منفصلان.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
python3 scripts/verify_extraction.py
python3 -m unittest discover -s scripts/tests -v
for crate in e2ee-protocol e2ee-ratchet-contract e2ee-mls e2ee-media; do
  cargo metadata --locked --offline --format-version 1 \
    --manifest-path "core/$crate/Cargo.toml" > /dev/null
done
```

</div>

<div dir="ltr">

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

</div>


## المراجع

- [أمثلة التعلم](examples/README.ar.md)
- [الاستخدام والمسؤوليات](docs/USAGE.ar.md)
- [نطاق التراخيص](LICENSE-SCOPE.ar.md)
- [القياسات وحدودها](docs/BENCHMARKS.ar.md)
- [الحزم وتوقيع التوزيع](docs/PACKAGES.ar.md)
- [`PACKAGES.ja.md`](docs/PACKAGES.ja.md)
- [`SOURCE-MANIFEST.json`](provenance/SOURCE-MANIFEST.json)
- [المعمارية والملكية](docs/ARCHITECTURE.ar.md)
- [دمج مكتبات Apple](docs/APPLE-CANDIDATE.ar.md)
- [عقود JNI على Android](docs/ANDROID-BINDING.ar.md)
- [إعادة الاختبار على المضيف](docs/REPRODUCE-ACCEPTANCE.ar.md)
- [إعادة الاختبارات المحمولة](docs/REPRODUCE-MOBILE.ar.md)
- [`MLS-ALL-MEMBERS-20261223.json`](provenance/MLS-ALL-MEMBERS-20261223.json)
- [`MLS-EVIDENCE-1.38.1-20261224.json`](provenance/MLS-EVIDENCE-1.38.1-20261224.json)
- [نطاق التحقق](docs/VALIDATION.ar.md)
- [شروط النشر والإنتاج](docs/RELEASE-GATES.ar.md)
- [البنية وحدود النشر](docs/LAYOUT.ar.md)
- [سياسة الأمن](SECURITY.ar.md)
- [المساهمة والتطوير](CONTRIBUTING.ar.md)
- [سياسة مراجعة الإصدار](docs/RELEASE-REVIEW-POLICY.ar.md)
- [`LICENSE`](LICENSE)
- [`LICENSE.ja.md`](LICENSE.ja.md)
- [اعتماديات الجهات الأخرى](THIRD-PARTY.ar.md)
- [إشعارات التوزيع وإتاحة المصدر](docs/DISTRIBUTION-NOTICES.ar.md)

</div>
