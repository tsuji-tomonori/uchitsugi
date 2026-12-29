// Companion to Editor.cs, built on the disposable Windows runner only.
// Use the WPF thread's real TSF manager. No hooks, SendInput or global profile.
#include "../../native/windows/keyboard.hpp"
#include <cstdio>
#include <cstring>
using namespace uchitsugi;

static HRESULT WpfManager(ITfThreadMgr **manager) {
    HMODULE library = GetModuleHandleW(L"msctf.dll");
    if (!library) return E_UNEXPECTED;
    using Get = HRESULT (WINAPI *)(ITfThreadMgr **);
    Get get = nullptr;
    auto entry = GetProcAddress(library, "TF_GetThreadMgr");
    static_assert(sizeof(entry) == sizeof(get));
    std::memcpy(&get, &entry, sizeof(get));
    return get ? get(manager) : E_NOINTERFACE;
}

extern "C" __declspec(dllexport) HRESULT ChooseKeyboard() {
    ComPtr<ITfInputProcessorProfileMgr> profiles;
    HRESULT hr = CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr, CLSCTX_INPROC_SERVER,
                                  IID_PPV_ARGS(&profiles));
    if (FAILED(hr)) return hr;
    return profiles->ActivateProfile(TF_PROFILETYPE_INPUTPROCESSOR, kJapanese,
        kService, kProfile, nullptr, TF_IPPMF_FORPROCESS | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE);
}

extern "C" __declspec(dllexport) int EditorKey(UINT vk) {
    ComPtr<ITfThreadMgr> manager;
    ComPtr<ITfKeystrokeMgr> keys;
    if (WpfManager(&manager) != S_OK || !manager || manager.As(&keys) != S_OK) return -1;
    CLSID tip{};
    if (keys->GetForeground(&tip) != S_OK || tip != kService) return -2;
    ComPtr<ITfDocumentMgr> document;
    ComPtr<ITfContext> context;
    if (manager->GetFocus(&document) != S_OK || !document ||
        document->GetTop(&context) != S_OK || !context) return -3;
    if (!vk) return 1;
    const LPARAM scan = (MapVirtualKeyW(vk, MAPVK_VK_TO_VSC) << 16) | 1;
    BOOL handled = FALSE;
    if (keys->TestKeyDown(vk, scan, &handled) != S_OK) return -4;
    if (!handled) {
        std::printf("WPF key passed through, disabled=%d empty=%d\n",
            Disabled(context.Get(), GUID_COMPARTMENT_KEYBOARD_DISABLED),
            Disabled(context.Get(), GUID_COMPARTMENT_EMPTYCONTEXT));
        return 0;
    }
    if (keys->KeyDown(vk, scan, &handled) != S_OK) return -5;
    return handled ? 1 : -6;
}
