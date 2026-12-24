<div dir="rtl">

# واجهة Web/WASM والتخزين المشفر

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | **العربية** | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[الوثائق](../../docs/README.ar.md)
<!-- doc-languages:end -->

> هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.

[المرجع الإنجليزي](README.md) · 2026-10-29

بعد `initialize` استدعِ `evaluateSeparate` داخل Worker مخصص؛ التنفيذ على window مرفوض. تستخدم `sealMedia`/`openMedia` تنسيق STMEDIA1 المتوافق أصليًا: secretstream XChaCha20-Poly1305 وكتل1MiB وحد10MiB. احصل على مفتاح32B وربط65B وطول وSHA256 من manifest موثّق. لا يعاد Blob واضح قبل فحص كل MAC وFINAL والطول وEOF. لا API ويب للأرشيف/النسخ الاحتياطي.

يستخدم BrowserVault ‏AES-256-GCM وIndexedDB لكل owner/generation. افتراضيًا يحفظ CryptoKey غير قابل للاستخراج؛ مع externalKey لا يحفظه ويرفض سجل تحقق المفتاح المفتاح الخاطئ. يلزم AES256 وencrypt/decrypt وعدم الاستخراج. اشتق owner من تسجيل موثّق. اقرأ revision ثم state وقيّم واحفظ الحالة/outbox/السجل بمعاملة CAS واحدة ثم أرسل. حذف outbox بعد ACK ذري أيضًا.

الإلغاء وفشل التخزين والتعارض تحفظ الحالة السابقة. يحذف revoke المفتاح والسجلات ويُبقي tombstone للجيل؛ ليس نقلًا للسجل. يبطل close المقبض. الحدود: سجل32MiB ومعاملة64MiB/256 عنصرًا وlistIDs حتى1000 بترتيب معجمي و1000000 سجل مشفر لكل مفتاح. الحصة والإخلاء والاستعادة والنقل ومرساة منع rollback مسؤولية المضيف.

ليس عزلًا ماديًا ضد XSS أو كود الأصل نفسه أو سرقة الملف الشخصي. لا يضمن محو نسخ JS/Blob/GC/wrappers. تحقق عبر Playwright على محركات Chromium وFirefox وWebKit، وليس على منتجي Safari/Firefox ومتصفحات الجوال. تُثبّت sodium JS 0.8.4/runtime 1.0.22 وتُحفظ نصوص ISC.

أصلحت المراجعة المحدودة النهائية تبديل manifest أثناء التوقيع وتسرب الملفات المحلية للحزم وفشل القراءة والعودة لصفحة Web وحدود مدخلات وتنظيف Android. اختُبرت الانحدارات المتأثرة دون إعادة التشفير أو أداء الأجهزة غير المتغير. تضم الحزم سبعة README؛ تشير الروابط المشتركة إلى وسم المصدر للإصدار نفسه وتعمل بعد دفع ذلك الوسم.

تتطلب الكتابة وإنشاء المفاتيح والإلغاء وحذف ACK متانة IndexedDB strict، وإلا تُرفض بـ durability_unavailable. هذا لا يضمن منع استرجاع قاعدة البيانات بالكامل أو فقدان الجهاز. يميز VaultError.code بين revision_conflict وstale_generation/closed وquota_exceeded وstorage_error/aborted. الإلغاء الناجح هو cancelled واسمه AbortError؛ بعد بدء commit تكون النتيجة الفعلية هي الحاسمة دون استثناء عام. بعد توثيق ACK يحذف acknowledgeOutbox({expectedRevision, ids, signal}) من 1 إلى 256 معرفاً فريداً ذرياً دون تغيير نص الحالة المشفر أو المراجعة أو السجل أو عدد استخدامات المفتاح، وبلا تشفير جديد. يتطلب التعارض إعادة القراءة والمطابقة، ويبقى deleteOutbox في commit مدعوماً. إلغاء Task أو مقاطعة الخيط لا يوقف MLS المتزامن؛ تحقق من الجيل وCAS قبل اعتماد النتائج.

تمسح شيفرة Rust الحالية مدخلات ومخرجات الجسر وأجسام عمليات الإرسال التي تملكها (Send / SendBound / SendBoundAttachments / SendBoundControl) وبايتات التخزين المشترك عند تحرير آخر مرجع. يمسح غلاف الوسائط حالة sodium. تحتفظ snapshots الحية ببايتاتها، ولا نضمن مسح جميع نسخ MLS أو التسلسل الوسيطة. لا نفترض أن الإصلاح موجود في WASM قديم مرفق. يميز MlsError.status رفض MLS عن TypeError لمدخلات JS. بعد versionchange أو إغلاق خارجي تعيد القراءة والكتابة closed دون إعادة إنشاء DB ضمنياً.

## العقود والاحتياطات

النتائج مؤقتة. صادق الحساب والجهاز ومفاتيح الطرف وافحص owner/generation/revision CAS، واحفظ الحالة المشفرة وoutbox والسجل ذريًا قبل الإرسال أو UI أو ACK. التعارض يتطلب إعادة قراءة وتقييم. الحالة الفارغة لا تستبدل ولا تحذف. لا تسجل أسرارًا أو نصًا واضحًا ونفّذ الكود الأصلي خارج UI.

تأتي البصمة والمفتاح والربط والطول المتوقع من manifest موثّق لا من الملف غير الموثوق. لا نص واضح قبل اكتمال التوثيق وFINAL والطول وEOF، ولا نتيجة جزئية عند الإلغاء أو الفشل.

قد يترك التوقف غير الطبيعي نصاً واضحاً في `.st-e2ee-<32 hex lowercase>.partial` داخل المجلد الأب الخاص للوجهة. الاسم العشوائي داخلي ولا يعاد إلى المضيف، فلا يمكن ربط كل ملف بصف في سجل العمليات. قبل التنظيف امنع العمليات الجديدة وتأكد من عدم وجود أي عملية حية تستخدم المجلد الفيزيائي كله عبر جميع المالكين والعمليات والامتدادات وworkers، واحتفظ بالإقصاء حتى النهاية؛ وإلا أجّل التنظيف. لا تفحص مجلدات مشتركة ولا تحذف بالاسم وحده. طابق الوجهات النهائية واعتماد DB مع السجل بشكل منفصل. معرفات archive/roster مبهمة ولا تدمج مباشرة في المسارات. لا توفر Web Blob تنظيف ملفات native. احذف الرابط باستخدام unlink فقط؛ لا تكتب فوق الملف ولا تختصره ولا تستخدم shred، فقد يشارك رابط صلب inode مع وجهة منشورة. تحقق من أنه ملف عادي دون تتبع الروابط الرمزية، واستخدم unlinkat نسبة إلى FD المحتفظ به للمجلد الأب، ولا تحذف بشكل تكراري.

## أمثلة ومخططات مشتركة بالنص الأصلي

<div dir="ltr">

```js
import {initialize,evaluateSeparate,BrowserVault} from '@chronosystem-oss/chrono-protocol';
await initialize();
// Authenticate the owner first. unlockedKey is an app-supplied non-extractable
// AES-256-GCM CryptoKey; its unlock/recovery mechanism belongs to the app.
const vault = await BrowserVault.open({owner:'env1.account.device',generation:1,
  externalKey:unlockedKey});
const revision = await vault.revision(); // Capture BEFORE reading/evaluating.
const current = await vault.read('state');
const prepared = evaluateSeparate(requestJSONBytes,current ?? new Uint8Array());
// For a state-transition operation only (read-only operations return empty state):
await vault.commit({expectedRevision:revision,state:prepared.state,
  outbox:[{id:logicalMessageID,bytes:prepared.metadata}],history:[]});
// Only now may the host send the staged outbox data.
```

</div>

<div dir="ltr">

```sh
wasm-bindgen .cache/package-target/wasm32-unknown-unknown/release/chrono_protocol_web.wasm \
  --target web --out-dir packages/web/wasm
cd packages/web
npm ci --ignore-scripts
npm test
npm run test:types
npm run test:browser
CHRONO_NATIVE_INTEROP=/absolute/path/to/chrono_mls_interop npm run test:native
CHRONO_NATIVE_MEDIA=/absolute/path/to/chrono_media_interop npm run test:media-native
```

</div>


## المراجع

- [الاستخدام والمسؤوليات](../../docs/USAGE.ar.md)

</div>
