#import <AppKit/AppKit.h>

void relay_play_completion_sound(void) {
    // Give simultaneous sessions independent playback at a modest volume.
    NSSound *sound = [[NSSound soundNamed:@"Tink"] copy];
    sound.volume = 0.65f;
    [sound play];
}
