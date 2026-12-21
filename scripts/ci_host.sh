#!/bin/sh
#
# chrono-protocol
# ci_host.sh
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

# Host suite entry point; scripts/ci_linux.sh runs it in the pinned Linux container.
set -eu
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$CHRONO_ROOT"
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR="$CHRONO_ROOT/.cache/target"
export CARGO_PROFILE_RELEASE_STRIP=none
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$CHRONO_ROOT/.cache/libsodium/install/lib"
sh scripts/test.sh
sh scripts/build_release.sh
cargo test --release --locked --manifest-path core/e2ee-mls/Cargo.toml -p chrono-protocol-mls-ffi --test product_protocol
cargo test --release --locked --manifest-path core/e2ee-media/Cargo.toml --test history06_contract
sh scripts/build_release.sh
for mode in static shared; do
    sh scripts/test_c_abi.sh "$CARGO_TARGET_DIR/release" "$mode"
    sh scripts/test_cpp_abi.sh "$CARGO_TARGET_DIR/release" "$mode"
done
sh scripts/test_ffi_mutations.sh "$CARGO_TARGET_DIR/release"

sh scripts/test_fifo.sh "$CARGO_TARGET_DIR/release"
