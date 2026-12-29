// Run as the interactive user, never as a service. Touch only our own TIP.
#include "profile.hpp"
#include <cwchar>
#include <cstring>

using namespace uchitsugi;

// Ask TSF for this profile only. This does not activate a keyboard, create
// a text service, or read a document in the foreground application.
enum class ProfileState : int { Enabled = 0, Disabled = 3, Unknown = 4 };

static ProfileState ReadProfile() {
    ComPtr<ITfInputProcessorProfiles> profiles;
    if (FAILED(CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr, CLSCTX_INPROC_SERVER,
                                IID_PPV_ARGS(&profiles)))) return ProfileState::Unknown;
    BSTR description = nullptr;
    HRESULT found = profiles->GetLanguageProfileDescription(kService, kJapanese, kProfile, &description);
    bool registered = found == S_OK && description && !wcscmp(description, kName);
    SysFreeString(description);
    BOOL enabled = FALSE;
    if (!registered || profiles->IsEnabledLanguageProfile(kService, kJapanese, kProfile, &enabled) != S_OK)
        return ProfileState::Unknown;
    return enabled ? ProfileState::Enabled : ProfileState::Disabled;
}

static ProfileState Status() {
    if (FAILED(CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED))) return ProfileState::Unknown;
    ProfileState state = ReadProfile();
    CoUninitialize();
    return state;
}

static void Explain(ProfileState state) {
    const wchar_t *text = state == ProfileState::Enabled ?
        L"このユーザーで打継は有効です。\nWindows + Space で「打継」を選び、通常の文章欄で lambda と入力してください。\n"
        L"一時停止は Windows + Space で元の入力方式に戻します。" :
        state == ProfileState::Disabled ?
        L"打継は登録済みで、このユーザーでは無効です。\n使うにはスタート → Uchitsugi → 打継を有効にする を選びます。" :
        L"打継の登録状態を確認できませんでした。\n日本語の言語オプションを確認し、必要ならセットアップを再実行してください。";
    MessageBoxW(nullptr, text, kName, MB_OK | (state == ProfileState::Unknown ? MB_ICONWARNING : MB_ICONINFORMATION));
}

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
    if (!wcscmp(options, L"--status") || !wcscmp(options, L"--status-quiet")) {
        ProfileState state = Status();
        if (!wcscmp(options, L"--status")) Explain(state);
        return static_cast<int>(state);
    }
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
