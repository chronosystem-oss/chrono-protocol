# Reproducción móvil

<!-- doc-languages:start -->
[English](REPRODUCE-MOBILE.md) | [日本語](REPRODUCE-MOBILE.ja.md) | [Français](REPRODUCE-MOBILE.fr.md) | **Español** | [العربية](REPRODUCE-MOBILE.ar.md) | [简体中文](REPRODUCE-MOBILE.zh-Hans.md) | [繁體中文](REPRODUCE-MOBILE.zh-Hant.md)

[Documentación](README.es.md)
<!-- doc-languages:end -->

> Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.

[Referencia inglesa](REPRODUCE-MOBILE.md) · 2026-12-12

Use Rust 1.100.1 (las ejecuciones móviles registradas usaron 1.99.1), targets, Xcode completo y NDK 30 verificado. El mínimo iOS 17.0 difiere del despliegue anfitrión 27.0. Android usa linker API 26 y alineación ELF 16KiB. No sobrescriba salidas sodium; separe `CARGO_TARGET_DIR` por destino.

Cree simulador/AVD dedicados con UUID/serial explícitos. Suites nativas, consumidores C e interoperabilidad son comprobaciones distintas. `chrono_mls_interop` y `chrono_media_interop` intercambian solo handshake público y cifrado, nunca snapshots privados. Limpie únicamente espacios recién creados y conserve fallos.

## Contratos y precauciones

Los resultados valen para entradas/versiones/herramientas/condiciones registradas. Reutilice evidencia idéntica y repita el mínimo afectado por cambio, fallo o ausencia. No reescriba fallos como éxitos; un cambio de texto no justifica repetir cripto/dispositivo/rendimiento.

## Ejemplos y diagramas comunes (originales)

```sh
python3 scripts/build_sodium_mobile.py ios-sim
python3 scripts/build_sodium_mobile.py android
```

```sh
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-mls/Cargo.toml \
  -p chrono-protocol-mls-ffi --test product_protocol --no-run --message-format=json > "$OUTPUT/mls.jsonl"
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-media/Cargo.toml \
  --test history06_contract --test history_ffi_contract --test cancel_contract \
  --no-run --message-format=json > "$OUTPUT/media.jsonl"
```

```sh
python3 scripts/test_mobile_native.py ios-sim --device "$SIMULATOR_UUID" \
  --artifacts "$IOS_OUTPUT/mls.jsonl" --artifacts "$IOS_OUTPUT/media.jsonl"
python3 scripts/test_mobile_native.py android --device "$EMULATOR_SERIAL" \
  --artifacts "$ANDROID_OUTPUT/mls.jsonl" --artifacts "$ANDROID_OUTPUT/media.jsonl"
```

```sh
python3 -O scripts/test_mobile_interop.py --simulator "$SIMULATOR_UUID" \
  --emulator "$EMULATOR_SERIAL" --ios-receipt "$IOS_PROBE_RECEIPT" \
  --android-receipt "$ANDROID_PROBE_RECEIPT"
python3 scripts/test_mobile_c_abi.py ios-sim "$IOS_RELEASE_DIRECTORY" --device "$SIMULATOR_UUID"
python3 scripts/test_mobile_c_abi.py android "$ANDROID_RELEASE_DIRECTORY" --device "$EMULATOR_SERIAL"
python3 -O -m unittest discover -s scripts/tests -p test_mobile_results.py -v
```


## Referencias

- [Alcance de validación](VALIDATION.es.md)
