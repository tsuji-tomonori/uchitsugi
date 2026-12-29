#pragma once
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <initializer_list>
#include <windows.h>
#include <msctf.h>
#include <wrl/client.h>

namespace uchitsugi {
using Microsoft::WRL::ComPtr;
inline constexpr CLSID kService = {0x2820f649,0x3156,0x420a,{0x80,0x9d,0x03,0x67,0xe5,0x22,0xba,0xff}};
inline constexpr GUID kProfile = {0xd27c1494,0xa73c,0x4d1a,{0x8c,0x52,0x64,0x7d,0x62,0xe6,0xba,0x02}};
inline constexpr LANGID kJapanese = MAKELANGID(LANG_JAPANESE, SUBLANG_DEFAULT);
inline constexpr wchar_t kName[] = L"打継 (Uchitsugi)";
inline constexpr wchar_t kClass[] = L"SOFTWARE\\Classes\\CLSID\\{2820F649-3156-420A-809D-0367E522BAFF}";
extern HMODULE module;
} // namespace uchitsugi
