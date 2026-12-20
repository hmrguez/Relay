#import <AppKit/AppKit.h>
#import <objc/runtime.h>

// GPUI 0.2.2 ignores reopen when hasVisibleWindows is YES and declares
// the delegate method void. AppKit expects a BOOL. Relay owns one window.
static BOOL reopen(id self, SEL selector, NSApplication *app, BOOL visible) {
    (void)self; (void)selector; (void)visible;
    for (NSWindow *window in app.windows) {
        if (![window canBecomeMainWindow]) continue;
        [app activateIgnoringOtherApps:YES];
        if (window.miniaturized) [window deminiaturize:nil];
        [window makeKeyAndOrderFront:nil];
        return NO;
    }
    return YES;
}
void relay_install_reopen(void) {
    Class cls = NSClassFromString(@"GPUIApplicationDelegate");
    SEL sel = @selector(applicationShouldHandleReopen:hasVisibleWindows:);
    if (cls && class_getInstanceMethod(cls, sel)) {
        struct objc_method_description signature =
            protocol_getMethodDescription(@protocol(NSApplicationDelegate), sel, NO, YES);
        class_replaceMethod(cls, sel, (IMP)reopen, signature.types);
    }
}

// Re-evaluate the editor's hovered token without moving the system pointer.
// Queue locally so GPUI finishes processing flagsChanged before hit-testing.
void relay_refresh_pointer(bool command) {
    NSWindow *window = NSApp.keyWindow;
    if (!window || NSEvent.pressedMouseButtons) return;
    NSPoint location = window.mouseLocationOutsideOfEventStream;
    if (!NSPointInRect(location, window.contentLayoutRect)) return;
    NSEventModifierFlags flags = NSEvent.modifierFlags & ~NSEventModifierFlagCommand;
    if (command) flags |= NSEventModifierFlagCommand;
    NSEvent *event = [NSEvent mouseEventWithType:NSEventTypeMouseMoved
        location:location modifierFlags:flags timestamp:NSProcessInfo.processInfo.systemUptime
        windowNumber:window.windowNumber context:nil eventNumber:0 clickCount:0 pressure:0];
    [NSApp postEvent:event atStart:NO];
}
