// Build and run on a disposable Mac only. The window belongs to this process.
// Test the same NSTextInputClient operations against an actual WebKit textarea,
// without user input events, accessibility permissions or a network server.
#import <WebKit/WebKit.h>

@interface WebClient : NSObject
@property(strong) id<NSTextInputClient> input;
@end

@implementation WebClient
- (NSString *)bundleIdentifier { return NSBundle.mainBundle.bundleIdentifier; }
- (NSRange)selectedRange { return self.input.selectedRange; }
- (NSRange)markedRange { return self.input.markedRange; }
- (void)setMarkedText:(id)text selectionRange:(NSRange)selection replacementRange:(NSRange)range {
    [self.input setMarkedText:text selectedRange:selection replacementRange:range];
}
- (void)insertText:(id)text replacementRange:(NSRange)range {
    [self.input insertText:text replacementRange:range];
}
- (NSDictionary *)attributesForCharacterIndex:(NSUInteger)index lineHeightRectangle:(NSRect *)rect {
    NSRange mark = self.input.markedRange;
    *rect = NSZeroRect;
    if (mark.location != NSNotFound && index <= mark.length)
        *rect = [self.input firstRectForCharacterRange:NSMakeRange(mark.location + index, 0)
                                            actualRange:NULL];
    return @{};
}
@end

static void WebTick(void) {
    [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.02]];
}

// WebKit maintains its document in a separate process. Wait for its replies
// and compare only the synthetic example in our local input field.
static BOOL WebCheck(WKWebView *view, NSString *condition) {
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:8];
    while (deadline.timeIntervalSinceNow > 0) {
        __block BOOL done = NO, passed = NO;
        [view evaluateJavaScript:condition completionHandler:^(id result, NSError *error) {
            passed = !error && [result isEqual:@YES];
            done = YES;
        }];
        while (!done && deadline.timeIntervalSinceNow > 0) WebTick();
        if (passed) return YES;
        WebTick();
    }
    fprintf(stderr, "WebKit timed out waiting for %s\n", condition.UTF8String);
    return NO;
}

static int TestWebView(void) {
    WKWebViewConfiguration *config = [WKWebViewConfiguration new];
    config.websiteDataStore = [WKWebsiteDataStore nonPersistentDataStore];
    NSRect rect = NSMakeRect(50, 50, 840, 640);
    NSWindow *window = [[NSWindow alloc] initWithContentRect:rect styleMask:NSWindowStyleMaskTitled
                                                   backing:NSBackingStoreBuffered defer:NO];
    window.releasedWhenClosed = NO;
    WKWebView *view = [[WKWebView alloc] initWithFrame:window.contentView.bounds configuration:config];
    window.contentView = view;
    NSURL *file = [NSURL fileURLWithPath:@"tools/try.html"];
    VERIFY([view loadFileURL:file allowingReadAccessToURL:file]);
    [window makeKeyAndOrderFront:nil];
    @try {
        VERIFY(WebCheck(view, @"document.readyState === 'complete' && !!document.getElementById('editor')"));
        VERIFY([window makeFirstResponder:view]);
        VERIFY(WebCheck(view, @"document.getElementById('editor').focus(); document.activeElement.id === 'editor'"));
        WebClient *client = [WebClient new];
        NSResponder *responder = window.firstResponder;
        VERIFY([responder respondsToSelector:@selector(markedRange)]);
        VERIFY([responder respondsToSelector:@selector(setMarkedText:selectedRange:replacementRange:)]);
        client.input = (id<NSTextInputClient>)responder;
        for (int i = 0; i < 100 && client.selectedRange.location == NSNotFound; ++i) WebTick();
        VERIFY(client.selectedRange.location == 0 && client.selectedRange.length == 0);
        TestCompositionEngine *engine = [[TestCompositionEngine alloc] init];
        for (const char *key = "lambda"; *key; ++key) {
            VERIFY(Type(engine, client, *key, 0));
            for (int i = 0; i < 100 && !client.input.hasMarkedText; ++i) WebTick();
            VERIFY(client.input.hasMarkedText);
        }
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'AWS Lambda'"));
        VERIFY(Type(engine, client, NSF6FunctionKey, 0));
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'Lambda'"));
        VERIFY(Type(engine, client, NSF7FunctionKey, 0));
        VERIFY(Type(engine, client, 'd', 0) && Type(engine, client, 'e', 0));
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'AWS Lambdaで' && "
                               "document.getElementById('hostStatus').textContent === '変換中です'"));
        VERIFY(Type(engine, client, 13, 0) && !Type(engine, client, 13, 0));
        VERIFY(WebCheck(view, @"document.getElementById('hostStatus').textContent.includes('一致を確認')"));
        VERIFY(Type(engine, client, 'x', 0));
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'AWS Lambdaでx'"));
        VERIFY(Type(engine, client, 27, 0));
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'AWS Lambdaで'"));
        puts("WKWebView textarea: marked text, candidates, composition events, commit and cancel passed");
    } @finally {
        [window close];
    }
    return 0;
}
