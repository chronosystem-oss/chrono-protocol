#!/bin/sh
#
# chrono-protocol
# test.sh
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

set -eu
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
# Repository-only: secrets, private paths and words, AI attribution in commits.
bash "$CHRONO_ROOT/scripts/check_publish.sh"
: "${SAFETAP_SODIUM_LIB_DIR:?Build pinned libsodium and set SAFETAP_SODIUM_LIB_DIR}"
python3 "$CHRONO_ROOT/scripts/verify_extraction.py"
python3 -m unittest discover -s "$CHRONO_ROOT/scripts/tests" -v
for component in e2ee-protocol e2ee-ratchet-contract e2ee-mls e2ee-media; do
    cargo test --locked --workspace --manifest-path "$CHRONO_ROOT/core/$component/Cargo.toml"
done

# Lint rules live in each own crate's Cargo.toml [lints]; vendored members are
# neither linted nor formatted.
for component in e2ee-protocol e2ee-ratchet-contract e2ee-media; do
    cargo fmt --check --manifest-path "$CHRONO_ROOT/core/$component/Cargo.toml"
    cargo clippy --locked --lib --manifest-path "$CHRONO_ROOT/core/$component/Cargo.toml"
done
cargo fmt --check --manifest-path "$CHRONO_ROOT/core/e2ee-mls/Cargo.toml" \
    -p chrono-protocol-mls -p chrono-protocol-mls-ffi -p chrono-protocol-web
cargo clippy --locked --lib --manifest-path "$CHRONO_ROOT/core/e2ee-mls/Cargo.toml" \
    -p chrono-protocol-mls -p chrono-protocol-mls-ffi -p chrono-protocol-web

# Feature-gated persistence fixtures must be exercised explicitly.
python3 "$CHRONO_ROOT/scripts/test_storage_features.py"

# Excluded patched crates need their own native regression gate on aarch64.
case "$(rustc -vV | sed -n 's/^host: //p')" in
    aarch64-*) python3 "$CHRONO_ROOT/scripts/test_dalek.py" ;;
esac
