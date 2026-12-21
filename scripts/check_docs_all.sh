#!/bin/sh
#
# chrono-protocol
# check_docs_all.sh
#
# Created by Kimiharu Miyakoshi on 2026/12/21.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

# Local CI: locales, reviewed sources, recipes, links and the public export.
set -eu
CHRONO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$CHRONO_ROOT"
python3 scripts/localize_docs.py --check
python3 scripts/check_docs.py
python3 scripts/check_source_hygiene.py
python3 scripts/check_source_signatures.py --all --product chrono-protocol --license MIT
python3 -m unittest discover -s scripts/tests -p 'test_documentation.py' -v
python3 -m unittest discover -s scripts/tests -p 'test_public_source_export.py' -v
python3 scripts/verify_extraction.py
python3 scripts/export_public_source.py
