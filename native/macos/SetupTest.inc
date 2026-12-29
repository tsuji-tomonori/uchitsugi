// Built only as a separate test binary. Never ship the system test entry point.
#define TEST(expr) do { if (!(expr)) { fprintf(stderr, "Setup check at %d: %s\n", __LINE__, #expr); \
    return 1; } } while (0)
static BOOL Enabled(void) {
    return AnySourceWith(kTISPropertyInputSourceIsEnabled);
}
static BOOL SelectInstalled(void) {
    for (id ref in Sources()) {
        TISInputSourceRef source = (__bridge TISInputSourceRef)ref;
        if (!Has(source, kTISPropertyInputSourceIsSelectCapable)) continue;
        OSStatus status = TISSelectInputSource(source);
        if (status == noErr && WaitFor(kTISPropertyInputSourceIsSelected, YES)) return YES;
        fprintf(stderr, "Input source selection request returned %d\n", (int)status);
    }
    return NO;
}
// Start the installed release executable itself. IMKServer initialization
// failure terminates the application before it enters the run loop.
static BOOL ServerStarts(NSURL *app) {
    NSTask *task = [NSTask new];
    task.executableURL = [app URLByAppendingPathComponent:@"Contents/MacOS/Uchitsugi"];
    if (![task launchAndReturnError:NULL]) return NO;
    [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:1.5]];
    if (!task.running) return NO;
    [task terminate];
    [task waitUntilExit];
    return YES;
}

int main(int argc, const char **argv) {
    @autoreleasepool {
        TEST(argc == 2 || argc == 3);
        [NSApplication sharedApplication];
        NSFileManager *manager = NSFileManager.defaultManager;
        NSBundle *setup = [NSBundle bundleWithPath:[NSString stringWithUTF8String:argv[1]].stringByStandardizingPath];
        TEST([setup.bundleIdentifier isEqual:@"local.uchitsugi.Setup"]);
        NSURL *bundle = Payload(setup);
        TEST(bundle && OurApp(bundle));
        NSURL *tmp = [manager.temporaryDirectory URLByAppendingPathComponent:NSUUID.UUID.UUIDString
                                                                  isDirectory:YES];
        NSURL *dest = [tmp URLByAppendingPathComponent:AppName isDirectory:YES];
        @try {
            TEST(!Apply(Install, bundle, tmp, NO));
            TEST(OurApp(dest));
            TEST(!Apply(Install, bundle, tmp, NO));
            TEST(!Apply(Stop, bundle, tmp, NO) && OurApp(dest));
            TEST(!Apply(Remove, bundle, tmp, NO) && !OurApp(dest));
            TEST(!Apply(Remove, bundle, tmp, NO));
            TEST([manager createDirectoryAtURL:dest withIntermediateDirectories:NO attributes:nil error:NULL]);
            TEST([SourceStatus(dest) containsString:@"別の項目"]);
            TEST(Apply(Install, bundle, tmp, NO) && Apply(Remove, bundle, tmp, NO));
            TEST([manager removeItemAtURL:dest error:NULL]);
            TEST([manager createSymbolicLinkAtURL:dest withDestinationURL:bundle error:NULL]);
            TEST(Apply(Install, bundle, tmp, NO) && Apply(Remove, bundle, tmp, NO) && OurApp(bundle));
            puts("Setup file operations and collision checks passed");
        } @finally {
            [manager removeItemAtURL:tmp error:NULL];
        }
        if (argc == 3) {
            NSDictionary *env = NSProcessInfo.processInfo.environment;
            TEST(!strcmp(argv[2], "--hosted-runner"));
            TEST([env[@"GITHUB_ACTIONS"] isEqual:@"true"] &&
                 [env[@"RUNNER_ENVIRONMENT"] isEqual:@"github-hosted"]);
            NSURL *folder = InputFolder();
            NSURL *installed = [folder URLByAppendingPathComponent:AppName isDirectory:YES];
            TEST(![manager fileExistsAtPath:installed.path] && !Enabled());
            TEST([SourceStatus(installed) containsString:@"まだインストールされていません"]);
            @try {
                TEST(!Apply(Install, bundle, folder, YES));
                TEST(Registered() && OurApp(installed));
                NSString *bom = @"Contents/Resources/NOTICES/uchitsugi.cdx.json";
                NSData *expected = [NSData dataWithContentsOfURL:[bundle URLByAppendingPathComponent:bom]];
                NSData *actual = [NSData dataWithContentsOfURL:[installed URLByAppendingPathComponent:bom]];
                TEST(expected.length && [expected isEqualToData:actual]);
                TEST(ServerStarts(installed));
                puts("Installed InputMethodKit server started");
                TEST(!Apply(Install, bundle, folder, YES));
                TEST(Registered() && OurApp(installed));
                BOOL enabled = Enabled();
                if (enabled) {
                    TEST(SelectInstalled());
                    TEST([SourceStatus(installed) containsString:@"選択されています"]);
                }
                else puts("User action required in System Settings. Automatic enable and selection unverified.");
                TEST(!Apply(Stop, bundle, folder, YES));
                TEST(!Enabled() && !AnySourceWith(kTISPropertyInputSourceIsSelected));
                TEST([SourceStatus(installed) containsString:@"登録済み・無効"]);
                TEST(OurApp(installed));
                TEST(!Apply(Remove, bundle, folder, YES));
                TEST(!Enabled() && ![manager fileExistsAtPath:installed.path]);
                TEST([SourceStatus(installed) containsString:@"まだインストールされていません"]);
                if (enabled) puts("TIS enable, select, switch back and disable passed");
                puts("TIS registration, upgrade, disabled state and removal passed");
            } @finally {
                if (OurApp(installed)) Apply(Remove, bundle, folder, YES);
            }
        }
        return 0;
    }
}
