<div dir="rtl">

# إعادة الاختبارات المحمولة

<!-- doc-languages:start -->
[English](REPRODUCE-MOBILE.md) | [日本語](REPRODUCE-MOBILE.ja.md) | [Français](REPRODUCE-MOBILE.fr.md) | [Español](REPRODUCE-MOBILE.es.md) | **العربية** | [简体中文](REPRODUCE-MOBILE.zh-Hans.md) | [繁體中文](REPRODUCE-MOBILE.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](REPRODUCE-MOBILE.md) · 2026-12-12

استخدم Rust 1.100.1 (استخدمت التشغيلات المسجلة على الأجهزة المحمولة 1.99.1) والأهداف المطلوبة وXcode كاملًا وNDK30 موثّقًا. الحد الأدنى iOS 17.0 مستقل عن نشر المضيف27.0. يستخدم Android رابط API 26 ومحاذاة ELF 16KiB. لا تستبدل نواتج sodium السابقة وافصل `CARGO_TARGET_DIR` لكل هدف.

أنشئ محاكيًا وAVD مخصصين وحدد UUID/serial صراحة. الاختبارات الأصلية ومستهلِكات C والتوافق اختبارات منفصلة. يتبادل `chrono_mls_interop` و`chrono_media_interop` المصافحة العامة والنص المشفر فقط، لا اللقطات الخاصة. نظّف المساحات الجديدة فقط واحتفظ بالإخفاقات.

## العقود والاحتياطات

تخص النتائج المدخلات والإصدارات والأدوات والظروف المسجلة. أعد استخدام الدليل المطابق واختبر الحد المتأثر بتغيير أو فشل أو نقص. لا تستبدل الفشل بنجاح ولا تعد اختبارات التشفير أو الأجهزة أو الأداء لتغيير نصي فقط.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
python3 scripts/build_sodium_mobile.py ios-sim
python3 scripts/build_sodium_mobile.py android
```

</div>

<div dir="ltr">

```sh
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-mls/Cargo.toml \
  -p chrono-protocol-mls-ffi --test product_protocol --no-run --message-format=json > "$OUTPUT/mls.jsonl"
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-media/Cargo.toml \
  --test history06_contract --test history_ffi_contract --test cancel_contract \
  --no-run --message-format=json > "$OUTPUT/media.jsonl"
```

</div>

<div dir="ltr">

```sh
python3 scripts/test_mobile_native.py ios-sim --device "$SIMULATOR_UUID" \
  --artifacts "$IOS_OUTPUT/mls.jsonl" --artifacts "$IOS_OUTPUT/media.jsonl"
python3 scripts/test_mobile_native.py android --device "$EMULATOR_SERIAL" \
  --artifacts "$ANDROID_OUTPUT/mls.jsonl" --artifacts "$ANDROID_OUTPUT/media.jsonl"
```

</div>

<div dir="ltr">

```sh
python3 -O scripts/test_mobile_interop.py --simulator "$SIMULATOR_UUID" \
  --emulator "$EMULATOR_SERIAL" --ios-receipt "$IOS_PROBE_RECEIPT" \
  --android-receipt "$ANDROID_PROBE_RECEIPT"
python3 scripts/test_mobile_c_abi.py ios-sim "$IOS_RELEASE_DIRECTORY" --device "$SIMULATOR_UUID"
python3 scripts/test_mobile_c_abi.py android "$ANDROID_RELEASE_DIRECTORY" --device "$EMULATOR_SERIAL"
python3 -O -m unittest discover -s scripts/tests -p test_mobile_results.py -v
```

</div>


## المراجع

- [نطاق التحقق](VALIDATION.ar.md)

</div>
