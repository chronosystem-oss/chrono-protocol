<div dir="rtl">

# الاستخدام والمسؤوليات

<!-- doc-languages:start -->
[English](USAGE.md) | [日本語](USAGE.ja.md) | [Français](USAGE.fr.md) | [Español](USAGE.es.md) | **العربية** | [简体中文](USAGE.zh-Hans.md) | [繁體中文](USAGE.zh-Hant.md)

[الوثائق](README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](USAGE.md) · 2026-12-12

يوفر SDK عمليات KeyPackage/Welcome في MLS ورسائل مرتبطة بسياقها وتدفقات مرفقات موثقة وترميز السجل واستعادة مرحلية. لا يوفر سياسات مجموعات عشوائية أو خادمًا كاملًا أو Push أو واجهة بلاغات. يدعم Web تشغيل MLS في Worker ومرفقات STMEDIA1 حتى10MiB وIndexedDB مشفرًا، دون API للأرشيف.

تقرأ الواجهة قاعدة محلية خاصة بالمالك وتشترك بتحديثاتها. يحضّر العامل نتيجة مؤقتة، ثم تتحقق القاعدة من المراجعة المتوقعة وتحفظ الحالة وoutbox والسجل ذريًا قبل الإرسال. عند الاستقبال، تتحقق وتفك التشفير وتحفظ الحالة ومنع التكرار والسجل قبل تحديث الواجهة وإرسال ACK. التعارض يتطلب إعادة القراءة والتقييم.

لا تنفّذ الاستدعاءات الأصلية المتزامنة على خيط الواجهة. احترم عمر callbacks والمخازن المستعارة، دون رمي استثناء أو إعادة دخول للكود الأصلي. تبقى الاستعادة المرحلية مخفية حتى اكتمال التحقق والتفعيل الذري.

لا تُحذف المفاتيح الخاصة لحزم KeyPackage غير المستخدمة تلقائيًا؛ اعرضها عبر `inspect_key_packages` واحذفها عبر `discard_key_packages`. لإخفاء المرسل، تغلّف `sealed_key_rotate` و`sealed_key_verify` و`seal_envelope` و`open_envelope` رسالة MLS؛ وتُحفظ أسرار ما يصل إلى 3 حقب سابقة، كل منها 7 أيام بعد أن تصبح سابقة (بحسب ساعة الجهاز). كل عملية تكتب الحالة تحذف الأقدم أولًا حتى من دون Commit، ولا تُحذف الحقبة الحالية أبدًا. وتُحذف الحقب السابقة في حالة كُتبت قبل هذه القاعدة عند العملية التالية.بعد فتح الظرف، يعيد `wire_routing` ربطًا غير موثَّق لاختيار المجموعة، ثم يوثّقه `receive_bound`. قيمة `epoch` في رد `receive_bound` هي الحقبة الحالية للمجموعة بعد المعالجة، وتكون أحدث من حقبة الظرف عند قراءة حقبة سابقة بعد Commit. يأخذ `sealed_key_rotate` صندوق البريد ذا 16 بايت ويعيد أيضًا مفتاح وصول جديدًا من 32 بايت (`secret`، لا يُحفظ)؛ ويغطي توقيع الهوية صندوق البريد ومفتاح الوصول ومفتاح الظرف، ويتحقق منها `sealed_key_verify` معًا. لتقييد كل مرسل، تعمّي `sealed_token_request` من 1 إلى 20 رمزًا من Privacy Pass (RFC 9578، النوع 0x0002؛ مفتاحان للمُصدِر كحد أقصى، RSASSA-PSS SHA-384 بطول 2048 بت فقط)، وتحوّل `sealed_token_finalize` التواقيع العمياء من المُصدِر إلى رموز متحقَّق منها. احتفظ بحالة التعمية (`secret`) على الجهاز حتى الإنهاء. للإبلاغ، تحمل كل رسالة `send_bound` توقيعًا بمفتاح هوية المرسل (مع التزام يخفي النص)؛ وتتحقق منه `receive_bound` وتعيد `report_nonce` و`report_signature`. يرفض المستلمون بالإصدارات السابقة هذه الرسائل. لا تحمل `send_bound_attachments` و`send_bound_control` وسمًا، ويقبل `receive_bound` نصًا بلا وسم؛ لذا على التطبيق الذي يستقبل النصوص في مظاريف، لا يحتفظ الخادم الوسيط بسجل تسليمها، أن يعزل نص المظروف الذي لا مرفقات له ولا يحمل `report_nonce` و`report_signature`. تحمي مفاتيح المغلّف الطبقة الخارجية فقط: من يحصل لاحقًا على المفتاح الخاص الحالي للمغلّف أو المفتاح السابق المحفوظ يستطيع فتح المغلّفات الملتقطة أثناء استخدامه وقراءة binding التوجيه الذي يحدّد credential الطرفين (أي المرسل) والمحادثة والمجموعة ومعرّفات الرسالة؛ أما المحتوى فيبقى بحاجة إلى أسرار مجموعة MLS. مع تدوير المفاتيح كل 30 يومًا تصل هذه النافذة إلى نحو 60 يومًا.

تستخدم الحالات المعادة الترميز المضغوط، وتبقى حالات JSON السابقة قابلة للقراءة. لتجنب قراءة كل المحادثات وإعادة كتابتها، حوّل الحالة مرة واحدة عبر `state_split` واحفظ النواة ومخزون KeyPackage وكل مجموعة في صفوف مشفرة منفصلة؛ مرّر في حاوية (`STMLSPT1`) النواة والأجزاء اللازمة فقط، واكتب كل الأجزاء المعادة واحذف المجموعات المذكورة في معاملة واحدة؛ ويفشل التنفيذ بشكل مغلق إذا نقص جزء. يمكن للجهاز الواحد أن يحمل 2048 مجموعة إجمالًا (256 قبل 1.39.0)؛ وتبلغ الحالة الكاملة حدّها البالغ 32 MiB بعد بضع مئات من المجموعات. يقرأ `group_inspect` (1.39.0) قيمة epoch وCommit المعلّق لمجموعة واحدة من عضوين من النواة وجزئها فقط.

منذ 1.2.0 تُخزَّن قيم OpenMLS داخل الحالة بصيغة ثنائية؛ يقرأ 1.2.0 الحالات التي كتبتها الإصدارات السابقة، لكن الإصدارات السابقة لا تقرأ حالة كتبها 1.2.0 (تعيد واجهتها الأصلية الحالة 8)، فلا تُعِد الحالة أبداً إلى مكتبة أقدم.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

احتفظ بالمدخلات حتى عودة الاستدعاء المتزامن وحرر النتيجة الأصلية الكاملة مرة واحدة لا أبناءها منفصلين. لا يضمن مسح نسخ Swift/JVM/JS/GC بالكامل.

تأتي البصمة والمفتاح والربط والطول المتوقع من manifest موثّق لا من الملف غير الموثوق. لا نص واضح قبل اكتمال التوثيق وFINAL والطول وEOF، ولا نتيجة جزئية عند الإلغاء أو الفشل.

قد يترك التوقف غير الطبيعي نصاً واضحاً في `.st-e2ee-<32 hex lowercase>.partial` داخل المجلد الأب الخاص للوجهة. الاسم العشوائي داخلي ولا يعاد إلى المضيف، فلا يمكن ربط كل ملف بصف في سجل العمليات. قبل التنظيف امنع العمليات الجديدة وتأكد من عدم وجود أي عملية حية تستخدم المجلد الفيزيائي كله عبر جميع المالكين والعمليات والامتدادات وworkers، واحتفظ بالإقصاء حتى النهاية؛ وإلا أجّل التنظيف. لا تفحص مجلدات مشتركة ولا تحذف بالاسم وحده. طابق الوجهات النهائية واعتماد DB مع السجل بشكل منفصل. معرفات archive/roster مبهمة ولا تدمج مباشرة في المسارات. لا توفر Web Blob تنظيف ملفات native. احذف الرابط باستخدام unlink فقط؛ لا تكتب فوق الملف ولا تختصره ولا تستخدم shred، فقد يشارك رابط صلب inode مع وجهة منشورة. تحقق من أنه ملف عادي دون تتبع الروابط الرمزية، واستخدم unlinkat نسبة إلى FD المحتفظ به للمجلد الأب، ولا تحذف بشكل تكراري.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

</div>

<div dir="ltr">

```mermaid
sequenceDiagram
 participant UI
 participant DB as Owner-scoped local DB
 participant Worker as Native worker
 participant Relay as Authenticated relay
 UI->>DB: Read history and subscribe
 DB->>Worker: Current state + expected revision + bound operation
 Worker-->>DB: Provisional next state and ciphertext
 DB->>DB: Atomically CAS state + outbox + history
 DB-->>UI: Publish committed local change
 DB->>Relay: Deliver committed outbox item
 Relay-->>DB: Receive authenticated envelope
 DB->>Worker: Validate/decrypt using current state
 Worker-->>DB: Provisional result
 DB->>DB: Atomically CAS state + dedup + history
 DB-->>UI: Publish after commit
 DB->>Relay: ACK after durable acceptance
```

</div>


## المراجع

- [المعمارية والملكية](ARCHITECTURE.ar.md)
- [سياسة الأمن](../SECURITY.ar.md)
- [اعتماديات الجهات الأخرى](../THIRD-PARTY.ar.md)
- [إعادة الاختبار على المضيف](REPRODUCE-ACCEPTANCE.ar.md)
- [دمج مكتبات Apple](APPLE-CANDIDATE.ar.md)
- [إعادة الاختبارات المحمولة](REPRODUCE-MOBILE.ar.md)
- [`apple_module_smoke.swift`](../tests/apple_module_smoke.swift)
- [`Conversation.swift`](../tests/apple-device/Conversation.swift)
- [عقود JNI على Android](ANDROID-BINDING.ar.md)
- [`NativeBridgeProbe.java`](../tests/android/jp/co/chrono/protocol/NativeBridgeProbe.java)
- [`safetap_mls.h`](../core/e2ee-mls/ffi/include/safetap_mls.h)
- [`safetap_e2ee_media.h`](../core/e2ee-media/include/safetap_e2ee_media.h)
- [`c_abi_smoke.c`](../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../tests/cpp_abi_smoke.cpp)
- [القياسات وحدودها](BENCHMARKS.ar.md)
- [شروط النشر والإنتاج](RELEASE-GATES.ar.md)
- [الحزم وتوقيع التوزيع](PACKAGES.ar.md)

</div>
