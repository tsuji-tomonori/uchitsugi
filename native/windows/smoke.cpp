// Exercise the installed class and a real thread manager in a disposable user.
#include "keyboard.hpp"
#include "fixture.hpp"
#include <richedit.h>
#include <initguid.h>
#include "tsf.hpp"
#include "textstore.hpp"
#include <cstdio>
#include <chrono>
#include <vector>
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

static ComPtr<ITfCandidateListUIElement> ActiveCandidates(ITfThreadMgr *manager) {
    ComPtr<ITfUIElementMgr> ui;
    ComPtr<IEnumTfUIElements> enumerator;
    if (manager->QueryInterface(IID_PPV_ARGS(&ui)) != S_OK ||
        ui->EnumUIElements(&enumerator) != S_OK || !enumerator) return {};
    ComPtr<ITfUIElement> element;
    ULONG count = 0;
    while (enumerator->Next(1, &element, &count) == S_OK && count && element) {
        ComPtr<ITfCandidateListUIElement> list;
        GUID name{};
        if (element->GetGUID(&name) == S_OK && name == kCandidateList &&
            element.As(&list) == S_OK) return list;
        element.Reset();
    }
    return {};
}

static bool CurrentCandidate(ITfCandidateListUIElement *list, const wchar_t *expected) {
    UINT count = 0, selected = 0, page = 1, pages = 0;
    if (!list || list->GetCount(&count) != S_OK || count != 3 ||
        list->GetSelection(&selected) != S_OK || selected != 0 ||
        list->GetPageIndex(&page, 1, &pages) != S_OK || page || pages != 1) return false;
    BSTR value = nullptr;
    bool same = list->GetString(selected, &value) == S_OK && value && !wcscmp(value, expected);
    SysFreeString(value);
    return same;
}

static int ExerciseEditor(HWND hwnd, ITfThreadMgr *manager, ITfKeystrokeMgr *keys,
                          TfClientId editor, InputScope scope) {
    ComPtr<ITfDocumentMgr> doc;
    ComPtr<ITfContext> ctx;
    TfEditCookie cookie{};
    auto store = Microsoft::WRL::Make<TestStore>(hwnd, scope);
    if (!store) return 19;
    CHECK(manager->CreateDocumentMgr(&doc));
    CHECK(doc->CreateContext(editor, 0, static_cast<ITextStoreACP *>(store.Get()), &ctx, &cookie));
    CHECK(doc->Push(ctx.Get()));
    CHECK(manager->SetFocus(doc.Get()));
    PumpMessages(50);
    ComPtr<ITfDocumentMgr> focused;
    CHECK(manager->GetFocus(&focused));
    if (focused.Get() != doc.Get()) return 20;
    const bool allowed = ScopeSession::Allowed(ctx.Get(), editor);
    std::printf("Editor scope=%d allowed=%d disabled=%d empty=%d queries=%d\n",
        scope, allowed, Disabled(ctx.Get(), GUID_COMPARTMENT_KEYBOARD_DISABLED),
        Disabled(ctx.Get(), GUID_COMPARTMENT_EMPTYCONTEXT), store->scopeChecks);
    if (allowed != (scope == IS_TEXT) || store->scopeChecks == 0) return 21;
    auto send = [&](WPARAM vk, bool expect) -> int {
        const LPARAM scan = (MapVirtualKeyW(static_cast<UINT>(vk), MAPVK_VK_TO_VSC) << 16) | 1;
        BOOL handled = FALSE;
        CHECK(keys->TestKeyDown(vk, scan, &handled));
        if (!!handled != expect) return 22;
        if (expect) {
            CHECK(keys->KeyDown(vk, scan, &handled));
            if (!handled) return 23;
        }
        return 0;
    };
    if (scope == IS_TEXT) {
        for (const char *k = "LAMBDADE"; *k; ++k) {
            const int rc = send(*k, true);
            if (rc) { std::fprintf(stderr,"Dispatcher rc=%d edits=%d\n",rc,store->edits); return rc; }
        }
        if (store->text != L"🙂AWS Lambdaで後" || store->started != 1 || store->ended) {
            std::fprintf(stderr,"Unexpected mark length %zu starts %d ends %d edits %d\n",
                store->text.size(), store->started, store->ended, store->edits);
            return 24;
        }
        if (send(VK_BACK, true) || send('E', true) || send(VK_F10, true) ||
            store->text != L"🙂lambdade後" || send(VK_F6, true) || send(VK_F7, true) ||
            store->text != L"🙂lambdade後" || send(VK_F10, true)) return 25;
        if (send(VK_RETURN, true) || send(VK_RETURN, false) || store->ended != 1) return 26;
        if (send('X', true) || send(VK_ESCAPE, true) || store->ended != 2) return 27;
        wchar_t text[80]{};
        GetWindowTextW(hwnd, text, 80);
        if (wcscmp(text, L"🙂AWS Lambdaで後")) return 28;
        const std::wstring prefix = L"🙂AWS Lambdaで";
        auto matches = [&](const wchar_t *middle) {
            return store->text == prefix + middle + L"後";
        };
        for (const char *k = "LAMDBA"; *k; ++k) if (send(*k, true)) return 30;
        if (!matches(L"AWS Lambda") || send(VK_F8, true) || !matches(L"lamdba") ||
            send(VK_F8, true) || !matches(L"AWS Lambda") || send(VK_ESCAPE, true)) return 31;
        for (const char *k = "LAMBDA"; *k; ++k) if (send(*k, true)) return 32;
        const auto previousEdits = store->edits;
        if (send(VK_F7, true) || previousEdits != store->edits || !matches(L"AWS Lambda")) return 40;
        HWND focusedBefore = GetFocus();
        if (ActiveCandidates(manager) || send(VK_F6, true) || !matches(L"Lambda")) return 33;
        auto first = ActiveCandidates(manager);
        if (!CurrentCandidate(first.Get(), L"Lambda") || GetFocus() != focusedBefore) return 37;
        BOOL shown = FALSE;
        CHECK(first->IsShown(&shown));
        std::printf("TSF current candidate verified, window=%d\n", shown);
        if (send(VK_F6, true) || !matches(L"lambda") ||
            !CurrentCandidate(ActiveCandidates(manager).Get(), L"lambda")) return 38;
        // Even if an editor keeps a reference, end-of-list releases its strings.
        UINT count = 3;
        CHECK(first->GetCount(&count));
        if (count || send('D', true) || ActiveCandidates(manager) || send('E', true) ||
            !matches(L"lambdaで") || send(VK_F7, true) || !matches(L"AWS Lambdaで")) return 39;
        if (send(VK_F9, true) || !matches(L"Lambdaで") || send(VK_F9, true) ||
            !matches(L"AWS Lambdaで") || send(VK_ESCAPE, true)) return 34;
        std::puts("Real TSF: mark, F6-F10, confirm once, cancel and exclusion checks in editor");
        // Send only to the test application's active TSF manager and finish
        // synchronous RichEdit painting. No physical display timing is implied.
        using Clock = std::chrono::steady_clock;
        std::vector<double> times;
        for (int round = 0; round < 20; ++round) {
            for (const char *k = "LAMBDADES3NIFAIRUWOHOZONSURU"; *k; ++k) {
                const auto start = Clock::now();
                if (send(*k, true)) return 35;
                UpdateWindow(hwnd);
                times.push_back(std::chrono::duration<double, std::milli>(Clock::now() - start).count());
            }
            if (!matches(L"AWS LambdaでAmazon S3にファイルを保存する") ||
                send(VK_ESCAPE, true) || !matches(L"")) return 36;
        }
        std::sort(times.begin(), times.end());
        auto pct = [&](size_t n) { return times[(times.size() * n + 99) / 100 - 1]; };
        std::printf("TSF synthetic key through RichEdit update, n=%zu p50=%.3f p95=%.3f p99=%.3f ms\n",
            times.size(), pct(50), pct(95), pct(99));
    } else {
        if (send('L', false) || store->edits || store->started) return 29;
        std::puts("Real TSF: protected input passed through");
    }
    CHECK(doc->Pop(TF_POPF_ALL));
    CHECK(manager->SetFocus(nullptr));
    return 0;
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
        // Never inject keyboard events into the desktop. Use only our own
        // document and in-process TSF key manager on the disposable runner.
        for (InputScope scope : {IS_TEXT, IS_PASSWORD, IS_PRIVATE}) {
            const int rc = ExerciseEditor(edit, manager.Get(), shortcuts.Get(), application, scope);
            if (rc) return rc;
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
