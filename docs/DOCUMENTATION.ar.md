<div dir="rtl">

# جرد الوثائق وصيانتها

<!-- doc-languages:start -->
[English](DOCUMENTATION.md) | [日本語](DOCUMENTATION.ja.md) | [Français](DOCUMENTATION.fr.md) | [Español](DOCUMENTATION.es.md) | **العربية** | [简体中文](DOCUMENTATION.zh-Hans.md) | [繁體中文](DOCUMENTATION.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](DOCUMENTATION.md) · 2026-12-08

الإنجليزية مرجع تقني مفصل. اللغات مثل SafeTap: en/ja/fr/es/ar/zh-Hans/zh-Hant. الكتابتان الصينيتان منفصلتان؛ النص العربي RTL والكود LTR. اللغة والبلد والمنطقة الزمنية مختلفة.

تُحفظ الأدلة اليابانية الكاملة الموجودة وتُصحح. النسخ الجديدة أدلة دلالية موجزة بالعقود الأساسية لا ترجمة حرفية كاملة لكل الجداول التاريخية. تبقى الشيفرة والأوامر والمخططات أصلية ويُربط التفصيل بالإنجليزية. لا مراجعة تحرير مستقلة من ناطقين أصليين.

حدّث الفهرس ثم أعد التوليد وافحص البصمات والتغطية والروابط والكود والاستخراج. لا تعدّل LICENSE أو أصول المنبع أو الأدلة الآلية أو fixtures. لا تكرر اختبارات التشفير والأجهزة والأداء للنص؛ ولا يعني العمل على الوثائق إذنًا بالـ push أو النشر.

تبقى تعليمات وإعدادات المساعدين محلية ومستثناة وغير متتبعة بـGit. يرفضها الاستخراج حتى لو أضيفت لقائمة السماح. تُفحص نسب التأليف للمساعدين مع الحفاظ على المعرفات العادية وحقوق المنبع.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```mermaid
flowchart LR
 A[README] --> B[Locale index]
 B --> C[First conversation / examples]
 C --> D[Usage / platform contracts]
 D --> E[Scoped verification]
 E --> F[Security / licenses / release gates]
 classDef entry fill:#dbeafe,color:#111827
 classDef contract fill:#dcfce7,color:#111827
 class A,B,C entry
 class D,E,F contract
```

</div>

<div dir="ltr">

```sh
python3 scripts/localize_docs.py
python3 scripts/localize_docs.py --check
python3 scripts/check_docs.py
python3 scripts/check_source_hygiene.py
python3 -m unittest discover -s scripts/tests -p 'test_documentation.py' -v
python3 -m unittest discover -s scripts/tests -p 'test_public_source_export.py' -v
python3 scripts/verify_extraction.py
python3 scripts/export_public_source.py
```

</div>


</div>
