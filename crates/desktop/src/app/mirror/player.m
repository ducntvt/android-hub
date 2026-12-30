// AppKit lives on the main queue. The Rust reader is the only writer to the
// AVFoundation sample queue, which decodes compressed video without RGBA readback.
#import <AppKit/AppKit.h>
#import <AVFoundation/AVFoundation.h>
#import <QuartzCore/QuartzCore.h>

// The host is an AppKit subview of the Iced content view. All pointer events
// pass through to the same Canvas that supplies its logical bounds.
@interface HubVideoView : NSView
@end
@implementation HubVideoView
- (NSView *)hitTest:(NSPoint)point { return nil; }
@end

@interface HubMirror : NSObject
@property(nonatomic,strong) HubVideoView *view;
@property(nonatomic,strong) AVSampleBufferDisplayLayer *layer;
@property(nonatomic) CMVideoFormatDescriptionRef format;
@end

@implementation HubMirror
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
    dispatch_async(dispatch_get_main_queue(), ^{
        [player.view removeFromSuperview];
        player.view = nil;
    });
}

void hub_player_place(void *handle, double x, double y, double width, double height) {
    HubMirror *player = (__bridge HubMirror *)handle;
    void (^place)(void) = ^{
        if (width <= 0 || height <= 0) {
            player.view.hidden = YES;
            return;
        }
        NSView *parent = player.view.superview;
        if (!parent) {
            // Hub has one document window. mainWindow can be nil while another
            // application is active, or a file picker may own key focus.
            for (NSWindow *window in NSApp.windows) {
                if (window.canBecomeMainWindow && ![window isKindOfClass:NSPanel.class]
                    && (window.styleMask & NSWindowStyleMaskTitled) && window.contentView) {
                    parent = window.contentView;
                    break;
                }
            }
        }
        if (!parent) return;
        NSRect frame = NSMakeRect(x, parent.isFlipped ? y : parent.bounds.size.height - y - height,
                                  width, height);
        if (!player.view) {
            player.view = [[HubVideoView alloc] initWithFrame:frame];
            player.view.layer = player.layer;
            player.view.wantsLayer = YES;
            [parent addSubview:player.view positioned:NSWindowAbove relativeTo:nil];
        }
        [CATransaction begin];
        [CATransaction setDisableActions:YES];
        if (!NSEqualRects(player.view.frame, frame)) player.view.frame = frame;
        player.layer.masksToBounds = YES;
        player.layer.cornerRadius = MIN(width, height) * 0.018;
        player.view.hidden = NO;
        [CATransaction commit];
    };
    if (NSThread.isMainThread) place();
    else dispatch_async(dispatch_get_main_queue(), place);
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
