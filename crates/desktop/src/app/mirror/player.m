// AppKit lives on the main queue. The Rust reader is the only writer to the
// AVFoundation sample queue, which decodes compressed video without RGBA readback.
#import <AppKit/AppKit.h>
#import <AVFoundation/AVFoundation.h>

// Keep the Hub's own window as NSApplication.mainWindow for its sizing policy.
@interface HubVideoWindow : NSWindow
@end
@implementation HubVideoWindow
- (BOOL)canBecomeMainWindow { return NO; }
@end

@interface HubMirror : NSObject <NSWindowDelegate>
@property(nonatomic,strong) NSWindow *window;
@property(nonatomic,strong) AVSampleBufferDisplayLayer *layer;
@property(atomic) BOOL closed;
@property(nonatomic) CMVideoFormatDescriptionRef format;
@end

@implementation HubMirror
- (void)windowWillClose:(NSNotification *)notification {
    self.closed = YES;
}
- (void)dealloc {
    if (_format) CFRelease(_format);
}
@end

void *hub_player_new(void) {
    @autoreleasepool {
        HubMirror *player = [HubMirror new];
        player.layer = [AVSampleBufferDisplayLayer layer];
        player.layer.videoGravity = AVLayerVideoGravityResizeAspect;
        return (__bridge_retained void *)player;
    }
}

void hub_player_drop(void *handle) {
    HubMirror *player = (__bridge_transfer HubMirror *)handle;
    player.closed = YES;
    dispatch_async(dispatch_get_main_queue(), ^{
        player.window.delegate = nil;
        [player.window close];
        player.window = nil;
    });
}

bool hub_player_closed(void *handle) {
    return ((__bridge HubMirror *)handle).closed;
}

void hub_player_size(void *handle, unsigned width, unsigned height) {
    HubMirror *player = (__bridge HubMirror *)handle;
    dispatch_async(dispatch_get_main_queue(), ^{
        if (player.closed) return;
        NSScreen *screen = player.window.screen ?: NSScreen.mainScreen;
        NSRect area = screen.visibleFrame;
        CGFloat scale = MIN(1, MIN(area.size.width * .78 / width, area.size.height * .78 / height));
        NSSize size = NSMakeSize(round(width * scale), round(height * scale));
        if (!player.window) {
            NSWindowStyleMask style = NSWindowStyleMaskTitled | NSWindowStyleMaskClosable |
                NSWindowStyleMaskResizable | NSWindowStyleMaskMiniaturizable;
            NSWindow *window = [[HubVideoWindow alloc] initWithContentRect:(NSRect){NSZeroPoint,size}
                styleMask:style backing:NSBackingStoreBuffered defer:NO];
            window.releasedWhenClosed = NO;
            window.delegate = player;
            window.title = @"Android Hub · USB";
            window.backgroundColor = NSColor.blackColor;
            window.contentView.layer = player.layer;
            window.contentView.wantsLayer = YES;
            window.collectionBehavior = NSWindowCollectionBehaviorFullScreenPrimary;
            player.window = window;
            [window center];
            [window makeKeyAndOrderFront:nil];
        } else if (!(player.window.styleMask & NSWindowStyleMaskFullScreen)) {
            [player.window setContentSize:size];
            [player.window setFrame:[player.window constrainFrameRect:player.window.frame toScreen:screen] display:YES];
        }
        player.window.contentAspectRatio = NSMakeSize(width,height);
    });
}

bool hub_player_format(void *handle, const uint8_t *sps, size_t slen, const uint8_t *pps, size_t plen) {
    @autoreleasepool {
        HubMirror *player = (__bridge HubMirror *)handle;
        const uint8_t *sets[] = {sps, pps};
        size_t sizes[] = {slen, plen};
        CMVideoFormatDescriptionRef format = NULL;
        if (CMVideoFormatDescriptionCreateFromH264ParameterSets(NULL, 2, sets, sizes, 4, &format)) return false;
        if (player.format) CFRelease(player.format);
        player.format = format;
        [player.layer.sampleBufferRenderer flush];
        return true;
    }
}

// 0 = failed, 1 = accepted, 2 = backpressure. Never buffer stale frames on the UI queue.
int hub_player_frame(void *handle, const uint8_t *bytes, size_t len) {
    @autoreleasepool {
        HubMirror *player = (__bridge HubMirror *)handle;
        AVSampleBufferVideoRenderer *layer = player.layer.sampleBufferRenderer;
        if (!player.format || layer.status == AVQueuedSampleBufferRenderingStatusFailed) return 0;
        if (!layer.readyForMoreMediaData) return 2;
        CMBlockBufferRef block = NULL;
        CMSampleBufferRef sample = NULL;
        OSStatus status = CMBlockBufferCreateWithMemoryBlock(NULL, NULL, len, NULL, NULL, 0, len, 0, &block);
        if (!status) status = CMBlockBufferReplaceDataBytes(bytes, block, 0, len);
        CMSampleTimingInfo timing = { kCMTimeInvalid, CMClockGetTime(CMClockGetHostTimeClock()), kCMTimeInvalid };
        if (!status) status = CMSampleBufferCreateReady(NULL, block, player.format, 1, 1, &timing, 1, &len, &sample);
        if (block) CFRelease(block);
        if (status) return 0;
        CFArrayRef info = CMSampleBufferGetSampleAttachmentsArray(sample, true);
        CFDictionarySetValue((CFMutableDictionaryRef)CFArrayGetValueAtIndex(info, 0),
                             kCMSampleAttachmentKey_DisplayImmediately, kCFBooleanTrue);
        [layer enqueueSampleBuffer:sample];
        CFRelease(sample);
        return 1;
    }
}
