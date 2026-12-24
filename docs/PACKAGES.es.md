# Paquetes y firmas

<!-- doc-languages:start -->
[English](PACKAGES.md) | [日本語](PACKAGES.ja.md) | [Français](PACKAGES.fr.md) | **Español** | [العربية](PACKAGES.ar.md) | [简体中文](PACKAGES.zh-Hans.md) | [繁體中文](PACKAGES.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](PACKAGES.md) · 2026-12-12

Apple usa un paquete SPM local generado con actor Swift y dos XCFrameworks. Android produce AAR verificado y POM en Maven local. El tarball npm Web contiene ESM, tipos, WASM y dependencias sodium fijadas. No se ha publicado en registros.

Rust 1.99.1 recompiló por separado iOS dispositivo/simulador y Android. Se verificaron cuatro pruebas SPM, un APK que consume realmente el AAR Maven e intercambios bidireccionales de mensajes y medios en dispositivos virtuales dedicados. Node/Chromium Worker comprobaron adjuntos compatibles y DB cifrada sin red: CAS, cancelación, rollback y revocación. No certifica el SO mínimo ni rendimiento físico.

Minisign firma versión, lista exacta de archivos y hashes. Fije la clave pública por un canal independiente y compruebe la versión esperada. Checksum SwiftPM, firma Apple, PGP Maven y procedencia npm/OIDC son distintos. Claves ficticias o firmas ad-hoc no sirven para distribución formal. Termine el paquete, firme y regenere ZIP y checksums finales.

La revisión final acotada corrigió intercambios de manifiesto al firmar, archivos locales en paquetes, fallos de lectura y retorno de página Web, y límites de entrada/limpieza Android. Se verificaron regresiones específicas; no se repitieron criptografía ni rendimiento físico sin cambios. Los paquetes incluyen siete README; los enlaces cruzados apuntan al tag fuente de la misma versión y funcionan una vez subido ese tag.

La versión es `1.38.1`. La preparación SwiftPM usa la etiqueta Git del código fuente `v1.38.1`; Package.swift no tiene un campo de versión del paquete. Las releases de GitHub contienen solo el código fuente; no se ha publicado ningún paquete en un registro.

## Contratos y precauciones

Los resultados son provisionales. Autentique cuenta/dispositivo y claves del par; compruebe owner/generation/revisión CAS y confirme estado cifrado/outbox/historial atómicamente antes de enviar, UI o ACK. Ante conflicto, relea/reevalúe. Estado vacío no reemplaza ni borra. No registre secretos ni claro; ejecute nativo fuera de UI.

Compruebe versión esperada y lista exacta; fije clave pública por vía independiente del artefacto. Checksum e identidad firmada son distintos. Firma desechable/ad-hoc no es oficial. No guarde claves privadas, certificados ni tokens en fuentes.

Preversión sin recomendación productiva. Auditoría externa opcional/no realizada; siguen revisión interna, defectos, validación, licencias y canal privado. Fuentes públicas y distribución formal se deciden aparte.

## Ejemplos y diagramas comunes (originales)

```sh
# Collect complete legal materials, after the native sodium setup in existing guides.
python3 scripts/collect_notices.py --fetch-missing
# Keep NOTICE_INVENTORY as the inventory.json path printed above.

# Apple: native candidate assembly remains in package_apple_candidate.py.
python3 scripts/prepare_apple_package.py "$APPLE_CANDIDATE" \
  --unsigned-test-input --codesign-identity -
# Use the generated package path with SwiftPM/Xcode, not the source directory
# whose ignored Artifacts/ inputs have not been prepared.

# Android: native input is the exact candidate AAR from build_android_binding.py.
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar="$ANDROID_CANDIDATE_AAR" \
  -PchronoCandidateSHA256="$ANDROID_CANDIDATE_SHA256" \
  -PchronoUnsignedLocalCandidate=true

# Web: wasm32 target + exact wasm-bindgen CLI must be installed first.
python3 scripts/build_web_package.py --notices "$NOTICE_INVENTORY"
```

```sh
# Secret key file comes from external local/CI secret storage. Never commit it.
CHRONO_SIGNING_KEY_FILE="$EXTERNAL_SECRET_KEY" \
  python3 scripts/sign_package.py sign "$PAYLOAD_DIRECTORY" --version 1.38.1
python3 scripts/sign_package.py verify "$PAYLOAD_DIRECTORY" --version 1.38.1 \
  --public-key "$PINNED_PUBLIC_KEY"
```

```sh
python3 -m unittest discover -s scripts/tests -p test_package_signatures.py -v
# Real local payloads, disposable signing key only:
python3 scripts/test_signed_packages.py --apple "$GENERATED_SPM_PACKAGE" \
  --android "$LOCAL_MAVEN_REPOSITORY" --web "$NPM_TARBALL"
```


## Referencias

- [API Swift/SPM](../packages/apple/README.es.md)
- [API AAR/Java Android](../packages/android/README.es.md)
- [API Web/WASM y almacenamiento cifrado](../packages/web/README.es.md)
- [`PACKAGE-VALIDATION-20261029.json`](../provenance/PACKAGE-VALIDATION-20261029.json)
- [Criterios de publicación](RELEASE-GATES.es.md)
- [`TOOLCHAIN-1.99.1-VALIDATION-20261029.json`](../provenance/TOOLCHAIN-1.99.1-VALIDATION-20261029.json)
- [`SDK-CONTINUATION-20261029.json`](../provenance/SDK-CONTINUATION-20261029.json)
- [Preparar la publicación](../release/SETUP.es.md)
- [Alcance de validación](VALIDATION.es.md)
