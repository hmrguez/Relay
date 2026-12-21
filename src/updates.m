#import <AppKit/AppKit.h>
#import <objc/runtime.h>

// Only the distribution bundle contains Sparkle. Load it from the signed app's
// private Frameworks directory so local cargo builds need no additional SDK.
#if __has_include(<Sparkle/Sparkle.h>)
#import <Sparkle/Sparkle.h>
#else
@interface SPUUpdater : NSObject
@property BOOL automaticallyChecksForUpdates;
@property BOOL automaticallyDownloadsUpdates;
@property (readonly) BOOL canCheckForUpdates;
- (BOOL)startUpdater:(NSError **)error;
@end
@interface SPUStandardUpdaterController : NSObject
@property (readonly) SPUUpdater *updater;
- (instancetype)initWithStartingUpdater:(BOOL)start updaterDelegate:(id)delegate userDriverDelegate:(id)driver;
- (void)checkForUpdates:(id)sender;
@end
#endif

static SPUStandardUpdaterController *controller;

// Sparkle asks NSApp to terminate directly, bypassing Relay's Quit action.
// Consult GPUI's window close handler, which saves edits and vetoes conflicts.
static NSApplicationTerminateReply shouldTerminate(id self, SEL selector, NSApplication *app) {
    (void)self; (void)selector;
    for (NSWindow *window in app.windows) {
        if ([window isKindOfClass:NSClassFromString(@"GPUIWindow")] &&
            [window.delegate respondsToSelector:@selector(windowShouldClose:)] &&
            ![window.delegate windowShouldClose:window]) {
            [window makeKeyAndOrderFront:nil];
            return NSTerminateCancel;
        }
    }
    return NSTerminateNow;
}

void relay_automatic_updates(bool enabled) {
    SPUUpdater *updater = controller.updater;
    if (updater.automaticallyChecksForUpdates != enabled)
        updater.automaticallyChecksForUpdates = enabled;
    if (updater.automaticallyDownloadsUpdates != enabled)
        updater.automaticallyDownloadsUpdates = enabled;
}

void relay_start_updates(bool automatic) {
    NSBundle *app = NSBundle.mainBundle;
    if (![app objectForInfoDictionaryKey:@"SUPublicEDKey"]) return;
    NSURL *url = [app.privateFrameworksURL URLByAppendingPathComponent:@"Sparkle.framework"];
    Class cls = [[NSBundle bundleWithURL:url] classNamed:@"SPUStandardUpdaterController"];
    if (!cls) return;
    SEL selector = @selector(applicationShouldTerminate:);
    struct objc_method_description method =
        protocol_getMethodDescription(@protocol(NSApplicationDelegate), selector, NO, YES);
    if (!class_addMethod(NSApp.delegate.class, selector, (IMP)shouldTerminate, method.types)) {
        NSLog(@"Cannot install Relay's save guard for updates");
        return;
    }
    controller = [[cls alloc] initWithStartingUpdater:NO updaterDelegate:nil userDriverDelegate:nil];
    NSError *error = nil;
    if (![controller.updater startUpdater:&error]) {
        NSLog(@"Cannot start Relay updates: %@", error);
        controller = nil;
        return;
    }
    // Reconcile Sparkle's defaults before it schedules its first run-loop cycle.
    relay_automatic_updates(automatic);
}

void relay_check_updates(void) {
    // Let GPUI release the window borrow before opening any AppKit UI.
    dispatch_async(dispatch_get_main_queue(), ^{
        if (controller.updater.canCheckForUpdates) {
            [controller checkForUpdates:nil];
        } else if (controller) {
            NSAlert *alert = [NSAlert new];
            alert.messageText = @"An update check is already in progress";
            alert.informativeText = @"Wait for the current check or download to finish.";
            [alert runModal];
        } else {
            NSAlert *alert = [NSAlert new];
            alert.messageText = @"In-app updates are unavailable";
            alert.informativeText = @"Install the signed GitHub release of Relay to get in-app updates.";
            [alert addButtonWithTitle:@"Open Releases"];
            [alert addButtonWithTitle:@"Cancel"];
            if ([alert runModal] == NSAlertFirstButtonReturn) {
                [NSWorkspace.sharedWorkspace openURL:
                    [NSURL URLWithString:@"https://github.com/hmrguez/Relay/releases/latest"]];
            }
        }
    });
}
