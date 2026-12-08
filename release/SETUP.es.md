# Preparar la publicación

<!-- doc-languages:start -->
[English](SETUP.md) | [日本語](SETUP.ja.md) | [Français](SETUP.fr.md) | **Español** | [العربية](SETUP.ar.md) | [简体中文](SETUP.zh-Hans.md) | [繁體中文](SETUP.zh-Hant.md)

[Documentación](../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](SETUP.md) · 2026-12-08

Repositorio previsto: `chronosystem-oss/chrono-protocol`; nombre npm: `@chronosystem-oss/chrono-protocol`. Crear el repositorio no verifica permisos de mantenedores, canal privado, npm/OIDC, namespace de Maven ni firmas reales. Publicar requiere una decisión explícita y separada del propietario. Publicar el código requiere los pasos 1–3, la parte de código del paso 7 y el paso 8; los pasos 4–6 solo afectan a los paquetes. Canal de reporte: cree el repositorio privado, revise su contenido, hágalo público y active de inmediato el reporte privado mediante la API del repositorio (o por defecto para los nuevos repositorios públicos de la organización), verifique tras publicar la configuración y un reporte de prueba, y solo entonces anuncie.

Cree historial público nuevo desde la extracción, nunca desde Git privado. Configure 2FA, suplentes, clave pública fijada y rotación/revocación. El acuse en 5 días laborables es un objetivo aprobado el 2026-12-08, no un SLA. `prepare_release.py` genera revisión local sin push, firma ni publicación. Revise manifiesto SPM raíz y checksums tras firmar formalmente. El commit de publicación actualiza RELEASE-GATES y `release/targets.json`.

## Contratos y precauciones

Preversión sin recomendación productiva. Auditoría externa opcional/no realizada; siguen revisión interna, defectos, validación, licencias y canal privado. Fuentes públicas y distribución formal se deciden aparte.

Compruebe versión esperada y lista exacta; fije clave pública por vía independiente del artefacto. Checksum e identidad firmada son distintos. Firma desechable/ad-hoc no es oficial. No guarde claves privadas, certificados ni tokens en fuentes.

## Ejemplos y diagramas comunes (originales)

```sh
python3 scripts/prepare_release.py --version 1.0.0-rc.1
```


## Referencias

- [Criterios de publicación](../docs/RELEASE-GATES.es.md)
