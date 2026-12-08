# Estructura y publicación

<!-- doc-languages:start -->
[English](LAYOUT.md) | [日本語](LAYOUT.ja.md) | [Français](LAYOUT.fr.md) | **Español** | [العربية](LAYOUT.ar.md) | [简体中文](LAYOUT.zh-Hans.md) | [繁體中文](LAYOUT.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](LAYOUT.md) · 2026-10-29

`core/` contiene Rust compartido; `packages/{apple,android,web}`, adaptadores; y `examples/{ios,android,web}`, ejemplos. Pruebas, vectores, scripts y procedencia conservan evidencia reproducible. Mantenga las relaciones entre workspaces y lockfiles.

Registros internos, árbol anterior y bundle Git son privados. Nunca publique el historial Git actual: extraiga solo la lista exacta de `PUBLICATION.json` mediante `export_public_source.py`. Excluya cachés, claves, aplicaciones firmadas, datos personales y AGENTS.md. Los binarios son activos de versiones, no código fuente.

Las instrucciones/configuraciones de asistentes quedan locales, ignoradas y sin seguimiento Git. La extracción las rechaza incluso en la lista permitida. Se comprueban atribuciones a asistentes, preservando identificadores normales y copyright upstream.

## Contratos y precauciones

Preversión sin recomendación productiva. Auditoría externa opcional/no realizada; siguen revisión interna, defectos, validación, licencias y canal privado. Fuentes públicas y distribución formal se deciden aparte.

## Ejemplos y diagramas comunes (originales)

```text
chrono-protocol/
  core/                   Shared Rust components, C ABI and upstream patches
    e2ee-mls/
    e2ee-media/
    e2ee-protocol/
    e2ee-ratchet-contract/
  packages/
    apple/                Swift actor and local Swift Package (SPM)
    android/              JNI/Java adapter, AAR and local Maven package
    web/                  Worker-only MLS/media and encrypted storage
  tests/                  Cross-language/platform consumers and dummy probes
  test-vectors/           Public dummy protocol vectors
  scripts/                Build, package, verification and export tools
  docs/                   Usage, architecture and benchmark guides
  provenance/             Source hashes and notice inventory
  notices/                Preserved upstream legal texts
  PUBLICATION.json        Exact public-source membership
  .cache/                 Ignored generated outputs; never published
```

```sh
python3 scripts/export_public_source.py
```


## Referencias

- [Criterios de publicación](RELEASE-GATES.es.md)
- [`LAYOUT-VERIFICATION.json`](../provenance/LAYOUT-VERIFICATION.json)
- [Paquetes y firmas](PACKAGES.es.md)
- [Ejemplos de aprendizaje](../examples/README.es.md)
