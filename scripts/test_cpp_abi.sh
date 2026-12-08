#!/bin/sh
#
# chrono-protocol
# test_cpp_abi.sh
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

set -eu
if [ "$#" -ne 2 ]; then
    echo 'usage: sh scripts/test_cpp_abi.sh RELEASE_DIRECTORY static|shared' >&2
    exit 64
fi
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CHRONO_LIB=$(CDPATH= cd -- "$1" && pwd)
mkdir -p "$CHRONO_ROOT/.cache"
CHRONO_OUTPUT=$(mktemp -d "$CHRONO_ROOT/.cache/cpp-abi.XXXXXX")
CHRONO_CXX=${CXX:-c++}
CHRONO_MODE=$2
case "$CHRONO_MODE" in
    static)
        set -- "$CHRONO_LIB/libchrono_protocol_mls_ffi.a" "$CHRONO_LIB/libchrono_protocol_media.a"
        case "$(uname -s)" in
            Darwin) set -- "$@" -framework Security -framework CoreFoundation -liconv -lresolv ;;
            Linux) set -- "$@" -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc ;;
            *) exit 64 ;;
        esac
        ;;
    shared) set -- -L "$CHRONO_LIB" -Wl,-rpath,"$CHRONO_LIB" -lchrono_protocol_mls_ffi -lchrono_protocol_media ;;
    *) exit 64 ;;
esac
if [ "$(uname -s)" = Darwin ]; then
    CHRONO_SDK=$(xcrun --sdk macosx --show-sdk-path)
    set -- -isysroot "$CHRONO_SDK" "$@"
fi
"$CHRONO_CXX" -std=c++17 -Wall -Wextra -Werror -pedantic -O2 \
    -I "$CHRONO_ROOT/core/e2ee-mls/ffi/include" -I "$CHRONO_ROOT/core/e2ee-media/include" \
    "$CHRONO_ROOT/tests/cpp_abi_smoke.cpp" "$@" -o "$CHRONO_OUTPUT/smoke"
"$CHRONO_OUTPUT/smoke"
