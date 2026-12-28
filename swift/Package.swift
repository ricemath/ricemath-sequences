// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathSequences",
    products: [
        .library(name: "RiceMathSequences", targets: ["RiceMathSequences"]),
        .executable(name: "RiceMathSequencesExample", targets: ["RiceMathSequencesExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSequences", path: "Sources/CRiceMathSequences"),
        .target(name: "RiceMathSequences", dependencies: ["CRiceMathSequences"]),
        .executableTarget(name: "RiceMathSequencesExample", dependencies: ["RiceMathSequences"]),
        .testTarget(
            name: "RiceMathSequencesTests",
            dependencies: ["RiceMathSequences"],
            path: "tests/RiceMathSequencesTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
