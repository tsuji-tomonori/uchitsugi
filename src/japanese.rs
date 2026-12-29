use crate::{Context, State};

/// Replaceable local kana-kanji conversion. The dictionary result remains
/// usable while a host waits for a suggestion, or if the backend is absent.
pub trait KanaKanji {
    fn convert(&self, kana: &str) -> Option<String>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reading {
    pub revision: u64,
    pub start: usize,
    pub end: usize,
    pub kana: String,
}

impl State {
    /// Snapshot only contiguous, unlocked Japanese readings. The converter
    /// receives neither the surrounding raw keys nor technical/opaque spans.
    pub fn readings(&self) -> Vec<Reading> {
        if self.options.raw || self.context != Context::Prose {
            return vec![];
        }
        let mut out: Vec<Reading> = vec![];
        for s in &self.segments {
            if s.locked {
                continue;
            }
            let Some(yomi) = s.reading else {
                continue;
            };
            if let Some(last) = out.last_mut().filter(|r| r.end == s.start) {
                last.end = s.end;
                last.kana.push_str(yomi);
            } else {
                out.push(Reading {
                    revision: self.revision,
                    start: s.start,
                    end: s.end,
                    kana: yomi.to_owned(),
                });
            }
        }
        out
    }
}
