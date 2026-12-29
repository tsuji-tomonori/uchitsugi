// Offline, per-user installer. No authorization helper, network, shell, or login item.
#import <Cocoa/Cocoa.h>
#import <Carbon/Carbon.h>
#import <sys/stat.h>
#import <stdio.h>
#import <unistd.h>

static NSString *const InputID = @"local.uchitsugi.inputmethod.Uchitsugi";
static NSString *const AppName = @"Uchitsugi.app";

static NSURL *InputFolder(void) {
    return [[NSFileManager.defaultManager URLsForDirectory:NSLibraryDirectory
        inDomains:NSUserDomainMask].firstObject URLByAppendingPathComponent:@"Input Methods"
        isDirectory:YES];
}

static NSURL *Payload(NSBundle *setup) {
    NSURL *app = [setup URLForAuxiliaryExecutable:@"Uchitsugi.app"];
    return app ?: [setup.bundleURL URLByAppendingPathComponent:@"Contents/Helpers/Uchitsugi.app"
                                                  isDirectory:YES];
}

static BOOL RegularDirectory(NSURL *url) {
    struct stat info;
    return lstat(url.fileSystemRepresentation, &info) == 0 && S_ISDIR(info.st_mode);
}

static BOOL OurApp(NSURL *app) {
    if (!RegularDirectory(app)) return NO;
    NSURL *contents = [app URLByAppendingPathComponent:@"Contents" isDirectory:YES];
    if (!RegularDirectory(contents)) return NO;
    NSDictionary *info = [NSDictionary dictionaryWithContentsOfURL:
        [contents URLByAppendingPathComponent:@"Info.plist"]];
    return [info[@"CFBundleIdentifier"] isEqual:InputID] &&
           [info[@"CFBundleExecutable"] isEqual:@"Uchitsugi"];
}

static NSArray *Sources(void) {
    NSDictionary *filter = @{(__bridge NSString *)kTISPropertyBundleID: InputID};
    return CFBridgingRelease(TISCreateInputSourceList((__bridge CFDictionaryRef)filter, true)) ?: @[];
}

static BOOL Has(TISInputSourceRef source, CFStringRef field) {
    CFBooleanRef value = TISGetInputSourceProperty(source, field);
    return value && CFBooleanGetValue(value);
}

// An accepted TIS request can precede the change in the system's source list.
// Re-read the list after notifications rather than relying on a cached source.
static BOOL AnySourceWith(CFStringRef field) {
    for (id ref in Sources())
        if (Has((__bridge TISInputSourceRef)ref, field)) return YES;
    return NO;
}

static BOOL WaitFor(CFStringRef field, BOOL value) {
    for (int n = 0; n < 50; ++n) {
        if (AnySourceWith(field) == value) return YES;
        [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.1]];
    }
    return AnySourceWith(field) == value;
}

static BOOL Disable(void) {
    for (id ref in Sources()) {
        TISInputSourceRef input = (__bridge TISInputSourceRef)ref;
        if (Has(input, kTISPropertyInputSourceIsSelected)) {
            TISInputSourceRef fallback = TISCopyCurrentASCIICapableKeyboardLayoutInputSource();
            if (!fallback) return NO;
            OSStatus status = TISSelectInputSource(fallback);
            CFRelease(fallback);
            if (status != noErr || !WaitFor(kTISPropertyInputSourceIsSelected, NO)) return NO;
        }
    }
    for (id ref in Sources()) {
        TISInputSourceRef input = (__bridge TISInputSourceRef)ref;
        if (Has(input, kTISPropertyInputSourceIsEnabled) &&
            TISDisableInputSource(input) != noErr) return NO;
    }
    return WaitFor(kTISPropertyInputSourceIsEnabled, NO);
}

// Registration and the user's choice to enable a third-party keyboard are
// separate. A successful TISEnableInputSource call does not imply consent.
// Never edit the user's input-source preference files to force activation.
static BOOL Registered(void) {
    for (id ref in Sources()) {
        TISInputSourceRef source = (__bridge TISInputSourceRef)ref;
        NSString *identifier = (__bridge NSString *)TISGetInputSourceProperty(
            source, kTISPropertyInputSourceID);
        if ([identifier isEqual:InputID] && Has(source, kTISPropertyInputSourceIsSelectCapable))
            return YES;
    }
    return NO;
}

// Show installation and TIS separately. A registered third-party source
// can still require an explicit choice by the user in System Settings.
static NSString *SourceStatus(NSURL *app) {
    if (!OurApp(app)) {
        struct stat info;
        if (lstat(app.fileSystemRepresentation, &info) == 0)
            return @"インストール先に別の項目があります。";
        return @"このユーザーにはまだインストールされていません。";
    }
    if (!Registered())
        return @"配置済みです。入力ソースの登録を確認できません。ログインし直してください。";
    if (!AnySourceWith(kTISPropertyInputSourceIsEnabled))
        return @"登録済み・無効です。使うにはキーボード設定の入力ソースから「打継」を追加します。";
    if (AnySourceWith(kTISPropertyInputSourceIsSelected))
        return @"打継が選択されています。";
    return @"打継は有効です。入力メニューから選べます。";
}

static BOOL Register(NSURL *app) {
    OSStatus result = TISRegisterInputSource((__bridge CFURLRef)app);
    for (int n = 0; n < 50 && !Registered(); ++n)
        [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.1]];
    if (!Registered()) {
        fprintf(stderr, "TIS registration %d, matching sources %lu\n",
            (int)result, (unsigned long)Sources().count);
        return NO;
    }
    for (id ref in Sources()) {
        TISInputSourceRef source = (__bridge TISInputSourceRef)ref;
        if (!Has(source, kTISPropertyInputSourceIsEnabled) &&
            Has(source, kTISPropertyInputSourceIsEnableCapable)) {
            OSStatus status = TISEnableInputSource(source);
            if (status == noErr) WaitFor(kTISPropertyInputSourceIsEnabled, YES);
#ifdef UCHI_SETUP_TEST
            fprintf(stderr, "TIS enable returned %d, enabled=%d\n", (int)status,
                AnySourceWith(kTISPropertyInputSourceIsEnabled));
#endif
        }
    }
    return Registered();
}

static BOOL StopApp(NSURL *app) {
    for (NSRunningApplication *process in
            [NSRunningApplication runningApplicationsWithBundleIdentifier:InputID]) {
        if (![process.bundleURL.URLByResolvingSymlinksInPath.path
                isEqual:app.URLByResolvingSymlinksInPath.path]) continue;
        if (!process.terminated && ![process terminate]) return NO;
        for (int n = 0; n < 30 && !process.terminated; ++n)
            [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.1]];
        if (!process.terminated) return NO;
    }
    return YES;
}

static NSString *const SwitchFirst =
    @"メニューバーで別の入力ソースを選び、書類を保存してから再度お試しください。"
     "終了できないときはログアウトしてからログインし直してください。";
static NSString *const Collision =
    @"同じ場所に別の項目があります。内容を保護するため処理を中止しました。";

typedef NS_ENUM(NSInteger, Operation) { Install, Stop, Remove };

// Returns nil on success. The staging directory and the old bundle share a volume.
// A single exclusive rename or exchange publishes the fully copied application.
static NSString *Apply(Operation action, NSURL *payload, NSURL *folder, BOOL system) {
    NSFileManager *fm = NSFileManager.defaultManager;
    NSURL *dest = [folder URLByAppendingPathComponent:AppName isDirectory:YES];
    NSError *error = nil;
    if (action == Install && ![fm createDirectoryAtURL:folder withIntermediateDirectories:YES
                                           attributes:nil error:&error]) return error.localizedDescription;
    if (!RegularDirectory(folder)) return Collision;
    struct stat st;
    BOOL exists = lstat(dest.fileSystemRepresentation, &st) == 0;
    if (!exists && errno != ENOENT) return Collision;
    if (exists && (!OurApp(dest) || st.st_uid != getuid())) return Collision;
    if (action != Install) {
        if (system && (!Disable() || (exists && !StopApp(dest)))) return SwitchFirst;
        if (action == Remove && exists && ![fm removeItemAtURL:dest error:&error])
            return error.localizedDescription;
        return nil;
    }
    if (!OurApp(payload)) return @"セットアップ内の打継アプリを確認できませんでした。";
    NSURL *stage = [folder URLByAppendingPathComponent:
        [@".uchitsugi-" stringByAppendingString:NSUUID.UUID.UUIDString] isDirectory:YES];
    if (![fm createDirectoryAtURL:stage withIntermediateDirectories:NO
                       attributes:@{NSFilePosixPermissions:@0700} error:&error])
        return error.localizedDescription;
    NSURL *fresh = [stage URLByAppendingPathComponent:AppName isDirectory:YES];
    BOOL cleanup = YES;
    @try {
        if (![fm copyItemAtURL:payload toURL:fresh error:&error]) return error.localizedDescription;
        if (!OurApp(fresh)) return Collision;
        if (system && exists && (!Disable() || !StopApp(dest))) return SwitchFirst;
        unsigned int flags = exists ? RENAME_SWAP : RENAME_EXCL;
        if (renamex_np(fresh.fileSystemRepresentation, dest.fileSystemRepresentation, flags)) {
            if (system && exists) Register(dest);
            return @"打継の配置に失敗しました。以前のファイルは残っています。";
        }
        if (system && !Register(dest)) {
            // Roll back to a working previous installation on a failed update.
            if (exists) {
                if (renamex_np(fresh.fileSystemRepresentation, dest.fileSystemRepresentation, RENAME_SWAP)) {
                    cleanup = NO;
                    return [@"旧版を退避しました。保存先は " stringByAppendingString:stage.path];
                }
                Register(dest);
                return @"新しい入力ソースを登録できなかったため旧版のファイルに戻しました。";
            }
            return @"アプリを配置しましたが入力ソースを有効にできませんでした。"
                    "ログインし直し、キーボード設定の入力ソースで「打継」を追加してください。";
        }
        return nil;
    } @finally {
        if (cleanup) [fm removeItemAtURL:stage error:NULL];
    }
}

#ifdef UCHI_SETUP_TEST
#include "SetupTest.inc"
#else
static void Notice(NSString *title, NSString *detail, BOOL problem) {
    NSAlert *alert = [NSAlert new];
    alert.alertStyle = problem ? NSAlertStyleWarning : NSAlertStyleInformational;
    alert.messageText = title;
    alert.informativeText = detail;
    [alert addButtonWithTitle:@"閉じる"];
    [alert runModal];
}

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        [NSApp activateIgnoringOtherApps:YES];
        NSAlert *menu = [NSAlert new];
        menu.messageText = @"打継  0.2.0";
        NSURL *app = [InputFolder() URLByAppendingPathComponent:AppName isDirectory:YES];
        menu.informativeText = [NSString stringWithFormat:@"%@\n\nこのユーザーの「ライブラリ ＞ Input Methods」に導入します。"
            "更新・停止・削除の前に、入力中の文字を確定し、別の入力ソースを選んでください。", SourceStatus(app)];
        [menu addButtonWithTitle:@"インストール・更新"];
        [menu addButtonWithTitle:@"無効にする"];
        [menu addButtonWithTitle:@"アンインストール"];
        [menu addButtonWithTitle:@"キャンセル"].keyEquivalent = @"\033";
        NSInteger selected = [menu runModal] - NSAlertFirstButtonReturn;
        if (selected < Install || selected > Remove) return 0;
        if (selected == Remove) {
            NSAlert *confirm = [NSAlert new];
            confirm.messageText = @"打継を入力ソースから外してアプリを削除しますか？";
            confirm.informativeText = @"ほかの入力ソースは削除しません。";
            [confirm addButtonWithTitle:@"キャンセル"];
            [confirm addButtonWithTitle:@"削除する"];
            if ([confirm runModal] != NSAlertSecondButtonReturn) return 0;
        }
        NSURL *payload = Payload(NSBundle.mainBundle);
        NSString *error = Apply((Operation)selected, payload, InputFolder(), YES);
        if (error) Notice(@"打継セットアップ", error, YES);
        else if (selected == Install && !AnySourceWith(kTISPropertyInputSourceIsEnabled))
            Notice(@"打継を登録しました。入力ソースに追加してください",
                @"システム設定 ＞ キーボード ＞ テキスト入力 ＞ 編集 ＞ ＋ ＞ 日本語 で「打継」を追加し、"
                 "入力メニューから選びます。一覧にない場合はログインし直してください。", NO);
        else if (selected == Install) Notice(@"打継を有効にしました",
            @"入力メニューから「打継」を選び、テキストエディットで lambda と入力してください。"
             "Enter で確定、Esc で取消です。元に戻すには別の入力ソースを選びます。", NO);
        else if (selected == Stop) Notice(@"打継を無効にしました",
            @"再開するときは「インストール・更新」を選んでください。", NO);
        else Notice(@"打継を削除しました",
            @"入力メニューに残る場合はログアウトしてからログインし直してください。", NO);
        return error ? 1 : 0;
    }
}
#endif
