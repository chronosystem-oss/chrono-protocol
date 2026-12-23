# Ejemplos de aprendizaje

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | **Español** | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentación](../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](README.md) · 2026-12-23

Aplicaciones ejecutables SwiftUI iOS, Java Android y Worker Web. Cree Alice/Bob, fije directamente claves, intercambie KeyPackage/Welcome y solo ciphertext, descifre y compruebe respuesta cifrada y rechazo de alteraciones. La pantalla solo muestra estados fijos, sin secretos.

Los pares comparten proceso y estado solo en memoria. Cada ejecución crea sesión nueva y bloquea clics concurrentes. Sin relay real, autenticación, sesión persistente, Push, selector de adjuntos ni backup. Añada persistencia atómica para producto. Salidas y claves debug desechables quedan en .cache ignorado, fuera de exportación/publicación.

El segundo botón «Run security features» comprueba el número de seguridad y el QR, la clave de llamada del exporter, la actualización de claves (época 1→2) un grupo de tres con el miembro retirado bloqueado la limpieza de KeyPackages no usados (listar, eliminar; un Welcome para un paquete eliminado se rechaza) y un sobre sellado (mensaje MLS envuelto para el buzón de Grace, rechazado en otro buzón, legible tras un Commit más reciente); cada paso escribe una línea fija sin secretos en pantalla y en el registro de la plataforma.

El ejemplo de línea de comandos `large_group` reúne 10 000 miembros en un grupo roster y comprueba la entrada, el descifrado y la igualdad de claves de 20 miembros elegidos. Solo este ejemplo amplía los límites; la biblioteca y los paquetes admiten 1000 miembros.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

## Ejemplos y diagramas comunes (originales)

```sh
cargo run --release --locked --manifest-path core/e2ee-mls/Cargo.toml \
  --features large-roster --example large_group
```


## Referencias

- [`README.ja.md`](README.ja.md)
- [Ejemplo iOS](ios/README.es.md)
- [Ejemplo Android](android/README.es.md)
- [Ejemplo Web](web/README.es.md)
- [Uso y responsabilidades](../docs/USAGE.es.md)
- [API Web/WASM y almacenamiento cifrado](../packages/web/README.es.md)
