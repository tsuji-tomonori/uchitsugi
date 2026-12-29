// Exercise the installed class and a real thread manager in a disposable user.
#include "keyboard.hpp"
#include <cstdio>
#define CHECK(x) do { const HRESULT h = (x); if (h != S_OK) { \
    std::fprintf(stderr, "%s = 0x%08lx\n", #x, h); return 1; } } while(false)
using namespace uchitsugi;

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
    if (removed) {
        if (found == S_OK || instance != REGDB_E_CLASSNOTREG) {
            std::fprintf(stderr, "Profile or class left registered: 0x%08lx 0x%08lx\n", found, instance);
            return 1;
        }
        return 0;
    }
    CHECK(found);
    CHECK(instance);
    if (profile.clsid != kService || profile.guidProfile != kProfile) return 2;
    ComPtr<ITfKeyEventSink> sink;
    CHECK(service.As(&sink));
    ComPtr<ITfThreadMgr> manager;
    CHECK(CoCreateInstance(CLSID_TF_ThreadMgr, nullptr, CLSCTX_INPROC_SERVER,
                           IID_PPV_ARGS(&manager)));
    TfClientId id = TF_CLIENTID_NULL;
    CHECK(manager->Activate(&id));
    CHECK(service->ActivateEx(manager.Get(), id, TF_TMF_SECUREMODE));
    BOOL eaten = TRUE;
    CHECK(sink->OnKeyDown(nullptr, 'A', 0, &eaten));
    if (eaten) return 3;
    CHECK(service->Deactivate());
    CHECK(service->Activate(manager.Get(), id));
    CHECK(sink->OnTestKeyDown(nullptr, 'A', 0, &eaten));
    if (eaten) return 4;
    CHECK(sink->OnKeyUp(nullptr, 'A', 0, &eaten));
    if (eaten) return 5;
    CHECK(service->Deactivate());
    CHECK(manager->Deactivate());
    BYTE keys[256]{};
    if (Translate(VK_RETURN, 0, keys, false) || Translate(VK_RETURN, 0, keys, true) != UCHI_ENTER ||
        Translate(VK_F10, 0, keys, true) != UCHI_RAW) return 6;
    keys[VK_CONTROL] = 0x80;
    if (Translate('V', 0, keys, true)) return 7;
    std::puts("COM profile, TSF lifecycle, keyboard and shortcut checks passed");
    return 0;
}
int main(int argc, char **) {
    CHECK(CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED));
    const int result = Probe(argc > 1);
    CoUninitialize();
    return result;
}
