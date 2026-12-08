# Primera conversación cifrada

<!-- doc-languages:start -->
[English](GETTING-STARTED.md) | [日本語](GETTING-STARTED.ja.md) | [Français](GETTING-STARTED.fr.md) | **Español** | [العربية](GETTING-STARTED.ar.md) | [简体中文](GETTING-STARTED.zh-Hans.md) | [繁體中文](GETTING-STARTED.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](GETTING-STARTED.md) · 2026-10-29

Elija iOS, Android o Web en examples y prepare SDK local verificado. iOS: Apple Silicon/Xcode/XcodeGen; Android: JDK 17+/Python 3.9+/SDK Android; Web: Node 22+/WASM generado. No requiere cuenta real, relay ni publicación.

Fije directamente claves de dos pares nuevos: KeyPackage, Welcome, ciphertext, descifrado, respuesta y rechazo de alteración. No use adopción en memoria como persistencia productiva: implemente DB/outbox/historial atómicos. HTTPS/WSS, autorización, claves, recuperación, retención y privacidad de notificaciones pertenecen a la aplicación.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

## Ejemplos y diagramas comunes (originales)

```mermaid
sequenceDiagram
 participant A as Alice (local)
 participant B as Bob (local)
 A->>B: Directly verify public identity pins
 B->>A: Public KeyPackage
 A->>B: Welcome
 A->>A: Prepare next state and encrypted message
 A->>B: Copy ciphertext only (in-memory relay)
 B->>B: Verify binding, decrypt, adopt ephemeral state
 B->>A: Encrypted reply
 A->>A: Verify reply; reject altered ciphertext
```


## Referencias

- [Ejemplo iOS](../examples/ios/README.es.md)
- [Ejemplo Android](../examples/android/README.es.md)
- [Ejemplo Web](../examples/web/README.es.md)
- [Uso y responsabilidades](USAGE.es.md)
- [Paquetes y firmas](PACKAGES.es.md)
- [Política de seguridad](../SECURITY.es.md)
- [Alcance de las licencias](../LICENSE-SCOPE.es.md)
- [Alcance de validación](VALIDATION.es.md)
- [Criterios de publicación](RELEASE-GATES.es.md)
