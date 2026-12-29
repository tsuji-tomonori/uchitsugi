#pragma once
#include "profile.hpp"
#include "uchitsugi.h"
#include <algorithm>
#include <new>
#include <string>
#include <utility>
#include <vector>

namespace uchitsugi {
inline constexpr GUID kCandidateList = {0x75f18b93,0x3344,0x434e,{0x99,0xb9,0xcc,0x27,0x72,0x7a,0x92,0xc8}};
inline volatile LONG candidateObjects = 0;

// The host may retain a COM reference past EndUIElement. Clear all content
// and the document at the end of the edit, even when such a reference exists.
class CandidateList final : public ITfCandidateListUIElement {
    volatile LONG refs_ = 1;
    ComPtr<ITfDocumentMgr> document_;
    std::vector<std::wstring> choices_;
    std::vector<UINT> pages_;
    HWND owner_ = nullptr;
    HWND window_ = nullptr;
    HFONT font_ = nullptr;
    RECT caret_{};
    static constexpr const wchar_t *property = L"Uchitsugi.CandidateList.0.2";

    void HideWindow() {
        if (window_ && GetPropW(window_, property) == this) {
            RemovePropW(window_, property);
            DestroyWindow(window_);
        }
        window_ = nullptr;
        if (font_) DeleteObject(font_);
        font_ = nullptr;
    }

    HRESULT Display() {
        if (!owner_ || !IsWindowVisible(owner_) || choices_.empty()) return S_FALSE;
        const auto count = (std::min)(choices_.size(), size_t{5});
        std::wstring title;
        for (size_t i = 0; i < count; ++i) {
            title.append(i == 0 ? L"  ▶  " : L"      ");
            title.append(choices_[i]).append(L"  \r\n");
        }
        title.append(L"  F6  次の候補    F7  固定を解除  ");
        MONITORINFO monitor{sizeof(MONITORINFO)};
        if (!GetMonitorInfoW(MonitorFromRect(&caret_, MONITOR_DEFAULTTONULL), &monitor))
            return S_FALSE;
        const auto area = monitor.rcWork;
        NONCLIENTMETRICSW metrics{sizeof(NONCLIENTMETRICSW)};
        if (!SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, sizeof(metrics), &metrics, 0))
            return S_FALSE;
        font_ = CreateFontIndirectW(&metrics.lfMessageFont);
        if (!font_) return E_OUTOFMEMORY;
        HDC dc = GetDC(owner_);
        if (!dc) return S_FALSE;
        auto old = SelectObject(dc, font_);
        RECT bounds{};
        DrawTextW(dc, title.c_str(), -1, &bounds, DT_CALCRECT | DT_NOPREFIX | DT_LEFT);
        SelectObject(dc, old);
        ReleaseDC(owner_, dc);
        const LONG width = (std::min)(bounds.right + 10, area.right - area.left);
        const LONG height = bounds.bottom + 8;
        if (width < 30 || height > area.bottom - area.top) return S_FALSE;
        const LONG x = std::clamp(caret_.left, area.left, area.right - width);
        LONG y = caret_.bottom + 3;
        if (y + height > area.bottom) y = caret_.top - height - 3;
        if (y < area.top) return S_FALSE;
        // An owned standard STATIC needs no hooks or custom window procedure.
        // It cannot activate, become a taskbar item, or float over other apps.
        window_ = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
            L"STATIC", title.c_str(), WS_POPUP | WS_BORDER | SS_LEFTNOWORDWRAP | SS_NOPREFIX,
            x, y, width, height, owner_, nullptr, GetModuleHandleW(nullptr), nullptr);
        if (!window_) return S_FALSE;
        if (!SetPropW(window_, property, this)) {
            DestroyWindow(window_);
            window_ = nullptr;
            return S_FALSE;
        }
        SendMessageW(window_, WM_SETFONT, reinterpret_cast<WPARAM>(font_), FALSE);
        ShowWindow(window_, SW_SHOWNOACTIVATE);
        return S_OK;
    }

public:
    CandidateList(ITfDocumentMgr *document, std::vector<std::wstring> choices, HWND owner, RECT rect)
        : document_(document), choices_(std::move(choices)), owner_(owner), caret_(rect) {
        for (size_t i = 0; i < choices_.size(); i += 5) pages_.push_back(static_cast<UINT>(i));
        InterlockedIncrement(&candidateObjects);
    }
    ~CandidateList() { HideWindow(); InterlockedDecrement(&candidateObjects); }
    void Close() {
        owner_ = nullptr;
        choices_.clear();
        pages_.clear();
        HideWindow();
        document_.Reset();
    }
    STDMETHODIMP QueryInterface(REFIID iid, void **out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid != IID_IUnknown && iid != IID_ITfUIElement && iid != IID_ITfCandidateListUIElement)
            return E_NOINTERFACE;
        *out = static_cast<ITfCandidateListUIElement *>(this);
        AddRef();
        return S_OK;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&refs_); }
    STDMETHODIMP_(ULONG) Release() override {
        const ULONG refs = InterlockedDecrement(&refs_);
        if (!refs) delete this;
        return refs;
    }
    STDMETHODIMP GetDescription(BSTR *out) override {
        if (!out) return E_POINTER;
        *out = SysAllocString(L"打継 変換候補");
        return *out ? S_OK : E_OUTOFMEMORY;
    }
    STDMETHODIMP GetGUID(GUID *out) override {
        if (!out) return E_POINTER;
        *out = kCandidateList;
        return S_OK;
    }
    STDMETHODIMP Show(BOOL visible) override {
        HideWindow();
        if (!visible) return S_OK;
        try { return Display(); } catch (...) { return E_OUTOFMEMORY; }
    }
    STDMETHODIMP IsShown(BOOL *out) override {
        if (!out) return E_POINTER;
        *out = window_ && GetPropW(window_, property) == this && IsWindowVisible(window_);
        return S_OK;
    }
    STDMETHODIMP GetUpdatedFlags(DWORD *out) override {
        if (!out) return E_POINTER;
        *out = TF_CLUIE_DOCUMENTMGR | TF_CLUIE_COUNT | TF_CLUIE_SELECTION |
               TF_CLUIE_STRING | TF_CLUIE_PAGEINDEX | TF_CLUIE_CURRENTPAGE;
        return S_OK;
    }
    STDMETHODIMP GetDocumentMgr(ITfDocumentMgr **out) override {
        if (!out) return E_POINTER;
        return document_.CopyTo(out);
    }
    STDMETHODIMP GetCount(UINT *out) override {
        if (!out) return E_POINTER;
        *out = static_cast<UINT>(choices_.size());
        return S_OK;
    }
    STDMETHODIMP GetSelection(UINT *out) override {
        if (!out) return E_POINTER;
        *out = 0; // The engine rotates the chosen form to the front.
        return choices_.empty() ? S_FALSE : S_OK;
    }
    STDMETHODIMP GetString(UINT index, BSTR *out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (index >= choices_.size()) return E_INVALIDARG;
        *out = SysAllocString(choices_[index].c_str());
        return *out ? S_OK : E_OUTOFMEMORY;
    }
    STDMETHODIMP GetPageIndex(UINT *out, UINT size, UINT *count) override {
        if (!count || (size && !out)) return E_POINTER;
        *count = static_cast<UINT>(pages_.size());
        if (out) std::copy_n(pages_.begin(), (std::min)(*count, size), out);
        return size >= *count ? S_OK : S_FALSE;
    }
    STDMETHODIMP SetPageIndex(UINT *pages, UINT count) override {
        if (!pages || !count || count > choices_.size() || pages[0]) return E_INVALIDARG;
        for (UINT i = 1; i < count; ++i)
            if (pages[i] <= pages[i - 1] || pages[i] >= choices_.size()) return E_INVALIDARG;
        try { pages_.assign(pages, pages + count); } catch (...) { return E_OUTOFMEMORY; }
        return S_OK;
    }
    STDMETHODIMP GetCurrentPage(UINT *out) override { return GetSelection(out); }
};

class CandidateGuide final {
    ComPtr<ITfUIElementMgr> manager_;
    ComPtr<CandidateList> list_;
    DWORD id_ = TF_INVALID_UIELEMENTID;
    bool allowWindow_;
    uint64_t revision_ = 0;
public:
    CandidateGuide(ITfUIElementMgr *manager, bool allowWindow) :
        manager_(manager), allowWindow_(allowWindow) {}
    ~CandidateGuide() { Hide(); }
    CandidateGuide(const CandidateGuide &) = delete;
    CandidateGuide &operator=(const CandidateGuide &) = delete;
    void Hide() {
        ++revision_;
        auto old = std::move(list_);
        DWORD id = std::exchange(id_, TF_INVALID_UIELEMENTID);
        if (old) {
            old->Close();
            manager_->EndUIElement(id);
        }
    }

    // Geometry is optional. A host drawing its own UI can still enumerate the
    // candidates when a window or layout is unavailable.
    void Present(ITfContext *context, TfEditCookie cookie, ComPtr<ITfRange> caret,
                 std::vector<std::wstring> choices) noexcept {
        if (!manager_ || choices.empty() || !caret) return;
        const auto revision = revision_;
        ComPtr<ITfDocumentMgr> document;
        if (context->GetDocumentMgr(&document) != S_OK || !document) return;
        HWND owner = nullptr;
        RECT rect{};
        ComPtr<ITfContextView> view;
        BOOL clipped = TRUE;
        DWORD process = 0;
        if (allowWindow_ && context->GetActiveView(&view) == S_OK && view &&
            view->GetTextExt(cookie, caret.Get(), &rect, &clipped) == S_OK && !clipped &&
            rect.bottom > rect.top && view->GetWnd(&owner) == S_OK && owner) {
            GetWindowThreadProcessId(owner, &process);
        }
        if (process != GetCurrentProcessId()) owner = nullptr;
        if (revision != revision_) return;
        ComPtr<CandidateList> list;
        try { list.Attach(new CandidateList(document.Get(), std::move(choices), owner, rect)); }
        catch (...) { return; }
        DWORD id = TF_INVALID_UIELEMENTID;
        BOOL show = allowWindow_;
        if (manager_->BeginUIElement(list.Get(), &show, &id) != S_OK) return;
        if (revision != revision_) {
            list->Close();
            manager_->EndUIElement(id);
            return;
        }
        id_ = id;
        list_ = list;
        if (show && allowWindow_) list->Show(TRUE);
        if (revision == revision_) manager_->UpdateUIElement(id);
    }
};
} // namespace uchitsugi
