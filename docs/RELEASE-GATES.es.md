# Criterios de publicación

<!-- doc-languages:start -->
[English](RELEASE-GATES.md) | [日本語](RELEASE-GATES.ja.md) | [Français](RELEASE-GATES.fr.md) | **Español** | [العربية](RELEASE-GATES.ar.md) | [简体中文](RELEASE-GATES.zh-Hans.md) | [繁體中文](RELEASE-GATES.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](RELEASE-GATES.md) · 2026-12-21

Publicar el código, distribuir los paquetes y recomendar una versión estable son tres decisiones distintas. `prepare_release.py` lista por separado, a partir de los indicadores de `release/targets.json`, lo que falta para publicar el código y para distribuir los paquetes.

Publicar el código requiere: propiedad del repositorio verificada, canal privado de vulnerabilidades (activado con la publicación y verificado con una prueba antes del anuncio), política de respuesta aprobada, revisión de licencias del código y decisión explícita del propietario. El código propio es MIT; las dependencias son MIT, Apache-2.0, BSD, ISC, MPL-2.0 (hpke-rs, sin modificar) y aws-lc, ninguna solo GPL. Distribuir paquetes requiere además: espacios de nombres de npm y Maven Central, identidades de firma de Apple y PGP de Maven, clave de artefactos independiente y revisión de licencias de los runtimes nativos incluidos. La aceptación técnica (ejecución en iOS 17) sigue aparte. La CI se ejecuta solo en local (no se usa GitHub Actions). El 2026-12-08 el propietario aprobó la propiedad del repositorio, la política de respuesta, la revisión de licencias del código y la publicación; el repositorio se crea privado, se revisa y luego se hace público. Quedan pendientes la verificación del canal de reporte y la distribución de paquetes. Exporte sin el historial Git existente. La auditoría externa es opcional y no se ha realizado; no exime de la revisión interna.

## Contratos y precauciones

Preversión sin recomendación productiva. Auditoría externa opcional/no realizada; siguen revisión interna, defectos, validación, licencias y canal privado. Fuentes públicas y distribución formal se deciden aparte.

## Referencias

- [Preparar la publicación](../release/SETUP.es.md)
- [Paquetes y firmas](PACKAGES.es.md)
- [Avisos y oferta de fuentes](DISTRIBUTION-NOTICES.es.md)
- [Alcance de validación](VALIDATION.es.md)
- [Política de revisión](RELEASE-REVIEW-POLICY.es.md)
- [Mediciones y límites](BENCHMARKS.es.md)
- [Estructura y publicación](LAYOUT.es.md)
