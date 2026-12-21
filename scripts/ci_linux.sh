#!/bin/sh
#
# chrono-protocol
# ci_linux.sh
#
# Created by Kimiharu Miyakoshi on 2026/12/21.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

# Local CI: the host suite inside the pinned Linux container. GitHub Actions is not used.
set -eu
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
IMAGE=rust:1.100.1-bookworm@sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85
exec docker run --rm -v "$CHRONO_ROOT:/src" -w /src "$IMAGE" sh -c '
    apt-get update && apt-get install -y --no-install-recommends minisign autoconf automake libtool python3 &&
    rustup component add rustfmt clippy &&
    sh scripts/ci_host.sh'
