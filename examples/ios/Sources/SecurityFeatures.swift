//
//  SecurityFeatures.swift
//  chrono-protocol
//
//  Created by Kimiharu Miyakoshi on 2026/11/07.
//  Copyright © 2003-2026 Chronosystem Co., Ltd.
//  SPDX-License-Identifier: MIT
//

import Foundation
import ChronoProtocol

// Security features on fresh, memory-only dummy identities: safety number/QR,
// exporter call key, key update (post-compromise security), a 3-member group, the
// cleanup of unused KeyPackage private keys and a sealed envelope (sender hiding).
// Step lines carry only step names, counts, epochs and rejection statuses — never
// keys, state, ciphertext, safety-number digits, exporter output or plaintext.
private func check(_ value: Bool) throws { if !value { throw DemoError.checkFailed } }
private func account(_ n: Int) -> [Int] { Array(repeating: n, count: 16) }
private func identity(_ n: Int) -> [Int] {
    Array("STIDENT1".utf8).map(Int.init) + [1] + account(n) + Array(repeating: n + 10, count: 16) + [0, 0, 0, 0, 0, 0, 0, 1]
}
private func text(_ value: String) -> [Int] { Array(value.utf8).map(Int.init) }
private let pair = Array(repeating: 4, count: 16)
private let group = Array(repeating: 61, count: 16)
private func callKey() -> [String: Any] { ["label": "Chrono example call key v1", "context": [1], "length": 32] }
private func route(_ sender: Int, _ recipient: Int, _ logical: Int, _ epoch: Int) -> [String: Any] {
    ["version": 1, "environment": 1, "thread_id": Array(repeating: 3, count: 16), "group_id": pair,
     "group_generation": 1, "mls_epoch": epoch, "sender_credential": identity(sender),
     "recipient_credential": identity(recipient), "logical_id": Array(repeating: logical, count: 16),
     "attempt_id": Array(repeating: logical + 1, count: 16)]
}

/// One participant's ephemeral state; replaced only when a response carries new state.
private final class Party {
    let n: Int
    var state = Data()
    var identity: [Int] = []
    var key: [Int] = []
    init(_ n: Int) { self.n = n }
    var pin: [String: Any] { ["identity": identity, "public_key": key] }
}

private struct Engine {
    let engine = ChronoProtocol()
    func call(_ request: [String: Any], _ party: Party? = nil) async throws -> [String: Any] {
        let metadata = try JSONSerialization.data(withJSONObject: request)
        let result = try await engine.evaluate(metadata: metadata, state: party?.state ?? Data())
        if let party, !result.state.isEmpty { party.state = result.state }
        guard let object = try JSONSerialization.jsonObject(with: result.metadata) as? [String: Any] else {
            throw DemoError.checkFailed
        }
        return object
    }
    /// Expected rejection: returns the native status; the party's state is unchanged.
    func rejected(_ request: [String: Any], _ party: Party) async throws -> UInt32 {
        do { _ = try await call(request, party) } catch ChronoError.rejected(let status) { return status }
        throw DemoError.checkFailed
    }
    func person(_ n: Int) async throws -> Party {
        let party = Party(n)
        _ = try await call(["operation": "bootstrap_bound", "identity": identity(n)], party)
        let pub = try await call(["operation": "public_identity"], party)
        party.identity = try ints(pub["identity"]); party.key = try ints(pub["public_key"])
        return party
    }
    func invite(_ party: Party) async throws -> [String: Any] {
        var out = party.pin
        out["key_package"] = try await call(["operation": "key_package"], party)["wire"]
        return out
    }
}
private func ints(_ value: Any?) throws -> [Int] {
    guard let value = value as? [Int] else { throw DemoError.checkFailed }; return value
}
/// `localAs` lets a different key claim another account (the swapped-key check).
private func safetyBody(_ local: Party, _ peer: Party, localAs: Int? = nil, scanned: [Int]? = nil) throws -> [Int] {
    var body: [String: Any] = ["version": 1,
        "local": ["id": account(localAs ?? local.n), "keys": [local.key]],
        "peer": ["id": account(peer.n), "keys": [peer.key]]]
    if let scanned { body["scanned"] = scanned }
    return Array(try JSONSerialization.data(withJSONObject: body)).map(Int.init)
}

/// Returns the fixed step lines and the summary; the caller decides where to show/log them.
func runSecurityFeatures() async throws -> (steps: [String], summary: String) {
    let e = Engine()
    var steps: [String] = []
    func step(_ line: String) { steps.append(line) }
    let alice = try await e.person(1), bob = try await e.person(2)
    let invite = try await e.invite(bob)
    let opened = try await e.call(["operation": "open_pinned", "group_id": pair, "peer_identity": identity(2),
        "key_package": invite["key_package"] as Any, "public_key": bob.key], alice)
    _ = try await e.call(["operation": "merge"], alice)
    _ = try await e.call(["operation": "join_pinned", "group_id": pair, "peer_identity": identity(1),
        "welcome": opened["welcome"] as Any, "public_key": alice.key], bob)

    // 1. Safety number and QR: equal on both sides; a swapped key does not verify.
    let mine = try await e.call(["operation": "safety_number", "body": try safetyBody(alice, bob)])
    let theirs = try await e.call(["operation": "safety_number", "body": try safetyBody(bob, alice)])
    let digits = try ints(mine["wire"]), qr = try ints(theirs["authenticator"])
    try check(digits.count == 60 && digits == (try ints(theirs["wire"])) && qr.count == 65)
    let scanned = try await e.call(["operation": "verify_safety_qr", "body": try safetyBody(alice, bob, scanned: qr)])
    let mallory = try await e.person(9)
    let swapped = try await e.call(["operation": "safety_number", "body": try safetyBody(mallory, alice, localAs: 2)])
    let forged = try await e.call(["operation": "verify_safety_qr",
        "body": try safetyBody(alice, bob, scanned: try ints(swapped["authenticator"]))])
    try check(try ints(scanned["wire"]) == [1] && (try ints(forged["wire"])) == [0])
    step("1/6 Safety number: \(digits.count) digits match on both sides · Bob's QR (\(qr.count) bytes) verified · swapped key rejected")

    // 2. Call key: the RFC 9420 exporter gives both members the same secret.
    let exportA = try await e.call(["operation": "group_export_secret", "group_id": pair, "export": callKey()], alice)
    let exportB = try await e.call(["operation": "group_export_secret", "group_id": pair, "export": callKey()], bob)
    let secret = try ints(exportA["secret"])
    try check(secret.count == 32 && secret == (try ints(exportB["secret"])) && exportA["epoch"] as? Int == 1)
    step("2/6 Call key: both sides derived the same \(secret.count)-byte key at epoch 1")

    // 3. Key update: a new epoch, a new call key, and the old state cannot read new messages.
    let update = try await e.call(["operation": "update"], alice)
    _ = try await e.call(["operation": "merge"], alice)
    let bobBefore = Party(2); bobBefore.state = bob.state
    let control = try await e.call(["operation": "receive_control", "wire": update["wire"] as Any], bob)
    // The update Commit is sent in epoch 1; both sides are in epoch 2 after merge/receive.
    let epoch = control["epoch"] as? Int ?? 0
    let newA = try await e.call(["operation": "group_export_secret", "group_id": pair, "export": callKey()], alice)
    let newB = try await e.call(["operation": "group_export_secret", "group_id": pair, "export": callKey()], bob)
    try check(update["epoch"] as? Int == 1 && epoch == 2 && newA["epoch"] as? Int == 2 && newB["epoch"] as? Int == 2
        && (try ints(newA["secret"])) == (try ints(newB["secret"])) && (try ints(newA["secret"])) != secret)
    let body = text("after key update")
    let sent = try await e.call(["operation": "send_bound", "binding": route(1, 2, 9, epoch), "body": body], alice)
    let stale = try await e.rejected(["operation": "receive_bound", "binding": route(1, 2, 9, epoch),
        "wire": sent["wire"] as Any], bobBefore)
    let got = try await e.call(["operation": "receive_bound", "binding": route(1, 2, 9, epoch), "wire": sent["wire"] as Any], bob)
    try check(try ints(got["plaintext"]) == body)
    step("3/6 Key update: epoch 1 → \(epoch) · call key changed on both sides · delivered after update · pre-update state rejected (status \(stale))")

    // 4. Group of 3: every member is pinned; a removed member is locked out.
    let a = try await e.person(21), b = try await e.person(22), c = try await e.person(23)
    let created = try await e.call(["operation": "roster_open", "group_id": group,
        "roster": [try await e.invite(b), try await e.invite(c)]], a)
    _ = try await e.call(["operation": "roster_merge", "group_id": group], a)
    _ = try await e.call(["operation": "roster_join", "group_id": group, "welcome": created["welcome"] as Any,
        "roster": [a.pin, c.pin]], b)
    _ = try await e.call(["operation": "roster_join", "group_id": group, "welcome": created["welcome"] as Any,
        "roster": [a.pin, b.pin]], c)
    let hello = text("hello from Carol")
    let fromCarol = try await e.call(["operation": "roster_send", "group_id": group, "body": hello], c)
    for member in [a, b] {
        let read = try await e.call(["operation": "roster_receive", "group_id": group, "wire": fromCarol["wire"] as Any], member)
        try check(try ints(read["plaintext"]) == hello && (try ints(read["identity"])) == c.identity)
    }
    let removal = try await e.call(["operation": "roster_remove", "group_id": group, "roster": [c.pin]], a)
    _ = try await e.call(["operation": "roster_merge", "group_id": group], a)
    let wrongRoster = try await e.rejected(["operation": "roster_receive_control", "group_id": group,
        "wire": removal["wire"] as Any, "roster": [a.pin, c.pin]], b)
    _ = try await e.call(["operation": "roster_receive_control", "group_id": group, "wire": removal["wire"] as Any,
        "roster": [a.pin]], b)
    let gone = try await e.call(["operation": "roster_receive_control", "group_id": group,
        "wire": removal["wire"] as Any, "roster": [] as [Any]], c)
    try check(gone["removed"] as? Bool == true)
    let carolSend = try await e.rejected(["operation": "roster_send", "group_id": group, "body": [1]], c)
    let after = text("after removal")
    let fromAlice = try await e.call(["operation": "roster_send", "group_id": group, "body": after], a)
    let carolRead = try await e.rejected(["operation": "roster_receive", "group_id": group, "wire": fromAlice["wire"] as Any], c)
    let bobRead = try await e.call(["operation": "roster_receive", "group_id": group, "wire": fromAlice["wire"] as Any], b)
    try check(try ints(bobRead["plaintext"]) == after)
    step("4/6 Group of 3: Carol's message read by Alice and Bob · wrong roster rejected (status \(wrongRoster)) · Carol removed: send rejected (status \(carolSend)), new message unreadable (status \(carolRead)) · Bob still reads")

    // 5. Unused KeyPackages: list them, discard named ones, and a Welcome for a
    // discarded package can no longer be joined.
    let dave = try await e.person(31), eve = try await e.person(32)
    var published: [[String: Any]] = []
    for _ in 0..<3 { published.append(try await e.invite(dave)) }
    var refs: [[Int]] = []
    for package in published {
        let verified = try await e.call(["operation": "verify_key_package", "identity": dave.identity,
            "public_key": dave.key, "key_package": package["key_package"] as Any])
        refs.append(try ints(verified["key_package_ref"]))
    }
    func inventory() async throws -> (revision: Int, refs: [[Int]], lifetimesOK: Bool) {
        let listed = try await e.call(["operation": "inspect_key_packages"], dave)
        guard let items = listed["key_packages"] as? [[String: Any]], let revision = listed["revision"] as? Int else {
            throw DemoError.checkFailed
        }
        let ok = items.allSatisfy { ($0["not_before"] as? Int ?? .max) < ($0["not_after"] as? Int ?? 0) }
        return (revision, try items.map { try ints($0["key_package_ref"]) }, ok)
    }
    func plan(_ list: [[Int]], _ revision: Int) throws -> [Int] {
        let data = try JSONSerialization.data(withJSONObject: ["key_package_refs": list, "expected_revision": revision])
        return data.map(Int.init)
    }
    let listed = try await inventory()
    try check(listed.refs.count == 3 && listed.lifetimesOK && refs.allSatisfy { listed.refs.contains($0) })
    _ = try await e.call(["operation": "discard_key_packages", "body": try plan(Array(refs.prefix(2)), listed.revision)], dave)
    let left = try await inventory()
    try check(left.refs == [refs[2]] && left.revision == listed.revision + 1)
    let staleRevision = try await e.rejected(["operation": "discard_key_packages", "body": try plan([refs[2]], listed.revision)], dave)
    let unknown = try await e.rejected(["operation": "discard_key_packages",
        "body": try plan([Array(repeating: 9, count: 32)], left.revision)], dave)
    func welcome(_ package: [String: Any], _ id: Int) async throws -> Any? {
        try await e.call(["operation": "open_pinned", "group_id": Array(repeating: id, count: 16), "peer_identity": identity(31),
            "key_package": package["key_package"] as Any, "public_key": dave.key], eve)["welcome"]
    }
    func join(_ welcome: Any?, _ id: Int) -> [String: Any] {
        ["operation": "join_pinned", "group_id": Array(repeating: id, count: 16), "peer_identity": identity(32),
         "welcome": welcome as Any, "public_key": eve.key]
    }
    let noKey = try await e.rejected(join(try await welcome(published[0], 71), 71), dave)
    _ = try await e.call(join(try await welcome(published[2], 72), 72), dave)
    let consumed = try await inventory()
    try check(consumed.refs.isEmpty)
    step("5/6 Unused KeyPackages: \(listed.refs.count) listed · 2 discarded, 1 kept · stale revision rejected (status \(staleRevision)) · unknown reference rejected (status \(unknown)) · Welcome for a discarded package rejected (status \(noKey)) · kept package joined, 0 left")

    // 6. Sealed envelope: the whole MLS message is wrapped for Grace's mailbox, so a
    // relay sees neither group nor sender; it still opens after a newer Commit.
    let frank = try await e.person(41), grace = try await e.person(42)
    let sealedGroup = Array(repeating: 81, count: 16), mailbox = Array(repeating: 9, count: 16)
    let invitation = try await e.invite(grace)
    let sopen = try await e.call(["operation": "open_pinned", "group_id": sealedGroup, "peer_identity": identity(42),
        "key_package": invitation["key_package"] as Any, "public_key": grace.key], frank)
    _ = try await e.call(["operation": "merge"], frank)
    _ = try await e.call(["operation": "join_pinned", "group_id": sealedGroup, "peer_identity": identity(41),
        "welcome": sopen["welcome"] as Any, "public_key": frank.key], grace)
    func json(_ value: [String: Any]) throws -> [Int] { try JSONSerialization.data(withJSONObject: value).map(Int.init) }
    // The signature covers Grace's mailbox and the access key the server checks envelopes with.
    let sealedKey = try await e.call(["operation": "sealed_key_rotate", "body": try json(["mailbox_id": mailbox])], grace)
    var sealedPublication: [String: Any] = ["credential": grace.identity, "public_key": grace.key, "key_version": sealedKey["key_version"] as Any,
        "mailbox_id": mailbox, "access_key": sealedKey["secret"] as Any,
        "sealed_public_key": sealedKey["public_key"] as Any, "signature": sealedKey["signature"] as Any]
    _ = try await e.call(["operation": "sealed_key_verify", "body": try json(sealedPublication)])
    sealedPublication["key_version"] = 2
    let forgedVersion = try await e.rejected(["operation": "sealed_key_verify", "body": try json(sealedPublication)], Party(0))
    func sroute(_ logical: Int, _ epoch: Int) -> [String: Any] {
        var value = route(41, 42, logical, epoch); value["group_id"] = sealedGroup; return value
    }
    func sealTo(_ wire: Any?) async throws -> Any? {
        try await e.call(["operation": "seal_envelope", "body": try json(["sealed_public_key": sealedKey["public_key"] as Any,
            "key_version": sealedKey["key_version"] as Any, "mailbox_id": mailbox, "payload": wire as Any])])["wire"]
    }
    func openFor(_ envelope: Any?, _ box: [Int]) throws -> [String: Any] {
        ["operation": "open_envelope", "body": try json(["mailbox_id": box, "envelope": envelope as Any])]
    }
    let sealedHello = text("sealed hello")
    let m1 = try await e.call(["operation": "send_bound", "binding": sroute(31, 1), "body": sealedHello], frank)
    let e1 = try await sealTo(m1["wire"])
    let inner = try await e.call(try openFor(e1, mailbox), grace)["plaintext"]
    try check(try ints(inner) == (try ints(m1["wire"])) && (try ints(e1)).count > (try ints(m1["wire"])).count)
    let r1 = try await e.call(["operation": "receive_bound", "binding": sroute(31, 1), "wire": inner as Any], grace)
    try check(try ints(r1["plaintext"]) == sealedHello)
    let otherMailbox = try await e.rejected(try openFor(e1, Array(repeating: 8, count: 16)), grace)
    let late = text("sent before the Commit")
    let m2 = try await e.call(["operation": "send_bound", "binding": sroute(33, 1), "body": late], frank)
    let e2 = try await sealTo(m2["wire"])
    let up = try await e.call(["operation": "update"], frank)
    _ = try await e.call(["operation": "merge"], frank)
    let sealedControl = try await e.call(["operation": "receive_control", "wire": up["wire"] as Any], grace)
    let reopened = try await e.call(try openFor(e2, mailbox), grace)["plaintext"]
    let r2 = try await e.call(["operation": "receive_bound", "binding": sroute(33, 1), "wire": reopened as Any], grace)
    let commitEpoch = sealedControl["epoch"] as? Int ?? 0
    try check(commitEpoch == 2 && (try ints(r2["plaintext"])) == late)
    step("6/6 Sealed envelope: Grace's key (\((try ints(sealedKey["public_key"])).count) bytes) verified, forged version rejected (status \(forgedVersion)) · Frank's message sealed, opened and authenticated · other mailbox rejected (status \(otherMailbox)) · epoch 1 message read after a Commit to epoch \(commitEpoch)")
    return (steps, "Security features verified · safety number · call key · key update · group of 3 · KeyPackage cleanup · sealed envelope")
}
