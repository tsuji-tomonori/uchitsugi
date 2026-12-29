// Build and run on a disposable Mac only. The window belongs to this process.
// Test the same NSTextInputClient operations against an actual WebKit textarea,
// without user input events, accessibility permissions or a network server.
#import <WebKit/WebKit.h>

@interface WebClient : NSObject
@property(strong) id<NSTextInputClient> input;
@property NSRange selectedRange;
@property NSRange markedRange;
@end

@implementation WebClient
- (NSString *)bundleIdentifier { return NSBundle.mainBundle.bundleIdentifier; }
- (void)setMarkedText:(id)text selectionRange:(NSRange)selection replacementRange:(NSRange)range {
    [self.input setMarkedText:text selectedRange:selection replacementRange:range];
}
- (void)insertText:(id)text replacementRange:(NSRange)range {
    [self.input insertText:text replacementRange:range];
}
- (NSDictionary *)attributesForCharacterIndex:(NSUInteger)index lineHeightRectangle:(NSRect *)rect {
    // Candidate geometry is covered by the separate NSTextView test.
    *rect = NSZeroRect;
    return @{};
}
@end

static void WebTick(void) {
    [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.02]];
}

// WebKit maintains its document in a separate process. Wait for its replies
// and compare only the synthetic example in our local input field.
static id WebResult(WKWebView *view, NSString *script, NSDate *deadline) {
    __block BOOL done = NO;
    __block id value = nil;
    [view evaluateJavaScript:script completionHandler:^(id result, NSError *error) {
        if (!error) value = result;
        done = YES;
    }];
    while (!done && deadline.timeIntervalSinceNow > 0) WebTick();
    return value;
}

static BOOL WebCheck(WKWebView *view, NSString *condition) {
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:8];
    while (deadline.timeIntervalSinceNow > 0) {
        if ([WebResult(view, condition, deadline) isEqual:@YES]) return YES;
        WebTick();
    }
    fprintf(stderr, "WebKit timed out waiting for %s\n", condition.UTF8String);
    return NO;
}

// WebKit's synchronous selectedRange and markedRange return NSNotFound.
// Read the live DOM selection and the composition event state instead.
// All characters still enter via NSTextInputClient. The test appends at
// a collapsed selection, so the mark spans the newly inserted UTF-16 units.
static BOOL ReadEditor(WKWebView *view, WebClient *client, BOOL expectMark) {
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:8];
    NSString *query = @"(() => {const e=document.getElementById('editor');"
        "if(document.activeElement!==e) return null;"
        "return [e.selectionStart,e.selectionEnd,e.value.length,"
        "document.getElementById('hostStatus').textContent==='変換中です'];})()";
    while (deadline.timeIntervalSinceNow > 0) {
        NSArray *a = WebResult(view, query, deadline);
        if ([a isKindOfClass:NSArray.class] && a.count == 4 && [a[3] boolValue] == expectMark) {
            NSUInteger start = [a[0] unsignedIntegerValue], end = [a[1] unsignedIntegerValue];
            NSUInteger size = [a[2] unsignedIntegerValue];
            NSRange prior = client.markedRange;
            NSUInteger base = prior.location == NSNotFound ? client.selectedRange.location : prior.location;
            if (start <= end && end <= size && (!expectMark || size > base)) {
                client.selectedRange = NSMakeRange(start, end - start);
                client.markedRange = expectMark ? NSMakeRange(base, size - base) : NSMakeRange(NSNotFound, 0);
                return YES;
            }
        }
        WebTick();
    }
    fprintf(stderr, "WebKit timeout awaiting composition state %d\n", expectMark);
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
        VERIFY([responder respondsToSelector:@selector(setMarkedText:selectedRange:replacementRange:)]);
        VERIFY([responder respondsToSelector:@selector(insertText:replacementRange:)]);
        client.input = (id<NSTextInputClient>)responder;
        VERIFY(ReadEditor(view, client, NO));
        VERIFY(client.selectedRange.location == 0 && client.selectedRange.length == 0);
        TestCompositionEngine *engine = [[TestCompositionEngine alloc] init];
        for (const char *key = "lambda"; *key; ++key) {
            VERIFY(Type(engine, client, *key, 0));
            VERIFY(ReadEditor(view, client, YES));
        }
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'AWS Lambda'"));
        VERIFY(Type(engine, client, NSF6FunctionKey, 0));
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'Lambda'"));
        VERIFY(Type(engine, client, NSF7FunctionKey, 0));
        VERIFY(Type(engine, client, 'd', 0) && Type(engine, client, 'e', 0));
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'AWS Lambdaで' && "
                               "document.getElementById('hostStatus').textContent === '変換中です'"));
        VERIFY(Type(engine, client, 13, 0));
        VERIFY(ReadEditor(view, client, NO));
        VERIFY(!Type(engine, client, 13, 0));
        VERIFY(WebCheck(view, @"document.getElementById('hostStatus').textContent.includes('一致を確認')"));
        VERIFY(Type(engine, client, 'x', 0));
        VERIFY(ReadEditor(view, client, YES));
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'AWS Lambdaでx'"));
        VERIFY(Type(engine, client, 27, 0));
        VERIFY(ReadEditor(view, client, NO));
        VERIFY(WebCheck(view, @"document.getElementById('editor').value === 'AWS Lambdaで'"));
        puts("WKWebView textarea: marked text, candidates, composition events, commit and cancel passed");
    } @finally {
        [window close];
    }
    return 0;
}
