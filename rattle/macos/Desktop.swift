import SwiftUI
import AppKit

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        if CommandLine.arguments.contains("--test-pair") { setbuf(stdout, nil) }
        NSApp.setActivationPolicy(.regular)
        if let icon = Bundle.main.url(forResource: "android-hub", withExtension: "png") {
            NSApp.applicationIconImage = NSImage(contentsOf: icon)
        }
        NSApp.activate(ignoringOtherApps: true)
        if CommandLine.arguments.contains("--smoke-test") {
            DispatchQueue.main.asyncAfter(deadline: .now() + 2) {
                let visible = NSApp.windows.contains { $0.isVisible && $0.contentView != nil }
                print("Native window visible: \(visible)")
                if !visible { exit(1) }
                NSApp.terminate(nil)
            }
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
    func applicationWillTerminate(_ notification: Notification) { Fleet.shared.shutdown() }
}

@main struct HubApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) var delegate
    var body: some Scene {
        Window("Android Hub Rattle", id: "hub") {
            Workspace().frame(minWidth: 790, minHeight: 560)
        }.defaultSize(width: 1060, height: 740)
    }
}

@MainActor final class Hub: ObservableObject {
    @Published var devices = [Device]()
    @Published var names = Fleet.shared.names()
    @Published var selected = [String]()
    @Published var message = ""
    @Published var busy = false
    @Published var error = ""
    private var displayed = Set<String>()
    private var testIDs = Set<String>()

    func testPair() async {
        guard CommandLine.arguments.contains("--test-pair") else { return }
        guard ProcessInfo.processInfo.environment["HUB_RATTLE_ROOT"] != nil else { exit(2) }
        Task {
            try? await Task.sleep(for: .seconds(240))
            Fleet.shared.shutdown()
            exit(1)
        }
        do {
            let ids = try await Task.detached {
                let fleet = Fleet.shared
                guard let package = fleet.images().first else { throw HubError("No test image") }
                var ids = [String]()
                for tablet in [false, true] {
                    let name = "Pair" + UUID().uuidString.prefix(8)
                    try fleet.create(name: String(name), package: package, tablet: tablet)
                    ids.append(try fleet.start(String(name)))
                }
                return ids
            }.value
            testIDs = Set(ids)
            split = true
            while !testIDs.isSubset(of: Set(devices.filter(\.online).map(\.id))) {
                try await Task.sleep(for: .seconds(1))
            }
            print("Selecting test displays", ids)
            selected = ids
        } catch {
            print("Failed to start test pair: \(error.localizedDescription)")
            Fleet.shared.shutdown()
            exit(1)
        }
    }

    func displayedFrame(_ id: String, _ screen: Screen) {
        guard testIDs.contains(id), Fleet.shared.owns(id), displayed.insert(id).inserted else { return }
        print("Rendered \(id) \(screen.description)")
        if displayed == testIDs {
            DispatchQueue.main.asyncAfter(deadline: .now() + 2) {
                guard NSApp.windows.contains(where: { $0.isVisible }) else {
                    Fleet.shared.shutdown()
                    exit(1)
                }
                print("Visible split view with both Android guests")
                NSApp.terminate(nil)
            }
        }
    }
    @Published var split = false {
        didSet { if !split { selected = Array(selected.prefix(1)) } }
    }

    func select(_ id: String) {
        if !split { selected = [id] }
        else if selected.contains(id) { selected.removeAll { $0 == id } }
        else { selected = Array((selected + [id]).suffix(2)) }
    }

    func poll() async {
        while !Task.isCancelled {
            do {
                let result = try await Task.detached { try Android.devices() }.value
                devices = result
                // A freshly launched emulator briefly drops off ADB while Android reboots adbd.
                selected.removeAll { id in
                    !Fleet.shared.owns(id) && !result.contains { $0.id == id && $0.online }
                }
                error = ""
            } catch {
                self.error = error.localizedDescription
                devices = []
                selected.removeAll { !Fleet.shared.owns($0) }
            }
            try? await Task.sleep(for: .seconds(2))
        }
    }

    func perform(_ task: @escaping () throws -> String) {
        guard !busy else { return }
        busy = true
        message = ""
        Task {
            defer { busy = false; names = Fleet.shared.names() }
            do { message = try await Task.detached { try task() }.value }
            catch { message = error.localizedDescription }
        }
    }

    func install(_ id: String, transport: String) {
        let panel = NSOpenPanel()
        panel.title = "Install APK on \(id)"
        panel.prompt = "Install"
        panel.canChooseDirectories = false
        guard panel.runModal() == .OK, let url = panel.url, url.pathExtension.lowercased() == "apk" else { return }
        perform {
            let data = try Android.run(Android.adb, ["-t", transport, "install", url.path], timeout: 120)
            let reply = String(decoding: data, as: UTF8.self)
            guard reply.split(whereSeparator: { $0.isNewline }).last == "Success" else {
                throw HubError("Installation failed on \(id)")
            }
            return "Installed \(url.lastPathComponent) on \(id)"
        }
    }
}

struct Workspace: View {
    @StateObject private var hub = Hub()
    @State private var creating = false
    @State private var name = ""
    @State private var tablet = false
    @State private var image = Fleet.shared.images().first ?? ""
    @AppStorage("rattle.appearance") private var appearance = 0

    var body: some View {
        NavigationSplitView {
            List {
                Section("Connected devices") {
                    if hub.devices.isEmpty { Text("No devices").foregroundStyle(.secondary) }
                    ForEach(hub.devices) { device in
                        Button { hub.select(device.id) } label: {
                            HStack {
                                Image(systemName: "iphone")
                                VStack(alignment: .leading) {
                                    Text(device.id).lineLimit(1)
                                    Text(device.online ? "Connected" : "Offline or unauthorized")
                                        .font(.caption).foregroundStyle(.secondary)
                                }
                                Spacer()
                                if hub.selected.contains(device.id) {
                                    Image(systemName: "checkmark.circle.fill").foregroundStyle(Color.accentColor)
                                }
                            }.contentShape(Rectangle()).padding(.vertical, 4)
                        }.buttonStyle(.plain).disabled(!device.online)
                    }
                }
                Section("Virtual devices") {
                    ForEach(hub.names, id: \.self) { avd in
                        HStack {
                            Text(avd)
                            Spacer()
                            Button {
                                hub.perform { "Starting " + (try Fleet.shared.start(avd)) }
                            } label: { Image(systemName: "play.fill") }
                            .help("Start \(avd)").disabled(hub.busy)
                        }
                    }
                    Button { creating = true } label: { Label("New device", systemImage: "plus.circle") }
                }
            }
            .navigationSplitViewColumnWidth(min: 206, ideal: 238)
            .safeAreaInset(edge: .bottom) {
                Picker("Theme", selection: $appearance) {
                    Text("Auto").tag(0)
                    Text("Light").tag(1)
                    Text("Dark").tag(2)
                }.labelsHidden().pickerStyle(.segmented).padding()
            }
        } detail: {
            VStack(spacing: 0) {
                if hub.selected.isEmpty {
                    ContentUnavailableView {
                        Label("Android Hub", systemImage: "rectangle.connected.to.line.below")
                    } description: {
                        Text(hub.error.isEmpty ? "Choose a connected device or start a virtual device." : hub.error)
                    } actions: {
                        Button("Create virtual device") { creating = true }.buttonStyle(.borderedProminent)
                    }
                } else {
                    HStack(spacing: 12) {
                        ForEach(hub.selected, id: \.self) { id in
                            if let transport = hub.devices.first(where: { $0.id == id && $0.online })?.transport {
                                Monitor(id: id, transport: transport, hub: hub).id(transport)
                            } else {
                                ProgressView("Waiting for " + id).frame(maxWidth: .infinity, maxHeight: .infinity)
                            }
                        }
                    }.padding()
                }
                Divider()
                HStack {
                    if hub.busy { ProgressView().controlSize(.small) }
                    Text(hub.message.isEmpty ? "\(hub.devices.count) devices • ADB" : hub.message)
                        .lineLimit(2).textSelection(.enabled)
                    Spacer()
                    Text("Rattle • ARM64").foregroundStyle(.secondary)
                }.font(.caption).padding(10)
            }
            .toolbar {
                Toggle(isOn: $hub.split) { Label("Split view", systemImage: "rectangle.split.2x1") }
                Button { creating = true } label: { Label("New device", systemImage: "plus") }
            }
        }
        .preferredColorScheme(appearance == 0 ? nil : (appearance == 1 ? .light : .dark))
        .task { await hub.poll() }
        .task { await hub.testPair() }
        .sheet(isPresented: $creating) {
            VStack(alignment: .leading, spacing: 18) {
                Text("New virtual device").font(.title2.bold())
                TextField("Device name", text: $name)
                Picker("Profile", selection: $tablet) {
                    Text("Pixel 5").tag(false)
                    Text("Pixel Tablet").tag(true)
                }.pickerStyle(.segmented)
                let images = Fleet.shared.images()
                if images.isEmpty {
                    Text("Install an ARM64 system image in Android Studio.").foregroundStyle(.secondary)
                } else {
                    Picker("Image", selection: $image) {
                        ForEach(images, id: \.self) { value in Text(value).tag(value) }
                    }
                }
                HStack {
                    Spacer()
                    Button("Cancel") { creating = false }.keyboardShortcut(.cancelAction)
                    Button("Create") {
                        let (label, package, large) = (name, image, tablet)
                        hub.perform {
                            try Fleet.shared.create(name: label, package: package, tablet: large)
                            return "Created \(label)"
                        }
                        creating = false
                        name = ""
                    }.keyboardShortcut(.defaultAction).disabled(name.isEmpty || image.isEmpty || hub.busy)
                }
            }.frame(width: 450).padding(24)
        }
    }
}

struct Monitor: View {
    let id: String
    let transport: String
    @ObservedObject var hub: Hub
    @State private var frame: Screen?
    @State private var status = "Connecting…"
    @State private var paused = false
    @State private var log = ""
    @State private var showLog = false

    var body: some View {
        VStack(spacing: 10) {
            HStack {
                Circle().fill(frame == nil ? Color.orange : .green).frame(width: 8, height: 8)
                Text(id).bold().lineLimit(1)
                Spacer()
                Button { paused.toggle() } label: {
                    Image(systemName: paused ? "play.fill" : "pause.fill")
                }.help(paused ? "Resume" : "Pause")
                Menu {
                    Button("Install APK…") { hub.install(id, transport: transport) }
                    Button("Device log") { loadLog() }
                    if Fleet.shared.owns(id) {
                        Divider()
                        Button("Stop virtual device") { Fleet.shared.stop(id) }
                    }
                    Button("Close display") { hub.selected.removeAll { $0 == id } }
                } label: { Image(systemName: "ellipsis.circle") }.menuStyle(.borderlessButton).fixedSize()
            }
            GeometryReader { proxy in
                ZStack {
                    RoundedRectangle(cornerRadius: 16).fill(Color.black.opacity(0.92))
                    if let screen = frame {
                        let scale = min(proxy.size.width / CGFloat(screen.width), proxy.size.height / CGFloat(screen.height))
                        let size = CGSize(width: CGFloat(screen.width) * scale, height: CGFloat(screen.height) * scale)
                        Image(decorative: screen.image, scale: 1).resizable()
                            .onAppear { hub.displayedFrame(id, screen) }
                            .frame(width: size.width, height: size.height)
                            .contentShape(Rectangle())
                            .gesture(DragGesture(minimumDistance: 0).onEnded { drag in
                                guard !paused else { return }
                                func point(_ v: CGPoint) -> [String] {
                                    [String(Int(max(0, min(CGFloat(screen.width - 1), v.x / scale)))),
                                     String(Int(max(0, min(CGFloat(screen.height - 1), v.y / scale))))]
                                }
                                let start = point(drag.startLocation), end = point(drag.location)
                                let distance = hypot(drag.translation.width, drag.translation.height)
                                send(distance < 5 ? ["tap"] + start : ["swipe"] + start + end + ["250"])
                            })
                    } else {
                        Text(status).foregroundStyle(.white).padding()
                    }
                }.clipShape(RoundedRectangle(cornerRadius: 16))
            }
            Text(paused ? "Paused" : (frame?.description ?? status))
                .foregroundStyle(.secondary).font(.caption).lineLimit(1)
            HStack(spacing: 24) {
                key("Back", "chevron.left", "BACK")
                key("Home", "circle", "HOME")
                key("Overview", "square", "APP_SWITCH")
                key("Power", "power", "POWER")
            }.controlSize(.large)
        }
        .task(id: id) { await watch() }
        .sheet(isPresented: $showLog) {
            VStack {
                ScrollView { Text(log).font(.system(.caption, design: .monospaced)).textSelection(.enabled) }
                Button("Done") { showLog = false }.keyboardShortcut(.defaultAction)
            }.padding().frame(width: 700, height: 480)
        }
    }

    private func key(_ title: String, _ icon: String, _ code: String) -> some View {
        Button { send(["keyevent", "KEYCODE_" + code]) } label: {
            Label(title, systemImage: icon).labelStyle(.iconOnly)
        }.help(title).disabled(frame == nil || paused)
    }

    private func send(_ args: [String]) {
        let session = transport
        Task {
            do {
                _ = try await Task.detached { try Android.shell(session, ["input"] + args) }.value
            } catch { hub.message = error.localizedDescription }
        }
    }

    private func loadLog() {
        let session = transport
        Task {
            do {
                let data = try await Task.detached {
                    try Android.run(Android.adb, ["-t", session, "logcat", "-d", "-t", "200"])
                }.value
                log = String(decoding: data.suffix(65536), as: UTF8.self)
                showLog = true
            } catch { hub.message = error.localizedDescription }
        }
    }

    private func watch() async {
        let session = transport
        let testing = CommandLine.arguments.contains("--test-pair")
        if testing { print("Watching", id) }
        var ready = false
        var live: FrameStream?
        var retry = ContinuousClock.now
        let serial = id
        defer { live?.stop() }
        while !Task.isCancelled {
            if paused || NSApp.isHidden || !NSApp.windows.contains(where: { $0.isVisible && !$0.isMiniaturized }) {
                live?.stop()
                live = nil
                try? await Task.sleep(for: .milliseconds(400))
                continue
            }
            do {
                if !ready {
                    ready = try await Task.detached {
                        try Android.shell(session, ["getprop", "sys.boot_completed"]) == "1"
                    }.value
                }
                guard ready else {
                    status = "Starting Android…"
                    try await Task.sleep(for: .seconds(1))
                    continue
                }
                if live == nil && ContinuousClock.now >= retry && Fleet.shared.owns(serial) {
                    live = await Task.detached { Fleet.shared.stream(serial, transport: session) }.value
                    retry = .now + .seconds(5)
                }
                if let stream = live {
                    if stream.running {
                        if let next = stream.take(), !Task.isCancelled && !paused {
                            if testing && frame == nil { print("Streaming", id, next.image.width, next.image.height) }
                            frame = next
                        }
                        try await Task.sleep(for: .milliseconds(16))
                        continue
                    }
                    stream.stop()
                    live = nil
                    retry = .now + .seconds(5)
                }
                let next = try await Task.detached { try Android.capture(session) }.value
                if !Task.isCancelled && !paused {
                    if testing && frame == nil { print("Decoded", id) }
                    frame = next
                }
                try await Task.sleep(for: .milliseconds(100))
            } catch {
                if Task.isCancelled { return }
                if CommandLine.arguments.contains("--test-pair") { print(id, error.localizedDescription) }
                status = error.localizedDescription
                frame = nil
                ready = false
                try? await Task.sleep(for: .seconds(1))
            }
        }
    }
}
