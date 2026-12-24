# API Web/WASM y almacenamiento cifrado

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | **Español** | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentación](../../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](README.md) · 2026-10-29

Tras `initialize`, llame `evaluateSeparate` en Worker dedicado; window se rechaza. `sealMedia`/`openMedia` usan STMEDIA1 compatible nativo: secretstream XChaCha20-Poly1305, bloques 1MiB, máximo 10MiB. Clave 32B, binding 65B, longitud y SHA256 deben venir de manifiesto autenticado. No se devuelve Blob claro antes de verificar todos los MAC, FINAL, longitud y EOF. Sin API Web archive/backup.

BrowserVault usa AES-256-GCM e IndexedDB por owner/generation. Por defecto persiste CryptoKey no extraíble; externalKey evita guardarla y un registro de comprobación rechaza claves erróneas. Exige AES256, encrypt/decrypt y no extraíble. Owner viene de admisión autenticada. Lea revision y state, evalúe, confirme estado/outbox/historial en una transacción CAS y envíe. Eliminar outbox tras ACK también es atómico.

Cancelación, fallo de almacenamiento y conflicto conservan estado anterior. Revoke destruye clave/registros y conserva tombstone de generación; no migra historial. Close invalida handle. Límites: registro 32MiB, commit 64MiB/256 elementos, listIDs 1000 lexicográficos, 1000000 registros cifrados por clave. Cuota, expulsión, recuperación, migración y ancla anti-rollback corresponden al anfitrión.

No es aislamiento de hardware contra XSS, código malicioso del mismo origen ni robo del perfil. No garantiza borrado completo JS/Blob/GC/wrappers. Motores Chromium, Firefox y WebKit verificados con Playwright; productos Safari/Firefox y navegadores móviles pendientes. Se fijan sodium JS 0.8.4/runtime 1.0.22 y textos ISC.

La revisión final acotada corrigió intercambios de manifiesto al firmar, archivos locales en paquetes, fallos de lectura y retorno de página Web, y límites de entrada/limpieza Android. Se verificaron regresiones específicas; no se repitieron criptografía ni rendimiento físico sin cambios. Los paquetes incluyen siete README; los enlaces cruzados apuntan al tag fuente de la misma versión y funcionan una vez subido ese tag.

Las escrituras, creación de claves, revocación y borrado por ACK requieren durabilidad IndexedDB strict; sin ella se rechazan con durability_unavailable. No garantiza protección ante rollback completo o pérdida del dispositivo. VaultError.code distingue revision_conflict, stale_generation/closed, quota_exceeded y storage_error/aborted. La cancelación efectiva usa cancelled (nombre AbortError); iniciado el commit, prevalece el resultado real sin excepción global. Tras autenticar el ACK, acknowledgeOutbox({expectedRevision, ids, signal}) elimina atómicamente entre 1 y 256 IDs únicos sin cambiar ciphertext del estado, revisión, historial ni usos de clave, con cero cifrados. Ante conflicto, releer y conciliar; deleteOutbox en commit sigue disponible. Cancelar una Task o interrumpir un hilo no detiene MLS síncrono: verificar generación y CAS antes de adoptar resultados.

El código fuente Rust actual borra las entradas/salidas del bridge, los cuerpos de las operaciones de envío que posee (Send / SendBound / SendBoundAttachments / SendBoundControl) y los bytes compartidos al liberar la última referencia. El wrapper de medios borra el estado sodium. Los snapshots vivos conservan sus bytes; no se garantiza borrar todos los intermediarios de MLS o serialización. No se supone que la corrección ya esté incluida en un WASM antiguo. MlsError.status identifica el rechazo MLS, distinto del TypeError de argumentos JS. Tras versionchange o cierre externo, las lecturas/escrituras devuelven closed sin recrear implícitamente la DB.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Digest, clave, binding y longitud esperados vienen de manifiesto autenticado, no del archivo no fiable. Sin claro antes de autenticación completa, FINAL, longitud y EOF; sin resultado parcial al cancelar/fallar.

Tras un cierre anormal, una transformación nativa puede dejar texto claro en `.st-e2ee-<32 hex minúsculos>.partial`, en el directorio padre privado del destino. El nombre aleatorio es interno y no permite asociar cada archivo con una fila del diario del host. Para limpiar, bloquear operaciones nuevas y confirmar cero operaciones activas en todo el directorio físico, para todos los propietarios, procesos, extensiones y workers; mantener la exclusión hasta terminar. Si no puede confirmarse, posponer. No recorrer directorios compartidos ni borrar solo por nombre. Conciliar por separado destinos finales y adopción DB con el diario. Los IDs archive/roster son opacos y no se concatenan como rutas. Las API Web Blob no ofrecen limpieza nativa. Eliminar solo el enlace mediante unlink: nunca sobrescribir, truncar ni usar shred, porque un enlace duro puede compartir el inode con un destino ya publicado. Comprobar que sea un archivo regular sin seguir enlaces simbólicos, usar unlinkat relativo al FD retenido del directorio padre y nunca borrar recursivamente.

## Ejemplos y diagramas comunes (originales)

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


## Referencias

- [Uso y responsabilidades](../../docs/USAGE.es.md)
