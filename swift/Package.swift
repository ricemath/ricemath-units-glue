// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathUnitsGlue",
    products: [
        .library(name: "RiceMathUnitsGlue", targets: ["RiceMathUnitsGlue"]),
        .executable(name: "RiceMathUnitsGlueExample", targets: ["RiceMathUnitsGlueExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathUnitsGlue", path: "Sources/CRiceMathUnitsGlue"),
        .target(name: "RiceMathUnitsGlue", dependencies: ["CRiceMathUnitsGlue"]),
        .executableTarget(name: "RiceMathUnitsGlueExample", dependencies: ["RiceMathUnitsGlue"]),
        .testTarget(
            name: "RiceMathUnitsGlueTests",
            dependencies: ["RiceMathUnitsGlue"],
            path: "tests/RiceMathUnitsGlueTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
