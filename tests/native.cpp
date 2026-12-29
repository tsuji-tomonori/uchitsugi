#include "uchitsugi.h"
#include <cassert>
#include <string>

static std::u16string apply(UchiSession *session, uint32_t key, UchiAction action,
                            bool accept = true) {
    UchiFrame frame{};
    assert(uchi_prepare(session, key, &frame));
    assert(frame.action == static_cast<uint32_t>(action));
    if (action == UCHI_MARK) {
        assert(frame.anchor <= frame.length && frame.cursor <= frame.length);
    }
    std::u16string text;
    if (frame.length) text.assign(frame.text, frame.text + frame.length);
    const uint16_t *candidate = nullptr;
    assert(!uchi_candidate(session, frame.ticket + 1, 0, &candidate) && !candidate);
    assert(!uchi_candidate(session, frame.ticket, SIZE_MAX, &candidate) && !candidate);
    if (key == UCHI_NEXT && action == UCHI_MARK) {
        size_t length = uchi_candidate(session, frame.ticket, 0, &candidate);
        assert(length && std::u16string(candidate, candidate + length) == text);
        length = uchi_candidate(session, frame.ticket, 1, &candidate);
        assert(length && std::u16string(candidate, candidate + length) != text);
    } else {
        assert(!uchi_candidate(session, frame.ticket, 0, &candidate) && !candidate);
    }
    assert(!uchi_resolve(session, frame.ticket + 1, 1));
    assert(uchi_resolve(session, frame.ticket, accept));
    assert(!uchi_resolve(session, frame.ticket, 1));
    assert(!uchi_candidate(session, frame.ticket, 0, &candidate) && !candidate);
    return text;
}

int main() {
    auto *s = uchi_create();
    UchiFrame frame{};
    assert(!uchi_prepare(s, 'l', &frame));
    uchi_focus(s, 1);
    assert(!uchi_prepare(s, UCHI_NEXT, &frame));
    assert(!uchi_prepare(s, UCHI_UNLOCK, &frame));
    assert(apply(s, 'l', UCHI_MARK) == u"l");
    apply(s, UCHI_NEXT, UCHI_NONE);
    apply(s, UCHI_UNLOCK, UCHI_NONE);
    for (auto key : std::string("ambd")) apply(s, key, UCHI_MARK);
    assert(apply(s, 'a', UCHI_MARK, false) == u"AWS Lambda");
    assert(apply(s, 'a', UCHI_MARK) == u"AWS Lambda");
    assert(apply(s, UCHI_NEXT, UCHI_MARK, false) == u"Lambda");
    assert(apply(s, UCHI_NEXT, UCHI_MARK) == u"Lambda");
    assert(apply(s, UCHI_NEXT, UCHI_MARK) == u"lambda");
    assert(apply(s, UCHI_UNLOCK, UCHI_MARK) == u"AWS Lambda");
    apply(s, 'd', UCHI_MARK);
    assert(apply(s, 'e', UCHI_MARK) == u"AWS Lambdaで");
    assert(apply(s, UCHI_RAW, UCHI_MARK) == u"lambdade");
    apply(s, UCHI_NEXT, UCHI_NONE);
    apply(s, UCHI_UNLOCK, UCHI_NONE);
    apply(s, UCHI_RAW, UCHI_MARK);
    apply(s, UCHI_BACKSPACE, UCHI_MARK);
    apply(s, 'e', UCHI_MARK);
    assert(apply(s, UCHI_ENTER, UCHI_COMMIT) == u"AWS Lambdaで");
    assert(!uchi_prepare(s, UCHI_ENTER, &frame));
    assert(!uchi_prepare(s, 0, &frame));
    assert(uchi_prepare(s, 'x', &frame));
    auto ticket = frame.ticket;
    UchiFrame other{};
    assert(!uchi_prepare(s, 'y', &other));
    uchi_focus(s, 0);
    assert(!uchi_resolve(s, ticket, 1));
    assert(!uchi_prepare(s, 'q', &other) && !other.length && !other.text);
    uchi_focus(s, 1);
    for (auto c : std::string("DynamoD")) apply(s, c, UCHI_MARK);
    assert(apply(s, UCHI_ENTER, UCHI_COMMIT) == u"Amazon DynamoDB");
    apply(s, 'x', UCHI_MARK);
    apply(s, UCHI_ESCAPE, UCHI_CANCEL);
    for (auto c : std::string("lambda")) apply(s, c, UCHI_MARK);
    assert(uchi_prepare(s, UCHI_NEXT, &frame));
    const uint16_t *choice = nullptr;
    assert(uchi_candidate(s, frame.ticket, 1, &choice) && choice);
    uchi_focus(s, 0);
    assert(!uchi_candidate(s, frame.ticket, 0, &choice) && !choice);
    assert(!uchi_candidate(nullptr, frame.ticket, 0, &choice));
    assert(!uchi_candidate(s, frame.ticket, 0, nullptr));
    assert(!uchi_resolve(s, frame.ticket, 1));
    uchi_destroy(s);
}
