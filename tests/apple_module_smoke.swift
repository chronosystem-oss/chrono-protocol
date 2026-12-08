//
//  apple_module_smoke.swift
//  chrono-protocol
//
//  Created by Kimiharu Miyakoshi on 2026/10/28.
//  Copyright © 2003-2026 Chronosystem Co., Ltd.
//  SPDX-License-Identifier: MIT
//

// Public dummy-only foreign-language packaging probe, not an application adapter.
import Foundation
import ChronoMLS
import ChronoMedia

var identity = Array("STIDENT1".utf8) + [UInt8(1)]
identity += Array(repeating: UInt8(1), count: 16)
identity += Array(repeating: UInt8(11), count: 16)
identity += [0, 0, 0, 0, 0, 0, 0, 1]
var request = try JSONSerialization.data(withJSONObject: ["operation": "bootstrap_bound", "identity": identity])
let evaluation = request.withUnsafeBytes { bytes in
    st_mls_evaluate_separate(bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count, nil, 0)
}
defer { st_mls_free_separate(evaluation) }
precondition(evaluation.response.ptr != nil && evaluation.response.len > 0)
precondition(evaluation.state.ptr != nil && evaluation.state.len > 0)
let metadata = Data(bytes: evaluation.response.ptr!, count: evaluation.response.len)
let response = try JSONSerialization.jsonObject(with: metadata) as! [String: Any]
precondition((response["status"] as? Int) == 0 && response["state"] == nil)
request.resetBytes(in: request.startIndex..<request.endIndex)

var master = [UInt8](repeating: 7, count: 32)
var first = [UInt8](repeating: 0, count: 32)
var second = first
let status = master.withUnsafeBufferPointer { input in
    first.withUnsafeMutableBufferPointer { output in
        st_e2ee_archive_key(input.baseAddress, output.baseAddress)
    }
}
let repeated = master.withUnsafeBufferPointer { input in
    second.withUnsafeMutableBufferPointer { output in
        st_e2ee_archive_key(input.baseAddress, output.baseAddress)
    }
}
precondition(status == 0 && repeated == 0 && first == second && first != master)
master.withUnsafeMutableBytes { _ = $0.initializeMemory(as: UInt8.self, repeating: 0) }
first.withUnsafeMutableBytes { _ = $0.initializeMemory(as: UInt8.self, repeating: 0) }
second.withUnsafeMutableBytes { _ = $0.initializeMemory(as: UInt8.self, repeating: 0) }
print("chrono-protocol Swift modules: passed")
