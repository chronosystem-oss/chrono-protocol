# Alcance de validación

<!-- doc-languages:start -->
[English](VALIDATION.md) | [日本語](VALIDATION.ja.md) | [Français](VALIDATION.fr.md) | **Español** | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | [繁體中文](VALIDATION.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](VALIDATION.md) · 2026-10-29

La evidencia cubre anfitrión/Linux, C estático/dinámico y C++, entradas malformadas acotadas, rechazo FIFO e intercambios MLS/medios entre SO virtuales. Se verificaron dos iPhones aislados y Android arm64 API 26/35, incluido núcleo 16KiB. Los paquetes Rust 1.99.1 y ejemplos tienen evidencia virtual separada.

iOS 17 es mínimo de compilación, no certificado en ejecución. No cubre todas las configuraciones, Push, Files, bloqueo ni recuperación real. Un escaneo anterior halló cero coincidencias de vulnerabilidad y una advertencia RUSTSEC-2026-0173; no garantiza seguridad actual. No repita criptografía ni dispositivos por cambios documentales.

La revisión final acotada corrigió intercambios de manifiesto al firmar, archivos locales en paquetes, fallos de lectura y retorno de página Web, y límites de entrada/limpieza Android. Se verificaron regresiones específicas; no se repitieron criptografía ni rendimiento físico sin cambios. Los paquetes incluyen siete README; enlaces cruzados apuntan al futuro tag fuente, sin afirmar que esté publicado.

## Contratos y precauciones

Los resultados valen para entradas/versiones/herramientas/condiciones registradas. Reutilice evidencia idéntica y repita el mínimo afectado por cambio, fallo o ausencia. No reescriba fallos como éxitos; un cambio de texto no justifica repetir cripto/dispositivo/rendimiento.

## Referencias

- [Mediciones y límites](BENCHMARKS.es.md)
- [Reproducción en anfitrión](REPRODUCE-ACCEPTANCE.es.md)
- [Reproducción móvil](REPRODUCE-MOBILE.es.md)
- [Validación física Apple](PHYSICAL-ACCEPTANCE.es.md)
- [Paquetes y firmas](PACKAGES.es.md)
- [`FINAL-REVIEW-20261029.json`](../provenance/FINAL-REVIEW-20261029.json)
