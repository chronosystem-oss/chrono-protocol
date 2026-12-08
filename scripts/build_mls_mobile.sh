#!/bin/sh
#
# chrono-protocol
# build_mls_mobile.sh
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

# MLS core only. Does not install an app, start a device or publish artifacts.
set -eu
if [ "$#" -ne 1 ]; then
    echo 'usage: sh scripts/build_mls_mobile.sh ios-sim|android' >&2
    exit 64
fi
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR="$CHRONO_ROOT/.cache/mobile-target"
    export CARGO_TARGET_DIR
fi
if [ "$(uname -s)" = Darwin ]; then
    : "${MACOSX_DEPLOYMENT_TARGET:?Set an explicit target for host procedural macros}"
    CARGO_PROFILE_RELEASE_STRIP=none
    export CARGO_PROFILE_RELEASE_STRIP
fi
case "$1" in
    ios-sim)
        : "${DEVELOPER_DIR:?Select a full Xcode installation}"
        IPHONEOS_DEPLOYMENT_TARGET=17.0
        export IPHONEOS_DEPLOYMENT_TARGET
        CHRONO_TARGET=aarch64-apple-ios-sim
        ;;
    android)
        : "${ANDROID_NDK_HOME:?Provide the independently verified Android NDK30 installation}"
        case "$(uname -s)" in
            Darwin) CHRONO_HOST=darwin-x86_64 ;;
            Linux) CHRONO_HOST=linux-x86_64 ;;
            *) echo 'unverified NDK host' >&2; exit 64 ;;
        esac
        CHRONO_TOOLS="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$CHRONO_HOST/bin"
        test -x "$CHRONO_TOOLS/aarch64-linux-android26-clang"
        test -x "$CHRONO_TOOLS/llvm-ar"
        CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CHRONO_TOOLS/aarch64-linux-android26-clang"
        CC_aarch64_linux_android="$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"
        AR_aarch64_linux_android="$CHRONO_TOOLS/llvm-ar"
        if [ -n "${CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS:-}" ] &&
           [ "$CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS" != '-C link-arg=-Wl,-z,max-page-size=16384' ]; then
            echo 'review custom Android linker flags explicitly; they are not overwritten' >&2
            exit 64
        fi
        CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS='-C link-arg=-Wl,-z,max-page-size=16384'
        export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER CC_aarch64_linux_android AR_aarch64_linux_android
        export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS
        CHRONO_TARGET=aarch64-linux-android
        ;;
    *) echo 'target must be ios-sim or android' >&2; exit 64 ;;
esac
cargo build --release --locked --target "$CHRONO_TARGET" \
    --manifest-path "$CHRONO_ROOT/core/e2ee-mls/Cargo.toml" -p chrono-protocol-mls-ffi
