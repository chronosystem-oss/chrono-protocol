# Dependencias de terceros

<!-- doc-languages:start -->
[English](THIRD-PARTY.md) | [日本語](THIRD-PARTY.ja.md) | [Français](THIRD-PARTY.fr.md) | **Español** | [العربية](THIRD-PARTY.ar.md) | [简体中文](THIRD-PARTY.zh-Hans.md) | [繁體中文](THIRD-PARTY.zh-Hant.md)

[Documentación](docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](THIRD-PARTY.md) · 2026-10-29

Conserve licencias y procedencia de parches OpenMLS provider/credential/storage, ed25519-dalek y curve25519-dalek. Cargo.lock no identifica por sí solo fuentes modificadas: use hashes del manifiesto. Sodium 1.0.22 se construye aparte desde fuente firmada.

El inventario histórico Cargo 199 es conservador; std/compiler-builtins Rust, runtime NDK y JS Web son grafos distintos. Web incluye libsodium-wrappers-sumo/libsodium-sumo0.8.4 y textos ISC, verificando runtime 1.0.22. Recopilar textos no aprueba su aplicabilidad. No traduzca ni sobrescriba originales legales o upstream.

## Contratos y precauciones

Conserve LICENSE inglés y textos legales/copyright upstream. La traducción orienta sin relicenciar dependencias a MIT ni eliminar obligaciones/ofertas de fuente. Recopilar avisos mecánicamente no aprueba aplicabilidad.

## Referencias

- [`notice-inventory.json`](provenance/notice-inventory.json)
- [`manifest.json`](notices/runtime/manifest.json)
- [`MPL-2.0.txt`](notices/MPL-2.0.txt)
- [Avisos y oferta de fuentes](docs/DISTRIBUTION-NOTICES.es.md)
- [Alcance de validación](docs/VALIDATION.es.md)
- [Paquetes y firmas](docs/PACKAGES.es.md)
