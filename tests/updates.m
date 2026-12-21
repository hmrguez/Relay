// Run inside a disposable app bundle containing the distribution framework.
// No event loop runs, so the scheduled check never contacts GitHub.
#import "../src/updates.m"
#include <assert.h>

@interface TestDelegate : NSObject <NSApplicationDelegate>
@end
@implementation TestDelegate
@end

@interface GPUIWindow : NSObject <NSWindowDelegate>
@property BOOL canSave;
@property BOOL raised;
@end
@implementation GPUIWindow
- (NSArray *)windows { return @[self]; }
- (id)delegate { return self; }
- (BOOL)windowShouldClose:(id)sender { return self.canSave; }
- (void)makeKeyAndOrderFront:(id)sender { self.raised = YES; }
@end

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        TestDelegate *delegate = [TestDelegate new];
        NSApp.delegate = delegate;
        relay_start_updates(false);
        assert(controller != nil);
        SPUUpdater *updater = controller.updater;
        assert(!updater.automaticallyChecksForUpdates && !updater.automaticallyDownloadsUpdates);
        relay_automatic_updates(true);
        assert(updater.automaticallyChecksForUpdates && updater.automaticallyDownloadsUpdates);
        relay_automatic_updates(false);
        assert(!updater.automaticallyChecksForUpdates && !updater.automaticallyDownloadsUpdates);

        GPUIWindow *window = [GPUIWindow new];
        assert([delegate applicationShouldTerminate:(id)window] == NSTerminateCancel);
        assert(window.raised);
        window.canSave = YES;
        assert([delegate applicationShouldTerminate:(id)window] == NSTerminateNow);
    }
    return 0;
}
