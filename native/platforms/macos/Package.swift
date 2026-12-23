// swift-tools-version: 5.9
import Foundation
import PackageDescription

let core = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
    .appendingPathComponent("../../core/target/release/libopencalendar_core.a")
    .standardizedFileURL.path

let package = Package(
    name: "OpenCalendar",
    platforms: [.macOS(.v13)],
    targets: [
        .systemLibrary(name: "CCalendar"),
        .executableTarget(name: "OpenCalendar", dependencies: ["CCalendar"],
                          linkerSettings: [.unsafeFlags([core])])
    ]
)
