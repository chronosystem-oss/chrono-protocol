# Uso y responsabilidades

<!-- doc-languages:start -->
[English](USAGE.md) | [日本語](USAGE.ja.md) | [Français](USAGE.fr.md) | **Español** | [العربية](USAGE.ar.md) | [简体中文](USAGE.zh-Hans.md) | [繁體中文](USAGE.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](USAGE.md) · 2026-12-12

El SDK aporta KeyPackage/Welcome MLS, mensajes ligados al contexto, flujos autenticados de adjuntos, códecs de historial y restauración por etapas. No ofrece políticas arbitrarias de grupo ni un servidor, Push o interfaz de denuncias completos. Web incluye MLS en Worker, STMEDIA1 hasta 10MiB e IndexedDB cifrado, sin API de archivo.

La UI lee y observa la base local por propietario. El worker prepara resultados; la base comprueba la revisión esperada y confirma estado/outbox/historial atómicamente antes de enviar. Al recibir, verifica y descifra, guarda estado/deduplicación/historial y solo entonces actualiza la UI y confirma mediante ACK. Ante un conflicto, vuelva a leer y evaluar.

Ejecute llamadas nativas síncronas fuera del hilo UI. Respete la vida útil y préstamo de búferes de callbacks, sin excepciones ni reentrada nativa. La restauración provisional permanece invisible hasta autenticarla completamente y activarla atómicamente.

Las claves privadas de los KeyPackages no usados no se eliminan automáticamente: lístelas con `inspect_key_packages` y elimínelas con `discard_key_packages`. Para ocultar al remitente, `sealed_key_rotate`, `sealed_key_verify`, `seal_envelope` y `open_envelope` envuelven el mensaje MLS; se conservan los secretos de hasta 3 épocas pasadas, cada uno 7 días después de pasar a ser pasado (reloj del dispositivo). Cada operación que escribe el estado elimina primero los más antiguos, incluso sin Commit; la época actual nunca se elimina. Las épocas pasadas de un estado anterior a esta regla se eliminan en la siguiente operación.Tras abrirlo, `wire_routing` devuelve el binding no autenticado que permite elegir el grupo; después `receive_bound` lo autentica. El `epoch` de la respuesta de `receive_bound` es la época actual del grupo tras el procesamiento; es posterior a la del sobre cuando se lee una época pasada después de un Commit. `sealed_key_rotate` recibe el buzón de 16 bytes y devuelve también una nueva clave de acceso de 32 bytes (`secret`, no se conserva); la firma de identidad cubre el buzón, la clave de acceso y la clave de sobre, y `sealed_key_verify` los verifica juntos. Para limitar a cada remitente, `sealed_token_request` ciega de 1 a 20 tokens Privacy Pass (RFC 9578, tipo 0x0002; como máximo dos claves del emisor, solo RSASSA-PSS SHA-384 de 2048 bits) y `sealed_token_finalize` convierte las firmas ciegas del emisor en tokens verificados. Conserve el estado de cegado (`secret`) en el dispositivo hasta finalizar. Para las denuncias, cada mensaje `send_bound` lleva una firma de la clave de identidad del remitente (con un compromiso que oculta el cuerpo); `receive_bound` la verifica y devuelve `report_nonce` y `report_signature`. Los destinatarios de versiones anteriores rechazan estos mensajes. `send_bound_attachments` y `send_bound_control` no llevan etiqueta y `receive_bound` acepta un texto sin ella; una app que recibe textos en sobres, de los que el relé no guarda registro de entrega, debe apartar un texto de sobre sin adjuntos que no tenga `report_nonce` y `report_signature`. Las claves de sobre solo protegen la capa externa: quien obtenga después la clave privada de sobre actual o la anterior conservada puede abrir los sobres capturados mientras se usaba y leer el binding de enrutamiento, que nombra ambas credenciales (es decir, el remitente), el hilo, el grupo y los identificadores del mensaje; el cuerpo sigue necesitando los secretos del grupo MLS. Con rotación cada 30 días, esta ventana llega a unos 60 días.

Los estados devueltos usan el códec compacto; los estados JSON anteriores siguen siendo legibles. Para no leer y reescribir todas las conversaciones, convierta una vez con `state_split` y guarde el núcleo, el inventario de KeyPackages y cada grupo en filas cifradas separadas; pase en un contenedor (`STMLSPT1`) el núcleo y solo las partes necesarias, escriba todas las partes devueltas y elimine los grupos indicados en una sola transacción; si falta una parte, la operación falla de forma cerrada. Un dispositivo puede tener 2048 grupos en total (256 antes de 1.39.0); un estado completo alcanza su límite de 32 MiB tras unos cientos de grupos. `group_inspect` (1.39.0) lee el epoch y el Commit pendiente de un solo grupo de dos miembros a partir del núcleo y de su parte.

Desde 1.2.0, los valores OpenMLS de un estado se guardan en forma binaria; 1.2.0 lee estados escritos por versiones anteriores, pero estas no leen un estado escrito por 1.2.0 (su API nativa devuelve el estado 8): nunca devuelva un estado a una biblioteca más antigua.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Mantenga entradas hasta retorno síncrono y libere una vez el resultado completo original, nunca hijos por separado. No se garantiza borrado total de copias Swift/JVM/JS/GC.

Digest, clave, binding y longitud esperados vienen de manifiesto autenticado, no del archivo no fiable. Sin claro antes de autenticación completa, FINAL, longitud y EOF; sin resultado parcial al cancelar/fallar.

Tras un cierre anormal, una transformación nativa puede dejar texto claro en `.st-e2ee-<32 hex minúsculos>.partial`, en el directorio padre privado del destino. El nombre aleatorio es interno y no permite asociar cada archivo con una fila del diario del host. Para limpiar, bloquear operaciones nuevas y confirmar cero operaciones activas en todo el directorio físico, para todos los propietarios, procesos, extensiones y workers; mantener la exclusión hasta terminar. Si no puede confirmarse, posponer. No recorrer directorios compartidos ni borrar solo por nombre. Conciliar por separado destinos finales y adopción DB con el diario. Los IDs archive/roster son opacos y no se concatenan como rutas. Las API Web Blob no ofrecen limpieza nativa. Eliminar solo el enlace mediante unlink: nunca sobrescribir, truncar ni usar shred, porque un enlace duro puede compartir el inode con un destino ya publicado. Comprobar que sea un archivo regular sin seguir enlaces simbólicos, usar unlinkat relativo al FD retenido del directorio padre y nunca borrar recursivamente.

## Ejemplos y diagramas comunes (originales)

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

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


## Referencias

- [Arquitectura y propiedad](ARCHITECTURE.es.md)
- [Política de seguridad](../SECURITY.es.md)
- [Dependencias de terceros](../THIRD-PARTY.es.md)
- [Reproducción en anfitrión](REPRODUCE-ACCEPTANCE.es.md)
- [Integración Apple](APPLE-CANDIDATE.es.md)
- [Reproducción móvil](REPRODUCE-MOBILE.es.md)
- [`apple_module_smoke.swift`](../tests/apple_module_smoke.swift)
- [`Conversation.swift`](../tests/apple-device/Conversation.swift)
- [Contratos JNI Android](ANDROID-BINDING.es.md)
- [`NativeBridgeProbe.java`](../tests/android/jp/co/chrono/protocol/NativeBridgeProbe.java)
- [`safetap_mls.h`](../core/e2ee-mls/ffi/include/safetap_mls.h)
- [`safetap_e2ee_media.h`](../core/e2ee-media/include/safetap_e2ee_media.h)
- [`c_abi_smoke.c`](../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../tests/cpp_abi_smoke.cpp)
- [Mediciones y límites](BENCHMARKS.es.md)
- [Criterios de publicación](RELEASE-GATES.es.md)
- [Paquetes y firmas](PACKAGES.es.md)
