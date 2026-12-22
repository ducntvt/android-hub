import Foundation

// Private AVD namespace. Never point avdmanager at Android Hub's existing registry.
final class Fleet {
    static let shared = Fleet()
    let root: URL
    private let lock = NSLock()
    private var running: [String: Process] = [:]
    private var closing = false

    init() {
        if let path = ProcessInfo.processInfo.environment["HUB_RATTLE_ROOT"] {
            root = URL(fileURLWithPath: path)
        } else {
            root = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
                .appendingPathComponent("Android Hub Rattle")
        }
    }

    var avds: URL { root.appendingPathComponent("avd") }
    var env: [String: String] {
        var values = ["ANDROID_HOME": Android.sdk, "ANDROID_AVD_HOME": avds.path,
                      "ANDROID_USER_HOME": root.appendingPathComponent("android").path]
        let java = "/Applications/Android Studio.app/Contents/jbr/Contents/Home"
        if FileManager.default.isExecutableFile(atPath: java + "/bin/java") {
            values["JAVA_HOME"] = java
        }
        return values
    }

    func images() -> [String] {
        let base = URL(fileURLWithPath: Android.sdk).appendingPathComponent("system-images")
        return (31...37).reversed().flatMap { api in
            ["google_apis_playstore", "google_apis", "default"].compactMap { flavor in
                let relative = "android-\(api)/\(flavor)/arm64-v8a"
                guard FileManager.default.fileExists(atPath: base.appendingPathComponent(relative + "/system.img").path)
                    else { return nil }
                return "system-images;" + relative.replacingOccurrences(of: "/", with: ";")
            }
        }
    }

    func names() -> [String] {
        let files = (try? FileManager.default.contentsOfDirectory(atPath: avds.path)) ?? []
        return files.filter { $0.hasSuffix(".ini") }.map { String($0.dropLast(4)) }.sorted()
    }

    func create(name: String, package: String, tablet: Bool) throws {
        guard name.range(of: "^[A-Za-z][A-Za-z0-9_-]{0,39}$", options: .regularExpression) != nil,
              !names().contains(name), images().contains(package) else {
            throw HubError("Use a unique name starting with a letter and an installed ARM64 image.")
        }
        try FileManager.default.createDirectory(at: avds, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: root.appendingPathComponent("android"), withIntermediateDirectories: true)
        _ = try Android.run(Android.sdk + "/cmdline-tools/latest/bin/avdmanager",
            ["create", "avd", "-n", name, "-k", package, "-d", tablet ? "pixel_tablet" : "pixel_5"],
            timeout: 90, environment: env)
    }

    func start(_ name: String) throws -> String {
        let existing = try Android.devices()
        lock.lock()
        defer { lock.unlock() }
        guard !closing, names().contains(name) else { throw HubError("Unknown virtual device") }
        running = running.filter { $0.value.isRunning }
        guard !running.values.contains(where: { $0.arguments?.first == "@" + name }) else {
            throw HubError("Already running")
        }
        guard let port = (5580...5680).first(where: { p in
            let serial = "emulator-\(p)"
            return hub_valid_port(UInt16(p)) && running[serial] == nil && !existing.contains { $0.id == serial }
        }) else { throw HubError("All Hub ports are in use") }
        let process = Process()
        process.executableURL = URL(fileURLWithPath: Android.sdk + "/emulator/emulator")
        process.arguments = ["@" + name, "-port", String(port), "-no-window", "-no-audio",
                             "-no-snapshot", "-gpu", "host", "-no-boot-anim",
                             "-grpc-use-token", "-grpc", String(port + 3000), "-vsync-rate", "60"]
        process.environment = ProcessInfo.processInfo.environment.merging(env) { _, new in new }
        process.standardInput = FileHandle.nullDevice
        process.standardOutput = FileHandle.nullDevice
        process.standardError = FileHandle.nullDevice
        try process.run()
        let id = "emulator-\(port)"
        running[id] = process
        return id
    }

    func owns(_ serial: String) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return running[serial]?.isRunning == true
    }

    func stop(_ serial: String) {
        lock.lock()
        defer { lock.unlock() }
        if let process = running[serial], process.isRunning { process.terminate() }
    }

    func shutdown() {
        lock.lock()
        closing = true
        let children = Array(running.values)
        lock.unlock()
        for child in children where child.isRunning { child.terminate() }
        for child in children where child.isRunning { child.waitUntilExit() }
    }
}

extension Fleet {
    func stream(_ id: String, transport: String) -> FrameStream? {
        func unavailable(_ reason: String) -> FrameStream? {
            if CommandLine.arguments.contains("--test-pair") || CommandLine.arguments.first?.hasSuffix("/probe") == true {
                print("Stream unavailable", id, reason)
            }
            return nil
        }
        guard let child = lock.withLock({ running[id] }), child.isRunning,
              let name = child.arguments?.first?.dropFirst(),
              let port = UInt16(id.dropFirst("emulator-".count)) else { return unavailable("process") }
        let file = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Caches/TemporaryItems/avd/running/pid_\(child.processIdentifier).ini")
        guard let contents = try? String(contentsOf: file, encoding: .utf8) else { return unavailable("discovery") }
        var fields = [String: String]()
        for line in contents.split(whereSeparator: { $0.isNewline }) {
            let pair = line.split(separator: "=", maxSplits: 1)
            if pair.count == 2 { fields[String(pair[0])] = String(pair[1]) }
        }
        guard fields["avd.name"] == String(name) else { return unavailable("name") }
        guard fields["avd.dir"] == avds.appendingPathComponent("\(name).avd").path else { return unavailable("directory") }
        guard fields["port.serial"] == String(port), fields["grpc.port"] == String(port + 3000),
              let token = fields["grpc.token"] else { return unavailable("port or token") }
        guard let size = try? Android.shell(transport, ["wm", "size"]).split(whereSeparator: { $0.isWhitespace }).last,
              child.isRunning else { return unavailable("identity or size") }
        let dimensions = size.split(separator: "x").compactMap { UInt32($0) }
        guard dimensions.count == 2, let short = dimensions.min(), let long = dimensions.max(),
              short > 0, long <= 32768 else { return unavailable("dimensions") }
        return FrameStream(child, port + 3000, token, short, long)
    }
}
