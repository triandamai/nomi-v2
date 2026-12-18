// swift-tools-version: 6.0

import PackageDescription

let package = Package(
    name: "SoraLabsMac",
    platforms: [
        .macOS(.v14)
    ],
    products: [
        .library(
            name: "SoraLabsCore",
            targets: ["SoraLabsCore"]
        ),
        .executable(
            name: "SoraLabsMac",
            targets: ["SoraLabsMac"]
        )
    ],
    targets: [
        .target(
            name: "SoraLabsCore",
            path: "Sources/SoraLabsCore"
        ),
        .executableTarget(
            name: "SoraLabsMac",
            dependencies: ["SoraLabsCore"],
            path: "Sources/SoraLabsMac"
        ),
        .testTarget(
            name: "SoraLabsMacTests",
            dependencies: ["SoraLabsCore"],
            path: "Tests/SoraLabsMacTests"
        )
    ]
)
