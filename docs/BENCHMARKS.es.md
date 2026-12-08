# Mediciones y límites

<!-- doc-languages:start -->
[English](BENCHMARKS.md) | [日本語](BENCHMARKS.ja.md) | [Français](BENCHMARKS.fr.md) | **Español** | [العربية](BENCHMARKS.ar.md) | [简体中文](BENCHMARKS.zh-Hans.md) | [繁體中文](BENCHMARKS.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](BENCHMARKS.md) · 2026-10-29

Un ensayo histórico aislado en anfitrión Release cifró 100,177,920B en 0.590s y descifró en 0.558s, con RSS máximo de 4,456,448B (4.25MiB) al cifrar. Usó Rust 1.98.1 y libsodium 1.0.22 antes de extraer el SDK. Es un resultado prometedor, no garantía del candidato actual.

En la aplicación SafeTap separada, 100000 elementos en dispositivo: exportación 645.5→496.0s y restauración 705.0→497.1s por segmento. Tiempos totales de fase: creación/exportación 1150.3s, restauración/comparación 1011.0s y limpieza 543.9s; no son tiempos de segmento. Usó bibliotecas originales y diminutas imágenes ficticias: 26147306B de archivo en claro, no 5GB ni 100000 entregas MLS.

El ensayo previo superó 1GiB; el final respetó el mismo límite. Los presupuestos de fase pasaron a1800/1800/600s: cambiarlos no es acelerar. RSS es el máximo del proceso, no solo criptografía ni footprint del SO. Un ensayo no permite p50/p95, superioridad frente a libsignal/LINE ni extrapolación a todos los dispositivos.

## Contratos y precauciones

Los resultados valen para entradas/versiones/herramientas/condiciones registradas. Reutilice evidencia idéntica y repita el mínimo afectado por cambio, fallo o ausencia. No reescriba fallos como éxitos; un cambio de texto no justifica repetir cripto/dispositivo/rendimiento.

## Referencias

- [`host-stream-exploratory-20261025.json`](benchmarks/host-stream-exploratory-20261025.json)
- [`native-memory-20261028.json`](benchmarks/native-memory-20261028.json)
- [Alcance de validación](VALIDATION.es.md)
- [`summary.json`](benchmarks/application-history-20261029/summary.json)
- [`before.json`](benchmarks/application-history-20261029/before.json)
- [Reproducción en anfitrión](REPRODUCE-ACCEPTANCE.es.md)
- [Validación física Apple](PHYSICAL-ACCEPTANCE.es.md)
