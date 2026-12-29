// Uses a real AppKit text view. Send synthetic keys directly, no global key events.
@interface TestView : NSTextView
@property(copy) NSString *appID;
@property BOOL noGeometry;
@end
@implementation TestView
- (NSString *)bundleIdentifier { return self.appID; }
- (NSDictionary *)attributesForCharacterIndex:(NSUInteger)index lineHeightRectangle:(NSRect *)rect {
    if (self.noGeometry) [NSException raise:NSInvalidArgumentException format:@"No view"];
    NSRect screen = NSScreen.screens.firstObject.visibleFrame;
    *rect = NSMakeRect(NSMaxX(screen) - 30, NSMinY(screen) + 14, 1, 18);
    return @{};
}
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

static BOOL Type(Composition *engine, id view, unichar value, NSEventModifierFlags mods) {
    NSString *key = [NSString stringWithCharacters:&value length:1];
    NSEvent *event = [NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint
        modifierFlags:mods timestamp:0 windowNumber:0 context:nil characters:key
        charactersIgnoringModifiers:key isARepeat:NO keyCode:0];
    return [engine handleEvent:event client:(id<IMKTextInput>)view];
}

#define VERIFY(expr) do { if (!(expr)) { fprintf(stderr, "AppKit check failed at %d: %s\n", \
    __LINE__, #expr); return 1; } } while (0)
static int ByTime(const void *left, const void *right) {
    const double a = *(const double *)left, b = *(const double *)right;
    return (a > b) - (a < b);
}

static int MeasureAppKit(Composition *engine, TestView *view) {
    // Render to an off-screen bitmap. This does not include IMK IPC or
    // display scan-out, and does not bring a test window to the foreground.
    NSWindow *window = [[NSWindow alloc] initWithContentRect:view.frame
        styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
    window.contentView = view;
    view.string = @"";
    view.selectedRange = NSMakeRange(0, 0);
    NSRect area = view.bounds;
    NSBitmapImageRep *pixels = [view bitmapImageRepForCachingDisplayInRect:area];
    VERIFY(pixels != nil);
    [view cacheDisplayInRect:area toBitmapImageRep:pixels];
    const char keys[] = "lambdades3nifairuwohozonsuru";
    double timings[20 * (sizeof(keys) - 1)];
    size_t count = 0;
    for (int round = 0; round < 20; ++round) {
        @autoreleasepool {
            for (const char *k = keys; *k; ++k) {
                NSTimeInterval start = NSProcessInfo.processInfo.systemUptime;
                VERIFY(Type(engine, view, *k, 0));
                [view cacheDisplayInRect:area toBitmapImageRep:pixels];
                timings[count++] = (NSProcessInfo.processInfo.systemUptime - start) * 1000;
            }
            VERIFY([view.string isEqualToString:@"AWS LambdaでAmazon S3にファイルを保存する"]);
            VERIFY(Type(engine, view, 27, 0) && view.string.length == 0);
        }
    }
    qsort(timings, count, sizeof(double), ByTime);
    printf("AppKit synthetic key through bitmap draw, n=%zu p50=%.3f p95=%.3f p99=%.3f ms\n",
        count, timings[count/2 - 1], timings[(95 * count + 99)/100 - 1],
        timings[(99 * count + 99)/100 - 1]);
    return 0;
}

#ifdef UCHI_WEB_TEST
#include "WebTest.inc"
#endif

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
    VERIFY(!Type(engine, view, NSF6FunctionKey, 0) && !Type(engine, view, NSF7FunctionKey, 0));
    for (const char *key = "lamdba"; *key; ++key) VERIFY(Type(engine, view, *key, 0));
    VERIFY([view.string isEqualToString:@"🙂AWS Lambda後"]);
    VERIFY(Type(engine, view, NSF8FunctionKey, 0) && [view.string isEqualToString:@"🙂lamdba後"]);
    VERIFY(Type(engine, view, NSF8FunctionKey, 0) && [view.string isEqualToString:@"🙂AWS Lambda後"]);
    VERIFY(Type(engine, view, 27, 0));
    for (const char *key = "lambda"; *key; ++key) VERIFY(Type(engine, view, *key, 0));
    VERIFY(Type(engine, view, NSF7FunctionKey, 0) && ![engine candidatePanel]);
    VERIFY(view.hasMarkedText && [view.string isEqualToString:@"🙂AWS Lambda後"]);
    VERIFY(Type(engine, view, NSF6FunctionKey, 0) && [view.string isEqualToString:@"🙂Lambda後"]);
    @autoreleasepool {
        NSPanel *panel = [engine candidatePanel];
        VERIFY(panel && panel.visible && !panel.keyWindow && panel.ignoresMouseEvents);
        VERIFY(NSContainsRect(NSScreen.screens.firstObject.visibleFrame, panel.frame));
        NSTextField *selected = (NSTextField *)panel.contentView.subviews.firstObject;
        VERIFY([selected.stringValue isEqual:@"Lambda"] && panel.contentView.subviews.count == 4);
        view.noGeometry = YES;
        VERIFY(Type(engine, view, NSF6FunctionKey, 0) && [view.string isEqualToString:@"🙂lambda後"]);
        VERIFY(!panel.visible && ![engine candidatePanel]);
        view.noGeometry = NO;
    }
    puts("AppKit candidate guide, screen bounds and missing caret geometry passed");
    VERIFY(Type(engine, view, 'd', 0) && Type(engine, view, 'e', 0));
    VERIFY([view.string isEqualToString:@"🙂lambdaで後"]);
    VERIFY(Type(engine, view, NSF7FunctionKey, 0));
    VERIFY([view.string isEqualToString:@"🙂AWS Lambdaで後"]);
    VERIFY(Type(engine, view, NSF9FunctionKey, 0) && [view.string isEqualToString:@"🙂Lambdaで後"]);
    VERIFY(Type(engine, view, NSF9FunctionKey, 0));
    VERIFY(view.hasMarkedText && [view.string isEqualToString:@"🙂AWS Lambdaで後"]);
    VERIFY(Type(engine, view, NSDeleteCharacter, 0));
    VERIFY(Type(engine, view, 'e', 0));
    VERIFY(Type(engine, view, NSF10FunctionKey, 0));
    VERIFY([view.string isEqualToString:@"🙂lambdade後"]);
    VERIFY(Type(engine, view, NSF10FunctionKey, 0));
    VERIFY(Type(engine, view, 13, 0));
    VERIFY(![engine candidatePanel]);
    VERIFY(!view.hasMarkedText && [view.string isEqualToString:@"🙂AWS Lambdaで後"]);
    VERIFY(!Type(engine, view, 13, 0));
    VERIFY(Type(engine, view, 'x', 0));
    VERIFY(Type(engine, view, 27, 0));
    VERIFY([view.string isEqualToString:@"🙂AWS Lambdaで後"]);
    view.selectedRange = NSMakeRange(0, 2);
    VERIFY(!Type(engine, view, 'y', 0));
    puts("AppKit marked text, F6-F10, corrections, confirm, cancel and exclusions passed");
    VERIFY(MeasureAppKit(engine, view) == 0);
#ifdef UCHI_WEB_TEST
    return TestWebView();
#else
    return 0;
#endif
}
