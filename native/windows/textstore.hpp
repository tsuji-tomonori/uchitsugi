#pragma once
#include <algorithm>
#include <string>
#include <textstor.h>

// A small, test-only ACP text store bound to the runner's own editor.
// TSF supplies the real ITfContext, document, ranges, locks and composition.
namespace uchitsugi {
class TestStore final : public Microsoft::WRL::RuntimeClass<
        Microsoft::WRL::RuntimeClassFlags<Microsoft::WRL::ClassicCom>,
        ITextStoreACP, ITfContextOwnerCompositionSink, ITfInputScope> {
    ComPtr<ITextStoreACPSink> sink_;
    TS_SELECTION_ACP selection_{2, 2, {TS_AE_END, FALSE}};
    bool locked_ = false, requested_ = false;
    HWND window_;
    InputScope scope_;
    LONG end() const { return static_cast<LONG>(text.size()); }
    void Draw() {
        SetWindowTextW(window_, text.c_str());
        SendMessageW(window_, EM_SETSEL, selection_.acpStart, selection_.acpEnd);
    }
public:
    std::wstring text = L"🙂後";
    int started = 0, ended = 0, edits = 0, scopeChecks = 0;
    TestStore(HWND window, InputScope scope) : window_(window), scope_(scope) { Draw(); }

    STDMETHODIMP AdviseSink(REFIID iid, IUnknown *observer, DWORD) override {
        if (iid != IID_ITextStoreACPSink || !observer) return E_INVALIDARG;
        return observer->QueryInterface(IID_PPV_ARGS(sink_.ReleaseAndGetAddressOf()));
    }
    STDMETHODIMP UnadviseSink(IUnknown *) override { sink_.Reset(); return S_OK; }
    STDMETHODIMP RequestLock(DWORD flags, HRESULT *result) override {
        if (!sink_) return E_UNEXPECTED;
        if (locked_) { *result = TS_E_SYNCHRONOUS; return S_OK; }
        locked_ = true;
        *result = sink_->OnLockGranted(flags);
        locked_ = false;
        return S_OK;
    }
    STDMETHODIMP GetStatus(TS_STATUS *status) override {
        *status = {0, TS_SS_NOHIDDENTEXT};
        return S_OK;
    }
    STDMETHODIMP QueryInsert(LONG start, LONG limit, ULONG, LONG *left, LONG *right) override {
        if (start < 0 || start > limit || limit > end()) return TS_E_INVALIDPOS;
        *left = start;
        *right = limit;
        return S_OK;
    }
    STDMETHODIMP GetSelection(ULONG index, ULONG count, TS_SELECTION_ACP *item, ULONG *got) override {
        *got = 0;
        if (count && (index == 0 || index == TS_DEFAULT_SELECTION)) {
            *item = selection_;
            *got = 1;
        }
        return S_OK;
    }
    STDMETHODIMP SetSelection(ULONG count, const TS_SELECTION_ACP *item) override {
        if (count != 1 || item->acpStart < 0 || item->acpStart > item->acpEnd ||
            item->acpEnd > end()) return TS_E_INVALIDPOS;
        selection_ = *item;
        Draw();
        return S_OK;
    }
    STDMETHODIMP GetText(LONG start, LONG limit, WCHAR *buf, ULONG capacity, ULONG *length,
                         TS_RUNINFO *runs, ULONG nRuns, ULONG *used, LONG *next) override {
        if (limit == -1) limit = end();
        if (start < 0 || start > limit || limit > end()) return TS_E_INVALIDPOS;
        ULONG count = static_cast<ULONG>(limit - start);
        if (capacity) count = std::min(count, capacity);
        if (length) *length = capacity ? count : 0;
        if (capacity && count) text.copy(buf, count, start);
        if (used) *used = nRuns && count ? 1 : 0;
        if (nRuns && count) runs[0] = {count, TS_RT_PLAIN};
        *next = start + count;
        return S_OK;
    }
    STDMETHODIMP SetText(DWORD, LONG start, LONG limit, const WCHAR *buf, ULONG count,
                         TS_TEXTCHANGE *change) override {
        if (start < 0 || start > limit || limit > end()) return TS_E_INVALIDPOS;
        text.replace(start, limit - start, buf ? buf : L"", count);
        const LONG after = start + static_cast<LONG>(count);
        if (change) *change = {start, limit, after};
        selection_ = {after, after, {TS_AE_END, FALSE}};
        ++edits;
        Draw();
        return S_OK;
    }
    STDMETHODIMP InsertTextAtSelection(DWORD flags, const WCHAR *buf, ULONG count,
                LONG *start, LONG *limit, TS_TEXTCHANGE *change) override {
        const LONG left = selection_.acpStart, right = selection_.acpEnd;
        if (start) *start = left;
        if (limit) *limit = (flags & TS_IAS_QUERYONLY) ? right : left + count;
        if (flags & TS_IAS_QUERYONLY) return S_OK;
        return SetText(0, left, right, buf, count, change);
    }
    STDMETHODIMP GetFormattedText(LONG, LONG, IDataObject **) override { return E_NOTIMPL; }
    STDMETHODIMP GetEmbedded(LONG, REFGUID, REFIID, IUnknown **) override { return E_NOTIMPL; }
    STDMETHODIMP QueryInsertEmbedded(const GUID *, const FORMATETC *, BOOL *allow) override {
        *allow = FALSE;
        return S_OK;
    }
    STDMETHODIMP InsertEmbedded(DWORD, LONG, LONG, IDataObject *, TS_TEXTCHANGE *) override {
        return E_NOTIMPL;
    }
    STDMETHODIMP InsertEmbeddedAtSelection(DWORD, IDataObject *, LONG *, LONG *, TS_TEXTCHANGE *) override {
        return E_NOTIMPL;
    }

    STDMETHODIMP RequestSupportedAttrs(DWORD, ULONG count, const TS_ATTRID *ids) override {
        requested_ = !count || std::find(ids, ids + count, GUID_PROP_INPUTSCOPE) != ids + count;
        return S_OK;
    }
    STDMETHODIMP RequestAttrsAtPosition(LONG, ULONG count, const TS_ATTRID *ids, DWORD flags) override {
        return RequestSupportedAttrs(flags, count, ids);
    }
    STDMETHODIMP RequestAttrsTransitioningAtPosition(LONG, ULONG, const TS_ATTRID *, DWORD) override {
        requested_ = false;
        return S_OK;
    }
    STDMETHODIMP FindNextAttrTransition(LONG, LONG halt, ULONG, const TS_ATTRID *, DWORD,
                                        LONG *next, BOOL *found, LONG *offset) override {
        *next = halt;
        *found = FALSE;
        if (offset) *offset = 0;
        return S_OK;
    }
    STDMETHODIMP RetrieveRequestedAttrs(ULONG count, TS_ATTRVAL *attrs, ULONG *got) override {
        *got = 0;
        if (requested_ && count) {
            requested_ = false;
            attrs->idAttr = GUID_PROP_INPUTSCOPE;
            attrs->dwOverlapId = 0;
            VariantInit(&attrs->varValue);
            attrs->varValue.vt = VT_UNKNOWN;
            attrs->varValue.punkVal = static_cast<ITfInputScope *>(this);
            AddRef();
            *got = 1;
        }
        return S_OK;
    }
    STDMETHODIMP GetInputScopes(InputScope **scopes, UINT *count) override {
        ++scopeChecks;
        *scopes = static_cast<InputScope *>(CoTaskMemAlloc(sizeof(InputScope)));
        if (!*scopes) return E_OUTOFMEMORY;
        **scopes = scope_;
        *count = 1;
        return S_OK;
    }
    STDMETHODIMP GetPhrase(BSTR **, UINT *) override { return E_NOTIMPL; }
    STDMETHODIMP GetRegularExpression(BSTR *) override { return E_NOTIMPL; }
    STDMETHODIMP GetSRGS(BSTR *) override { return E_NOTIMPL; }
    STDMETHODIMP GetXML(BSTR *) override { return E_NOTIMPL; }
    STDMETHODIMP GetEndACP(LONG *last) override { *last = end(); return S_OK; }
    STDMETHODIMP GetActiveView(TsViewCookie *view) override { *view = 1; return S_OK; }
    STDMETHODIMP GetACPFromPoint(TsViewCookie, const POINT *, DWORD, LONG *) override { return E_NOTIMPL; }
    STDMETHODIMP GetTextExt(TsViewCookie, LONG, LONG, RECT *box, BOOL *clipped) override {
        *clipped = FALSE;
        GetWindowRect(window_, box);
        return S_OK;
    }
    STDMETHODIMP GetScreenExt(TsViewCookie, RECT *box) override {
        GetWindowRect(window_, box);
        return S_OK;
    }
    STDMETHODIMP GetWnd(TsViewCookie, HWND *window) override { *window = window_; return S_OK; }
    STDMETHODIMP OnStartComposition(ITfCompositionView *, BOOL *ok) override {
        ++started;
        *ok = TRUE;
        return S_OK;
    }
    STDMETHODIMP OnUpdateComposition(ITfCompositionView *, ITfRange *) override { return S_OK; }
    STDMETHODIMP OnEndComposition(ITfCompositionView *) override { ++ended; return S_OK; }
};
} // namespace uchitsugi
