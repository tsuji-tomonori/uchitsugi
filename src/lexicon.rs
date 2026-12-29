//! Read-only Japanese word forms derived from the open source Mozc data.
//! These are lower-priority edges, independent of the technical/typo trie.
//! The index is computed at build time, with no file I/O on the input path.
use crate::kana;
use std::cmp::Ordering;

const DATA: &str = include_str!("../data/mozc/general.tsv");
const OFFSETS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/lexicon.idx"));

const PREFIX: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/prefix.idx"));

fn prefix(first: char, second: char) -> std::ops::Range<usize> {
    let pos = kana::initial_pair(first, second) * 4;
    let start = u32::from_le_bytes(PREFIX[pos..pos + 4].try_into().unwrap());
    let end = u32::from_le_bytes(PREFIX[pos + 4..pos + 8].try_into().unwrap());
    start as usize..end as usize
}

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
pub(crate) type Syllable = Option<(usize, &'static str)>;

pub(crate) fn matches(syllables: &[Syllable], mut emit: impl FnMut(usize, Lexeme)) {
    let Some(&(len, first)) = syllables.first().and_then(|s| s.as_ref()) else {
        return;
    };
    let mut chars = first.chars();
    let head = chars.next().unwrap();
    let Some(second) = chars
        .next()
        .or_else(|| syllables.get(len)?.as_ref()?.1.chars().next())
    else {
        return;
    };
    let mut range = prefix(head, second);
    if range.is_empty() {
        return;
    }
    let mut used = 0;
    let mut bytes = 0;
    while let Some(&Some((len, syllable))) = syllables.get(used) {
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
        // The prefix table already matched two UTF-8 kana. A digraph
        // may extend past the second character, so still compare it in full.
        if bytes + syllable.len() > 6 {
            range.start = partition(range.start, range.end, false);
            range.end = partition(range.start, range.end, true);
            if range.is_empty() {
                break;
            }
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
    fn all_readings_have_correct_byte_and_prefix_offsets() {
        for (n, line) in DATA.lines().enumerate() {
            let mut chars = line.chars();
            assert!(prefix(chars.next().unwrap(), chars.next().unwrap()).contains(&n));
            assert_eq!(row(n), line);
        }
    }

    #[test]
    fn prefix_index_and_reading_variants() {
        for key in ["jitenshade", "zitensyade", "jitennsyade", "jitenshad"] {
            let mut seen = false;
            let syllables: Vec<_> = (0..key.len())
                .map(|i| kana::syllable(&key[i..], true))
                .collect();
            matches(&syllables, |n, entry| {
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
