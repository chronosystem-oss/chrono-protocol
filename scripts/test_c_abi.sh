#!/bin/sh
#
# chrono-protocol
# test_c_abi.sh
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

set -eu
if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    echo 'usage: sh scripts/test_c_abi.sh <release-library-directory> [static|shared]' >&2
    exit 64
fi
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CHRONO_LIB=$(CDPATH= cd -- "$1" && pwd)
CHRONO_CC=${CC:-cc}
CHRONO_MODE=${2:-static}
mkdir -p "$CHRONO_ROOT/.cache"
CHRONO_OUTPUT=$(mktemp -d "$CHRONO_ROOT/.cache/abi-smoke.XXXXXX")
case "$CHRONO_MODE" in
    static)
        set -- "$CHRONO_LIB/libchrono_protocol_mls_ffi.a" "$CHRONO_LIB/libchrono_protocol_media.a"
        case "$(uname -s)" in
            Darwin) set -- "$@" -framework Security -framework CoreFoundation -liconv -lresolv ;;
            Linux) set -- "$@" -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc ;;
            *) echo 'unverified static-link platform' >&2; exit 64 ;;
        esac
        ;;
    shared) set -- -L "$CHRONO_LIB" -Wl,-rpath,"$CHRONO_LIB" -lchrono_protocol_mls_ffi -lchrono_protocol_media ;;
    *) echo 'mode must be static or shared' >&2; exit 64 ;;
esac
"$CHRONO_CC" -std=c11 -Wall -Wextra -Werror -O2 \
    -I "$CHRONO_ROOT/core/e2ee-mls/ffi/include" \
    -I "$CHRONO_ROOT/core/e2ee-media/include" \
    "$CHRONO_ROOT/tests/c_abi_smoke.c" "$@" \
    -o "$CHRONO_OUTPUT/smoke"
"$CHRONO_OUTPUT/smoke"
