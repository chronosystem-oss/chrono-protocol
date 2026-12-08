#!/bin/sh
#
# chrono-protocol
# test_fifo.sh
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

set -eu
if [ "$#" -ne 1 ]; then echo 'usage: test_fifo.sh RELEASE_DIRECTORY' >&2; exit 64; fi
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CHRONO_LIB=$(CDPATH= cd -- "$1" && pwd)
mkdir -p "$CHRONO_ROOT/.cache"
CHRONO_OUTPUT=$(mktemp -d "$CHRONO_ROOT/.cache/fifo.XXXXXX")
chmod 700 "$CHRONO_OUTPUT"
mkdir -m 700 "$CHRONO_OUTPUT/fixture"
if [ "$(uname -s)" = Darwin ]; then
    set -- -isysroot "$(xcrun --sdk macosx --show-sdk-path)"
else
    set --
fi
"${CC:-cc}" "$@" -std=c11 -Wall -Wextra -Werror -O2 \
    -I "$CHRONO_ROOT/core/e2ee-media/include" "$CHRONO_ROOT/tests/fifo_probe.c" \
    -L "$CHRONO_LIB" -Wl,-rpath,"$CHRONO_LIB" -lchrono_protocol_media -o "$CHRONO_OUTPUT/probe"
"$CHRONO_OUTPUT/probe" "$CHRONO_OUTPUT/fixture"
rmdir "$CHRONO_OUTPUT/fixture"
