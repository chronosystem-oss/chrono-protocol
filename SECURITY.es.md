# Política de seguridad

<!-- doc-languages:start -->
[English](SECURITY.md) | [日本語](SECURITY.ja.md) | [Français](SECURITY.fr.md) | **Español** | [العربية](SECURITY.ar.md) | [简体中文](SECURITY.zh-Hans.md) | [繁體中文](SECURITY.zh-Hant.md)

[Documentación](docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](SECURITY.md) · 2026-12-08

No hay versión soportada para producción. La auditoría externa es opcional y no realizada; siguen revisión interna, correcciones y aceptación técnica. Informe de vulnerabilidades en privado mediante el reporte privado de GitHub (pestaña Security, «Report a vulnerability»). El canal se activa cuando el repositorio pasa a ser público y se verifica con un reporte de prueba antes del anuncio; la política de respuesta se aprobó el 2026-12-08. No exponga claves reales, texto claro, datos personales ni detalles de explotación en issues.

BrowserVault autentica filas y verifica generación/CAS, no al llamador. Derive owner de admisión autenticada, nunca de URL. CryptoKey no extraíble no es aislamiento de hardware contra XSS, código del mismo origen o robo del perfil. Clave externa, desbloqueo/recuperación y ancla anti-rollback son responsabilidades separadas. Invalide handles y respuestas UI tardías al cambiar cuenta.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Preversión sin recomendación productiva. Auditoría externa opcional/no realizada; siguen revisión interna, defectos, validación, licencias y canal privado. Fuentes públicas y distribución formal se deciden aparte.

## Referencias

- [Política de revisión](docs/RELEASE-REVIEW-POLICY.es.md)
- [Preparar la publicación](release/SETUP.es.md)
