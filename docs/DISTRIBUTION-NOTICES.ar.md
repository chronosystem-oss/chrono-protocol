<div dir="rtl">

# إشعارات التوزيع وإتاحة المصدر

<!-- doc-languages:start -->
[English](DISTRIBUTION-NOTICES.md) | [日本語](DISTRIBUTION-NOTICES.ja.md) | [Français](DISTRIBUTION-NOTICES.fr.md) | [Español](DISTRIBUTION-NOTICES.es.md) | **العربية** | [简体中文](DISTRIBUTION-NOTICES.zh-Hans.md) | [繁體中文](DISTRIBUTION-NOTICES.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](DISTRIBUTION-NOTICES.md) · 2026-10-29

اجمع Cargo وsodium الموقع وRust std/compiler-builtins وNDK ونص MPL بعد تحقق SHA256، دون تعديل النصوص الأصلية. اشترط مسارات نسبية معيارية وملفات عادية وقائمة دقيقة وارفض الإضافة والنقص والتعديل. يرث APK إشعارات AAR المستهلك.

المجموعات المحافظة ليست SBOM دقيقًا لما رُبط ولا رأيًا قانونيًا. استخراج المصدر العام ليس عرض المصدر الكامل؛ الأخير يضم Cargo المصحح وsodium ويُحل دون شبكة مع Cargo home فارغ. عند تغيير الإشعارات فقط افحص المنتج المستهلك والنصوص بدل إعادة تشفير لم يتغير.

تبقى تعليمات وإعدادات المساعدين محلية ومستثناة وغير متتبعة بـGit. يرفضها الاستخراج حتى لو أضيفت لقائمة السماح. تُفحص نسب التأليف للمساعدين مع الحفاظ على المعرفات العادية وحقوق المنبع.

## العقود والاحتياطات

احفظ LICENSE الإنجليزي والنصوص القانونية وحقوق المنبع. الترجمة إرشادية ولا تعيد ترخيص الاعتماديات إلىMIT أو تلغي الالتزامات وإتاحة المصدر. جمع الإشعارات آليًا لا يعتمد انطباقها.

تخص النتائج المدخلات والإصدارات والأدوات والظروف المسجلة. أعد استخدام الدليل المطابق واختبر الحد المتأثر بتغيير أو فشل أو نقص. لا تستبدل الفشل بنجاح ولا تعد اختبارات التشفير أو الأجهزة أو الأداء لتغيير نصي فقط.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```mermaid
flowchart LR
 C[Cargo notice inventory plus sodium] --> A[Apple sidecar]
 O[Own MIT plus references] --> B[Android AAR]
 R[Rust standard library / NDK runtime materials] --> G[Uncollected runtime notices]
 classDef old fill:#fee2e2,stroke:#b91c1c,color:#111827;
 class C,A,O,B,R,G old;
```

</div>

<div dir="ltr">

```mermaid
flowchart LR
 C[Hash-verified Cargo and sodium texts] --> N[Distribution notice tree]
 R[Hash-verified runtime capsule] --> N
 N --> A[Apple sidecar and complete source offer]
 N --> B[AAR assets then consuming APK assets]
 B --> V[Exact names and bytes plus unchanged native/code evidence]
 classDef fixed fill:#dcfce7,stroke:#15803d,color:#111827;
 class C,R,N,A,B,V fixed;
```

</div>


</div>
