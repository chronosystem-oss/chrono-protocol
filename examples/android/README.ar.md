<div dir="rtl">

# تشغيل مثال Android

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | **العربية** | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[الوثائق](../../docs/README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](README.md) · 2026-10-29

استخدم JDK 17+ وPython3.9+ وAndroid36/build-tools36.1.0 ومحاكي arm64 API 26+. مرر إلى build.py ملف AAR موثّق التوقيع باستقلال وSHA256 المتوقع. يفحص الحدود والإشعارات ويوقّع بهوية debug مؤقتة ليومين ويتحقق من محاذاة16KiB. لا يثبت أو ينشر.

ثبّت صراحة على المحاكي المخصص واضغط الزر. لا إذن شبكة. يرفض check.py الأجهزة الحقيقية والبيانات السابقة؛ يثبت جديدًا ويضغط مرتين ويحذف تطبيقه فقط.

أصلحت المراجعة المحدودة النهائية تبديل manifest أثناء التوقيع وتسرب الملفات المحلية للحزم وفشل القراءة والعودة لصفحة Web وحدود مدخلات وتنظيف Android. اختُبرت الانحدارات المتأثرة دون إعادة التشفير أو أداء الأجهزة غير المتغير. تضم الحزم سبعة README؛ تشير الروابط المشتركة إلى وسم المصدر للإصدار نفسه وتعمل بعد دفع ذلك الوسم.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
export JAVA_HOME=/path/to/jdk
export ANDROID_HOME=/path/to/android-sdk
python3 examples/android/build.py --aar /path/to/verified-sdk.aar --sha256 VERIFIED_SHA256
# Only when ready to use a dedicated emulator; substitute its serial and printed APK:
adb -s EMULATOR_SERIAL install -t /path/to/example.apk
adb -s EMULATOR_SERIAL shell am start -n jp.co.chrono.examples.protocol/jp.co.chrono.examples.DemoActivity
# After inspection, remove only this example:
adb -s EMULATOR_SERIAL uninstall jp.co.chrono.examples.protocol
```

</div>

<div dir="ltr">

```sh
python3 examples/android/check.py --serial EMULATOR_SERIAL --apk /path/to/example.apk
```

</div>


## المراجع

- [الحزم وتوقيع التوزيع](../../docs/PACKAGES.ar.md)

</div>
