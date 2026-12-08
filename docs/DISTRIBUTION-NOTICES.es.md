# Avisos y oferta de fuentes

<!-- doc-languages:start -->
[English](DISTRIBUTION-NOTICES.md) | [日本語](DISTRIBUTION-NOTICES.ja.md) | [Français](DISTRIBUTION-NOTICES.fr.md) | **Español** | [العربية](DISTRIBUTION-NOTICES.ar.md) | [简体中文](DISTRIBUTION-NOTICES.zh-Hans.md) | [繁體中文](DISTRIBUTION-NOTICES.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](DISTRIBUTION-NOTICES.md) · 2026-10-29

Ensamble Cargo, sodium firmado, std/compiler-builtins Rust, NDK y texto MPL tras verificar SHA256, sin alterar originales. Exija rutas relativas canónicas, archivos regulares y lista exacta; rechace añadidos, ausencias o cambios. El APK hereda avisos del AAR consumido.

Los inventarios conservadores no son SBOM enlazado exacto ni dictamen jurídico. La extracción pública no es oferta completa: esta incluye Cargo parcheado y sodium y resuelve sin red con Cargo home vacío. Si solo cambian avisos, verifique artefacto consumidor y textos en vez de repetir criptografía intacta.

Las instrucciones/configuraciones de asistentes quedan locales, ignoradas y sin seguimiento Git. La extracción las rechaza incluso en la lista permitida. Se comprueban atribuciones a asistentes, preservando identificadores normales y copyright upstream.

## Contratos y precauciones

Conserve LICENSE inglés y textos legales/copyright upstream. La traducción orienta sin relicenciar dependencias a MIT ni eliminar obligaciones/ofertas de fuente. Recopilar avisos mecánicamente no aprueba aplicabilidad.

Los resultados valen para entradas/versiones/herramientas/condiciones registradas. Reutilice evidencia idéntica y repita el mínimo afectado por cambio, fallo o ausencia. No reescriba fallos como éxitos; un cambio de texto no justifica repetir cripto/dispositivo/rendimiento.

## Ejemplos y diagramas comunes (originales)

```mermaid
flowchart LR
 C[Cargo notice inventory plus sodium] --> A[Apple sidecar]
 O[Own MIT plus references] --> B[Android AAR]
 R[Rust standard library / NDK runtime materials] --> G[Uncollected runtime notices]
 classDef old fill:#fee2e2,stroke:#b91c1c,color:#111827;
 class C,A,O,B,R,G old;
```

```mermaid
flowchart LR
 C[Hash-verified Cargo and sodium texts] --> N[Distribution notice tree]
 R[Hash-verified runtime capsule] --> N
 N --> A[Apple sidecar and complete source offer]
 N --> B[AAR assets then consuming APK assets]
 B --> V[Exact names and bytes plus unchanged native/code evidence]
 classDef fixed fill:#dcfce7,stroke:#15803d,color:#111827;
 class C,R,N,A,B,V fixed;
```

