// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathEdl",
    products: [
        .library(name: "RiceMathEdl", targets: ["RiceMathEdl"]),
        .executable(name: "RiceMathEdlExample", targets: ["RiceMathEdlExample"])
    ],
    targets: [
        .systemLibrary(name: "CRiceMathEdl"),
        .target(name: "RiceMathEdl", dependencies: ["CRiceMathEdl"]),
        .executableTarget(name: "RiceMathEdlExample", dependencies: ["RiceMathEdl"]),
        .testTarget(name: "RiceMathEdlTests", dependencies: ["RiceMathEdl"],
                    path: "tests/RiceMathEdlTests")
    ],
    swiftLanguageModes: [.v6]
)
