#pragma once
#include "profile.hpp"
#include <wrl/implements.h>

// A noninteractive Windows Server session may not have an active Japanese
// keyboard. Keep the system's real ITfSource and substitute only the dispatcher
// that accepts the foreground TIP. This class is compiled into smoke.exe only.
namespace uchitsugi {
class TestManager final : public Microsoft::WRL::RuntimeClass<
    Microsoft::WRL::RuntimeClassFlags<Microsoft::WRL::ClassicCom>,
    ITfThreadMgr, ITfSource, ITfKeystrokeMgr> {
    ComPtr<ITfSource> events_;
    TfClientId expected_;

public:
    ComPtr<ITfKeyEventSink> keyboard;
    DWORD cookie = TF_INVALID_COOKIE;

    TestManager(ITfSource *events, TfClientId id) : events_(events), expected_(id) {}
    STDMETHODIMP AdviseSink(REFIID iid, IUnknown *sink, DWORD *out) override {
        if (iid != IID_ITfThreadMgrEventSink || cookie != TF_INVALID_COOKIE || !out) return E_INVALIDARG;
        HRESULT hr = events_->AdviseSink(iid, sink, out);
        if (hr == S_OK) cookie = *out;
        return hr;
    }
    STDMETHODIMP UnadviseSink(DWORD subscription) override {
        if (subscription != cookie) return E_INVALIDARG;
        HRESULT hr = events_->UnadviseSink(subscription);
        if (hr == S_OK) cookie = TF_INVALID_COOKIE;
        return hr;
    }
    STDMETHODIMP AdviseKeyEventSink(TfClientId id, ITfKeyEventSink *keys, BOOL front) override {
        if (!front || id != expected_ || !keys || keyboard) return E_INVALIDARG;
        keyboard = keys;
        return S_OK;
    }
    STDMETHODIMP UnadviseKeyEventSink(TfClientId id) override {
        if (id != expected_ || !keyboard) return E_INVALIDARG;
        keyboard.Reset();
        return S_OK;
    }

    STDMETHODIMP Activate(TfClientId *) override { return E_NOTIMPL; }
    STDMETHODIMP Deactivate() override { return E_NOTIMPL; }
    STDMETHODIMP CreateDocumentMgr(ITfDocumentMgr **) override { return E_NOTIMPL; }
    STDMETHODIMP EnumDocumentMgrs(IEnumTfDocumentMgrs **) override { return E_NOTIMPL; }
    STDMETHODIMP GetFocus(ITfDocumentMgr **) override { return E_NOTIMPL; }
    STDMETHODIMP SetFocus(ITfDocumentMgr *) override { return E_NOTIMPL; }
    STDMETHODIMP AssociateFocus(HWND, ITfDocumentMgr *, ITfDocumentMgr **) override { return E_NOTIMPL; }
    STDMETHODIMP IsThreadFocus(BOOL *) override { return E_NOTIMPL; }
    STDMETHODIMP GetFunctionProvider(REFCLSID, ITfFunctionProvider **) override { return E_NOTIMPL; }
    STDMETHODIMP EnumFunctionProviders(IEnumTfFunctionProviders **) override { return E_NOTIMPL; }
    STDMETHODIMP GetGlobalCompartment(ITfCompartmentMgr **) override { return E_NOTIMPL; }
    STDMETHODIMP GetForeground(CLSID *) override { return E_NOTIMPL; }
    STDMETHODIMP TestKeyDown(WPARAM, LPARAM, BOOL *) override { return E_NOTIMPL; }
    STDMETHODIMP TestKeyUp(WPARAM, LPARAM, BOOL *) override { return E_NOTIMPL; }
    STDMETHODIMP KeyDown(WPARAM, LPARAM, BOOL *) override { return E_NOTIMPL; }
    STDMETHODIMP KeyUp(WPARAM, LPARAM, BOOL *) override { return E_NOTIMPL; }
    STDMETHODIMP GetPreservedKey(ITfContext *, const TF_PRESERVEDKEY *, GUID *) override { return E_NOTIMPL; }
    STDMETHODIMP IsPreservedKey(REFGUID, const TF_PRESERVEDKEY *, BOOL *) override { return E_NOTIMPL; }
    STDMETHODIMP PreserveKey(TfClientId, REFGUID, const TF_PRESERVEDKEY *, const WCHAR *, ULONG) override { return E_NOTIMPL; }
    STDMETHODIMP UnpreserveKey(REFGUID, const TF_PRESERVEDKEY *) override { return E_NOTIMPL; }
    STDMETHODIMP SetPreservedKeyDescription(REFGUID, const WCHAR *, ULONG) override { return E_NOTIMPL; }
    STDMETHODIMP GetPreservedKeyDescription(REFGUID, BSTR *) override { return E_NOTIMPL; }
    STDMETHODIMP SimulatePreservedKey(ITfContext *, REFGUID, BOOL *) override { return E_NOTIMPL; }
};
} // namespace uchitsugi
