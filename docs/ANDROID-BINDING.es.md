# Contratos JNI Android

<!-- doc-languages:start -->
[English](ANDROID-BINDING.md) | [日本語](ANDROID-BINDING.ja.md) | [Français](ANDROID-BINDING.fr.md) | **Español** | [العربية](ANDROID-BINDING.ar.md) | [简体中文](ANDROID-BINDING.zh-Hans.md) | [繁體中文](ANDROID-BINDING.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](ANDROID-BINDING.md) · 2026-10-29

Adaptador acotado arm64-v8a/API 26, bytecode Java 17. Límites: metadata 128MiB, estado 32MiB, clave de archivo de respaldo 32B, clave de fichero 32B/binding 65B/digest 32B y entrada history06 de 256KiB. Cancelación mediante sondeo síncrono AtomicBoolean; null la desactiva. Se borran copias JNI, no se garantizan las JVM/GC.

Solo se resuelve el ancestro fijo del alias Android `/data/user/<current-user>`; sufijos no fiables conservan FD/no-follow. FIFO abre sin bloquear y exige archivo regular. El manifiesto fija ambos .so y SHA256; ELF LOAD alineado 16KiB. Instale solo APK nuevo y limpie sus objetos exactos tras éxito.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Mantenga entradas hasta retorno síncrono y libere una vez el resultado completo original, nunca hijos por separado. No se garantiza borrado total de copias Swift/JVM/JS/GC.

Tras un cierre anormal, una transformación nativa puede dejar texto claro en `.st-e2ee-<32 hex minúsculos>.partial`, en el directorio padre privado del destino. El nombre aleatorio es interno y no permite asociar cada archivo con una fila del diario del host. Para limpiar, bloquear operaciones nuevas y confirmar cero operaciones activas en todo el directorio físico, para todos los propietarios, procesos, extensiones y workers; mantener la exclusión hasta terminar. Si no puede confirmarse, posponer. No recorrer directorios compartidos ni borrar solo por nombre. Conciliar por separado destinos finales y adopción DB con el diario. Los IDs archive/roster son opacos y no se concatenan como rutas. Las API Web Blob no ofrecen limpieza nativa. Eliminar solo el enlace mediante unlink: nunca sobrescribir, truncar ni usar shred, porque un enlace duro puede compartir el inode con un destino ya publicado. Comprobar que sea un archivo regular sin seguir enlaces simbólicos, usar unlinkat relativo al FD retenido del directorio padre y nunca borrar recursivamente.

## Ejemplos y diagramas comunes (originales)

```mermaid
flowchart LR
    A[Native executable tests] --> B[Shell-owned private paths]
    B --> C[App sandbox unverified]
    classDef known fill:#d7f0de,color:#102a15
    classDef gap fill:#ffe1d5,color:#512512
    class A,B known
    class C gap
```

```mermaid
flowchart LR
    A[Hash-pinned two native libraries] --> B[Private AAR]
    B --> C[Fresh test-only APK consumes AAR]
    C --> D[Actual ART / JNI / app-private storage]
    D --> E[Result and exact-owned cleanup receipt]
    classDef measured fill:#d7f0de,color:#102a15
    class A,B,C,D,E measured
```


## Referencias

- [Paquetes y firmas](PACKAGES.es.md)
- [Uso y responsabilidades](USAGE.es.md)
