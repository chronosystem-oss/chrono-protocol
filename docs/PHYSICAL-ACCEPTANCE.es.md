# Validación física Apple

<!-- doc-languages:start -->
[English](PHYSICAL-ACCEPTANCE.md) | [日本語](PHYSICAL-ACCEPTANCE.ja.md) | [Français](PHYSICAL-ACCEPTANCE.fr.md) | **Español** | [العربية](PHYSICAL-ACCEPTANCE.ar.md) | [简体中文](PHYSICAL-ACCEPTANCE.zh-Hans.md) | [繁體中文](PHYSICAL-ACCEPTANCE.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](PHYSICAL-ACCEPTANCE.md) · 2026-10-29

Dos iPhones autorizados explícitamente y firma externa ejecutan una app ficticia aislada. Preparar no instala; xcodebuild puede registrar un identificador de ensayo en la cuenta de desarrollador. No modifica SafeTap ni cuentas.

`smoke` cubre C/Swift, archivos y Keychain desbloqueado; `conversation`, dos pares por teléfono; `cross`, solo KeyPackage/Welcome/cifrado públicos entre teléfonos. No transfiere estado privado ni texto claro. La protección comprobada es la del archivo de entrada configurado por el llamador, no todas las salidas. Bloqueo, Push, Files y rendimiento masivo son pruebas separadas.

## Contratos y precauciones

Los resultados valen para entradas/versiones/herramientas/condiciones registradas. Reutilice evidencia idéntica y repita el mínimo afectado por cambio, fallo o ausencia. No reescriba fallos como éxitos; un cambio de texto no justifica repetir cripto/dispositivo/rendimiento.

## Ejemplos y diagramas comunes (originales)

```mermaid
flowchart LR
 A[Candidate device slice] --> B[Cross-compile only]
 B --> C[Physical execution unverified]
 classDef pending fill:#fee2e2,color:#111827
 class A,B,C pending
```

```mermaid
flowchart LR
 A[Verify candidate hashes] --> B[Build isolated signed dummy app]
 B --> C[Explicit physical device]
 C --> D[MLS ABI and private file rejection checks]
 D --> E[Exact result and owned cleanup]
 classDef target fill:#dbeafe,color:#111827
 class A,B,C,D,E target
```

```sh
python3 scripts/prepare_apple_device_probe.py --candidate "$CANDIDATE" --team "$TEAM"
```

```sh
xcodebuild -project "$PREPARED/ChronoDeviceProbe.xcodeproj" \
  -scheme ChronoDeviceProbe -configuration Release \
  -destination "platform=iOS,id=$PHONE_A" \
  -derivedDataPath "$PREPARED/DerivedData" -allowProvisioningUpdates build
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode smoke
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode conversation
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode cross
```


## Referencias

- [Alcance de validación](VALIDATION.es.md)
