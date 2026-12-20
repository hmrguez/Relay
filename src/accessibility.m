#import <AppKit/AppKit.h>

extern void relay_ax_press(size_t index);

@interface RelayElement : NSAccessibilityElement
@property (weak) NSView *host;
@property NSRect layout;
@end

@interface RelayToolbarButton : RelayElement
@property NSUInteger index;
@end

static RelayElement *toolbar;
static NSMutableArray<RelayToolbarButton *> *items;
static BOOL enabled;

@implementation RelayElement
- (NSRect)accessibilityFrame {
    NSView *view = self.host;
    NSRect rect = self.layout;
    if (!view.isFlipped) rect.origin.y = NSHeight(view.bounds) - NSMaxY(rect);
    return [view.window convertRectToScreen:[view convertRect:rect toView:nil]];
}
@end

@implementation RelayToolbarButton
- (BOOL)accessibilityPerformPress {
    if (!enabled || ![items containsObject:self]) return NO;
    dispatch_async(dispatch_get_main_queue(), ^{
        if (enabled && self.host.window && [items containsObject:self])
            relay_ax_press(self.index);
    });
    return YES;
}
@end

void relay_ax_begin(bool interactive) {
    if (!toolbar.host) {
        for (NSWindow *window in NSApp.windows) {
            if (!window.canBecomeMainWindow) continue;
            NSView *host = window.contentView;
            toolbar = [RelayElement new];
            toolbar.host = host;
            toolbar.accessibilityParent = window;
            toolbar.accessibilityRole = NSAccessibilityToolbarRole;
            toolbar.accessibilityLabel = @"Relay";
            host.accessibilityChildren = @[toolbar];
            break;
        }
    }
    enabled = interactive;
    items = [NSMutableArray array];
    toolbar.layout = NSMakeRect(0, 0, NSWidth(toolbar.host.bounds), 46);
}

void relay_ax_item(size_t index, const char *label, int value,
                   float x, float y, float width, float height) {
    if (!toolbar.host) return;
    NSString *name = [NSString stringWithUTF8String:label];
    RelayToolbarButton *item = nil;
    for (RelayToolbarButton *previous in toolbar.accessibilityChildren) {
        if ([previous.accessibilityLabel isEqualToString:name]) {
            item = previous;
            break;
        }
    }
    if (!item) {
        item = [RelayToolbarButton new];
        item.host = toolbar.host;
        item.accessibilityParent = toolbar;
        item.accessibilityLabel = name;
        item.accessibilityRole = value < 0 ? NSAccessibilityButtonRole : NSAccessibilityCheckBoxRole;
    }
    item.index = index;
    item.layout = NSMakeRect(x, y, width, height);
    item.accessibilityEnabled = enabled;
    if (value >= 0 && ![item.accessibilityValue isEqual:@(value)]) {
        item.accessibilityValue = @(value);
        NSAccessibilityPostNotification(item, NSAccessibilityValueChangedNotification);
    }
    [items addObject:item];
}

void relay_ax_end(void) {
    if (![toolbar.accessibilityChildren isEqual:items]) {
        toolbar.accessibilityChildren = items;
        NSAccessibilityPostNotification(toolbar, NSAccessibilityLayoutChangedNotification);
    }
}
