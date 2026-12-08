<div dir="rtl">

# سياسة مراجعة الإصدار

<!-- doc-languages:start -->
[English](RELEASE-REVIEW-POLICY.md) | [日本語](RELEASE-REVIEW-POLICY.ja.md) | [Français](RELEASE-REVIEW-POLICY.fr.md) | [Español](RELEASE-REVIEW-POLICY.es.md) | **العربية** | [简体中文](RELEASE-REVIEW-POLICY.zh-Hans.md) | [繁體中文](RELEASE-REVIEW-POLICY.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](RELEASE-REVIEW-POLICY.md) · 2026-10-29

تدقيق التشفير وإدارة المفاتيح الخارجي المستقل اختياري ولم يُجرَ. تبقى المراجعة الداخلية وإصلاح العيوب والتحقق من الأنظمة والمنتجات المعلنة والتراخيص وقناة الإبلاغ الخاصة والقرار الصريح مطلوبة. لا تسمّ الاختبارات الآلية أو مراجعة المشرفين تدقيقًا خارجيًا.

## العقود والاحتياطات

نسخة أولية دون توصية إنتاجية. التدقيق الخارجي اختياري وغير منفذ؛ تبقى المراجعة والإصلاح والتحقق والتراخيص والإبلاغ الخاص لازمة. نشر المصدر والتوزيع الرسمي منفصلان.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```mermaid
flowchart LR
 A[Internal review and defect remediation] --> B[Platform and artifact acceptance]
 B --> C[License and distribution checks]
 C --> D[Explicit release decision]
 E[Optional external audit] -.findings.-> A
 classDef required fill:#dcfce7,color:#111827
 classDef optional fill:#dbeafe,color:#111827
 class A,B,C,D required
 class E optional
```

</div>


## المراجع

- [شروط النشر والإنتاج](RELEASE-GATES.ar.md)
- [نطاق التحقق](VALIDATION.ar.md)

</div>
