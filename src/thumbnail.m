#import <Foundation/Foundation.h>
#import <ImageIO/ImageIO.h>

// The caller owns a zeroed maxSide × maxSide RGBA buffer. ImageIO applies
// camera orientation and can downsample large photos while decoding.
bool relay_thumbnail(const char *path, uint32_t maxSide, uint8_t *pixels,
                     uint32_t *width, uint32_t *height) {
    @autoreleasepool {
        NSURL *url = [NSURL fileURLWithFileSystemRepresentation:path isDirectory:NO relativeToURL:nil];
        CGImageSourceRef source = CGImageSourceCreateWithURL((__bridge CFURLRef)url, NULL);
        if (!source) return false;
        NSDictionary *options = @{
            (__bridge NSString *)kCGImageSourceCreateThumbnailFromImageAlways: @YES,
            (__bridge NSString *)kCGImageSourceCreateThumbnailWithTransform: @YES,
            (__bridge NSString *)kCGImageSourceThumbnailMaxPixelSize: @(maxSide),
        };
        CGImageRef image = CGImageSourceCreateThumbnailAtIndex(source, 0, (__bridge CFDictionaryRef)options);
        CFRelease(source);
        if (!image) return false;
        size_t w = CGImageGetWidth(image), h = CGImageGetHeight(image);
        if (w == 0 || h == 0 || w > maxSide || h > maxSide) {
            CGImageRelease(image);
            return false;
        }
        CGColorSpaceRef space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        CGContextRef context = CGBitmapContextCreate(pixels, w, h, 8, w * 4, space,
            kCGBitmapByteOrder32Big | kCGImageAlphaPremultipliedLast);
        CGColorSpaceRelease(space);
        if (context) {
            CGContextDrawImage(context, CGRectMake(0, 0, w, h), image);
            CGContextRelease(context);
            *width = (uint32_t)w;
            *height = (uint32_t)h;
        }
        CGImageRelease(image);
        return context != NULL;
    }
}
