//! Read-only Japanese word forms derived from the open source Mozc data.
//! These are lower-priority edges, independent of the technical/typo trie.
//! The index is computed at build time, with no file I/O on the input path.
use crate::kana;
use std::cmp::Ordering;

const DATA: &str = include_str!("../data/mozc/general.tsv");
const OFFSETS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/lexicon.idx"));

#[derive(Clone, Copy)]
pub(crate) struct Lexeme {
    pub reading: &'static str,
    pub surfaces: &'static str,
    pub cost: i64,
}

fn offset(n: usize) -> usize {
    u32::from_le_bytes(OFFSETS[4 * n..4 * n + 4].try_into().unwrap()) as usize
}

fn row(n: usize) -> &'static str {
    DATA[offset(n)..offset(n + 1) - 1].trim_end_matches('\r')
}

// The source is sorted by kana. After matching each syllable, restrict the
// binary searches for the next one to just the remaining common prefix.
pub(crate) fn matches(keys: &str, commit: bool, mut emit: impl FnMut(usize, Lexeme)) {
    let mut range = 0..OFFSETS.len() / 4 - 1;
    let mut used = 0;
    let mut bytes = 0;
    while let Some((len, syllable)) = kana::syllable(&keys[used..], commit) {
        let cmp = |n| {
            let tail = &row(n).as_bytes()[bytes..];
            tail[..tail.len().min(syllable.len())].cmp(syllable.as_bytes())
        };
        let partition = |mut lo, mut hi, upper| {
            while lo < hi {
                let mid = lo + (hi - lo) / 2;
                let ord = cmp(mid);
                if ord == Ordering::Less || (upper && ord == Ordering::Equal) {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            lo
        };
        range.start = partition(range.start, range.end, false);
        range.end = partition(range.start, range.end, true);
        if range.is_empty() {
            break;
        }
        used += len;
        bytes += syllable.len();
        let first = row(range.start);
        if first.as_bytes()[bytes] == b'\t' {
            let (cost, surfaces) = first[bytes + 1..].split_once('\t').unwrap();
            emit(
                used,
                Lexeme {
                    reading: &first[..bytes],
                    surfaces,
                    cost: cost.parse().unwrap(),
                },
            );
            range.start += 1;
            if range.is_empty() {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_index_and_reading_variants() {
        for key in ["jitenshade", "zitensyade", "jitennsyade", "jitenshad"] {
            let mut seen = false;
            matches(key, true, |n, entry| {
                if entry.reading == "じてんしゃ" {
                    assert!(entry.surfaces.split('\t').any(|v| v == "自転車"));
                    assert!(key[..n].ends_with("ya") || key[..n].ends_with("ha"));
                    seen = true;
                }
            });
            assert!(seen, "{key}");
        }
    }
}
