// Older Northstar clients accept five files, each up to 512 MiB. Their
// signed update contains this small universal launcher and the hashes of
// the full offline package and its app. Stage it during --check-installation
// so an interrupted download never replaces the working client.
import CryptoKit
import Darwin
import Foundation

enum UpdateError: Error {
    case invalidPackage, missingApp, commandFailed(String), launchFailed(Int32)
}

let fm = FileManager.default

func digest(_ file: URL) throws -> String {
    guard try file.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey]).isRegularFile == true,
          try file.resourceValues(forKeys: [.isSymbolicLinkKey]).isSymbolicLink != true
    else { throw UpdateError.invalidPackage }
    let input = try FileHandle(forReadingFrom: file)
    defer { try? input.close() }
    var hash = SHA256()
    while let chunk = try input.read(upToCount: 1024 * 1024), !chunk.isEmpty {
        hash.update(data: chunk)
    }
    return hash.finalize().map { String(format: "%02x", $0) }.joined()
}

func run(_ tool: String, _ arguments: [String]) throws {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: tool)
    process.arguments = arguments
    process.standardOutput = FileHandle.standardError
    try process.run()
    process.waitUntilExit()
    guard process.terminationStatus == 0 else { throw UpdateError.commandFailed(tool) }
}

func verify(_ app: URL) throws {
    for (path, expected) in appHashes {
        guard try digest(app.appendingPathComponent(path)) == expected else {
            throw UpdateError.invalidPackage
        }
    }
    try run("/usr/bin/codesign", ["--verify", "--strict", app.path])
}

func prepare() throws -> URL {
    guard let home = ProcessInfo.processInfo.environment["HOME"], home.hasPrefix("/") else {
        throw UpdateError.missingApp
    }
    let root = URL(fileURLWithPath: home)
        .appendingPathComponent("Library/Application Support/Geothite/mac-releases")
        .appendingPathComponent(packageHash)
    let app = root.appendingPathComponent("Northstar.app")
    if fm.fileExists(atPath: app.path) {
        try verify(app)
        return app
    }
    try fm.createDirectory(at: root, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
    let work = root.appendingPathComponent(UUID().uuidString)
    try fm.createDirectory(at: work, withIntermediateDirectories: false)
    defer { try? fm.removeItem(at: work) }
    let package = work.appendingPathComponent("Northstar-macOS.pkg")
    if let local = ProcessInfo.processInfo.environment["NORTHSTAR_OFFLINE_INSTALLER"] {
        try fm.copyItem(at: URL(fileURLWithPath: local), to: package)
    } else {
        try run("/usr/bin/curl", ["-q", "--fail", "--silent", "--show-error",
            "--max-time", "1800", "--max-filesize", String(packageSize),
            "--output", package.path,
            "https://geothite.ryanculligan.com/downloads/Northstar-macOS.pkg?v=" + releaseNumber])
    }
    guard try digest(package) == packageHash else { throw UpdateError.invalidPackage }
    let expanded = work.appendingPathComponent("expanded")
    try run("/usr/sbin/pkgutil", ["--expand-full", package.path, expanded.path])
    guard let entries = fm.enumerator(at: expanded, includingPropertiesForKeys: nil) else {
        throw UpdateError.missingApp
    }
    for case let candidate as URL in entries where candidate.lastPathComponent == "Northstar.app" {
        try verify(candidate)
        do {
            try fm.moveItem(at: candidate, to: app)
        } catch {
            // Another launch may have finished the same verified package first.
            try verify(app)
        }
        return app
    }
    throw UpdateError.missingApp
}

do {
    let executable = try prepare().appendingPathComponent("Contents/MacOS/Northstar").path
    let arguments = ([executable] + Array(CommandLine.arguments.dropFirst())).map { strdup($0) } + [nil]
    execv(executable, arguments)
    throw UpdateError.launchFailed(errno)
} catch {
    fputs("Northstar Mac update failed: \(error)\n", stderr)
    exit(1)
}
