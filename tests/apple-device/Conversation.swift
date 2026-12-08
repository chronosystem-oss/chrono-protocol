//
//  Conversation.swift
//  chrono-protocol
//
//  Created by Kimiharu Miyakoshi on 2026/10/29.
//  Copyright © 2003-2026 Chronosystem Co., Ltd.
//  SPDX-License-Identifier: MIT
//

import Foundation
import ChronoMLS

private final class DummyPeer {
    private var state = Data()
    deinit { state.resetBytes(in: state.startIndex..<state.endIndex) }
    func evaluate(_ request: [String: Any], success: Bool = true) throws -> [String: Any] {
        var input = try JSONSerialization.data(withJSONObject: request)
        defer { input.resetBytes(in: input.startIndex..<input.endIndex) }
        let evaluated = input.withUnsafeBytes { bytes in
            state.withUnsafeBytes { stored in
                st_mls_evaluate_separate(bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count,
                                        stored.bindMemory(to: UInt8.self).baseAddress, stored.count)
            }
        }
        defer { st_mls_free_separate(evaluated) }
        guard let pointer = evaluated.response.ptr, evaluated.response.len > 0 else {
            throw ProbeFailure(check: "mls-response-allocation")
        }
        let resultData = Data(bytes: pointer, count: evaluated.response.len)
        guard let result = try JSONSerialization.jsonObject(with: resultData) as? [String: Any],
              let status = result["status"] as? Int else { throw ProbeFailure(check: "mls-response-shape") }
        try require(result["state"] == nil, "mls-separate-state-not-json")
        if success {
            try require(status == 0, "mls-" + (request["operation"] as? String ?? "operation"))
            if let pointer = evaluated.state.ptr, evaluated.state.len > 0 {
                let next = Data(bytes: pointer, count: evaluated.state.len)
                state.resetBytes(in: state.startIndex..<state.endIndex)
                state = next
            }
        } else {
            try require(status != 0, "mls-invalid-input-rejected")
        }
        return result
    }
}

func conversationProbe() throws -> [String] {
    func identity(_ account: UInt8) -> [UInt8] {
        Array("STIDENT1".utf8) + [1] + Array(repeating: account, count: 16)
            + Array(repeating: account + 10, count: 16) + [0, 0, 0, 0, 0, 0, 0, 1]
    }
    let alice = DummyPeer(), bob = DummyPeer()
    _ = try alice.evaluate(["operation": "bootstrap_bound", "identity": identity(1)])
    _ = try bob.evaluate(["operation": "bootstrap_bound", "identity": identity(2)])
    let ap = try alice.evaluate(["operation": "public_identity"])
    let bp = try bob.evaluate(["operation": "public_identity"])
    let package = try bob.evaluate(["operation": "key_package"])
    let group = [UInt8](repeating: 4, count: 16)
    let opened = try alice.evaluate(["operation": "open_pinned", "group_id": group,
                                    "peer_identity": identity(2), "key_package": package["wire"]!,
                                    "public_key": bp["public_key"]!])
    _ = try bob.evaluate(["operation": "join_pinned", "group_id": group,
                          "peer_identity": identity(1), "welcome": opened["welcome"]!,
                          "public_key": ap["public_key"]!])
    _ = try alice.evaluate(["operation": "merge"])
    var route: [String: Any] = ["version": 1, "environment": 1,
        "thread_id": [UInt8](repeating: 3, count: 16), "group_id": group,
        "group_generation": 1, "mls_epoch": 1, "sender_credential": identity(1),
        "recipient_credential": identity(2), "logical_id": [UInt8](repeating: 5, count: 16),
        "attempt_id": [UInt8](repeating: 6, count: 16)]
    let body = [UInt8]("public-dummy-physical-message".utf8)
    let sent = try alice.evaluate(["operation": "send_bound", "binding": route, "body": body])
    guard let wire = sent["wire"] as? [UInt8], !wire.isEmpty else { throw ProbeFailure(check: "mls-wire") }
    var wrongRoute = route; wrongRoute["thread_id"] = [UInt8](repeating: 7, count: 16)
    _ = try bob.evaluate(["operation": "receive_bound", "binding": wrongRoute, "wire": wire], success: false)
    var changed = wire; changed[changed.count - 1] ^= 1
    _ = try bob.evaluate(["operation": "receive_bound", "binding": route, "wire": changed], success: false)
    let received = try bob.evaluate(["operation": "receive_bound", "binding": route, "wire": wire])
    try require(received["plaintext"] as? [UInt8] == body, "mls-decrypted-body")
    _ = try bob.evaluate(["operation": "receive_bound", "binding": route, "wire": wire], success: false)
    route["sender_credential"] = identity(2); route["recipient_credential"] = identity(1)
    route["logical_id"] = [UInt8](repeating: 8, count: 16)
    route["attempt_id"] = [UInt8](repeating: 9, count: 16)
    let response = [UInt8]("public-dummy-physical-reply".utf8)
    let reply = try bob.evaluate(["operation": "send_bound", "binding": route, "body": response])
    let replyReceived = try alice.evaluate(["operation": "receive_bound", "binding": route, "wire": reply["wire"]!])
    try require(replyReceived["plaintext"] as? [UInt8] == response, "mls-reply-body")
    return ["mls-pinned-key-package-welcome", "mls-bound-send-receive", "mls-wrong-thread-rejected",
            "mls-tamper-rejected", "mls-replay-rejected", "mls-encrypted-reply"]
}

// Public fixture relay only. Private MLS snapshots stay inside each phone's RAM.
func crossDeviceProbe(role: String) throws -> [String] {
    let root = FileManager.default.temporaryDirectory
    let names = role == "a" ? ["hello-b.json", "welcome-a.json", "message-a.json", "reply-b.json"]
                            : ["hello-b.json", "welcome-a.json", "message-a.json", "reply-b.json"]
    defer { for name in names { try? FileManager.default.removeItem(at: root.appendingPathComponent(name)) } }
    func write(_ name: String, _ object: [String: Any]) throws {
        try JSONSerialization.data(withJSONObject: object, options: [.sortedKeys]).write(
            to: root.appendingPathComponent(name), options: [.atomic, .completeFileProtectionUntilFirstUserAuthentication])
    }
    func wait(_ name: String) throws -> Data {
        let url = root.appendingPathComponent(name)
        let deadline = ProcessInfo.processInfo.systemUptime + 90
        while !FileManager.default.fileExists(atPath: url.path) {
            try require(ProcessInfo.processInfo.systemUptime < deadline, "cross-device-relay-timeout")
            Thread.sleep(forTimeInterval: 0.1)
        }
        let data = try Data(contentsOf: url)
        try require(data.count < 1024 * 1024, "cross-device-public-packet-bound")
        return data
    }
    func read(_ name: String) throws -> [String: Any] {
        guard let value = try JSONSerialization.jsonObject(with: wait(name)) as? [String: Any] else {
            throw ProbeFailure(check: "cross-device-json")
        }
        try require(value["state"] == nil && value["plaintext"] == nil && value["private_key"] == nil,
                    "cross-device-no-private-packet")
        return value
    }
    func identity(_ account: UInt8) -> [UInt8] {
        Array("STIDENT1".utf8) + [1] + Array(repeating: account, count: 16)
            + Array(repeating: account + 10, count: 16) + [0, 0, 0, 0, 0, 0, 0, 1]
    }
    let group = [UInt8](repeating: 4, count: 16)
    let peer = DummyPeer()
    let account: UInt8 = role == "a" ? 1 : 2
    _ = try peer.evaluate(["operation": "bootstrap_bound", "identity": identity(account)])
    let publicIdentity = try peer.evaluate(["operation": "public_identity"])
    var route: [String: Any] = ["version": 1, "environment": 1,
        "thread_id": [UInt8](repeating: 3, count: 16), "group_id": group,
        "group_generation": 1, "mls_epoch": 1, "sender_credential": identity(1),
        "recipient_credential": identity(2), "logical_id": [UInt8](repeating: 5, count: 16),
        "attempt_id": [UInt8](repeating: 6, count: 16)]
    let body = [UInt8]("public-dummy-cross-device-message".utf8)
    let replyBody = [UInt8]("public-dummy-cross-device-reply".utf8)
    if role == "a" {
        let hello = try read("hello-b.json")
        let opened = try peer.evaluate(["operation": "open_pinned", "group_id": group,
            "peer_identity": identity(2), "key_package": hello["key_package"]!, "public_key": hello["public_key"]!])
        _ = try peer.evaluate(["operation": "merge"])
        try write("welcome-a.json", ["public_key": publicIdentity["public_key"]!, "welcome": opened["welcome"]!])
        let sent = try peer.evaluate(["operation": "send_bound", "binding": route, "body": body])
        try write("message-a.json", ["wire": sent["wire"]!])
        let reply = try read("reply-b.json")
        route["sender_credential"] = identity(2); route["recipient_credential"] = identity(1)
        route["logical_id"] = [UInt8](repeating: 8, count: 16)
        route["attempt_id"] = [UInt8](repeating: 9, count: 16)
        let openedReply = try peer.evaluate(["operation": "receive_bound", "binding": route, "wire": reply["wire"]!])
        try require(openedReply["plaintext"] as? [UInt8] == replyBody, "cross-device-reply-equality")
        _ = try wait("finish-a.txt")
    } else {
        let package = try peer.evaluate(["operation": "key_package"])
        try write("hello-b.json", ["public_key": publicIdentity["public_key"]!, "key_package": package["wire"]!])
        let welcome = try read("welcome-a.json")
        _ = try peer.evaluate(["operation": "join_pinned", "group_id": group,
            "peer_identity": identity(1), "welcome": welcome["welcome"]!, "public_key": welcome["public_key"]!])
        let message = try read("message-a.json")
        let received = try peer.evaluate(["operation": "receive_bound", "binding": route, "wire": message["wire"]!])
        try require(received["plaintext"] as? [UInt8] == body, "cross-device-message-equality")
        _ = try peer.evaluate(["operation": "receive_bound", "binding": route, "wire": message["wire"]!], success: false)
        route["sender_credential"] = identity(2); route["recipient_credential"] = identity(1)
        route["logical_id"] = [UInt8](repeating: 8, count: 16)
        route["attempt_id"] = [UInt8](repeating: 9, count: 16)
        let reply = try peer.evaluate(["operation": "send_bound", "binding": route, "body": replyBody])
        try write("reply-b.json", ["wire": reply["wire"]!])
        _ = try wait("finish-b.txt")
    }
    return ["cross-device-" + role, "private-state-never-exported", "pinned-mls-handshake", "bound-ciphertext-relay"]
}
