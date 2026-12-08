# Reproducción en anfitrión

<!-- doc-languages:start -->
[English](REPRODUCE-ACCEPTANCE.md) | [日本語](REPRODUCE-ACCEPTANCE.ja.md) | [Français](REPRODUCE-ACCEPTANCE.fr.md) | **Español** | [العربية](REPRODUCE-ACCEPTANCE.ar.md) | [简体中文](REPRODUCE-ACCEPTANCE.zh-Hans.md) | [繁體中文](REPRODUCE-ACCEPTANCE.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](REPRODUCE-ACCEPTANCE.md) · 2026-10-29

Use libsodium verificado, locks fijados y una nueva salida propia del ensayo. En macOS seleccione Xcode completo y un `MACOSX_DEPLOYMENT_TARGET` coherente; 27.0 es la condición registrada, no una promesa para sistemas antiguos. Mantenga `strip=none` en Release y macros procedurales.

Pruebe solo el límite afectado. Tras sobrescribir bibliotecas, fije hashes finales y repita consumidores C estáticos/dinámicos. La medición de memoria exige un caso por proceso y comprueba cantidad real y unidades RSS: bytes Darwin, kilobytes Linux. No ejecute benchmarks por cambios de texto.

## Contratos y precauciones

Los resultados valen para entradas/versiones/herramientas/condiciones registradas. Reutilice evidencia idéntica y repita el mínimo afectado por cambio, fallo o ausencia. No reescriba fallos como éxitos; un cambio de texto no justifica repetir cripto/dispositivo/rendimiento.

## Ejemplos y diagramas comunes (originales)

```sh
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-mls/Cargo.toml -p chrono-protocol-mls-ffi --test product_protocol
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-media/Cargo.toml --test history06_contract
```

```sh
sh scripts/build_mls_mobile.sh ios-sim
sh scripts/build_mls_mobile.sh android
```


## Referencias

- [Reproducción móvil](REPRODUCE-MOBILE.es.md)
- [Alcance de validación](VALIDATION.es.md)
