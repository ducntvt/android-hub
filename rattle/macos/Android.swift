import Foundation
import ImageIO

struct HubError: LocalizedError {
    let message: String
    init(_ message: String) { self.message = message }
    var errorDescription: String? { message }
}

struct Device: Identifiable, Equatable {
    let id: String
    let online: Bool
}

struct Screen {
    let image: CGImage
    let width: UInt32
    let height: UInt32

    init(_ data: Data) throws {
        guard data.count <= 40 * 1024 * 1024,
              let source = CGImageSourceCreateWithData(data as CFData, nil),
              let info = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
              let w = info[kCGImagePropertyPixelWidth] as? UInt32,
              let h = info[kCGImagePropertyPixelHeight] as? UInt32,
              hub_device_state(true, true, w, h) == 2,
              hub_frame_pixels(w, h) <= 8_388_608,
              let decoded = CGImageSourceCreateImageAtIndex(source, 0, nil),
              decoded.width == Int(w), decoded.height == Int(h),
              decoded.bitsPerPixel == 32,
              hub_frame_fits(w, h, 8_388_608, UInt64(decoded.bytesPerRow * decoded.height))
        else { throw HubError("Invalid Android frame") }
        image = decoded
        width = w
        height = h
    }

    var description: String {
        let a = min(width, height), b = max(width, height)
        let type = hub_is_tablet(a, b) ? "Tablet" : "Phone"
        return "\(type) · \(width) × \(height) · preset \(hub_display_density(a, b)) dpi"
    }
}

struct Android {
    static let sdk = ProcessInfo.processInfo.environment["ANDROID_HOME"]
        ?? FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Android/sdk").path
    static var adb: String { sdk + "/platform-tools/adb" }

    // Drain stdout while the child runs. No shell expansion of device IDs or paths.
    static func run(_ tool: String, _ args: [String], timeout: Double = 12,
                    environment: [String: String] = [:]) throws -> Data {
        let process = Process()
        let output = Pipe()
        process.executableURL = URL(fileURLWithPath: tool)
        process.arguments = args
        process.environment = ProcessInfo.processInfo.environment.merging(environment) { _, value in value }
        process.standardOutput = output
        process.standardError = FileHandle.nullDevice
        process.standardInput = FileHandle.nullDevice
        try process.run()
        let watchdog = DispatchWorkItem {
            if process.isRunning { process.terminate() }
        }
        DispatchQueue.global().asyncAfter(deadline: .now() + timeout, execute: watchdog)
        defer { watchdog.cancel() }
        var data = Data()
        while let chunk = try output.fileHandleForReading.read(upToCount: 65536), !chunk.isEmpty {
            if data.count + chunk.count > 40 * 1024 * 1024 {
                process.terminate()
                throw HubError("Android response exceeded 40 MiB")
            }
            data.append(chunk)
        }
        process.waitUntilExit()
        guard process.terminationStatus == 0 else {
            throw HubError("\(URL(fileURLWithPath: tool).lastPathComponent) failed. Check the device and SDK.")
        }
        return data
    }

    static func devices() throws -> [Device] {
        let data = try run(adb, ["devices"])
        let list = data.withUnsafeBytes { (raw: UnsafeRawBufferPointer) in
            hub_devices_parse(raw.bindMemory(to: CChar.self).baseAddress, raw.count)
        }
        guard let list else { throw HubError("Invalid device list") }
        defer { hub_devices_free(list) }
        return (0..<hub_devices_count(list)).map {
            Device(id: String(cString: hub_devices_serial(list, $0)), online: hub_devices_online(list, $0))
        }
    }

    static func shell(_ serial: String, _ args: [String]) throws -> String {
        String(decoding: try run(adb, ["-s", serial, "shell"] + args), as: UTF8.self)
            .trimmingCharacters(in: .whitespacesAndNewlines)
    }

    static func capture(_ id: String) throws -> Screen {
        try Screen(run(adb, ["-s", id, "exec-out", "screencap", "-p"]))
    }
}
