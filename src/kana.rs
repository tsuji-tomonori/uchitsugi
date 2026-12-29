//! Readings and fallback syllables use the same romanization table.
use std::{collections::HashMap, sync::LazyLock};

struct Table {
    lookup: HashMap<&'static str, &'static str>,
    #[allow(dead_code)] // used by the build script and dictionary tests
    spellings: HashMap<&'static str, Vec<&'static str>>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    let mut lookup = HashMap::new();
    let mut spellings = HashMap::new();
    for row in include_str!("../data/romaji.txt").lines() {
        let mut cols = row.split_whitespace();
        let kana = cols.next().unwrap();
        let keys = cols.collect::<Vec<_>>();
        assert!(!keys.is_empty());
        for &key in &keys {
            assert!(lookup.insert(key, kana).is_none());
        }
        spellings.insert(kana, keys);
    }
    Table { lookup, spellings }
});

pub(crate) fn syllable(keys: &str, commit: bool) -> Option<(usize, &'static str)> {
    let bytes = keys.as_bytes();
    let first = *bytes.first()?;
    if !first.is_ascii_lowercase() && first != b'-' {
        return None;
    }
    let next = bytes.get(1);
    if first == b'n' {
        if next == Some(&b'n') && bytes.get(2).is_some_and(|b| b"aiueoy".contains(b)) {
            return Some((1, "ん")); // konnichi, not ko-n-i-chi
        }
        if next.map_or(commit, |b| !b"aiueoyn'".contains(b)) {
            return Some((1, "ん"));
        }
    } else if first.is_ascii_lowercase()
        && !b"aeiou".contains(&first)
        && (next == Some(&first) || keys.starts_with("tch"))
    {
        return Some((1, "っ"));
    }
    (1..=keys.len().min(4))
        .rev()
        .find_map(|len| TABLE.lookup.get(&keys[..len]).map(|&kana| (len, kana)))
}

/// Expand a dictionary reading once. Bound variation even for long foreign words.
#[allow(dead_code)] // used by the build script and dictionary tests
pub(crate) fn spellings(reading: &str) -> Vec<String> {
    if reading.is_ascii() {
        return vec![reading.to_owned()];
    }
    let mut rest = reading;
    let mut words = vec![String::new()];
    let mut geminate = false;
    while !rest.is_empty() {
        let mut chars = rest.chars();
        let c = chars.next().unwrap();
        let mut len = c.len_utf8();
        // A technical reading may include literal digits or a Latin acronym
        // (2しんすう, ipあどれす). Expand the kana on either side normally.
        if c.is_ascii_alphanumeric() {
            for word in &mut words {
                word.push(c.to_ascii_lowercase());
            }
            rest = &rest[len..];
            continue;
        }
        if c == 'っ' && !chars.as_str().is_empty() {
            geminate = true;
            rest = &rest[len..];
            continue;
        }
        if let Some(d) = chars.next() {
            let pair = len + d.len_utf8();
            if TABLE.spellings.contains_key(&rest[..pair]) {
                len = pair;
            }
        }
        let kana = &rest[..len];
        let mut variants = TABLE
            .spellings
            .get(kana)
            .unwrap_or_else(|| panic!("未登録のかな {kana}"))
            .clone();
        rest = &rest[len..];
        if kana == "うぉ" {
            // In foreign names, "wo" is common. The normal kana key remains を.
            variants.push("wo");
        }
        if kana == "ん" && !rest.starts_with(['あ', 'い', 'う', 'え', 'お', 'や', 'ゆ', 'よ'])
        {
            variants.insert(0, "n");
        }
        let mut next = Vec::new();
        for word in &words {
            for &key in &variants {
                if geminate && key == "chi" && next.len() < 63 {
                    next.push(format!("{word}tchi"));
                }
                let mut s = word.clone();
                if geminate {
                    s.push(key.as_bytes()[0] as char);
                }
                s.push_str(key);
                next.push(s);
                if next.len() >= 64 {
                    break;
                }
            }
            if next.len() >= 64 {
                break;
            }
        }
        words = next;
        geminate = false;
    }
    words
}

// Dense, ordered positions for the initial two kana of a general reading.
// The long vowel sign sorts after the contiguous hiragana range.
pub(crate) fn initial_pair(first: char, second: char) -> usize {
    const LONG: usize = 'ゔ' as usize - 'ぁ' as usize + 1;
    fn position(c: char) -> usize {
        match c {
            'ぁ'..='ゔ' => c as usize - 'ぁ' as usize,
            'ー' => LONG,
            _ => unreachable!("invalid kana in the built-in table"),
        }
    }
    position(first) * (LONG + 1) + position(second)
}

#[test]
fn evaluation_uses_the_same_reading_for_both_engines() {
    for row in include_str!("../tests/japanese.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let mut keys = fields[1];
        let mut kana = String::new();
        while !keys.is_empty() {
            let (n, mora) = syllable(keys, true).unwrap_or_else(|| panic!("{} {keys}", fields[0]));
            kana.push_str(mora);
            keys = &keys[n..];
        }
        assert_eq!(kana, fields[2], "{}", fields[0]);
    }
}
