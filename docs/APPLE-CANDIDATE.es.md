# Integración Apple

<!-- doc-languages:start -->
[English](APPLE-CANDIDATE.md) | [日本語](APPLE-CANDIDATE.ja.md) | [Français](APPLE-CANDIDATE.fr.md) | **Español** | [العربية](APPLE-CANDIDATE.ar.md) | [简体中文](APPLE-CANDIDATE.zh-Hans.md) | [繁體中文](APPLE-CANDIDATE.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](APPLE-CANDIDATE.md) · 2026-10-29

ChronoMLS/ChronoMedia son XCFrameworks arm64 para dispositivo y simulador. Los encabezados tienen namespaces separados para evitar colisiones. Compare hashes de entrada y empaquetado e incluya avisos.

Generación SPM, prueba Swift de módulo/enlace y ensayo físico autorizado son etapas distintas. Compilar para 17.0 no certifica iOS 17. No versione binarios, certificados, perfiles ni IDs de dispositivo. Keychain, protección de archivos, DB atómica y ciclo de vida corresponden al anfitrión.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Compruebe versión esperada y lista exacta; fije clave pública por vía independiente del artefacto. Checksum e identidad firmada son distintos. Firma desechable/ad-hoc no es oficial. No guarde claves privadas, certificados ni tokens en fuentes.

## Ejemplos y diagramas comunes (originales)

```sh
python3 scripts/package_apple_candidate.py --device-libraries "$DEVICE_RELEASE"   --simulator-libraries "$SIMULATOR_RELEASE" --notices "$NOTICE_INVENTORY"
python3 scripts/test_apple_modules.py "$CANDIDATE" --simulator "$SIMULATOR_UUID"
```


## Referencias

- [Paquetes y firmas](PACKAGES.es.md)
- [Reproducción móvil](REPRODUCE-MOBILE.es.md)
- [Validación física Apple](PHYSICAL-ACCEPTANCE.es.md)
- [Alcance de validación](VALIDATION.es.md)
