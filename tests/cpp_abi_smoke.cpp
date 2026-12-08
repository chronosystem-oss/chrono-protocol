// Created by Kimiharu Miyakoshi on 2026/10/29.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: MIT
// Include normally, as a JNI/C++ consumer does; no caller-side extern-C fixup.
#include "safetap_mls.h"
#include "safetap_e2ee_media.h"
#include <array>
#include <cassert>
#include <cstring>
#include <iostream>

int main() {
    const auto result = st_mls_evaluate(nullptr, 0);
    constexpr char expected[] = "{\"status\":1}";
    assert(result.ptr != nullptr && result.len == sizeof(expected) - 1);
    assert(std::memcmp(result.ptr, expected, result.len) == 0);
    st_mls_free(result);
    std::array<uint8_t, 32> key{}, first{}, second{};
    key.fill(7); // Public dummy material only.
    assert(st_e2ee_archive_key(key.data(), first.data()) == 0);
    assert(st_e2ee_archive_key(key.data(), second.data()) == 0);
    assert(first == second && first != key);
    std::cout << "chrono-protocol C++ ABI smoke: passed\n";
}
