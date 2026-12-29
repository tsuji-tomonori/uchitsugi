// InputMethodKit prototype. Conversion and state transitions live in Rust.
#import <Cocoa/Cocoa.h>
#import <Carbon/Carbon.h>
#import <InputMethodKit/InputMethodKit.h>
#include "uchitsugi.h"

@interface UchitsugiController : IMKInputController
@end

@implementation UchitsugiController {
    UchiSession *_session;
    BOOL _active;
    BOOL _marked;
    BOOL _editing;
}

- (instancetype)initWithServer:(IMKServer *)server delegate:(id)delegate client:(id)client {
    self = [super initWithServer:server delegate:delegate client:client];
    if (self) _session = uchi_create();
    return self;
}

- (void)dealloc {
    uchi_destroy(_session);
}

- (NSUInteger)recognizedEvents:(id)sender {
    return NSEventMaskKeyDown;
}

- (void)reset {
    uchi_focus(_session, 0);
    _active = NO;
    _marked = NO;
}

- (BOOL)canCompose:(id<IMKTextInput>)client {
    if (!client || IsSecureEventInputEnabled()) return NO;
    NSString *app = [client bundleIdentifier];
    if (!app.length) return NO;
    NSArray *excluded = [NSBundle.mainBundle objectForInfoDictionaryKey:@"UchitsugiExcludedApps"];
    return ![excluded containsObject:app];
}

- (BOOL)sendKey:(uint32_t)key client:(id<IMKTextInput>)client {
    if (_editing) return NO;
    if (!_active) {
        uchi_focus(_session, 1);
        _active = YES;
    }
    UchiFrame frame = {0};
    if (!uchi_prepare(_session, key, &frame)) return NO;
    BOOL applied = NO;
    _editing = YES;
    @try {
        NSString *text = frame.length ? [[NSString alloc] initWithCharacters:frame.text length:frame.length] : @"";
        NSRange markedRange = NSMakeRange(NSNotFound, 0);
        switch (frame.action) {
            case UCHI_MARK:
                [client setMarkedText:text selectionRange:NSMakeRange(frame.cursor, 0)
                      replacementRange:markedRange];
                _marked = YES;
                break;
            case UCHI_COMMIT:
                [client insertText:text replacementRange:markedRange];
                _marked = NO;
                break;
            case UCHI_CANCEL:
                if (_marked) [client insertText:@"" replacementRange:markedRange];
                _marked = NO;
                break;
        }
        applied = YES;
    } @finally {
        uchi_resolve(_session, frame.ticket, applied);
        _editing = NO;
    }
    return applied;
}

- (void)commitComposition:(id)sender {
    if (!_marked || _editing) return;
    if ([self canCompose:sender]) [self sendKey:UCHI_ENTER client:sender];
    else [self reset];
}

- (void)deactivateServer:(id)sender {
    [self commitComposition:sender];
    [self reset];
    [super deactivateServer:sender];
}

- (BOOL)handleEvent:(NSEvent *)event client:(id)sender {
    if (event.type != NSEventTypeKeyDown || _editing) return NO;
    // Never inspect the characters of an excluded or secure input event.
    if (![self canCompose:sender]) {
        [self reset];
        return NO;
    }
    if (event.modifierFlags & (NSEventModifierFlagCommand | NSEventModifierFlagControl |
                               NSEventModifierFlagOption)) {
        [self commitComposition:sender];
        return NO;
    }
    // Do not take over an existing selection or a mark created by another input source.
    if (!_marked && ([sender hasMarkedText] || [sender selectedRange].length)) return NO;
    if (_marked && ![sender hasMarkedText]) [self reset];
    NSString *characters = event.characters;
    if (characters.length != 1) return NO;
    uint32_t key = [characters characterAtIndex:0];
    if (key < 32 || key > 126) {
        if (event.modifierFlags & NSEventModifierFlagShift) return NO;
        switch (key) {
            case NSCarriageReturnCharacter: case NSEnterCharacter: key = UCHI_ENTER; break;
            case 27: key = UCHI_ESCAPE; break;
            case NSDeleteCharacter: case NSBackspaceCharacter: key = UCHI_BACKSPACE; break;
            case NSDeleteFunctionKey: key = UCHI_DELETE; break;
            case NSLeftArrowFunctionKey: key = UCHI_LEFT; break;
            case NSRightArrowFunctionKey: key = UCHI_RIGHT; break;
            case NSHomeFunctionKey: key = UCHI_HOME; break;
            case NSEndFunctionKey: key = UCHI_END; break;
            case NSF6FunctionKey: key = UCHI_NEXT; break;
            case NSF7FunctionKey: key = UCHI_UNLOCK; break;
            case NSF8FunctionKey: key = UCHI_FIX; break;
            case NSF9FunctionKey: key = UCHI_SHORT; break;
            case NSF10FunctionKey: key = UCHI_RAW; break;
            default: return NO;
        }
    }
    return [self sendKey:key client:sender];
}
@end

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        NSBundle *bundle = NSBundle.mainBundle;
        NSString *name = [bundle objectForInfoDictionaryKey:@"InputMethodConnectionName"];
        __attribute__((objc_precise_lifetime)) IMKServer *server =
            [[IMKServer alloc] initWithName:name bundleIdentifier:bundle.bundleIdentifier];
        if (!server) return 1;
        [NSApp run];
    }
    return 0;
}
