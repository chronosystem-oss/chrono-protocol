# Ejemplo iOS

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | **Español** | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentación](../../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](README.md) · 2026-10-29

Requiere Apple Silicon, Xcode completo, XcodeGen y SPM local generado con XCFrameworks verificados. Ajuste ruta del paquete en project.yml y genere proyecto. No presupone URL SPM pública. Solo arm64, mínimo iOS 17 sin garantía de todas versiones.

En simulador dedicado pulse Run encrypted conversation: mensaje, respuesta y alteración rechazada. DemoUITests pulsa dos veces, verifica sesiones nuevas y conserva captura. No incorpora identidad empresarial/team; solo firma de simulador.

## Ejemplos y diagramas comunes (originales)

```sh
cd examples/ios
xcodegen generate
xcodebuild -project ChronoProtocolDemo.xcodeproj -scheme ChronoProtocolDemo \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath ../../.cache/examples-ios CODE_SIGNING_ALLOWED=NO build
open ChronoProtocolDemo.xcodeproj
```


## Referencias

- [Paquetes y firmas](../../docs/PACKAGES.es.md)
