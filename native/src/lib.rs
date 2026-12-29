//! Minimal synchronous C bridge. The host controls input eligibility and owns
//! its marked range. Never mutate the active session before the OS accepts it.
#![deny(unsafe_op_in_unsafe_fn)]

use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};
use uchitsugi::{Event, Kind, Reply, Session};

#[repr(C)]
pub struct UchiFrame {
    ticket: u64,
    action: u32,
    text: *const u16,
    length: usize,
    anchor: usize,
    cursor: usize,
}

struct Pending {
    next: Session,
    text: Vec<u16>,
}

#[derive(Default)]
pub struct UchiSession {
    enabled: bool,
    live: Session,
    ticket: u64,
    pending: Option<Pending>,
}

fn event(session: &Session, key: u32) -> Option<Event> {
    let state = session.state();
    let name = match key {
        32..=126 => {
            return Some(Event::Key {
                key: char::from(key as u8).into(),
            })
        }
        128 => "Backspace",
        129 => "Delete",
        130 => "Left",
        131 => "Right",
        132 => "Home",
        133 => "End",
        134 => "Enter",
        135 => "Escape",
        136 => "F10",
        137 | 138 => {
            let segment = state.segments.iter().rposition(|s| {
                s.start < state.cursor
                    && if key == 138 {
                        s.locked
                    } else {
                        s.choices.len() > 1 && !matches!(s.kind, Kind::Protected | Kind::Literal)
                    }
            })?;
            let revision = state.revision;
            return Some(if key == 137 {
                Event::Choose {
                    revision,
                    segment,
                    choice: 1,
                }
            } else {
                Event::Unlock { revision, segment }
            });
        }
        139 | 140 => {
            let mut options = state.options;
            if key == 139 {
                options.fix = !options.fix;
            } else {
                options.short = !options.short;
            }
            return Some(Event::Options { options });
        }
        _ => return None,
    };
    Some(Event::Key { key: name.into() })
}

impl UchiSession {
    fn prepare(&mut self, key: u32) -> Option<UchiFrame> {
        if !self.enabled || self.pending.is_some() {
            return None;
        }
        let command = event(&self.live, key)?;
        let mut next = self.live.clone();
        let Reply {
            handled,
            commit,
            cancelled,
            state,
        } = next.apply(command);
        if !handled {
            return None;
        }
        let (action, value) = if let Some(text) = commit.as_ref() {
            (2, text.as_str())
        } else if cancelled {
            (3, "")
        } else if !state.raw.is_empty() {
            (1, state.preedit.as_str())
        } else {
            (0, "")
        };
        let [anchor, cursor] = state.selection;
        let text: Vec<u16> = value.encode_utf16().collect();
        self.ticket = self.ticket.checked_add(1)?;
        let frame = UchiFrame {
            ticket: self.ticket,
            action,
            text: if text.is_empty() {
                ptr::null()
            } else {
                text.as_ptr()
            },
            length: text.len(),
            anchor,
            cursor,
        };
        self.pending = Some(Pending { next, text });
        Some(frame)
    }
}

#[no_mangle]
pub extern "C" fn uchi_create() -> *mut UchiSession {
    if catch_unwind(uchitsugi::warm_up).is_err() {
        return ptr::null_mut();
    }
    Box::into_raw(Box::default())
}

/// # Safety
/// Pass null or a live pointer returned by uchi_create, exactly once.
#[no_mangle]
pub unsafe extern "C" fn uchi_destroy(session: *mut UchiSession) {
    if !session.is_null() {
        // SAFETY: ownership is returned to the allocator that created the handle.
        unsafe {
            drop(Box::from_raw(session));
        }
    }
}

/// # Safety
/// The session must be exclusively borrowed, and all frame borrows must have ended.
#[no_mangle]
pub unsafe extern "C" fn uchi_focus(session: *mut UchiSession, allow_prose: u32) {
    // SAFETY: the caller exclusively owns the session.
    if let Some(s) = unsafe { session.as_mut() } {
        s.enabled = allow_prose == 1;
        s.pending = None;
        s.live = Session::default();
    }
}

/// # Safety
/// The session must be exclusively borrowed. On success the writable output
/// frame points into session-owned storage until resolve, focus or destroy.
#[no_mangle]
pub unsafe extern "C" fn uchi_prepare(
    session: *mut UchiSession,
    key: u32,
    out: *mut UchiFrame,
) -> u32 {
    if out.is_null() {
        return 0;
    }
    // SAFETY: output is writable and independent from the session.
    unsafe {
        ptr::write(
            out,
            UchiFrame {
                ticket: 0,
                action: 0,
                text: ptr::null(),
                length: 0,
                anchor: 0,
                cursor: 0,
            },
        )
    }
    // SAFETY: the caller exclusively owns the session.
    let Some(s) = (unsafe { session.as_mut() }) else {
        return 0;
    };
    match catch_unwind(AssertUnwindSafe(|| s.prepare(key))) {
        Ok(Some(frame)) => {
            // SAFETY: the output has been checked above.
            unsafe {
                ptr::write(out, frame);
            }
            1
        }
        _ => 0,
    }
}

/// # Safety
/// The session must be exclusively borrowed. No frame may be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn uchi_resolve(
    session: *mut UchiSession,
    ticket: u64,
    accepted: u32,
) -> u32 {
    // SAFETY: the caller exclusively owns the session.
    let Some(s) = (unsafe { session.as_mut() }) else {
        return 0;
    };
    if ticket != s.ticket {
        return 0;
    }
    let Some(Pending { next, text }) = s.pending.take() else {
        return 0;
    };
    drop(text);
    if accepted == 1 {
        s.live = next;
    }
    1
}
