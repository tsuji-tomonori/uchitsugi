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
    assert(!uchi_resolve(session, frame.ticket + 1, 1));
    assert(uchi_resolve(session, frame.ticket, accept));
    assert(!uchi_resolve(session, frame.ticket, 1));
    return text;
}

int main() {
    auto *s = uchi_create();
    UchiFrame frame{};
    assert(!uchi_prepare(s, 'l', &frame));
    uchi_focus(s, 1);
    for (auto key : std::string("lambd")) apply(s, key, UCHI_MARK);
    assert(apply(s, 'a', UCHI_MARK, false) == u"AWS Lambda");
    assert(apply(s, 'a', UCHI_MARK) == u"AWS Lambda");
    assert(apply(s, UCHI_NEXT, UCHI_MARK) == u"Lambda");
    assert(apply(s, UCHI_NEXT, UCHI_MARK) == u"lambda");
    assert(apply(s, UCHI_UNLOCK, UCHI_MARK) == u"AWS Lambda");
    apply(s, 'd', UCHI_MARK);
    assert(apply(s, 'e', UCHI_MARK) == u"AWS Lambdaで");
    assert(apply(s, UCHI_RAW, UCHI_MARK) == u"lambdade");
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
    uchi_destroy(s);
}
