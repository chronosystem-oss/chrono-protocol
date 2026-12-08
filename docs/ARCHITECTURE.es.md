# Arquitectura y propiedad

<!-- doc-languages:start -->
[English](ARCHITECTURE.md) | [日本語](ARCHITECTURE.ja.md) | [Français](ARCHITECTURE.fr.md) | **Español** | [العربية](ARCHITECTURE.ar.md) | [简体中文](ARCHITECTURE.zh-Hans.md) | [繁體中文](ARCHITECTURE.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](ARCHITECTURE.md) · 2026-12-08

La aplicación posee UI, DB por propietario, relay autenticado y custodia de claves. Los adaptadores Swift/Java/Worker llaman a protocol/MLS/media Rust compartidos sin duplicar criptografía.

La seguridad de asignaciones nativas no sustituye autenticación, autorización, persistencia ni custodia. Conserve firmas, contexto ligado, deduplicación durable y barreras de generación. Mantenga parches y hashes; este SDK independiente no implica que SafeTap lo haya adoptado.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

## Ejemplos y diagramas comunes (originales)

```mermaid
flowchart LR
 A[Application UI and owner-scoped DB] --> B[Swift / Java / Worker adapter]
 B --> C[Rust protocol / MLS / media]
 A --> D[Authenticated relay and transport]
 E[Platform key custody] --> B
 classDef app fill:#dbeafe,color:#111827
 classDef core fill:#dcfce7,color:#111827
 class A,B,D,E app
 class C core
```


## Referencias

- [Uso y responsabilidades](USAGE.es.md)
- [`SOURCE-MANIFEST.json`](../provenance/SOURCE-MANIFEST.json)
- [Estructura y publicación](LAYOUT.es.md)
