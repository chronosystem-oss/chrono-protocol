# ABI C MLS

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | **Español** | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentación](../../../docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](README.md) · 2026-10-29

`st_mls_evaluate` es JSON UTF-8 síncrono; `st_mls_evaluate_separate` separa metadata sin estado y snapshot secreto. Libere una sola vez la asignación completa original con `st_mls_free`/`st_mls_free_separate`, nunca hijos por separado. safetap_mls.h define límites/estados.

Éxito no autoriza adopción. merge/clear obedecen protocolo autenticado y conciliación durable. C/C++ y corpus acotado son fixtures públicos, no API de firma arbitraria ni registro productivo.

Desde la versión 1.4.0, `st_mls_evaluate_message` recibe el cuerpo o el mensaje cifrado en un búfer separado. Si la operación tiene éxito, el array vacío wire o plaintext indica el contenido de payload. Libere el resultado completo una sola vez con `st_mls_free_message`.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Mantenga entradas hasta retorno síncrono y libere una vez el resultado completo original, nunca hijos por separado. No se garantiza borrado total de copias Swift/JVM/JS/GC.

## Referencias

- [Uso y responsabilidades](../../../docs/USAGE.es.md)
- [Arquitectura y propiedad](../../../docs/ARCHITECTURE.es.md)
- [Alcance de validación](../../../docs/VALIDATION.es.md)
- [`safetap_mls.h`](include/safetap_mls.h)
- [`c_abi_smoke.c`](../../../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../../../tests/cpp_abi_smoke.cpp)
- [`bounded_corpus.py`](bounded_corpus.py)
