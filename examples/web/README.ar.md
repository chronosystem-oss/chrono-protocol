<div dir="rtl">

# تشغيل مثال Web

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | **العربية** | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[الوثائق](../../docs/README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](README.md) · 2026-10-29

يلزم Node 22+ وحزمة Web مبنية محليًا. مرر إلى serve.mjs مجلد package/ الذي يضم src/ وwasm/ وnode_modules/، لا المجلد الأب. افتح localhost في Chromium واضغط. لا نشر npm أو CDN أو حساب وسيط.

يُنشأ Worker قصير كل مرة لفحص التشفير والرد ورفض العبث/replay/التوجيه الخاطئ. لا نص واضح أو حالة خاصة إلى الصفحة. توجد طلبات HTTP لأصول محلية. الخادم للتطوير على loopback؛ الإنتاج يستخدم bundler وHTTPS. يضغط check.mjs مرتين.

أصلحت المراجعة المحدودة النهائية تبديل manifest أثناء التوقيع وتسرب الملفات المحلية للحزم وفشل القراءة والعودة لصفحة Web وحدود مدخلات وتنظيف Android. اختُبرت الانحدارات المتأثرة دون إعادة التشفير أو أداء الأجهزة غير المتغير. تضم الحزم سبعة README؛ تشير الروابط المشتركة إلى وسم المصدر للإصدار نفسه وتعمل بعد دفع ذلك الوسم.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
node examples/web/serve.mjs /path/to/verified-web-package
# Open http://127.0.0.1:8787 in Chromium
```

</div>


## المراجع

- [`build_web_package.py`](../../scripts/build_web_package.py)

</div>
