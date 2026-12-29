#pragma once
#include "profile.hpp"
#include "candidates.hpp"
#include <cwchar>
#include <msctf.h>
#include <InputScope.h>
#include <wrl/client.h>
#include <wrl/implements.h>
#include <memory>
#include <utility>
#include <string>
#include "uchitsugi.h"

namespace uchitsugi {
using Microsoft::WRL::ComPtr;

// Owned by a TSF text service, one instance per context. The service owns the
// sink and routes OnCompositionTerminated here. No application text is read.
class TsfComposition final {
    friend class ScopeSession;
    friend class KeyEditSession;
    UchiSession *session_ = uchi_create();
    ComPtr<ITfContext> context_;
    ComPtr<ITfComposition> marked_;
    ComPtr<ITfRange> caret_;
    bool busy_ = false;
    bool active_ = false;
    CandidateGuide candidates_;

    static bool Ordinary(ITfContext *ctx, TfEditCookie cookie, ITfRange *range) {
        // An old Win32 Edit control can omit InputScope. Only allow that
        // fallback for the focused, non-password edit window itself.
        bool plainEdit = false;
        ComPtr<ITfContextView> view;
        HWND hwnd = nullptr;
        if (ctx->GetActiveView(&view) == S_OK && view && view->GetWnd(&hwnd) == S_OK && hwnd) {
            wchar_t name[64]{};
            if (GetClassNameW(hwnd, name, 64) && (!_wcsicmp(name, L"Edit") ||
                    !_wcsicmp(name, L"RichEdit20W") || !_wcsicmp(name, L"RICHEDIT50W") ||
                    !_wcsicmp(name, L"RichEditD2DPT"))) {
                SetLastError(ERROR_SUCCESS);
                const LONG_PTR style = GetWindowLongPtrW(hwnd, GWL_STYLE);
                if ((!style && GetLastError()) || (style & ES_PASSWORD)) return false;
                plainEdit = hwnd == GetFocus();
            }
        }
        ComPtr<ITfReadOnlyProperty> property;
        const HRESULT queried = ctx->GetAppProperty(GUID_PROP_INPUTSCOPE, &property);
        if (queried != S_OK || !property) return queried == S_FALSE && plainEdit;
        VARIANT value;
        VariantInit(&value);
        ComPtr<ITfInputScope> scopes;
        const HRESULT status = property->GetValue(cookie, range, &value);
        const bool absent = SUCCEEDED(status) && value.vt == VT_EMPTY;
        if (status == S_OK && value.vt == VT_UNKNOWN && value.punkVal) {
            value.punkVal->QueryInterface(IID_PPV_ARGS(&scopes));
        }
        VariantClear(&value);
        if (!scopes) return absent && plainEdit;
        InputScope *items = nullptr;
        UINT count = 0;
        bool ok = scopes->GetInputScopes(&items, &count) == S_OK && items && count;
        for (UINT i = 0; ok && i < count; ++i) {
            switch (items[i]) {
                case IS_DEFAULT: case IS_TEXT: case IS_CHAT: case IS_CHAT_WITHOUT_EMOJI:
                case IS_SEARCH: case IS_SEARCH_INCREMENTAL: break;
                default: ok = false; // Includes passwords, PINs, IS_PRIVATE, URLs and paths.
            }
        }
        CoTaskMemFree(items);
        return ok;
    }

    bool PlaceCaret(ITfRange *range, TfEditCookie cookie, LONG offset) {
        ComPtr<ITfRange> caret;
        LONG moved = 0;
        if (FAILED(range->Clone(&caret)) ||
            FAILED(caret->Collapse(cookie, TF_ANCHOR_START)) ||
            FAILED(caret->ShiftEnd(cookie, offset, &moved, nullptr)) || moved != offset ||
            FAILED(caret->Collapse(cookie, TF_ANCHOR_END))) return false;
        TF_SELECTION pos{caret.Get(), {TF_AE_NONE, FALSE}};
        if (FAILED(context_->SetSelection(cookie, 1, &pos))) return false;
        caret_ = caret;
        return true;
    }

    void End(TfEditCookie cookie) {
        candidates_.Hide();
        auto comp = marked_;
        marked_.Reset();
        caret_.Reset();
        if (comp) comp->EndComposition(cookie);
    }

public:
    explicit TsfComposition(ITfContext *ctx, ITfUIElementMgr *ui = nullptr, bool allowWindow = true)
        : context_(ctx), candidates_(ui, allowWindow) {}
    TsfComposition(const TsfComposition &) = delete;
    TsfComposition &operator=(const TsfComposition &) = delete;
    ~TsfComposition() { uchi_destroy(session_); }

    bool Matches(ITfContext *ctx) const { return ctx == context_.Get(); }
    bool Composing() const { return marked_ != nullptr; }
    void HideCandidates() { candidates_.Hide(); }

    // Invoke in a write edit session for the OLD context before detaching.
    void Detach(TfEditCookie cookie) {
        active_ = false;
        uchi_focus(session_, 0);
        End(cookie);
    }

    void Terminated(ITfComposition *which) {
        if (which == marked_.Get()) {
            candidates_.Hide();
            marked_.Reset();
            caret_.Reset();
            uchi_focus(session_, 1);
        }
    }

    // Called only inside DoEditSession after TF_ES_SYNC | TF_ES_READWRITE.
    // The host filters shortcuts, code/shell contexts, and excluded apps.
    bool Edit(TfEditCookie cookie, ITfCompositionSink *sink, uint32_t key, bool prose) {
        if (busy_ || !context_ || !sink) return false;
        busy_ = true;
        struct Guard { bool &flag; ~Guard() { flag = false; } } guard{busy_};
        candidates_.Hide();
        TF_SELECTION selected{};
        ULONG fetched = 0;
        if (!prose || context_->GetSelection(cookie, TF_DEFAULT_SELECTION, 1, &selected, &fetched)
                != S_OK || fetched != 1) {
            Detach(cookie);
            return false;
        }
        ComPtr<ITfRange> position;
        position.Attach(selected.range);
        BOOL collapsed = FALSE;
        LONG delta = 0;
        if (!position || !Ordinary(context_.Get(), cookie, position.Get()) ||
            FAILED(position->IsEmpty(cookie, &collapsed)) || !collapsed ||
            (caret_ && (FAILED(position->CompareStart(cookie, caret_.Get(), TF_ANCHOR_START, &delta)) || delta))) {
            Detach(cookie);
            return false;
        }
        if (!active_) {
            uchi_focus(session_, 1);
            active_ = true;
        }
        UchiFrame frame{};
        if (!uchi_prepare(session_, key, &frame)) return false;
        struct Resolve {
            UchiSession *session;
            uint64_t ticket;
            bool accepted = false;
            ~Resolve() { uchi_resolve(session, ticket, accepted); }
        } pending{session_, frame.ticket};
        if (frame.action == UCHI_NONE) { pending.accepted = true; return true; }
        // Own a copy before calling back into a possibly reentrant host.
        std::wstring text;
        if (frame.length) text.assign(frame.text, frame.text + frame.length);
        if (text.size() > LONG_MAX) return false;
        std::vector<std::wstring> candidates;
        if (key == UCHI_NEXT) {
            for (size_t index = 0;; ++index) {
                const uint16_t *choice = nullptr;
                const size_t length = uchi_candidate(session_, frame.ticket, index, &choice);
                if (!length) break;
                candidates.emplace_back(choice, choice + length);
            }
        }
        const bool starting = !marked_;
        if (starting) {
            ComPtr<ITfContextComposition> owner;
            if (frame.action != UCHI_MARK || FAILED(context_.As(&owner)) ||
                owner->StartComposition(cookie, position.Get(), sink, &marked_) != S_OK ||
                !marked_) return false;
        }
        ComPtr<ITfRange> range;
        if (FAILED(marked_->GetRange(&range)) ||
            FAILED(range->SetText(cookie, 0, text.c_str(), static_cast<LONG>(text.size())))) {
            if (starting) End(cookie);
            return false;
        }
        pending.accepted = true;
        // Never re-insert the same key if the host already applied SetText.
        LONG cursor = static_cast<LONG>(frame.action == UCHI_MARK ? frame.cursor : text.size());
        if (!marked_ || !PlaceCaret(range.Get(), cookie, cursor)) Detach(cookie);
        else if (frame.action != UCHI_MARK) End(cookie);
        else if (!candidates.empty())
            candidates_.Present(context_.Get(), cookie, caret_, std::move(candidates));
        return true;
    }
};
// Preflight with a read lock. Check again in the actual write edit session.
class ScopeSession final : public Microsoft::WRL::RuntimeClass<
        Microsoft::WRL::RuntimeClassFlags<Microsoft::WRL::ClassicCom>, ITfEditSession> {
    ComPtr<ITfContext> ctx_;
public:
    explicit ScopeSession(ITfContext *ctx) : ctx_(ctx) {}
    HRESULT STDMETHODCALLTYPE DoEditSession(TfEditCookie cookie) override {
        TF_SELECTION selection{};
        ULONG fetched = 0;
        if (ctx_->GetSelection(cookie, TF_DEFAULT_SELECTION, 1, &selection, &fetched)
                != S_OK || fetched != 1) return S_FALSE;
        ComPtr<ITfRange> position;
        position.Attach(selection.range);
        BOOL collapsed = FALSE;
        return position && position->IsEmpty(cookie, &collapsed) == S_OK && collapsed &&
            TsfComposition::Ordinary(ctx_.Get(), cookie, position.Get()) ? S_OK : S_FALSE;
    }
    static bool Allowed(ITfContext *ctx, TfClientId id) {
        auto edit = Microsoft::WRL::Make<ScopeSession>(ctx);
        HRESULT result = E_FAIL;
        return edit && ctx->RequestEditSession(id, edit.Get(), TF_ES_SYNC | TF_ES_READ, &result)
                == S_OK && result == S_OK;
    }
};

// Synchronous only. A service should call Request from its OnKeyDown after
// ruling out shortcuts and sensitive/excluded input, never from OnTestKeyDown.
class KeyEditSession final : public Microsoft::WRL::RuntimeClass<
        Microsoft::WRL::RuntimeClassFlags<Microsoft::WRL::ClassicCom>, ITfEditSession> {
    std::shared_ptr<TsfComposition> owner_;
    ComPtr<ITfCompositionSink> sink_;
    uint32_t key_;
    bool prose_;

public:
    KeyEditSession(std::shared_ptr<TsfComposition> owner, ITfCompositionSink *sink,
                   uint32_t key, bool prose)
        : owner_(std::move(owner)), sink_(sink), key_(prose ? key : 0), prose_(prose) {}

    HRESULT STDMETHODCALLTYPE DoEditSession(TfEditCookie cookie) override {
        try {
            return owner_->Edit(cookie, sink_.Get(), key_, prose_) ? S_OK : S_FALSE;
        } catch (const std::bad_alloc &) {
            return E_OUTOFMEMORY;
        } catch (...) {
            return E_FAIL;
        }
    }

    // S_OK alone means the service can mark the key as consumed. A rejected
    // edit, an unknown input scope or a missing synchronous lock passes it on.
    static HRESULT Request(const std::shared_ptr<TsfComposition> &owner,
                           TfClientId id, ITfCompositionSink *sink, uint32_t key, bool prose) {
        if (!owner || !owner->context_ || !sink) return E_INVALIDARG;
        auto edit = Microsoft::WRL::Make<KeyEditSession>(owner, sink, key, prose);
        if (!edit) return E_OUTOFMEMORY;
        HRESULT applied = E_FAIL;
        HRESULT status = owner->context_->RequestEditSession(
            id, edit.Get(), TF_ES_SYNC | TF_ES_READWRITE, &applied);
        return status == S_OK ? applied : status;
    }
};
} // namespace uchitsugi
