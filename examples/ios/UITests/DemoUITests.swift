//
//  DemoUITests.swift
//  chrono-protocol
//
//  Created by Kimiharu Miyakoshi on 2026/10/29.
//  Copyright © 2003-2026 Chronosystem Co., Ltd.
//  SPDX-License-Identifier: MIT
//

import XCTest
final class DemoUITests: XCTestCase {
    @MainActor func testEncryptedConversationAndRetry() {
        let app = XCUIApplication(); app.launch()
        let run = app.buttons["Run encrypted conversation"]
        XCTAssertTrue(run.waitForExistence(timeout: 15))
        for _ in 0..<2 {
            run.tap()
            let success = app.staticTexts.matching(NSPredicate(format: "label CONTAINS %@", "reply verified")).firstMatch
            XCTAssertTrue(success.waitForExistence(timeout: 20))
            XCTAssertTrue(run.isEnabled)
        }
        let image = XCTAttachment(screenshot: app.screenshot()); image.lifetime = .keepAlways; add(image)
    }
    @MainActor func testSecurityFeaturesAndRetry() {
        let app = XCUIApplication(); app.launch()
        let features = app.buttons["Run security features"]
        XCTAssertTrue(features.waitForExistence(timeout: 15))
        for _ in 0..<2 {
            features.tap()
            let status = app.staticTexts["demo-status"]
            let done = NSPredicate(format: "label BEGINSWITH %@", "Security features verified")
            expectation(for: done, evaluatedWith: status); waitForExpectations(timeout: 60)
            XCTAssertTrue(features.isEnabled)
            XCTAssertTrue(app.buttons["Run encrypted conversation"].isEnabled)
            for prefix in ["1/6 ", "2/6 ", "3/6 ", "4/6 ", "5/6 ", "6/6 "] {
                let line = app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH %@", prefix)).firstMatch
                XCTAssertTrue(line.exists, prefix)
                // No step line may carry a digit run (safety number) or a byte array (key/state/ciphertext).
                XCTAssertNil(line.label.range(of: "[0-9]{6,}|\\[[0-9]", options: .regularExpression), prefix)
            }
        }
        let image = XCTAttachment(screenshot: app.screenshot()); image.lifetime = .keepAlways; add(image)
    }
}
