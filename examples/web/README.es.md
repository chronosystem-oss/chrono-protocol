# Ejemplo Web

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | **Español** | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentación](../../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](README.md) · 2026-10-29

Requiere Node 22+ y paquete Web construido localmente. Pase a serve.mjs el subdirectorio package/ con src/, wasm/, node_modules/, no el padre. Abra localhost en Chromium y pulse. Sin publicación npm, CDN ni cuenta relay.

Crea Worker breve en cada ejecución; verifica cifrado/respuesta y rechazo de alteración/replay/ruta errónea. No envía claro ni estado privado a la página. Sí hay HTTP de recursos locales. Servidor loopback de desarrollo; producción con bundler/HTTPS. check.mjs pulsa dos veces.

La revisión final acotada corrigió intercambios de manifiesto al firmar, archivos locales en paquetes, fallos de lectura y retorno de página Web, y límites de entrada/limpieza Android. Se verificaron regresiones específicas; no se repitieron criptografía ni rendimiento físico sin cambios. Los paquetes incluyen siete README; los enlaces cruzados apuntan al tag fuente de la misma versión y funcionan una vez subido ese tag.

## Ejemplos y diagramas comunes (originales)

```sh
node examples/web/serve.mjs /path/to/verified-web-package
# Open http://127.0.0.1:8787 in Chromium
```


## Referencias

- [`build_web_package.py`](../../scripts/build_web_package.py)
