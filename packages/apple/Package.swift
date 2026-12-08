// swift-tools-version: 6.0
// Created by Kimiharu Miyakoshi on 2026/10/29.
// Copyright © 2003-2026 Chronosystem Co., Ltd. SPDX-License-Identifier: MIT
import PackageDescription

let package = Package(
    name: "ChronoProtocol",
    platforms: [.iOS(.v17)],
    products: [.library(name: "ChronoProtocol", targets: ["ChronoProtocol"])],
    targets: [
        .binaryTarget(name: "ChronoMLS", path: "Artifacts/ChronoMLS.xcframework"),
        .binaryTarget(name: "ChronoMedia", path: "Artifacts/ChronoMedia.xcframework"),
        .target(name: "ChronoProtocol", dependencies: ["ChronoMLS", "ChronoMedia"],
                linkerSettings: [.linkedFramework("Security"), .linkedFramework("CoreFoundation"),
                                 .linkedLibrary("iconv"), .linkedLibrary("resolv")]),
        .testTarget(name: "ChronoProtocolTests", dependencies: ["ChronoProtocol"])
    ]
)
