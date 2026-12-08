//
//  Probe.swift
//  chrono-protocol
//
//  Created by Kimiharu Miyakoshi on 2026/10/29.
//  Copyright © 2003-2026 Chronosystem Co., Ltd.
//  SPDX-License-Identifier: MIT
//

import UIKit
import Foundation
import Security
import ChronoMLS
import ChronoMedia

func moduleProbe() throws {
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
}

struct ProbeFailure: Error { let check: String }
func require(_ value: Bool, _ check: String) throws {
    if !value { throw ProbeFailure(check: check) }
}

func mediaProbe(root: URL) throws -> [String] {
    let manager = FileManager.default
    try manager.createDirectory(at: root, withIntermediateDirectories: false)
    defer { try? manager.removeItem(at: root) }
    let plain = root.appendingPathComponent("dummy.bin")
    let sealed = root.appendingPathComponent("sealed.bin")
    let opened = root.appendingPathComponent("opened.bin")
    let bytes = Data((0..<(4 * 1024 * 1024)).map { UInt8(truncatingIfNeeded: $0) })
    try bytes.write(to: plain, options: [.atomic, .completeFileProtectionUntilFirstUserAuthentication])
    var key = [UInt8](repeating: 7, count: 32)
    var binding = [UInt8](repeating: 1, count: 65)
    var digest = [UInt8](repeating: 0, count: 32)
    defer {
        key.withUnsafeMutableBytes { _ = $0.initializeMemory(as: UInt8.self, repeating: 0) }
    }
    func transform(_ mode: UInt8, _ source: URL, _ destination: URL,
                   key inputKey: [UInt8], binding inputBinding: [UInt8], cancel: Bool = false) -> Int32 {
        let input = Array(source.path.utf8), output = Array(destination.path.utf8)
        return inputKey.withUnsafeBufferPointer { k in
            inputBinding.withUnsafeBufferPointer { b in
                input.withUnsafeBufferPointer { i in
                    output.withUnsafeBufferPointer { o in
                        digest.withUnsafeMutableBufferPointer { d in
                            if cancel {
                                return st_e2ee_media_transform_verified_cancellable(
                                    mode, 0, k.baseAddress, b.baseAddress, i.baseAddress, i.count,
                                    o.baseAddress, o.count, UInt64(bytes.count), d.baseAddress, { _ in 1 }, nil)
                            }
                            return st_e2ee_media_transform_verified(
                                mode, 0, k.baseAddress, b.baseAddress, i.baseAddress, i.count,
                                o.baseAddress, o.count, UInt64(bytes.count), d.baseAddress)
                        }
                    }
                }
            }
        }
    }
    try require(transform(0, plain, sealed, key: key, binding: binding) == 0, "seal")
    try require(transform(1, sealed, opened, key: key, binding: binding) == 0, "open")
    try require(try Data(contentsOf: opened) == bytes, "full-byte-equality")
    let attributes = try manager.attributesOfItem(atPath: plain.path)
    try require(attributes[.protectionKey] as? String ==
                FileProtectionType.completeUntilFirstUserAuthentication.rawValue, "real-file-protection")
    let rejected = root.appendingPathComponent("rejected.bin")
    digest[0] ^= 1
    try require(transform(1, sealed, rejected, key: key, binding: binding) == 2, "wrong-digest")
    try require(!manager.fileExists(atPath: rejected.path), "wrong-digest-no-publication")
    digest[0] ^= 1
    var wrongKey = key; wrongKey[0] ^= 1
    try require(transform(1, sealed, rejected, key: wrongKey, binding: binding) == 2, "wrong-key")
    try require(!manager.fileExists(atPath: rejected.path), "wrong-key-no-publication")
    binding[1] ^= 1
    try require(transform(1, sealed, rejected, key: key, binding: binding) == 2, "wrong-binding")
    try require(!manager.fileExists(atPath: rejected.path), "wrong-binding-no-publication")
    binding[1] ^= 1
    try require(transform(0, plain, rejected, key: key, binding: binding, cancel: true) == 6, "cancel")
    try require(!manager.fileExists(atPath: rejected.path), "cancel-no-publication")
    try require(transform(1, sealed, opened, key: key, binding: binding) == 4, "existing-output")
    try require(try Data(contentsOf: opened) == bytes, "existing-output-unchanged")
    return ["media-seal-open-4MiB", "wrong-digest", "wrong-key", "wrong-owner-binding",
            "cancel-before-publication", "immutable-destination", "real-file-protection"]
}

func keychainProbe(run: String) throws {
    let query: [String: Any] = [kSecClass as String: kSecClassGenericPassword,
                               kSecAttrService as String: "chrono-protocol-physical-dummy",
                               kSecAttrAccount as String: run]
    var add = query
    let dummy = Data(repeating: 19, count: 32)
    add[kSecValueData as String] = dummy
    add[kSecAttrAccessible as String] = kSecAttrAccessibleWhenUnlockedThisDeviceOnly
    try require(SecItemAdd(add as CFDictionary, nil) == errSecSuccess, "keychain-fresh-add")
    defer { SecItemDelete(query as CFDictionary) }
    var read = query; read[kSecReturnData as String] = true
    var value: CFTypeRef?
    try require(SecItemCopyMatching(read as CFDictionary, &value) == errSecSuccess, "keychain-read")
    try require(value as? Data == dummy, "keychain-equality")
    try require(SecItemDelete(query as CFDictionary) == errSecSuccess, "keychain-exact-delete")
    try require(SecItemCopyMatching(read as CFDictionary, &value) == errSecItemNotFound, "keychain-absent")
}

@main
final class ProbeApp: UIResponder, UIApplicationDelegate {
    var window: UIWindow?
    func application(_ application: UIApplication,
                     didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]? = nil) -> Bool {
        let window = UIWindow(frame: UIScreen.main.bounds)
        let controller = UIViewController()
        controller.view.backgroundColor = .systemBackground
        window.rootViewController = controller; window.makeKeyAndVisible(); self.window = window
        DispatchQueue.global(qos: .userInitiated).async {
            guard let run = Bundle.main.object(forInfoDictionaryKey: "ProbeRunID") as? String,
                  UUID(uuidString: run) != nil || run.range(of: "^[0-9a-f]{32}$", options: .regularExpression) != nil else {
                print("CHRONO_DEVICE_PROBE missing-run-id"); fflush(stdout); return
            }
            let root = FileManager.default.temporaryDirectory.appendingPathComponent("chrono-probe-" + run)
            var result: [String: Any] = ["runID": run, "physicalDevice": true, "networkUsed": false,
                                         "schemaVersion": 1]
            do {
                if ProcessInfo.processInfo.arguments.contains("--cross-a") {
                    result["checks"] = try crossDeviceProbe(role: "a"); result["passed"] = true
                } else if ProcessInfo.processInfo.arguments.contains("--cross-b") {
                    result["checks"] = try crossDeviceProbe(role: "b"); result["passed"] = true
                } else if ProcessInfo.processInfo.arguments.contains("--mls-conversation") {
                    result["checks"] = try conversationProbe()
                    result["passed"] = true
                } else {
                try moduleProbe()
                result["checks"] = ["mls-separate-state", "archive-key"] + (try mediaProbe(root: root))
                try keychainProbe(run: run)
                result["keychainRoundTripAndCleanup"] = true
                try require(!FileManager.default.fileExists(atPath: root.path), "private-directory-cleanup")
                result["passed"] = true
                }
            } catch {
                result["passed"] = false
                result["failedCheck"] = (error as? ProbeFailure)?.check ?? "unexpected-error"
            }
            let destination = FileManager.default.temporaryDirectory.appendingPathComponent("result.json")
            do {
                let data = try JSONSerialization.data(withJSONObject: result, options: [.sortedKeys])
                try data.write(to: destination, options: [.atomic, .completeFileProtectionUntilFirstUserAuthentication])
                print("CHRONO_DEVICE_PROBE " + String(data: data, encoding: .utf8)!)
                fflush(stdout)
            } catch { print("CHRONO_DEVICE_PROBE receipt-write-failed"); fflush(stdout) }
        }
        return true
    }
}
