//
//  ChronoProtocol.swift
//  chrono-protocol
//
//  Created by Kimiharu Miyakoshi on 2026/10/29.
//  Copyright © 2003-2026 Chronosystem Co., Ltd.
//  SPDX-License-Identifier: MIT
//

import Foundation
import ChronoMLS
import ChronoMedia

public enum ChronoError: Error, Equatable, Sendable {
    case invalidInput
    case invalidResponse
    case rejected(UInt32)
}

/// These values may contain private material. Never log them. Swift Data copies
/// cannot be guaranteed erased. Store under owner-bound encryption and discard
/// superseded copies. A successful result is NOT a durable state commit.
public struct Evaluation: Sendable {
    public let metadata: Data
    public let state: Data
}

/// Serialized execution off the UI actor. The host must atomically adopt state,
/// outbox/history and expected revision before sending or publishing results.
public actor ChronoProtocol {
    /// Same bounds as the Rust FFI (`MAX_REQUEST`, `MAX_STATE`, `MAX_RESULT` in
    /// core/e2ee-mls/ffi/src/limits.rs), which enforces them; these checks only guard
    /// against a corrupted length or pointer. A tighter Swift-only bound would reject
    /// valid responses that Rust produced. scripts/tests keeps the values in step.
    static let maxRequest = 128 * 1024 * 1024
    static let maxState = 32 * 1024 * 1024
    static let maxResult = 160 * 1024 * 1024

    public init() {}

    public func evaluate(metadata: Data, state: Data = Data()) throws -> Evaluation {
        guard !metadata.isEmpty, metadata.count <= Self.maxRequest,
              state.count <= Self.maxState else { throw ChronoError.invalidInput }
        let value = metadata.withUnsafeBytes { input in
            state.withUnsafeBytes { snapshot in
                st_mls_evaluate_separate(input.bindMemory(to: UInt8.self).baseAddress,
                    input.count, snapshot.bindMemory(to: UInt8.self).baseAddress, snapshot.count)
            }
        }
        defer { st_mls_free_separate(value) }
        guard let pointer = value.response.ptr, value.response.len > 0,
              value.response.len <= Self.maxResult,
              value.state.len <= Self.maxState,
              value.state.len == 0 || value.state.ptr != nil else { throw ChronoError.invalidResponse }
        let response = Data(bytes: pointer, count: value.response.len)
        guard let object = try? JSONSerialization.jsonObject(with: response) as? [String: Any],
              let status = object["status"] as? UInt32 else { throw ChronoError.invalidResponse }
        guard status == 0 else { throw ChronoError.rejected(status) }
        let nextState = value.state.len == 0 ? Data() : Data(bytes: value.state.ptr!, count: value.state.len)
        return Evaluation(metadata: response, state: nextState)
    }

    public func archiveKey(master: Data) throws -> Data {
        guard master.count == 32 else { throw ChronoError.invalidInput }
        var key = Data(count: 32)
        let status = master.withUnsafeBytes { input in
            key.withUnsafeMutableBytes { output in
                st_e2ee_archive_key(input.bindMemory(to: UInt8.self).baseAddress,
                                   output.bindMemory(to: UInt8.self).baseAddress)
            }
        }
        guard status == 0 else { key.resetBytes(in: key.startIndex..<key.endIndex); throw ChronoError.rejected(UInt32(bitPattern: status)) }
        return key
    }
}
