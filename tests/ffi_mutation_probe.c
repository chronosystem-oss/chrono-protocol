/* Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 * Deterministic public malformed corpus, NOT a random generator for crypto. */
#include "safetap_mls.h"
#include "safetap_e2ee_media.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

static uint64_t fixture = UINT64_C(0x33eec01129);
static uint8_t next_byte(void) {
    fixture ^= fixture << 13;
    fixture ^= fixture >> 7;
    fixture ^= fixture << 17;
    return (uint8_t)fixture;
}
static void check_mls(StMlsBuffer value) {
    assert(value.ptr != NULL && value.len > 0 && value.len < 4096);
    assert(value.ptr[0] == '{' && value.ptr[value.len - 1] == '}');
    st_mls_free(value);
}
static void check_history(StE2EEHistoryBuffer value) {
    assert(value.status >= 0 && value.status <= 6);
    assert(value.len < 1024 * 1024 && (value.len == 0 || value.ptr != NULL));
    st_e2ee_history_free(value);
}
int main(void) {
    const char *corpus[] = {
        "{}", "[]", "null", "{\"operation\":\"public_identity\",\"state\":[]}",
        "{\"operation\":\"public_identity\",\"state\":[],\"extra\":true}",
        "{\"operation\":\"key_package\",\"state\":[256,-1,1.5]}",
        "{\"operation\":\"bootstrap_bound\",\"identity\":[1]}",
        "{\"operation\":\"receive_bound\",\"state\":[],\"wire\":[]}",
        "{\"operation\":\"bootstrap_bound\",\"operation\":\"key_package\"}",
        "{\"version\":18446744073709551616}", "{\"version\":-1}",
        "{\"body\":\"\\ud800\"}", "{\"body\":\"\\u0000\"}", "{\"a\":[[[[[[[[]]]]]]]]}"
    };
    uint8_t bytes[512];
    const StE2EEHistory06Limits limits = {64 * 1024 * 1024, 64 * 1024 * 1024};
    for (size_t index = 0; index < 10000; ++index) {
        size_t len = index % sizeof(bytes);
        for (size_t i = 0; i < len; ++i) bytes[i] = next_byte();
        if (index % 2 == 0) {
            const char *seed = corpus[(index / 2) % (sizeof(corpus) / sizeof(corpus[0]))];
            len = strlen(seed); memcpy(bytes, seed, len);
            if (index % 4 == 0 && len > 0) bytes[index % len] ^= next_byte();
        }
        check_mls(st_mls_evaluate(bytes, len));
        StMlsEvaluation separate = st_mls_evaluate_separate(bytes, len, NULL, 0);
        assert(separate.response.ptr != NULL && separate.response.len > 0 && separate.response.len < 4096);
        assert(separate.state.len == 0); // Corpus has no valid bound bootstrap.
        st_mls_free_separate(separate);
        StMlsMessage msg = st_mls_evaluate_message(bytes, len, bytes, len, bytes, len);
        assert(msg.response.ptr != NULL && msg.response.len > 0 && msg.response.len < 4096);
        assert(msg.state.len == 0 && msg.payload.len == 0);
        st_mls_free_message(msg);
        check_history(st_e2ee_history_transcode((uint8_t)(index % 3), bytes, len));
        check_history(st_e2ee_history_roster_transcode((uint8_t)(index % 3), bytes, len));
        check_history(st_e2ee_history06_transcode((uint8_t)(index % 3), limits, bytes, len));
        int32_t status = st_e2ee_attachments_verify_json(bytes, len);
        assert(status >= 0 && status <= 2);
    }
    check_mls(st_mls_evaluate(NULL, SIZE_MAX));
    check_history(st_e2ee_history_transcode(0, NULL, SIZE_MAX));
    check_history(st_e2ee_history06_transcode(0, limits, NULL, SIZE_MAX));
    puts("chrono-protocol mutation probe: passed 10000 inputs / 70003 calls");
    return 0;
}
