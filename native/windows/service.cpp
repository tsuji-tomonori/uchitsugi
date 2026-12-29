// In-process TSF text service. The OS dispatches keys only to the active TIP.
#include "keyboard.hpp"
#include <initguid.h>  // Instantiate InputScope.h GUIDs in this translation unit.
#include "tsf.hpp"
#include <new>

namespace uchitsugi {
HMODULE module;
static volatile LONG objects;

class Service final : public ITfTextInputProcessorEx, public ITfKeyEventSink,
                      public ITfThreadMgrEventSink, public ITfCompositionSink {
    volatile LONG refs_ = 1;
    TfClientId id_ = TF_CLIENTID_NULL;
    ComPtr<ITfSource> source_;
    ComPtr<ITfKeystrokeMgr> keys_;
    ComPtr<ITfUIElementMgr> ui_;
    bool allowWindow_ = false;
    DWORD cookie_ = TF_INVALID_COOKIE;
    bool subscribed_ = false;
    bool handling_ = false;
    std::shared_ptr<TsfComposition> state_;

    void Detach() {
        auto old = std::move(state_);
        if (old) old->HideCandidates();
        if (old && old->Composing())
            KeyEditSession::Request(old, id_, this, 0, false);
    }

    HRESULT Key(ITfContext *ctx, WPARAM vk, LPARAM data, BOOL *eaten, bool test) {
        if (!eaten) return E_POINTER;
        *eaten = FALSE;
        if (handling_ || !ctx || !subscribed_) return S_OK;
        handling_ = true;
        struct Guard { bool &flag; ~Guard() { flag = false; } } guard{handling_};
        try {
            if (state_ && !state_->Matches(ctx)) Detach();
            if (Disabled(ctx, GUID_COMPARTMENT_KEYBOARD_DISABLED) ||
                Disabled(ctx, GUID_COMPARTMENT_EMPTYCONTEXT) ||
                !ScopeSession::Allowed(ctx, id_)) {
                Detach();
                return S_OK;
            }
            BYTE keyboard[256]{};
            if (!GetKeyboardState(keyboard)) return S_OK;
            const uint32_t key = Translate(vk, data, keyboard, state_ && state_->Composing());
            if (!key) {
                // Finish before a shortcut/paste or navigation outside our mark.
                if (vk != VK_SHIFT && vk != VK_LSHIFT && vk != VK_RSHIFT &&
                    vk != VK_CAPITAL && vk != VK_CONTROL && vk != VK_MENU) Detach();
                return S_OK;
            }
            if (test) {
                *eaten = TRUE;
                return S_OK;
            }
            if (!state_) state_ = std::make_shared<TsfComposition>(ctx, ui_.Get(), allowWindow_);
            auto current = state_;  // A host callback can synchronously change focus.
            *eaten = KeyEditSession::Request(current, id_, this, key, true) == S_OK;
        } catch (...) {
            Detach();
        }
        return S_OK;
    }

public:
    Service() { InterlockedIncrement(&objects); }
    ~Service() { InterlockedDecrement(&objects); }
    STDMETHODIMP QueryInterface(REFIID iid, void **out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid == IID_IUnknown || iid == IID_ITfTextInputProcessor || iid == IID_ITfTextInputProcessorEx)
            *out = static_cast<ITfTextInputProcessorEx *>(this);
        else if (iid == IID_ITfKeyEventSink) *out = static_cast<ITfKeyEventSink *>(this);
        else if (iid == IID_ITfThreadMgrEventSink) *out = static_cast<ITfThreadMgrEventSink *>(this);
        else if (iid == IID_ITfCompositionSink) *out = static_cast<ITfCompositionSink *>(this);
        else return E_NOINTERFACE;
        AddRef();
        return S_OK;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&refs_); }
    STDMETHODIMP_(ULONG) Release() override {
        const ULONG count = InterlockedDecrement(&refs_);
        if (!count) delete this;
        return count;
    }

    STDMETHODIMP Activate(ITfThreadMgr *manager, TfClientId id) override {
        return ActivateEx(manager, id, 0);
    }
    STDMETHODIMP ActivateEx(ITfThreadMgr *manager, TfClientId id, DWORD flags) override {
        if (!manager || id == TF_CLIENTID_NULL) return E_INVALIDARG;
        if (id_ != TF_CLIENTID_NULL) return E_UNEXPECTED;
        id_ = id;
        if ((flags & (TF_TMF_SECUREMODE | TF_TMF_CONSOLE)) || !AllowedProcess()) return S_OK;
        // Candidate UI is optional. Follow UI-less clients' display policy.
        allowWindow_ = !(flags & TF_TMF_UIELEMENTENABLEDONLY);
        manager->QueryInterface(IID_PPV_ARGS(&ui_));
        HRESULT hr = manager->QueryInterface(IID_PPV_ARGS(&source_));
        if (SUCCEEDED(hr)) hr = manager->QueryInterface(IID_PPV_ARGS(&keys_));
        if (SUCCEEDED(hr)) hr = source_->AdviseSink(IID_ITfThreadMgrEventSink,
            static_cast<ITfThreadMgrEventSink *>(this), &cookie_);
        if (SUCCEEDED(hr)) {
            hr = keys_->AdviseKeyEventSink(id_, this, TRUE);
            subscribed_ = SUCCEEDED(hr);
        }
        if (FAILED(hr)) Deactivate();
        return hr;
    }
    STDMETHODIMP Deactivate() override {
        Detach();
        if (subscribed_) {
            subscribed_ = false;
            keys_->UnadviseKeyEventSink(id_);
        }
        if (cookie_ != TF_INVALID_COOKIE) {
            source_->UnadviseSink(cookie_);
            cookie_ = TF_INVALID_COOKIE;
        }
        ui_.Reset();
        keys_.Reset();
        source_.Reset();
        id_ = TF_CLIENTID_NULL;
        return S_OK;
    }
    STDMETHODIMP OnSetFocus(BOOL foreground) override {
        if (!foreground) Detach();
        return S_OK;
    }
    STDMETHODIMP OnSetFocus(ITfDocumentMgr *, ITfDocumentMgr *) override { Detach(); return S_OK; }
    STDMETHODIMP OnInitDocumentMgr(ITfDocumentMgr *) override { return S_OK; }
    STDMETHODIMP OnUninitDocumentMgr(ITfDocumentMgr *) override { return S_OK; }
    STDMETHODIMP OnPushContext(ITfContext *ctx) override {
        if (state_ && !state_->Matches(ctx)) Detach();
        return S_OK;
    }
    STDMETHODIMP OnPopContext(ITfContext *ctx) override {
        if (state_ && state_->Matches(ctx)) Detach();
        return S_OK;
    }
    STDMETHODIMP OnCompositionTerminated(TfEditCookie, ITfComposition *composition) override {
        if (state_) state_->Terminated(composition);
        return S_OK;
    }
    STDMETHODIMP OnKeyDown(ITfContext *ctx, WPARAM vk, LPARAM data, BOOL *eaten) override {
        return Key(ctx, vk, data, eaten, false);
    }
    STDMETHODIMP OnTestKeyDown(ITfContext *ctx, WPARAM vk, LPARAM data, BOOL *eaten) override {
        return Key(ctx, vk, data, eaten, true);
    }
    STDMETHODIMP OnKeyUp(ITfContext *, WPARAM, LPARAM, BOOL *eaten) override {
        if (!eaten) return E_POINTER;
        *eaten = FALSE;
        return S_OK;
    }
    STDMETHODIMP OnTestKeyUp(ITfContext *ctx, WPARAM vk, LPARAM data, BOOL *eaten) override {
        return OnKeyUp(ctx, vk, data, eaten);
    }
    STDMETHODIMP OnPreservedKey(ITfContext *, REFGUID, BOOL *eaten) override {
        return OnKeyUp(nullptr, 0, 0, eaten);
    }
};

class Factory final : public IClassFactory {
    volatile LONG refs_ = 1;
public:
    Factory() { InterlockedIncrement(&objects); }
    ~Factory() { InterlockedDecrement(&objects); }
    STDMETHODIMP QueryInterface(REFIID iid, void **out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid != IID_IUnknown && iid != IID_IClassFactory) return E_NOINTERFACE;
        *out = static_cast<IClassFactory *>(this);
        AddRef();
        return S_OK;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&refs_); }
    STDMETHODIMP_(ULONG) Release() override {
        const ULONG count = InterlockedDecrement(&refs_);
        if (!count) delete this;
        return count;
    }
    STDMETHODIMP CreateInstance(IUnknown *outer, REFIID iid, void **out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (outer) return CLASS_E_NOAGGREGATION;
        auto *service = new (std::nothrow) Service;
        if (!service) return E_OUTOFMEMORY;
        const HRESULT hr = service->QueryInterface(iid, out);
        service->Release();
        return hr;
    }
    STDMETHODIMP LockServer(BOOL lock) override {
        if (lock) InterlockedIncrement(&objects);
        else InterlockedDecrement(&objects);
        return S_OK;
    }
};
} // namespace uchitsugi

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) uchitsugi::module = instance;
    return TRUE;
}
STDAPI DllCanUnloadNow() {
    return uchitsugi::objects == 0 && uchitsugi::candidateObjects == 0 ? S_OK : S_FALSE;
}
STDAPI DllGetClassObject(REFCLSID clsid, REFIID iid, void **out) {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (clsid != uchitsugi::kService) return CLASS_E_CLASSNOTAVAILABLE;
    auto *factory = new (std::nothrow) uchitsugi::Factory;
    if (!factory) return E_OUTOFMEMORY;
    const HRESULT hr = factory->QueryInterface(iid, out);
    factory->Release();
    return hr;
}
