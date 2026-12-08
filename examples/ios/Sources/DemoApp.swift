//
//  DemoApp.swift
//  chrono-protocol
//
//  Created by Kimiharu Miyakoshi on 2026/10/29.
//  Copyright © 2003-2026 Chronosystem Co., Ltd.
//  SPDX-License-Identifier: MIT
//

import SwiftUI
import os

// Step lines are fixed text with counts only; they never carry keys or state.
private let log = Logger(subsystem: "jp.co.chrono.examples", category: "SecurityFeatures")

@main struct DemoApp: App {
    var body: some Scene { WindowGroup { DemoView() } }
}
struct DemoView: View {
    @State private var running = false
    @State private var status = "Local Alice ↔ Bob. Public dummy data only."
    @State private var steps: [String] = []
    var body: some View {
        // Scrollable so all five feature lines stay reachable on small screens.
        ScrollView { VStack(spacing: 24) {
            Text("chrono-protocol").font(.title)
            Text(status).accessibilityIdentifier("demo-status")
            Button("Run encrypted conversation") {
                guard !running else { return }; running = true
                status = "Establishing a fresh local session…"; steps = []
                Task {
                    defer { running = false }
                    do { status = try await runDummyConversation() }
                    catch { status = "Demo failed. No private details logged." }
                }
            }.disabled(running)
            Button("Run security features") {
                guard !running else { return }; running = true
                status = "Checking security features on fresh identities…"; steps = []
                Task {
                    defer { running = false }
                    do {
                        let result = try await runSecurityFeatures()
                        for line in result.steps { log.info("\(line, privacy: .public)") }
                        log.info("\(result.summary, privacy: .public)")
                        steps = result.steps; status = result.summary
                    } catch {
                        status = "Security features failed. No private details logged."
                        log.error("Security features failed. No private details logged.")
                    }
                }
            }.disabled(running)
            ForEach(Array(steps.enumerated()), id: \.offset) { _, line in
                Text(line).font(.footnote).frame(maxWidth: .infinity, alignment: .leading)
            }.accessibilityIdentifier("feature-steps")
            Text("Memory only · no server · not a production chat app").font(.footnote)
        }.padding() }
    }
}
