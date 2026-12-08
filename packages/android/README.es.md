# API AAR/Java Android

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | **Español** | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentación](../../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](README.md) · 2026-10-29

JNI/Java arm64-v8a, minSdk 26, Java 17; sin otros ABI ni wrapper Kotlin coroutine. Gradle usa plugins Java/Maven; AGP corresponde a la aplicación. Comprueba SHA256/ZIP/JNI/avisos y ensambla classes.jar actual.

Coordenada local: `jp.co.chrono:chrono-protocol-android:1.0.0-rc.1`, no publicada en Central. PGP proviene de `CHRONO_MAVEN_SIGNING_KEY` y `CHRONO_MAVEN_SIGNING_PASSWORD` externos. Prueba sin firma exige flag explícito; falta de clave real falla. Llame NativeBridge fuera de UI; sidecar vacío conserva estado. Un AAR no se firma como APK.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Mantenga entradas hasta retorno síncrono y libere una vez el resultado completo original, nunca hijos por separado. No se garantiza borrado total de copias Swift/JVM/JS/GC.

Compruebe versión esperada y lista exacta; fije clave pública por vía independiente del artefacto. Checksum e identidad firmada son distintos. Firma desechable/ad-hoc no es oficial. No guarde claves privadas, certificados ni tokens en fuentes.

## Ejemplos y diagramas comunes (originales)

```sh
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar=/absolute/path/to/verified-candidate.aar \
  -PchronoCandidateSHA256=EXPECTED_SHA256 \
  -PchronoUnsignedLocalCandidate=true
```

