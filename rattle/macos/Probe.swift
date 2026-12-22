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
            return
        }
        throw HubError("Timed out waiting for Android")
    }
}
