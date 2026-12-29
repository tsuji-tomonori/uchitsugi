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
int main(int argc, const char **argv) {
    @autoreleasepool {
        TEST(argc == 2 || argc == 3);
        [NSApplication sharedApplication];
        NSFileManager *manager = NSFileManager.defaultManager;
        NSURL *bundle = [NSURL fileURLWithPath:[NSString stringWithUTF8String:argv[1]] isDirectory:YES];
        TEST(OurApp(bundle));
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
            @try {
                TEST(!Apply(Install, bundle, folder, YES));
                TEST(Enabled() && OurApp(installed));
                TEST(!Apply(Install, bundle, folder, YES));
                TEST(Enabled() && OurApp(installed));
                TEST(SelectInstalled());
                TEST(!Apply(Stop, bundle, folder, YES));
                TEST(!Enabled() && !AnySourceWith(kTISPropertyInputSourceIsSelected));
                TEST(OurApp(installed));
                TEST(!Apply(Remove, bundle, folder, YES));
                TEST(!Enabled() && ![manager fileExistsAtPath:installed.path]);
                puts("TIS install, enable, upgrade, select, switch back, disable and remove passed");
            } @finally {
                if (OurApp(installed)) Apply(Remove, bundle, folder, YES);
            }
        }
        return 0;
    }
}
