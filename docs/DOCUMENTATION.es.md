# Inventario y mantenimiento documental

<!-- doc-languages:start -->
[English](DOCUMENTATION.md) | [日本語](DOCUMENTATION.ja.md) | [Français](DOCUMENTATION.fr.md) | **Español** | [العربية](DOCUMENTATION.ar.md) | [简体中文](DOCUMENTATION.zh-Hans.md) | [繁體中文](DOCUMENTATION.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](DOCUMENTATION.md) · 2026-12-08

El inglés es referencia técnica detallada. Locales como SafeTap: en/ja/fr/es/ar/zh-Hans/zh-Hant. Escrituras chinas separadas; prosa árabe RTL, código LTR. Idioma, país y zona horaria son distintos.

Se conservan/corrigen guías japonesas completas existentes. Las nuevas ediciones son guías semánticas concisas con contratos esenciales, no traducción íntegra línea por línea de tablas históricas. Código, comandos y diagramas idénticos; detalles enlazados al inglés. Sin revisión editorial independiente de hablantes nativos.

Actualice catálogo, regenere y compruebe hashes, cobertura, enlaces, código y exportación. No altere LICENSE, originales upstream, evidencia de máquina ni fixtures. No repita cripto/dispositivo/rendimiento por texto; este trabajo no autoriza push ni publicación.

Las instrucciones/configuraciones de asistentes quedan locales, ignoradas y sin seguimiento Git. La extracción las rechaza incluso en la lista permitida. Se comprueban atribuciones a asistentes, preservando identificadores normales y copyright upstream.

## Ejemplos y diagramas comunes (originales)

```mermaid
flowchart LR
 A[README] --> B[Locale index]
 B --> C[First conversation / examples]
 C --> D[Usage / platform contracts]
 D --> E[Scoped verification]
 E --> F[Security / licenses / release gates]
 classDef entry fill:#dbeafe,color:#111827
 classDef contract fill:#dcfce7,color:#111827
 class A,B,C entry
 class D,E,F contract
```

```sh
python3 scripts/localize_docs.py
python3 scripts/localize_docs.py --check
python3 scripts/check_docs.py
python3 scripts/check_source_hygiene.py
python3 -m unittest discover -s scripts/tests -p 'test_documentation.py' -v
python3 -m unittest discover -s scripts/tests -p 'test_public_source_export.py' -v
python3 scripts/verify_extraction.py
python3 scripts/export_public_source.py
```

