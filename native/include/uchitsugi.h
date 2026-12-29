#ifndef UCHITSUGI_H
#define UCHITSUGI_H
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* One thread-confined session per input context. Initially inactive. */
typedef struct UchiSession UchiSession;
typedef enum {
    UCHI_NONE = 0, UCHI_MARK = 1, UCHI_COMMIT = 2, UCHI_CANCEL = 3
} UchiAction;
typedef enum {
    UCHI_BACKSPACE = 128, UCHI_DELETE, UCHI_LEFT, UCHI_RIGHT, UCHI_HOME,
    UCHI_END, UCHI_ENTER, UCHI_ESCAPE, UCHI_RAW, UCHI_NEXT, UCHI_UNLOCK,
    UCHI_FIX, UCHI_SHORT
} UchiKey;
typedef struct {
    uint64_t ticket;
    uint32_t action;
    const uint16_t *text;
    size_t length, anchor, cursor;
} UchiFrame;

UchiSession *uchi_create(void);
void uchi_destroy(UchiSession *s);
/* Reset on focus change. Pass 1 only for ordinary, permitted prose.
   Do not call prepare with a protected key, shortcut, or pasted text. */
void uchi_focus(UchiSession *s, uint32_t allow_prose);
/* Printable ASCII 32..126 or UchiKey. 0 = do not consume the key.
   UCHI_NONE means consume without changing text (e.g. F7 with no lock).
   On success, the UTF-16 buffer is borrowed until resolve/focus/destroy.
   Copy it before invoking reentrant OS APIs. */
uint32_t uchi_prepare(UchiSession *s, uint32_t key, UchiFrame *frame);
/* Only a pending UCHI_NEXT provides candidates. Index 0 is the selected
   form. The length is in UTF-16 code units. Zero and NULL mean end of list
   or invalid ticket. The view has the same lifetime as the prepared frame. */
size_t uchi_candidate(const UchiSession *s, uint64_t ticket, size_t index, const uint16_t **out);
/* Resolve even on failure. Zero accepted rolls the engine back.
   A stale ticket or one from before a focus change is ignored. */
uint32_t uchi_resolve(UchiSession *s, uint64_t ticket, uint32_t accepted);

#ifdef __cplusplus
}
#endif
#endif
