# API Swift/SPM

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | **Español** | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentación](../../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](README.md) · 2026-12-12

Para arm64 iOS 17+ y simulador arm64; no macOS, Intel ni URL pública. Use el paquete generado por `prepare_apple_package.py`, no un checkout que carece de binarios ignorados.

El actor `ChronoProtocol` serializa C ABI MLS y expone `evaluate(metadata:state:)` y derivación de clave de archivo. Otras operaciones media/archive usan ChronoMedia nativo; faltan wrappers de alto nivel. Solicitudes JSON ligadas al contexto. Estado vacío significa sin reemplazo. No hay Keychain, red ni recuperación automáticos.

La versión es `1.38.0`. La preparación SwiftPM usa la etiqueta Git del código fuente `v1.38.0`; Package.swift no tiene un campo de versión del paquete. Las releases de GitHub contienen solo el código fuente; no se ha publicado ningún paquete en un registro.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Mantenga entradas hasta retorno síncrono y libere una vez el resultado completo original, nunca hijos por separado. No se garantiza borrado total de copias Swift/JVM/JS/GC.

Compruebe versión esperada y lista exacta; fije clave pública por vía independiente del artefacto. Checksum e identidad firmada son distintos. Firma desechable/ad-hoc no es oficial. No guarde claves privadas, certificados ni tokens en fuentes.

Tras un cierre anormal, una transformación nativa puede dejar texto claro en `.st-e2ee-<32 hex minúsculos>.partial`, en el directorio padre privado del destino. El nombre aleatorio es interno y no permite asociar cada archivo con una fila del diario del host. Para limpiar, bloquear operaciones nuevas y confirmar cero operaciones activas en todo el directorio físico, para todos los propietarios, procesos, extensiones y workers; mantener la exclusión hasta terminar. Si no puede confirmarse, posponer. No recorrer directorios compartidos ni borrar solo por nombre. Conciliar por separado destinos finales y adopción DB con el diario. Los IDs archive/roster son opacos y no se concatenan como rutas. Las API Web Blob no ofrecen limpieza nativa. Eliminar solo el enlace mediante unlink: nunca sobrescribir, truncar ni usar shred, porque un enlace duro puede compartir el inode con un destino ya publicado. Comprobar que sea un archivo regular sin seguir enlaces simbólicos, usar unlinkat relativo al FD retenido del directorio padre y nunca borrar recursivamente.

## Ejemplos y diagramas comunes (originales)

```swift
import ChronoProtocol
let engine = ChronoProtocol()
let output = try await engine.evaluate(metadata: requestJSON, state: currentState)
```


## Referencias

- [Uso y responsabilidades](../../docs/USAGE.es.md)
