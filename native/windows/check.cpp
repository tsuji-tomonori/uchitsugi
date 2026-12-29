// Compile-only entry for an x64 Native Tools prompt. Does not register a TIP.
#include "tsf.hpp"
#include <cstddef>

static_assert(sizeof(wchar_t) == sizeof(uint16_t));
static_assert(sizeof(void *) == 8 && sizeof(UchiFrame) == 48);
static_assert(offsetof(UchiFrame, text) == 16);
static_assert(offsetof(UchiFrame, cursor) == 40);

[[maybe_unused]] static HRESULT TryKey(ITfContext *context, ITfCompositionSink *sink, TfClientId id,
               uint32_t key, bool prose) {
    auto state = std::make_shared<uchitsugi::TsfComposition>(context);
    return uchitsugi::KeyEditSession::Request(state, id, sink, key, prose);
}
