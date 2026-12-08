#
# chrono-protocol
# test_source_signatures.py
#
# Created by Kimiharu Miyakoshi on 2026/12/08.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""The signature header check: the open-source form with --license and the unchanged closed form."""
import datetime
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from check_source_signatures import check_text

TODAY = datetime.date(2026, 12, 8)
OPEN_RS = """/*
 * chrono-protocol
 * lib.rs
 *
 * Created by Someone on 2026/12/01.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */
fn main() {}
"""
CLOSED_RS = """/*
 * SafeTap
 * lib.rs
 *
 * Created by Someone on 2026/12/01.
 * Copyright © 2003-2026 Chronosystem Co., Ltd. All Rights Reserved.
 */
fn main() {}
"""
OPEN_PY = """#!/usr/bin/env python3
#
# chrono-protocol
# tool.py
#
# Created by Someone on 2026/12/01.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#
"""
OPEN_SWIFT = """//
//  Probe.swift
//  chrono-protocol
//
//  Created by Someone on 2026/12/01.
//  Copyright © 2003-2026 Chronosystem Co., Ltd.
//  SPDX-License-Identifier: MIT
//
"""


class OpenSourceHeaderTests(unittest.TestCase):
    def check(self, path, text, license='MIT'):
        return check_text(path, text, 'chrono-protocol', TODAY, license)

    def test_open_headers_pass_in_every_comment_style(self):
        self.assertEqual(self.check('src/lib.rs', OPEN_RS), [])
        self.assertEqual(self.check('scripts/tool.py', OPEN_PY), [])
        self.assertEqual(self.check('tests/Probe.swift', OPEN_SWIFT), [])

    def test_reserved_rights_are_rejected_for_an_open_product(self):
        text = OPEN_RS.replace('Co., Ltd.\n', 'Co., Ltd. All Rights Reserved.\n')
        self.assertTrue(any('6 行目' in error for error in self.check('src/lib.rs', text)))

    def test_missing_or_different_spdx_line_is_rejected(self):
        missing = OPEN_RS.replace(' * SPDX-License-Identifier: MIT\n', '')
        self.assertTrue(self.check('src/lib.rs', missing))
        other = OPEN_RS.replace('SPDX-License-Identifier: MIT', 'SPDX-License-Identifier: Apache-2.0')
        self.assertTrue(any('SPDX' in error for error in self.check('src/lib.rs', other)))

    def test_spdx_after_the_header_does_not_count(self):
        text = OPEN_RS.replace(' * SPDX-License-Identifier: MIT\n */\n', ' */\n// SPDX-License-Identifier: MIT\n')
        self.assertTrue(self.check('src/lib.rs', text))


class ClosedHeaderTests(unittest.TestCase):
    """Without --license the existing seven-line form is required, as before."""

    def test_closed_header_still_passes(self):
        self.assertEqual(check_text('src/lib.rs', CLOSED_RS, 'SafeTap', TODAY), [])

    def test_open_header_is_not_accepted_without_license(self):
        self.assertTrue(check_text('src/lib.rs', OPEN_RS, 'chrono-protocol', TODAY))

    def test_closed_header_is_not_accepted_for_an_open_product(self):
        text = CLOSED_RS.replace(' * SafeTap\n', ' * chrono-protocol\n')
        self.assertTrue(check_text('src/lib.rs', text, 'chrono-protocol', TODAY, 'MIT'))


if __name__ == '__main__':
    unittest.main()
