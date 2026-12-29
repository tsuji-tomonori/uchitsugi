#pragma once
#include "profile.hpp"
#include "uchitsugi.h"
#include <cwchar>

namespace uchitsugi {
// Only translate events delivered to the selected TSF input profile.
inline bool AllowedProcess() {
    wchar_t path[MAX_PATH]{};
    const DWORD length = GetModuleFileNameW(nullptr, path, MAX_PATH);
    if (!length || length >= MAX_PATH) return false;
    const wchar_t *name = wcsrchr(path, L'\\');
    name = name ? name + 1 : path;
    for (const wchar_t *excluded : {
        L"WindowsTerminal.exe", L"WindowsTerminalPreview.exe", L"conhost.exe",
        L"OpenConsole.exe", L"mintty.exe", L"cmd.exe", L"powershell.exe", L"pwsh.exe",
        L"wezterm-gui.exe", L"alacritty.exe", L"LogonUI.exe", L"CredentialUIBroker.exe"}) {
        if (!_wcsicmp(name, excluded)) return false;
    }
    DWORD excluded = 0, size = sizeof(excluded);
    return RegGetValueW(HKEY_CURRENT_USER, L"Software\\Uchitsugi\\ExcludedApps", name,
        RRF_RT_REG_DWORD, nullptr, &excluded, &size) != ERROR_SUCCESS || !excluded;
}

inline bool Disabled(ITfContext *ctx, const GUID &key) {
    ComPtr<ITfCompartmentMgr> manager;
    ComPtr<ITfCompartment> field;
    if (FAILED(ctx->QueryInterface(IID_PPV_ARGS(&manager))) ||
        FAILED(manager->GetCompartment(key, &field)) || !field) return false;
    VARIANT value;
    VariantInit(&value);
    const bool disabled = field->GetValue(&value) == S_OK && value.vt == VT_I4 && value.lVal;
    VariantClear(&value);
    return disabled;
}

inline uint32_t Translate(WPARAM vk, LPARAM data, const BYTE *keys, bool composing) {
    if (vk > 255 || (keys[VK_CONTROL] | keys[VK_MENU] | keys[VK_LWIN] | keys[VK_RWIN]) & 0x80)
        return 0;
    if (composing && !(keys[VK_SHIFT] & 0x80)) {
        switch (vk) {
        case VK_BACK: return UCHI_BACKSPACE;
        case VK_DELETE: return UCHI_DELETE;
        case VK_LEFT: return UCHI_LEFT;
        case VK_RIGHT: return UCHI_RIGHT;
        case VK_HOME: return UCHI_HOME;
        case VK_END: return UCHI_END;
        case VK_RETURN: return UCHI_ENTER;
        case VK_ESCAPE: return UCHI_ESCAPE;
        case VK_F6: return UCHI_NEXT;
        case VK_F7: return UCHI_UNLOCK;
        case VK_F8: return UCHI_FIX;
        case VK_F9: return UCHI_SHORT;
        case VK_F10: return UCHI_RAW;
        default: break;
        }
    }
    if (vk == VK_PACKET || vk == VK_PROCESSKEY || vk < VK_SPACE || vk == VK_DELETE) return 0;
    wchar_t chars[8]{};
    // Flag 4 prevents ToUnicodeEx from consuming a pending dead key.
    const int count = ToUnicodeEx(static_cast<UINT>(vk), (data >> 16) & 0xff, keys, chars,
                                  8, 4, GetKeyboardLayout(0));
    return count == 1 && chars[0] >= 32 && chars[0] <= 126 ? chars[0] : 0;
}
} // namespace uchitsugi
