//! Immutable, build-time compiled spelling trie. The OS can share these pages
//! across applications. Only the selected candidates are copied into a session.

pub(crate) enum Entry {
    Term(&'static str),
    Brand(&'static str),
    Typo(&'static [&'static str]),
    Japanese(Word),
}

pub(crate) struct Word {
    pub reading: &'static str,
    pub choices: &'static [&'static str],
    pub technical: bool,
    pub volitional: bool,
}

pub(crate) struct Node {
    pub entry: Option<Entry>,
    pub verbatim: &'static [&'static str],
    pub term_prefix: bool,
}

include!(concat!(env!("OUT_DIR"), "/terms.rs"));
static LETTERS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/letters.bin"));
static STATES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/states.bin"));

fn index(offset: usize) -> usize {
    u32::from_le_bytes(STATES[offset..offset + 4].try_into().unwrap()) as usize
}

pub(crate) struct Trie;
pub(crate) const DICT: Trie = Trie;

impl Trie {
    // Each state stores two little-endian u32s, first child and value index.
    // The letter position in the breadth-first table is the next state ID.
    pub fn matches<'a>(&self, input: &'a str) -> impl Iterator<Item = (usize, &'static Node)> + 'a {
        Self::walk(input.bytes())
    }

    /// The first byte selects the counter branch, and isn't a user key.
    pub fn counters<'a>(
        &self,
        input: &'a str,
    ) -> impl Iterator<Item = (usize, &'static Word)> + 'a {
        Self::walk(std::iter::once(0).chain(input.bytes())).filter_map(|(len, node)| {
            match &node.entry {
                Some(Entry::Japanese(word)) => Some((len - 1, word)),
                _ => None,
            }
        })
    }

    fn walk(bytes: impl Iterator<Item = u8>) -> impl Iterator<Item = (usize, &'static Node)> {
        let mut at = 0;
        bytes.enumerate().map_while(move |(i, byte)| {
            let start = index(at);
            let children = &LETTERS[start..index(at + 8)];
            let offset = if children.len() <= 8 {
                children.iter().position(|&ch| ch == byte)?
            } else {
                children.binary_search(&byte).ok()?
            };
            at = (start + offset) * 8;
            Some((i + 1, &VALUES[index(at + 4)]))
        })
    }

    pub fn suggestions(&self, word: &str) -> Vec<String> {
        if !(6..=32).contains(&word.len()) || !word.bytes().all(|b| b.is_ascii_lowercase()) {
            return vec![];
        }
        PRODUCTS
            .iter()
            .filter(|(product, _)| crate::typo::weak_match(word, product))
            .map(|&(_, term)| term.to_owned())
            .collect()
    }
}
