# Ejemplo Android

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | **Español** | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentación](../../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](README.md) · 2026-10-29

Use JDK 17+, Python 3.9+, Android 36/build-tools36.1.0 y emulador arm64 API 26+. Pase a build.py AAR con firma verificada independientemente y SHA256 esperado. Comprueba límites/avisos, firma debug desechable de 2 días y alineación 16KiB. No instala ni publica.

Instale explícitamente en emulador dedicado y pulse botón. Sin permiso de red. check.py rechaza dispositivos reales y datos previos; instala nuevo, pulsa dos veces y elimina solo su aplicación.

La revisión final acotada corrigió intercambios de manifiesto al firmar, archivos locales en paquetes, fallos de lectura y retorno de página Web, y límites de entrada/limpieza Android. Se verificaron regresiones específicas; no se repitieron criptografía ni rendimiento físico sin cambios. Los paquetes incluyen siete README; los enlaces cruzados apuntan al tag fuente de la misma versión y funcionan una vez subido ese tag.

## Ejemplos y diagramas comunes (originales)

```sh
export JAVA_HOME=/path/to/jdk
export ANDROID_HOME=/path/to/android-sdk
python3 examples/android/build.py --aar /path/to/verified-sdk.aar --sha256 VERIFIED_SHA256
# Only when ready to use a dedicated emulator; substitute its serial and printed APK:
adb -s EMULATOR_SERIAL install -t /path/to/example.apk
adb -s EMULATOR_SERIAL shell am start -n jp.co.chrono.examples.protocol/jp.co.chrono.examples.DemoActivity
# After inspection, remove only this example:
adb -s EMULATOR_SERIAL uninstall jp.co.chrono.examples.protocol
```

```sh
python3 examples/android/check.py --serial EMULATOR_SERIAL --apk /path/to/example.apk
```


## Referencias

- [Paquetes y firmas](../../docs/PACKAGES.es.md)
