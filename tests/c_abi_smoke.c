/* Created by Kimiharu Miyakoshi on 2026/10/28.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 * Public dummy inputs only. ABI/linkage smoke, not a security audit. */
#include "safetap_mls.h"
#include "safetap_e2ee_media.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    const uint8_t expected[] = "{\"status\":1}";
    const size_t lengths[] = {0, 1, SIZE_MAX};
    for (size_t index = 0; index < sizeof(lengths) / sizeof(lengths[0]); ++index) {
        StMlsBuffer result = st_mls_evaluate(NULL, lengths[index]);
        assert(result.ptr != NULL && result.len == sizeof(expected) - 1);
        assert(memcmp(result.ptr, expected, result.len) == 0);
        st_mls_free(result);
    }
    st_mls_free((StMlsBuffer){NULL, 0});

    uint8_t master[32], first[32], repeated[32], changed[32];
    memset(master, 7, sizeof(master));
    assert(st_e2ee_archive_key(master, first) == 0);
    assert(st_e2ee_archive_key(master, repeated) == 0);
    assert(memcmp(first, repeated, sizeof(first)) == 0);
    assert(memcmp(first, master, sizeof(first)) != 0);
    memset(master, 8, sizeof(master));
    assert(st_e2ee_archive_key(master, changed) == 0);
    assert(memcmp(first, changed, sizeof(first)) != 0);
    assert(st_e2ee_archive_key(NULL, changed) == 1);
    assert(st_e2ee_archive_key(master, NULL) == 1);
    puts("chrono-protocol C ABI smoke: passed");
    return 0;
}
