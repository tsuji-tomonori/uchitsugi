// Only the installer calls these entry points, once per install/uninstall.
// No modification of other keyboard layouts, language order or current input.
#include "profile.hpp"
#include <cwchar>
#include <iterator>

namespace uchitsugi {
struct Apartment {
    const HRESULT hr = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    ~Apartment() { if (SUCCEEDED(hr)) CoUninitialize(); }
};

static HRESULT ClassKey(const wchar_t *path) {
    HKEY root = nullptr;
    LONG err = RegCreateKeyExW(HKEY_LOCAL_MACHINE, kClass, 0, nullptr, 0,
        KEY_WRITE | KEY_WOW64_64KEY, nullptr, &root, nullptr);
    if (err != ERROR_SUCCESS) return HRESULT_FROM_WIN32(err);
    auto set = [root](const wchar_t *key, const wchar_t *value, const wchar_t *text) {
        return RegSetKeyValueW(root, key, value, REG_SZ, text,
            static_cast<DWORD>((wcslen(text) + 1) * sizeof(wchar_t)));
    };
    err = set(nullptr, nullptr, kName);
    if (!err) err = set(L"InprocServer32", nullptr, path);
    if (!err) err = set(L"InprocServer32", L"ThreadingModel", L"Apartment");
    RegCloseKey(root);
    return HRESULT_FROM_WIN32(err);
}

static HRESULT ServiceRegistration(bool install) {
    Apartment apartment;
    if (FAILED(apartment.hr) && apartment.hr != RPC_E_CHANGED_MODE) return apartment.hr;
    wchar_t path[MAX_PATH]{};
    const DWORD length = GetModuleFileNameW(module, path, MAX_PATH);
    if (!length || length >= MAX_PATH) return HRESULT_FROM_WIN32(ERROR_BAD_PATHNAME);

    ComPtr<ITfInputProcessorProfiles> profiles;
    ComPtr<ITfCategoryMgr> categories;
    HRESULT hr = CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr, CLSCTX_INPROC_SERVER,
                                  IID_PPV_ARGS(&profiles));
    if (FAILED(hr)) return hr;
    hr = CoCreateInstance(CLSID_TF_CategoryMgr, nullptr, CLSCTX_INPROC_SERVER,
                          IID_PPV_ARGS(&categories));
    if (FAILED(hr)) return hr;
    const GUID capabilities[] = {
        GUID_TFCAT_TIP_KEYBOARD, GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
        GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT
    };
    if (install) {
        hr = ClassKey(path);
        if (SUCCEEDED(hr)) hr = profiles->Register(kService);
        if (SUCCEEDED(hr)) hr = profiles->AddLanguageProfile(kService, kJapanese, kProfile, kName,
            static_cast<ULONG>(std::size(kName) - 1), path, length, 0);
        for (const auto &category : capabilities) {
            if (SUCCEEDED(hr)) hr = categories->RegisterCategory(kService, category, kService);
        }
        if (SUCCEEDED(hr)) hr = profiles->EnableLanguageProfileByDefault(
            kService, kJapanese, kProfile, TRUE);
        if (SUCCEEDED(hr)) return S_OK;
    }
    // Remove only the profile and categories belonging to this COM server.
    for (const auto &category : capabilities)
        categories->UnregisterCategory(kService, category, kService);
    profiles->RemoveLanguageProfile(kService, kJapanese, kProfile);
    const HRESULT removed = profiles->Unregister(kService);
    if (!install && FAILED(removed)) {
        BSTR name = nullptr;
        HRESULT status = profiles->GetLanguageProfileDescription(kService, kJapanese, kProfile, &name);
        SysFreeString(name);
        if (status == S_OK) return removed;
    }
    const LONG err = RegDeleteTreeW(HKEY_LOCAL_MACHINE, kClass);
    if (install) return hr;
    if (err != ERROR_SUCCESS && err != ERROR_FILE_NOT_FOUND) return HRESULT_FROM_WIN32(err);
    return S_OK;
}
} // namespace uchitsugi

STDAPI DllRegisterServer() {
    return uchitsugi::ServiceRegistration(true);
}
STDAPI DllUnregisterServer() {
    return uchitsugi::ServiceRegistration(false);
}
