# Política de revisión

<!-- doc-languages:start -->
[English](RELEASE-REVIEW-POLICY.md) | [日本語](RELEASE-REVIEW-POLICY.ja.md) | [Français](RELEASE-REVIEW-POLICY.fr.md) | **Español** | [العربية](RELEASE-REVIEW-POLICY.ar.md) | [简体中文](RELEASE-REVIEW-POLICY.zh-Hans.md) | [繁體中文](RELEASE-REVIEW-POLICY.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](RELEASE-REVIEW-POLICY.md) · 2026-10-29

La auditoría externa independiente de criptografía y claves es opcional y no realizada. Siguen siendo obligatorias revisión interna, corrección de defectos, validación de SO/artefactos declarados, licencias, canal privado y decisión explícita. No presente pruebas ni revisión de mantenedores como auditoría externa.

## Contratos y precauciones

Preversión sin recomendación productiva. Auditoría externa opcional/no realizada; siguen revisión interna, defectos, validación, licencias y canal privado. Fuentes públicas y distribución formal se deciden aparte.

## Ejemplos y diagramas comunes (originales)

```mermaid
flowchart LR
 A[Internal review and defect remediation] --> B[Platform and artifact acceptance]
 B --> C[License and distribution checks]
 C --> D[Explicit release decision]
 E[Optional external audit] -.findings.-> A
 classDef required fill:#dcfce7,color:#111827
 classDef optional fill:#dbeafe,color:#111827
 class A,B,C,D required
 class E optional
```


## Referencias

- [Criterios de publicación](RELEASE-GATES.es.md)
- [Alcance de validación](VALIDATION.es.md)
