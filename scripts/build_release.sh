#!/bin/sh
#
# chrono-protocol
# build_release.sh
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

set -eu
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
: "${SAFETAP_SODIUM_LIB_DIR:?Build and verify the pinned libsodium first}"
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR="$CHRONO_ROOT/.cache/target"
    export CARGO_TARGET_DIR
fi
case "$(uname -s)" in
    Darwin)
        : "${MACOSX_DEPLOYMENT_TARGET:?Set one explicit deployment target for Rust/native/C acceptance}"
        if [ "${CARGO_PROFILE_RELEASE_STRIP:-none}" != none ]; then
            echo 'Darwin acceptance requires CARGO_PROFILE_RELEASE_STRIP=none' >&2
            exit 64
        fi
        # Apply to build dependencies/procedural macros too: a stripped
        # zeroize_derive dylib reproduced the same loader alignment error.
        CARGO_PROFILE_RELEASE_STRIP=none
        export CARGO_PROFILE_RELEASE_STRIP
        # Avoid the observed Mach-O LINKEDIT string-pool alignment failure
        # after default release stripping. This is not a binary patch.
        set -- -C strip=none
        ;;
    Linux) set -- ;;
    *) echo 'host release build not verified for this platform' >&2; exit 64 ;;
esac
cargo rustc --release --locked --manifest-path "$CHRONO_ROOT/core/e2ee-mls/Cargo.toml" \
    -p chrono-protocol-mls-ffi --lib -- "$@"
cargo rustc --release --locked --manifest-path "$CHRONO_ROOT/core/e2ee-media/Cargo.toml" \
    --lib -- "$@"
