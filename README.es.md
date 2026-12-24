# Chrono Protocol

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | **Español** | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentación](docs/README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](README.md) · 2026-12-23

Componentes E2EE multiplataforma escritos en Rust. Los mensajes usan MLS (RFC 9420) mediante OpenMLS, con una sola suite cuyo intercambio de claves es híbrido ML-KEM-768 + X25519; libsodium protege adjuntos e historiales portables. No se inventan primitivas criptográficas nuevas. Las interfaces incluyen C ABI, Swift/SPM, Android JNI/Java AAR y Web Worker/WASM. Los crates de Rust se llaman `chrono-protocol-*`; las cabeceras C y las funciones `st_mls_*` conservan sus nombres anteriores.

Preversión, sin recomendación para producción. No se ha realizado una auditoría criptográfica externa independiente; es opcional y superar pruebas no equivale a una auditoría. El código propio usa la licencia MIT; se conservan las licencias de origen. Quedan fuera las comparaciones con libsignal y las implementaciones de ratchet pairwise. Empiece con una conversación ficticia, sin cuentas ni claves reales.

Propiedades y límites: MLS ofrece secreto hacia adelante y seguridad poscompromiso cuando los miembros renuevan sus claves. Con sobres sellados (`seal_envelope`), el relé entrega sin conocer al remitente; sin ellos, lo ve. El intercambio de claves híbrido busca impedir que el tráfico grabado hoy sea descifrado por un futuro ordenador cuántico; los sobres sellados usan el mismo KEM híbrido. Las firmas siguen siendo clásicas (Ed25519), el cifrado de mensajes usa AES-128-GCM (claves de 128 bits, categoría 1 del NIST) y los tokens de Privacy Pass usan RSA ciego clásico (solo autorización). El punto de código 0x0010 proviene de un parche de OpenMLS incluido; si el borrador asigna otro, esta versión dejará de interoperar con las implementaciones que lo sigan.

Se compila con Rust 1.100.1; la versión mínima declarada sigue siendo 1.91. Una medición histórica aislada en el equipo anfitrión cifró unos 100MB en 0.590s y descifró en 0.558s, con 4.25MiB de RSS máximo al cifrar. No garantiza el rendimiento del SDK actual ni demuestra superioridad frente a otros productos.

El 2026-10-30, SafeTap iOS Staging usa el candidato SPM local: 32 pruebas dirigidas aprobadas, ninguna omitida, en iOS 26.5 Simulator. El smoke del SDK y el intercambio cifrado del mismo paquete SPM pasaron en dos iPhone. El chat Staging normal también pasó en ambos sentidos mediante el servidor: cuatro pruebas UI, representación en el receptor y comprobación acotada de cifrado/ACK. La cobertura completa UI/Push/Files y la adopción en producción siguen sin verificarse.

El 23/12/2026: 14 casos de vectores oficiales del grupo de trabajo MLS (16 archivos, suites 0x0001 a 0x0003) e interoperabilidad con OpenMLS 0.10.0 sin modificar y mls-rs 0.58.2 en la suite 0x0010. Se verificó en host un grupo roster de 10 000 miembros con límites ampliados; los 9999 miembros invitados entraron, descifraron y obtuvieron las mismas claves. No hay vectores oficiales para 0x0010; no es una prueba de seguridad ni una auditoría. La biblioteca y los paquetes admiten 1000 miembros.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Preversión sin recomendación productiva. Auditoría externa opcional/no realizada; siguen revisión interna, defectos, validación, licencias y canal privado. Fuentes públicas y distribución formal se deciden aparte.

## Ejemplos y diagramas comunes (originales)

```sh
python3 scripts/verify_extraction.py
python3 -m unittest discover -s scripts/tests -v
for crate in e2ee-protocol e2ee-ratchet-contract e2ee-mls e2ee-media; do
  cargo metadata --locked --offline --format-version 1 \
    --manifest-path "core/$crate/Cargo.toml" > /dev/null
done
```

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```


## Referencias

- [Ejemplos de aprendizaje](examples/README.es.md)
- [Uso y responsabilidades](docs/USAGE.es.md)
- [Alcance de las licencias](LICENSE-SCOPE.es.md)
- [Mediciones y límites](docs/BENCHMARKS.es.md)
- [Paquetes y firmas](docs/PACKAGES.es.md)
- [`PACKAGES.ja.md`](docs/PACKAGES.ja.md)
- [`SOURCE-MANIFEST.json`](provenance/SOURCE-MANIFEST.json)
- [Arquitectura y propiedad](docs/ARCHITECTURE.es.md)
- [Integración Apple](docs/APPLE-CANDIDATE.es.md)
- [Contratos JNI Android](docs/ANDROID-BINDING.es.md)
- [Reproducción en anfitrión](docs/REPRODUCE-ACCEPTANCE.es.md)
- [Reproducción móvil](docs/REPRODUCE-MOBILE.es.md)
- [`MLS-ALL-MEMBERS-20261223.json`](provenance/MLS-ALL-MEMBERS-20261223.json)
- [`MLS-EVIDENCE-1.38.1-20261224.json`](provenance/MLS-EVIDENCE-1.38.1-20261224.json)
- [Alcance de validación](docs/VALIDATION.es.md)
- [Criterios de publicación](docs/RELEASE-GATES.es.md)
- [Estructura y publicación](docs/LAYOUT.es.md)
- [Política de seguridad](SECURITY.es.md)
- [Contribuir](CONTRIBUTING.es.md)
- [Política de revisión](docs/RELEASE-REVIEW-POLICY.es.md)
- [`LICENSE`](LICENSE)
- [`LICENSE.ja.md`](LICENSE.ja.md)
- [Dependencias de terceros](THIRD-PARTY.es.md)
- [Avisos y oferta de fuentes](docs/DISTRIBUTION-NOTICES.es.md)
