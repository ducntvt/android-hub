import Foundation
import CoreGraphics

extension Screen {
    init?(rgba: UnsafePointer<UInt8>, w: Int, h: Int, short: UInt32, long: UInt32) {
        // The transport reuses its buffer. Keep one independent copy for Core Graphics.
        let data = Data(bytes: rgba, count: w * h * 4)
        guard let provider = CGDataProvider(data: data as CFData),
              let decoded = CGImage(width: w, height: h, bitsPerComponent: 8, bitsPerPixel: 32,
                  bytesPerRow: w * 4, space: CGColorSpaceCreateDeviceRGB(),
                  bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue).union(.byteOrder32Big),
                  provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
            else { return nil }
        image = decoded
        // Gestures use the guest's full logical resolution, including after rotation.
        width = w > h ? long : short
        height = w > h ? short : long
    }
}

final class FrameStream: @unchecked Sendable {
    private let lock = NSLock()
    private var active = true
    private var latest: Screen?
    private var received = false
    private let deadline = DispatchTime.now() + 5
    private let child: Process
    private let short: UInt32
    private let long: UInt32

    init(_ child: Process, _ port: UInt16, _ token: String, _ short: UInt32, _ long: UInt32) {
        self.child = child
        self.short = short
        self.long = long
        DispatchQueue.global(qos: .userInitiated).async { [self] in
            let context = Unmanaged.passUnretained(self).toOpaque()
            _ = hub_stream(port, token, context, { ptr, bytes, w, h in
                let stream = Unmanaged<FrameStream>.fromOpaque(ptr!).takeUnretainedValue()
                return autoreleasepool { stream.publish(bytes!, Int(w), Int(h)) }
            }, { ptr in
                Unmanaged<FrameStream>.fromOpaque(ptr!).takeUnretainedValue().running
            })
            stop()
        }
    }

    var running: Bool { lock.withLock { active && (received || DispatchTime.now() < deadline) } && child.isRunning }
    func stop() { lock.withLock { active = false } }

    private func publish(_ bytes: UnsafePointer<UInt8>, _ w: Int, _ h: Int) -> Bool {
        guard running, let frame = Screen(rgba: bytes, w: w, h: h, short: short, long: long) else { return false }
        return lock.withLock {
            latest = frame
            received = true
            return active
        }
    }

    func take() -> Screen? {
        lock.withLock {
            defer { latest = nil }
            return latest
        }
    }
}
