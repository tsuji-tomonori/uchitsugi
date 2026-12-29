use crate::{convert, Kind, Segment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Context {
    #[default]
    Prose,
    Code,
    Shell,
    Protected,
    Excluded,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Options {
    pub raw: bool,
    pub fix: bool,
    pub short: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            raw: false,
            short: false,
            fix: true,
        }
    }
}

/// One printable ASCII key or one named editing command per Key event.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Event {
    Key {
        key: String,
    },
    Select {
        anchor: usize,
        cursor: usize,
    },
    SelectDisplay {
        anchor: usize,
        cursor: usize,
    },
    Choose {
        revision: u64,
        segment: usize,
        choice: usize,
    },
    Unlock {
        revision: u64,
        segment: usize,
    },
    Options {
        #[serde(flatten)]
        options: Options,
    },
    Focus {
        context: Context,
    },
    Blur,
    Paste,
    Commit,
    Cancel,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct State {
    pub revision: u64,
    pub context: Context,
    pub options: Options,
    pub raw: String,
    pub anchor: usize,
    pub cursor: usize,
    pub preedit: String,
    pub selection: [usize; 2],
    pub segments: Vec<Segment>,
}

impl State {
    fn display_at(&self, key: usize) -> usize {
        self.segments
            .iter()
            .find(|s| key <= s.end)
            .map_or(0, |s| s.display_offset(key))
    }

    fn key_at(&self, pos: usize) -> Option<usize> {
        if pos == 0 {
            return Some(0);
        }
        let s = self.segments.iter().find(|s| pos <= s.display_end)?;
        let len = s.display_end - s.display_start;
        Some(s.start + ((pos - s.display_start) * (s.end - s.start) + len / 2) / len)
    }
}

/// Only this event's commit is returned. No history of accepted text is stored.
#[derive(Debug, Serialize)]
pub struct Reply<'a> {
    pub handled: bool,
    pub commit: Option<String>,
    pub cancelled: bool,
    #[serde(flatten)]
    pub state: &'a State,
}

#[derive(Default, Clone)]
pub struct Session {
    state: State,
    locks: Vec<Segment>,
}

impl Session {
    pub fn new(context: Context, options: Options) -> Self {
        Self {
            state: State {
                context,
                options,
                ..State::default()
            },
            locks: vec![],
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn key(&mut self, key: impl Into<String>) -> Reply<'_> {
        self.apply(Event::Key { key: key.into() })
    }

    fn clear(&mut self) {
        self.locks.clear();
        self.state = State {
            revision: self.state.revision,
            context: self.state.context,
            options: self.state.options,
            ..State::default()
        };
    }

    fn reply(&self, handled: bool) -> Reply<'_> {
        Reply {
            handled,
            commit: None,
            cancelled: false,
            state: &self.state,
        }
    }

    fn render(&mut self, committing: bool) {
        let s = &mut self.state;
        s.segments.clear();
        s.preedit.clear();
        if s.raw.is_empty() {
            return;
        }
        if s.options.raw || s.context != Context::Prose {
            s.segments
                .push(Segment::new(0, &s.raw, Kind::Literal, vec![]));
        } else {
            let mut start = 0;
            for lock in &self.locks {
                convert::append(
                    &mut s.segments,
                    &s.raw,
                    start..lock.start,
                    s.options,
                    committing,
                );
                s.segments.push(lock.clone());
                start = lock.end;
            }
            convert::append(
                &mut s.segments,
                &s.raw,
                start..s.raw.len(),
                s.options,
                committing,
            );
        }
        let mut position = 0;
        for segment in &mut s.segments {
            segment.display_start = position;
            position += segment.text().encode_utf16().count();
            segment.display_end = position;
            s.preedit.push_str(segment.text());
        }
    }

    fn edit(&mut self, start: usize, end: usize, text: &str) {
        // Keep pins on both sides. Only editing the pinned letters releases a pin.
        self.locks.retain_mut(|pin| {
            if pin.start >= end {
                pin.shift(text.len() as isize - (end - start) as isize);
            } else if pin.end > start {
                return false;
            }
            true
        });
        self.state.raw.replace_range(start..end, text);
        self.state.cursor = start + text.len();
        self.state.anchor = self.state.cursor;
    }

    fn pin(&mut self, mut pin: Segment) {
        pin.locked = true;
        self.locks.retain(|old| old.start != pin.start);
        let pos = self.locks.partition_point(|old| old.start < pin.start);
        self.locks.insert(pos, pin);
    }

    /// Apply a user-selected local kana-kanji candidate, only while its entire
    /// original Japanese span is still current and unlocked.
    pub fn accept_japanese(&mut self, span: &crate::Reading, text: &str) -> Reply<'_> {
        if span.revision != self.state.revision
            || text.is_empty()
            || text.len() > 4096
            || text.chars().any(char::is_control)
            || !self.state.readings().contains(span)
        {
            return self.reply(false);
        }
        let mut choices = vec![text.to_owned()];
        let original = self
            .state
            .segments
            .iter()
            .filter(|s| s.start >= span.start && s.end <= span.end)
            .map(Segment::text)
            .collect::<String>();
        if original != text {
            choices.push(original);
        }
        self.pin(Segment::new(
            span.start,
            &self.state.raw[span.start..span.end],
            Kind::Japanese,
            choices,
        ));
        self.render(false);
        self.updated();
        self.reply(true)
    }

    fn updated(&mut self) {
        let s = &mut self.state;
        s.revision += 1;
        s.selection = [s.display_at(s.anchor), s.display_at(s.cursor)];
    }

    pub fn apply(&mut self, event: Event) -> Reply<'_> {
        let active = !self.state.raw.is_empty();
        let mut redraw = true;
        let mut handled = true;
        let mut commit = None;
        let mut cancelled = false;
        let s = &mut self.state;
        let (a, b) = (s.anchor.min(s.cursor), s.anchor.max(s.cursor));
        match event {
            Event::Focus { context } => {
                s.context = context;
                self.clear();
                cancelled = active;
                handled = false;
            }
            Event::Options { options } => s.options = options,
            _ if matches!(s.context, Context::Protected | Context::Excluded) => {
                return self.reply(false)
            }
            Event::Key { key } => match key.as_str() {
                "Enter" => return self.apply(Event::Commit),
                "Escape" => return self.apply(Event::Cancel),
                "F10" => s.options.raw = !s.options.raw,
                "Backspace" | "Delete" if active => {
                    if a != b {
                        self.edit(a, b, "");
                    } else if key == "Backspace" && a > 0 {
                        self.edit(a - 1, a, "");
                    } else if key == "Delete" && a < s.raw.len() {
                        self.edit(a, a + 1, "");
                    }
                    cancelled = self.state.raw.is_empty();
                }
                "Left" | "Right" | "Home" | "End" if active => {
                    s.cursor = match key.as_str() {
                        "Left" if a == b => a.saturating_sub(1),
                        "Left" => a,
                        "Right" if a == b => (a + 1).min(s.raw.len()),
                        "Right" => b,
                        "Home" => 0,
                        _ => s.raw.len(),
                    };
                    s.anchor = s.cursor;
                    redraw = false;
                }
                _ if key.len() == 1 && (b' '..=b'~').contains(&key.as_bytes()[0]) => {
                    self.edit(a, b, &key)
                }
                _ => return self.reply(false),
            },
            Event::Select { anchor, cursor } if anchor.max(cursor) <= s.raw.len() => {
                s.anchor = anchor;
                s.cursor = cursor;
                redraw = false;
            }
            Event::SelectDisplay { anchor, cursor } => {
                let (Some(a), Some(c)) = (s.key_at(anchor), s.key_at(cursor)) else {
                    return self.reply(false);
                };
                (s.anchor, s.cursor) = (a, c);
                redraw = false;
            }
            Event::Choose {
                revision,
                segment,
                choice,
            } if revision == s.revision => {
                let Some(mut pin) = s.segments.get(segment).cloned() else {
                    return self.reply(false);
                };
                if choice >= pin.choices.len()
                    || s.options.raw
                    || s.context != Context::Prose
                    || pin.kind == Kind::Protected
                {
                    return self.reply(false);
                }
                pin.choices.rotate_left(choice);
                self.pin(pin);
            }
            Event::Unlock { revision, segment } if revision == s.revision => {
                let Some(pin) = s.segments.get(segment).filter(|s| s.locked) else {
                    return self.reply(false);
                };
                self.locks.retain(|old| old.start != pin.start);
            }
            Event::Commit | Event::Blur | Event::Paste | Event::Cancel => {
                cancelled = active && matches!(event, Event::Cancel);
                handled = active && matches!(event, Event::Commit | Event::Cancel);
                if active && !cancelled {
                    self.render(true);
                    commit = Some(std::mem::take(&mut self.state.preedit));
                }
                self.clear();
                if matches!(event, Event::Blur) {
                    self.state.context = Context::Excluded;
                }
                redraw = false;
            }
            _ => return self.reply(false),
        }
        if redraw {
            self.render(false);
        }
        self.updated();
        Reply {
            handled,
            commit,
            cancelled,
            state: &self.state,
        }
    }
}
