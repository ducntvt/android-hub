import Foundation

// Run only on an AVD launched by this process in a fresh test directory.
@main struct Probe {
    static func main() {
        do { try verify() }
        catch {
            FileHandle.standardError.write(Data((error.localizedDescription + "\n").utf8))
            exit(1)
        }
    }

    static func verify() throws {
        let fleet = Fleet.shared
        guard ProcessInfo.processInfo.environment["HUB_RATTLE_ROOT"] != nil,
              let image = fleet.images().first else { throw HubError("Set an isolated root and install an ARM64 image") }
        let name = "Probe" + String(UUID().uuidString.prefix(8))
        try fleet.create(name: name, package: image, tablet: false)
        let id = try fleet.start(name)
        defer { fleet.shutdown() }
        for _ in 0..<100 {
            Thread.sleep(forTimeInterval: 2)
            guard fleet.owns(id) else { throw HubError("Emulator exited during startup") }
            guard let devices = try? Android.devices(), let transport = devices.first(where: { $0.id == id && $0.online })?.transport,
                  (try? Android.shell(transport, ["getprop", "sys.boot_completed"])) == "1",
                  let frame = try? Android.capture(transport) else { continue }
            let identity = try Android.run(Android.adb, ["-s", id, "emu", "avd", "name"])
            guard String(decoding: identity, as: UTF8.self).split(whereSeparator: { $0.isNewline }).first == Substring(name)
                else { throw HubError("Unexpected AVD") }
            _ = try Android.shell(transport, ["input", "keyevent", "KEYCODE_HOME"])
            _ = try Android.shell(transport, ["input", "tap", "1", "1"])
            let next = try Android.capture(transport)
            print("Android AVD booted, captured two frames and sent Home + tap:", frame.description, next.width)
            // WindowManager can still be starting when the first PNG becomes available.
            var stream: FrameStream?
            for _ in 0..<10 {
                stream = fleet.stream(id, transport: transport)
                if stream != nil { break }
                Thread.sleep(forTimeInterval: 1)
            }
            guard let live = stream else { throw HubError("Missing stream") }
            defer { live.stop() }
            _ = try Android.shell(transport, ["am", "start", "-a", "android.settings.SETTINGS"])
            let started = Date()
            var count = 0
            for i in 0..<260 {
                if i < 240 && i % 40 == 0 {
                    let ys = i % 80 == 0 ? ["1650", "500"] : ["500", "1650"]
                    DispatchQueue.global().async {
                        _ = try? Android.shell(transport, ["input", "swipe", "500", ys[0], "500", ys[1], "350"])
                    }
                }
                Thread.sleep(forTimeInterval: 0.016)
                if let screen = live.take() {
                    guard screen.width == frame.width, screen.height == frame.height else { throw HubError("Wrong touch scale") }
                    count += 1
                }
            }
            print("Live frames consumed:", count, "seconds:", Date().timeIntervalSince(started))
            guard count > 5 else { throw HubError("Stream stalled") }
            return
        }
        throw HubError("Timed out waiting for Android")
    }
}
