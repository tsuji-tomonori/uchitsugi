//! 打継 — an offline composer. A session owns only its uncommitted ASCII keys.
#![forbid(unsafe_code)]

mod catalog;
#[cfg(test)]
mod compiler;
mod convert;
mod dictionary;
mod japanese;
mod kana;
mod lexicon;
mod protect;
mod session;
mod typo;
#[cfg(test)]
mod verbs;

pub use japanese::{KanaKanji, Reading};
use serde::Serialize;
pub use session::{Context, Event, Options, Reply, Session, State};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Term,
    Japanese,
    Kana,
    Literal,
    Protected,
    Correction,
    Suggestion,
    Partial,
}

/// Half-open ranges. Key offsets count ASCII keystrokes, display offsets count UTF-16 units.
#[derive(Debug, Clone, Eq, PartialEq, Serialize)]
pub struct Segment {
    pub start: usize,
    pub end: usize,
    pub display_start: usize,
    pub display_end: usize,
    pub kind: Kind,
    pub choices: Vec<String>,
    pub locked: bool,
    #[serde(skip)]
    reading: Option<&'static str>,
}

impl Segment {
    pub fn text(&self) -> &str {
        &self.choices[0]
    }

    fn new(start: usize, raw: &str, kind: Kind, mut choices: Vec<String>) -> Self {
        if !choices.iter().any(|c| c == raw) {
            choices.push(raw.to_owned());
        }
        Self {
            start,
            end: start + raw.len(),
            kind,
            choices,
            locked: false,
            reading: None,
            display_start: 0,
            display_end: 0,
        }
    }

    fn shift(&mut self, delta: isize) {
        self.start = self.start.saturating_add_signed(delta);
        self.end = self.end.saturating_add_signed(delta);
    }

    fn display_offset(&self, key: usize) -> usize {
        let text = self.text();
        let count = text.graphemes(true).count();
        let len = self.end - self.start;
        let at = ((key - self.start) * count + len / 2) / len;
        self.display_start
            + text
                .graphemes(true)
                .take(at)
                .map(|s| s.encode_utf16().count())
                .sum::<usize>()
    }
}

/// Return UTF-16 offsets at which a host editor can safely split its text.
pub fn grapheme_boundaries(s: &str) -> Vec<usize> {
    let mut n = 0;
    std::iter::once(0)
        .chain(s.graphemes(true).map(|g| {
            n += g.encode_utf16().count();
            n
        }))
        .collect()
}

/// Optional eager initialization for interactive hosts. Does not consume input.
pub fn warm_up() {
    kana::syllable("a", false);
    protect::warm_up();
}
