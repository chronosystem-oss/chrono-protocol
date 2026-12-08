<div dir="rtl">

# البنية وحدود النشر

<!-- doc-languages:start -->
[English](LAYOUT.md) | [日本語](LAYOUT.ja.md) | [Français](LAYOUT.fr.md) | [Español](LAYOUT.es.md) | **العربية** | [简体中文](LAYOUT.zh-Hans.md) | [繁體中文](LAYOUT.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](LAYOUT.md) · 2026-10-29

يحتوي `core/` على Rust المشترك، و`packages/{apple,android,web}` على الموائمات، و`examples/{ios,android,web}` على أمثلة التعلم. تحتفظ الاختبارات والمتجهات والبرامج وملفات المنشأ بالأدلة القابلة للإعادة. حافظ على علاقات workspaces وlockfiles.

تبقى سجلات الصيانة والشجرة القديمة وGit bundle خاصة. لا تنشر تاريخ Git الحالي؛ استخرج فقط قائمة `PUBLICATION.json` الدقيقة عبر `export_public_source.py`. استبعد الذاكرة المؤقتة والمفاتيح والتطبيقات الموقعة والبيانات الشخصية وAGENTS.md. تُحفظ الملفات الثنائية كأصول إصدارات لا ضمن المصدر.

تبقى تعليمات وإعدادات المساعدين محلية ومستثناة وغير متتبعة بـGit. يرفضها الاستخراج حتى لو أضيفت لقائمة السماح. تُفحص نسب التأليف للمساعدين مع الحفاظ على المعرفات العادية وحقوق المنبع.

## العقود والاحتياطات

نسخة أولية دون توصية إنتاجية. التدقيق الخارجي اختياري وغير منفذ؛ تبقى المراجعة والإصلاح والتحقق والتراخيص والإبلاغ الخاص لازمة. نشر المصدر والتوزيع الرسمي منفصلان.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```text
chrono-protocol/
  core/                   Shared Rust components, C ABI and upstream patches
    e2ee-mls/
    e2ee-media/
    e2ee-protocol/
    e2ee-ratchet-contract/
  packages/
    apple/                Swift actor and local Swift Package (SPM)
    android/              JNI/Java adapter, AAR and local Maven package
    web/                  Worker-only MLS/media and encrypted storage
  tests/                  Cross-language/platform consumers and dummy probes
  test-vectors/           Public dummy protocol vectors
  scripts/                Build, package, verification and export tools
  docs/                   Usage, architecture and benchmark guides
  provenance/             Source hashes and notice inventory
  notices/                Preserved upstream legal texts
  PUBLICATION.json        Exact public-source membership
  .cache/                 Ignored generated outputs; never published
```

</div>

<div dir="ltr">

```sh
python3 scripts/export_public_source.py
```

</div>


## المراجع

- [شروط النشر والإنتاج](RELEASE-GATES.ar.md)
- [`LAYOUT-VERIFICATION.json`](../provenance/LAYOUT-VERIFICATION.json)
- [الحزم وتوقيع التوزيع](PACKAGES.ar.md)
- [أمثلة التعلم](../examples/README.ar.md)

</div>
