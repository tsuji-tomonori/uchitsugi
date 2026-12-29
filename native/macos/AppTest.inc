// Uses a real AppKit text view. Send synthetic keys directly, no global key events.
@interface TestView : NSTextView
@property(copy) NSString *appID;
@end
@implementation TestView
- (NSString *)bundleIdentifier { return self.appID; }
// IMKTextInput uses selectionRange: where NSTextInputClient uses selectedRange:.
// The actual IMK client does this forwarding across the process boundary.
- (void)setMarkedText:(id)text selectionRange:(NSRange)selection replacementRange:(NSRange)range {
    [self setMarkedText:text selectedRange:selection replacementRange:range];
}
@end

// The build runner can have a locked login session. Inject both answers to
// the secure-input query without changing the machine's security settings.
@interface TestCompositionEngine : Composition
@property BOOL simulatedSecure;
@end
@implementation TestCompositionEngine
- (BOOL)secureInput { return self.simulatedSecure; }
@end

static BOOL Type(Composition *engine, TestView *view, unichar value, NSEventModifierFlags mods) {
    NSString *key = [NSString stringWithCharacters:&value length:1];
    NSEvent *event = [NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint
        modifierFlags:mods timestamp:0 windowNumber:0 context:nil characters:key
        charactersIgnoringModifiers:key isARepeat:NO keyCode:0];
    return [engine handleEvent:event client:view];
}

#define VERIFY(expr) do { if (!(expr)) { fprintf(stderr, "AppKit check failed at %d: %s\n", \
    __LINE__, #expr); return 1; } } while (0)
static int TestComposition(void) {
    TestView *view = [[TestView alloc] initWithFrame:NSMakeRect(0, 0, 520, 120)];
    TestCompositionEngine *engine = [[TestCompositionEngine alloc] init];
    VERIFY([NSBundle.mainBundle objectForInfoDictionaryKey:@"UchitsugiExcludedApps"]);
    view.string = @"🙂後";
    view.selectedRange = NSMakeRange(2, 0);
    view.appID = @"com.apple.Terminal";
    VERIFY(!Type(engine, view, 'x', 0));
    view.appID = @"local.uchitsugi.fixture";
    engine.simulatedSecure = YES;
    VERIFY(!Type(engine, view, 'x', 0) && !view.hasMarkedText);
    engine.simulatedSecure = NO;
    VERIFY(!Type(engine, view, 'v', NSEventModifierFlagCommand));
    VERIFY(!Type(engine, view, 13, 0));
    for (const char *key = "lambdade"; *key; ++key) {
        VERIFY(Type(engine, view, *key, 0));
    }
    VERIFY(view.hasMarkedText && [view.string isEqualToString:@"🙂AWS Lambdaで後"]);
    VERIFY(Type(engine, view, NSDeleteCharacter, 0));
    VERIFY(Type(engine, view, 'e', 0));
    VERIFY(Type(engine, view, NSF10FunctionKey, 0));
    VERIFY([view.string isEqualToString:@"🙂lambdade後"]);
    VERIFY(Type(engine, view, NSF10FunctionKey, 0));
    VERIFY(Type(engine, view, 13, 0));
    VERIFY(!view.hasMarkedText && [view.string isEqualToString:@"🙂AWS Lambdaで後"]);
    VERIFY(!Type(engine, view, 13, 0));
    VERIFY(Type(engine, view, 'x', 0));
    VERIFY(Type(engine, view, 27, 0));
    VERIFY([view.string isEqualToString:@"🙂AWS Lambdaで後"]);
    view.selectedRange = NSMakeRange(0, 2);
    VERIFY(!Type(engine, view, 'y', 0));
    puts("AppKit marked text, corrections, raw, confirm, cancel and exclusions passed");
    return 0;
}
