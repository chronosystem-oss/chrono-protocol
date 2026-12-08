//
//  DummyConversation.swift
//  chrono-protocol
//
//  Created by Kimiharu Miyakoshi on 2026/10/29.
//  Copyright © 2003-2026 Chronosystem Co., Ltd.
//  SPDX-License-Identifier: MIT
//

import Foundation
import ChronoProtocol

enum DemoError: Error { case checkFailed }
private func required<T>(_ value: T?) throws -> T {
    guard let value else { throw DemoError.checkFailed }; return value
}
// Ephemeral, single-owner in-memory fixture. No persisted session is resumed.
// Pins are exchanged directly between two local parties, never from an untrusted relay.
func runDummyConversation() async throws -> String {

        let engine = ChronoProtocol()
        func identity(_ n: UInt8) -> [UInt8] {
            Array("STIDENT1".utf8) + [1] + Array(repeating: n, count: 16)
                + Array(repeating: n + 10, count: 16) + [0, 0, 0, 0, 0, 0, 0, 1]
        }
        func run(_ request: [String: Any], _ state: Data = Data()) async throws -> Evaluation {
            let metadata = try JSONSerialization.data(withJSONObject: request)
            return try await engine.evaluate(metadata: metadata, state: state)
        }
        func object(_ value: Evaluation) throws -> [String: Any] {
            try required(JSONSerialization.jsonObject(with: value.metadata) as? [String: Any])
        }
        func route(_ a: UInt8, _ b: UInt8, _ logical: UInt8) -> [String: Any] {
            ["version": 1, "environment": 1, "thread_id": Array(repeating: 3, count: 16),
             "group_id": Array(repeating: 4, count: 16), "group_generation": 1, "mls_epoch": 1,
             "sender_credential": identity(a), "recipient_credential": identity(b),
             "logical_id": Array(repeating: logical, count: 16), "attempt_id": Array(repeating: logical + 1, count: 16)]
        }
        let a = try await run(["operation": "bootstrap_bound", "identity": identity(1)])
        let b = try await run(["operation": "bootstrap_bound", "identity": identity(2)])
        let ap = try await run(["operation": "public_identity"], a.state)
        let bp = try await run(["operation": "public_identity"], b.state)
        let aKey = try required(object(ap)["public_key"] as? [UInt8])
        let bKey = try required(object(bp)["public_key"] as? [UInt8])
        let package = try await run(["operation": "key_package"], b.state)
        let packageWire = try required(object(package)["wire"] as? [UInt8])
        let open = try await run(["operation": "open_pinned", "group_id": Array(repeating: 4, count: 16),
            "peer_identity": identity(2), "key_package": packageWire, "public_key": bKey], a.state)
        let merged = try await run(["operation": "merge"], open.state)
        let welcome = try required(object(open)["welcome"] as? [UInt8])
        let joined = try await run(["operation": "join_pinned", "group_id": Array(repeating: 4, count: 16),
            "peer_identity": identity(1), "welcome": welcome, "public_key": aKey], package.state)
        let plain = Array("public dummy Swift package message".utf8)
        let sent = try await run(["operation": "send_bound", "binding": route(1, 2, 5), "body": plain], merged.state)
        let wire = try required(object(sent)["wire"] as? [UInt8])
        var altered = wire; altered[altered.count - 1] ^= 1
        do {
            _ = try await run(["operation": "receive_bound", "binding": route(1, 2, 5), "wire": altered], joined.state)
            throw DemoError.checkFailed
        } catch ChronoError.rejected { }
        let received = try await run(["operation": "receive_bound", "binding": route(1, 2, 5), "wire": wire], joined.state)
        guard try object(received)["plaintext"] as? [UInt8] == plain else { throw DemoError.checkFailed }
        let reply = try await run(["operation": "send_bound", "binding": route(2, 1, 7), "body": [79, 75]], received.state)
        let replyWire = try required(object(reply)["wire"] as? [UInt8])
        let response = try await run(["operation": "receive_bound", "binding": route(2, 1, 7), "wire": replyWire], sent.state)
        guard try object(response)["plaintext"] as? [UInt8] == [79, 75] else { throw DemoError.checkFailed }
    return "Session established · encrypted message delivered · reply verified · tamper rejected"
}
