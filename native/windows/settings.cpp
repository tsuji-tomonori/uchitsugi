// Run as the interactive user, never as a service. Touch only our own TIP.
#include "profile.hpp"
#include <cwchar>
#include <cstring>

using namespace uchitsugi;
static bool Configure(bool enable) {
    wchar_t service[40]{}, profile[40]{}, tip[96]{};
    if (!StringFromGUID2(kService, service, 40) || !StringFromGUID2(kProfile, profile, 40))
        return false;
    if (swprintf_s(tip, L"0x%04X:%s%s", kJapanese, service, profile) < 0) return false;
    HMODULE input = LoadLibraryExW(L"input.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!input) return false;
    using Install = BOOL (WINAPI *)(LPCWSTR, DWORD);
    Install install = nullptr;
    auto address = GetProcAddress(input, "InstallLayoutOrTip");
    static_assert(sizeof(address) == sizeof(install));
    std::memcpy(&install, &address, sizeof(install));
    constexpr DWORD uninstall = 1; // ILOT_UNINSTALL. Never set ILOT_DEFPROFILE.
    bool done = install && install(tip, enable ? 0 : uninstall);
    FreeLibrary(input);
    return done;
}

int WINAPI wWinMain(HINSTANCE, HINSTANCE, PWSTR options, int) {
    bool enable = !wcscmp(options, L"--enable") || !wcscmp(options, L"--enable-quiet");
    bool disable = !wcscmp(options, L"--disable") || !wcscmp(options, L"--disable-quiet");
    if (!enable && !disable) return 2;
    bool done = Configure(enable);
    if (!wcsstr(options, L"-quiet")) {
        const wchar_t *text = done ? (enable ?
            L"打継を追加しました。Windows + Space で選んでください。" :
            L"打継を入力ソースから外しました。") :
            L"キーボードの設定を変更できませんでした。日本語の言語オプションを確認してください。";
        MessageBoxW(nullptr, text, kName, MB_OK | (done ? MB_ICONINFORMATION : MB_ICONWARNING));
    }
    return done ? 0 : 1;
}
