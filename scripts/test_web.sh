#!/bin/sh
#
# chrono-protocol
# test_web.sh
#
# Created by Kimiharu Miyakoshi on 2026/12/21.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

# Local CI: build the common MLS WASM and run the native-free Web and browser storage acceptance.
set -eu
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$CHRONO_ROOT"
export CARGO_TARGET_DIR="$CHRONO_ROOT/.cache/web-target"
export PLAYWRIGHT_BROWSERS_PATH="$CHRONO_ROOT/.cache/web-browsers"
RUST_VERSION=$(awk -F '"' '/^channel/ {print $2}' rust-toolchain.toml)
rustup toolchain install "$RUST_VERSION" --profile minimal --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked --root .cache/wasm-tools
cargo build --release --locked --target wasm32-unknown-unknown --manifest-path core/e2ee-mls/Cargo.toml -p chrono-protocol-web
.cache/wasm-tools/bin/wasm-bindgen "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/chrono_protocol_web.wasm" --target web --out-dir packages/web/wasm
npm ci --ignore-scripts --prefix packages/web
npm test --prefix packages/web
npm run test:types --prefix packages/web
packages/web/node_modules/.bin/playwright install chromium
npm run test:browser --prefix packages/web
