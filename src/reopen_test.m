#import <AppKit/AppKit.h>
#import <objc/runtime.h>

// Exercise the linked GPUI delegate with an already-visible background window.
@interface RelayDockProbe : NSObject
@property BOOL raised;
@property BOOL minimized;
@property BOOL activated;
@end
@implementation RelayDockProbe
- (NSArray *)windows { return @[self]; }
- (BOOL)canBecomeMainWindow { return YES; }
- (BOOL)isMiniaturized { return self.minimized; }
- (void)deminiaturize:(id)sender { self.minimized = NO; }
- (void)activateIgnoringOtherApps:(BOOL)flag { self.activated = YES; }
- (void)makeKeyAndOrderFront:(id)sender { self.raised = YES; }
@end

int relay_test_reopen(void) {
    @autoreleasepool {
        id<NSApplicationDelegate> delegate = [NSClassFromString(@"GPUIApplicationDelegate") new];
        RelayDockProbe *app = [RelayDockProbe new];
        [delegate applicationShouldHandleReopen:(NSApplication *)app hasVisibleWindows:YES];
        if (!app.raised || !app.activated) return 0;
        app.minimized = YES; app.raised = NO; app.activated = NO;
        [delegate applicationShouldHandleReopen:(NSApplication *)app hasVisibleWindows:NO];
        return !app.minimized && app.raised && app.activated;
    }
}
