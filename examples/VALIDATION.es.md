# Validación de ejemplos

<!-- doc-languages:start -->
[English](VALIDATION.md) | [日本語](VALIDATION.ja.md) | [Français](VALIDATION.fr.md) | **Español** | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | [繁體中文](VALIDATION.zh-Hant.md)

[Documentación](../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](VALIDATION.md) · 2026-10-29

El 2026-10-29:1 prueba UI sin fallos en simulador iOS 26.5 arm64; Android API 36 dedicado con AAR real, firma APK/alineación 16KiB y dos pulsaciones; Chromium, dos pulsaciones. Ocho pruebas de extracción superadas. Sin dispositivo real, cuenta, relay, despliegue ni push.

Se corrigieron helper Java duplicado, solicitud x86_64, carpeta Web errónea, barras Android superpuestas, éxito obsoleto al repetir, tamaño de inicio iOS y consulta de app ausente. Fallos brutos privados; SHA256 finales en referencia inglesa. Traducir no certifica dispositivo/cripto/rendimiento nuevos.

2026-11-07: se añadió el botón de número de seguridad/clave de llamada/actualización de claves/grupo de tres. Web e iOS (simulador iOS 26.5 dedicado, 2 pruebas UI sin fallos, líneas comprobadas en el registro) superados. Android: compilación y firma APK superadas y, en un emulador API 31 dedicado, cada botón pulsado dos veces con las líneas comprobadas en logcat: superado. Los nuevos emuladores API 36.1/37 se bloqueaban al principio al arrancar por la conexión al netsim compartido; sin UWB ni flujo de paquetes WiFi arrancan, y la comprobación también se superó en API 36 y API 37. El 2026-11-08 se añadió a los tres ejemplos un quinto paso «KeyPackages no usados» (listar, eliminar; un Welcome para un paquete eliminado se rechaza), comprobado en Web, iOS (simulador iOS 26.5 dedicado) y Android (emulador API 36.1 dedicado). El mismo día se añadió un sexto paso «Sobre sellado» (ocultación del remitente), comprobado en Web, iOS (simulador iOS 26.5 dedicado) y Android (emulador API 36.1 dedicado). El mismo día, la firma de la clave de sobre pasó a cubrir también el buzón y la clave de acceso (`f7fee8c`) y se adaptó el paso 6; Web superó la prueba. El 2026-11-11 se volvieron a ejecutar los tres ejemplos con un SDK del mismo código que HEAD (`5b32289`): iOS (simulador iOS 26.5 dedicado, 2 pruebas de UI, 0 fallos) y Android (emulador API 36.1 dedicado, `check.py` superado; los intentos 2 y 3 fallaron en `uiautomator` antes de cualquier criptografía) se superaron, lo que cierra el vacío. En Web, la compilación wasm fallaba en HEAD (cambio de épocas pasadas `9ce203b`, E0308); tras la corrección `7fbe152`, `check.mjs` y las pruebas de `packages/web` se superaron.

## Contratos y precauciones

Los resultados valen para entradas/versiones/herramientas/condiciones registradas. Reutilice evidencia idéntica y repita el mínimo afectado por cambio, fallo o ausencia. No reescriba fallos como éxitos; un cambio de texto no justifica repetir cripto/dispositivo/rendimiento.
