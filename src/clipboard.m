#import <AppKit/AppKit.h>

// GPUI's text clipboard view exposes Finder's display names, losing the URLs.
void relay_copied_files(void *context, void (*add)(void *, const char *)) {
    @autoreleasepool {
        NSPasteboard *board = NSPasteboard.generalPasteboard;
        if (![board.types containsObject:NSPasteboardTypeFileURL]) return;
        NSDictionary *options = @{NSPasteboardURLReadingFileURLsOnlyKey: @YES};
        for (NSURL *file in [board readObjectsForClasses:@[NSURL.class] options:options]) {
            if (file.fileSystemRepresentation) add(context, file.fileSystemRepresentation);
        }
    }
}
