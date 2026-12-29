// Exercise the installed class and a real thread manager in a disposable user.
#include "keyboard.hpp"
#include "fixture.hpp"
#include <richedit.h>
#include <initguid.h>
#include "tsf.hpp"
#include <cstdio>
#define CHECK(x) do { const HRESULT h = (x); if (h != S_OK) { \
    std::fprintf(stderr, "%s = 0x%08lx\n", #x, h); return 1; } } while(false)
using namespace uchitsugi;

static void PumpMessages(DWORD milliseconds) {
    const ULONGLONG end = GetTickCount64() + milliseconds;
    do {
        MSG msg{};
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        MsgWaitForMultipleObjects(0, nullptr, FALSE, 20, QS_ALLINPUT);
    } while (GetTickCount64() < end);
}

static int Probe(bool removed) {
    ComPtr<ITfInputProcessorProfileMgr> profiles;
    CHECK(CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr, CLSCTX_INPROC_SERVER,
                           IID_PPV_ARGS(&profiles)));
    TF_INPUTPROCESSORPROFILE profile{};
    HRESULT found = profiles->GetProfile(TF_PROFILETYPE_INPUTPROCESSOR, kJapanese,
                                          kService, kProfile, nullptr, &profile);
    ComPtr<ITfTextInputProcessorEx> service;
    HRESULT instance = CoCreateInstance(kService, nullptr, CLSCTX_INPROC_SERVER,
                                         IID_PPV_ARGS(&service));
    ComPtr<ITfInputProcessorProfiles> store;
    CHECK(profiles.As(&store));
    BSTR name = nullptr;
    const HRESULT description = store->GetLanguageProfileDescription(kService, kJapanese, kProfile, &name);
    const bool named = description == S_OK && name && wcscmp(name, kName) == 0;
    SysFreeString(name);
    BOOL enabled = FALSE;
    const HRESULT available = store->IsEnabledLanguageProfile(kService, kJapanese, kProfile, &enabled);
    std::printf("GetProfile 0x%08lx, COM 0x%08lx, description 0x%08lx, enabled 0x%08lx (%d)\n",
        found, instance, description, available, enabled);
    if (removed) {
        if (description == S_OK || found == S_OK || instance != REGDB_E_CLASSNOTREG) {
            std::fprintf(stderr, "Profile or class left registered: 0x%08lx 0x%08lx\n", found, instance);
            return 1;
        }
        return 0;
    }
    CHECK(instance);
    CHECK(description);
    if (!named) return 2;
    if (found == S_OK && (profile.clsid != kService || profile.guidProfile != kProfile)) return 2;
    if (found != S_OK) {
        // ProfileMgr reports only available profiles on some Server images.
        // Verify the language store directly even with no Japanese layout active.
        CHECK(available);
        if (!enabled) return 8;
    }
    ComPtr<ITfKeyEventSink> sink;
    CHECK(service.As(&sink));
    ComPtr<ITfThreadMgr> manager;
    CHECK(CoCreateInstance(CLSID_TF_ThreadMgr, nullptr, CLSCTX_INPROC_SERVER,
                           IID_PPV_ARGS(&manager)));
    TfClientId application = TF_CLIENTID_NULL, id = TF_CLIENTID_NULL;
    CHECK(manager->Activate(&application));
    // AdviseKeyEventSink must use the TIP's client ID, not the editor's ID.
    ComPtr<ITfClientId> ids;
    CHECK(manager.As(&ids));
    CHECK(ids->GetClientId(kService, &id));
    CHECK(service->ActivateEx(manager.Get(), id, TF_TMF_SECUREMODE));
    BOOL eaten = TRUE;
    CHECK(sink->OnKeyDown(nullptr, 'A', 0, &eaten));
    if (eaten) return 3;
    CHECK(service->Deactivate());
    ComPtr<ITfSource> events;
    ComPtr<ITfKeystrokeMgr> shortcuts;
    ComPtr<ITfThreadMgrEventSink> observer;
    CHECK(manager.As(&events));
    CHECK(manager.As(&shortcuts));
    CHECK(service.As(&observer));
    DWORD cookie = TF_INVALID_COOKIE;
    CHECK(events->AdviseSink(IID_ITfThreadMgrEventSink, observer.Get(), &cookie));
    CHECK(events->UnadviseSink(cookie));
    std::printf("app=%lu tip=%lu\n", application, id);
    // Ask TSF to activate the installed TIP for this process only. A headless
    // Server runner can have no Japanese layout in its list of user languages.
    HMODULE richEdit = LoadLibraryExW(L"msftedit.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!richEdit) return 14;
    HWND edit = CreateWindowExW(0, MSFTEDIT_CLASS, L"", WS_OVERLAPPEDWINDOW | ES_MULTILINE,
        0, 0, 360, 100, nullptr, nullptr, GetModuleHandleW(nullptr), nullptr);
    if (!edit) return 14;
    SendMessageW(edit, EM_SETEDITSTYLE, SES_USECTF, SES_USECTF);
    ShowWindow(edit, SW_SHOW);
    SetFocus(edit);
    PumpMessages(250);
    CLSID foreground{};
    HRESULT status = E_FAIL;
    HRESULT active = E_FAIL;
    TF_INPUTPROCESSORPROFILE current{};
    for (int i = 0; i < 4; ++i) {
        if (active != S_OK)
            active = profiles->ActivateProfile(TF_PROFILETYPE_INPUTPROCESSOR, kJapanese,
                kService, kProfile, nullptr, TF_IPPMF_FORPROCESS | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE);
        PumpMessages(300);
        status = shortcuts->GetForeground(&foreground);
        if (status == S_OK && foreground == kService) break;
    }
    const HRESULT queried = profiles->GetActiveProfile(GUID_TFCAT_TIP_KEYBOARD, &current);
    std::printf("ActivateProfile 0x%08lx, GetForeground 0x%08lx, TIP %08lx, current 0x%08lx %08lx\n",
        active, status, foreground.Data1, queried, current.clsid.Data1);
    if (status == S_OK && foreground == kService) {
        std::puts("TSF selected the installed Japanese profile and foreground key sink");
        // Send only synthetic ASCII to our own Edit control; never inject
        // keystrokes into the desktop or dispatch to another application.
        ComPtr<ITfDocumentMgr> doc;
        ComPtr<ITfContext> ctx;
        if (::GetFocus() == edit && manager->GetFocus(&doc) == S_OK && doc &&
            doc->GetTop(&ctx) == S_OK && ctx) {
            ComPtr<ITfContextView> view;
            HWND host = nullptr;
            if (ctx->GetActiveView(&view) == S_OK && view) view->GetWnd(&host);
            TF_STATUS flags{};
            ctx->GetStatus(&flags);
            std::printf("RichEdit matches %d disabled %d empty %d scope %d status %lx/%lx\n",
                host == edit, Disabled(ctx.Get(), GUID_COMPARTMENT_KEYBOARD_DISABLED),
                Disabled(ctx.Get(), GUID_COMPARTMENT_EMPTYCONTEXT),
                ScopeSession::Allowed(ctx.Get(), application), flags.dwDynamicFlags, flags.dwStaticFlags);
            BOOL handled = FALSE;
            for (const char *k = "LAMBDADE"; *k; ++k) {
                const LPARAM scan = (MapVirtualKeyW(*k, MAPVK_VK_TO_VSC) << 16) | 1;
                CHECK(shortcuts->TestKeyDown(*k, scan, &handled));
                if (!handled) {
                    std::fprintf(stderr, "RichEdit preflight rejected synthetic key %c\n", *k);
                    break;
                }
                CHECK(shortcuts->KeyDown(*k, scan, &handled));
                if (!handled) {
                    std::fprintf(stderr, "RichEdit declined synthetic key %c\n", *k);
                    return 15;
                }
            }
            if (handled) {
                CHECK(shortcuts->KeyDown(VK_RETURN, 1, &handled));
                wchar_t text[80]{};
                GetWindowTextW(edit, text, 80);
                if (!handled || wcscmp(text, L"AWS Lambdaで")) {
                    std::fprintf(stderr, "Expected one confirmation in RichEdit, observed length %zu\n", wcslen(text));
                    return 16;
                }
                std::puts("Native Edit received and confirmed AWS Lambda with a Japanese particle");
            } else {
                return 17;
            }
        } else {
            return 18;
        }
    } else {
        std::fprintf(stderr, "TSF did not select the registered keyboard after activation\n");
        return 9;
    }
    DestroyWindow(edit);
    FreeLibrary(richEdit);

    // Always exercise the same deterministic callback contract, including
    // the case in which TSF denies a foreground sink for a different client.
    auto test = Microsoft::WRL::Make<TestManager>(events.Get(), id);
    if (!test) return 10;
    if (SUCCEEDED(service->Activate(test.Get(), application)) ||
        test->keyboard || test->cookie != TF_INVALID_COOKIE) return 11;
    CHECK(service->Activate(test.Get(), id));
    if (test->keyboard.Get() != sink.Get() || test->cookie == TF_INVALID_COOKIE) return 12;
    CHECK(test->keyboard->OnTestKeyDown(nullptr, 'A', 0, &eaten));
    if (eaten) return 4;
    CHECK(test->keyboard->OnKeyUp(nullptr, 'A', 0, &eaten));
    if (eaten) return 5;
    CHECK(service->Deactivate());
    if (test->keyboard || test->cookie != TF_INVALID_COOKIE) return 13;
    CHECK(manager->Deactivate());
    BYTE keys[256]{};
    if (Translate(VK_RETURN, 0, keys, false) || Translate(VK_RETURN, 0, keys, true) != UCHI_ENTER ||
        Translate(VK_F10, 0, keys, true) != UCHI_RAW) return 6;
    keys[VK_CONTROL] = 0x80;
    if (Translate('V', 0, keys, true)) return 7;
    std::puts("COM profile, TSF subscriptions with test dispatcher and shortcut checks passed");
    return 0;
}
int main(int argc, char **) {
    CHECK(CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED));
    const int result = Probe(argc > 1);
    CoUninitialize();
    return result;
}
