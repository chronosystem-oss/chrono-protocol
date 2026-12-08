#!/bin/sh
#
# chrono-protocol
# test_ffi_mutations.sh
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

# Sanitizers instrument the external caller, not Rust or sodium; do not overclaim.
set -eu
if [ "$#" -ne 1 ]; then echo 'usage: test_ffi_mutations.sh RELEASE_DIRECTORY' >&2; exit 64; fi
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CHRONO_LIB=$(CDPATH= cd -- "$1" && pwd)
CHRONO_CC=${CC:-cc}
mkdir -p "$CHRONO_ROOT/.cache"
CHRONO_OUTPUT=$(mktemp -d "$CHRONO_ROOT/.cache/ffi-mutations.XXXXXX")
if [ "$(uname -s)" = Darwin ]; then
    CHRONO_SDK=$(xcrun --sdk macosx --show-sdk-path)
    set -- -isysroot "$CHRONO_SDK"
else
    set --
fi
"$CHRONO_CC" "$@" -std=c11 -Wall -Wextra -Werror -O1 -g -fno-omit-frame-pointer \
    -fsanitize=address,undefined -I "$CHRONO_ROOT/core/e2ee-mls/ffi/include" \
    -I "$CHRONO_ROOT/core/e2ee-media/include" "$CHRONO_ROOT/tests/ffi_mutation_probe.c" \
    -L "$CHRONO_LIB" -Wl,-rpath,"$CHRONO_LIB" -lchrono_protocol_mls_ffi -lchrono_protocol_media \
    -o "$CHRONO_OUTPUT/probe"
ASAN_OPTIONS=halt_on_error=1 UBSAN_OPTIONS=halt_on_error=1 "$CHRONO_OUTPUT/probe"
