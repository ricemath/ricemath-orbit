// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathOrbit",
    products: [
        .library(name: "RiceMathOrbit", targets: ["RiceMathOrbit"]),
        .executable(name: "RiceMathOrbitExample", targets: ["RiceMathOrbitExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathOrbit", path: "Sources/CRiceMathOrbit"),
        .target(name: "RiceMathOrbit", dependencies: ["CRiceMathOrbit"]),
        .executableTarget(name: "RiceMathOrbitExample", dependencies: ["RiceMathOrbit"]),
        .testTarget(
            name: "RiceMathOrbitTests",
            dependencies: ["RiceMathOrbit"],
            path: "tests/RiceMathOrbitTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
