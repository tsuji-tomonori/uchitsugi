use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Term {
    display: String,
    kana: Vec<String>,
    aliases: Vec<String>,
}

#[derive(Debug)]
pub(crate) enum Entry {
    Term(String),
    Brand(String),
    Typo(Vec<String>),
    Japanese(Word),
}

#[derive(Debug)]
pub(crate) struct Word {
    pub reading: String,
    pub choices: Vec<String>,
}

#[derive(Default)]
pub(crate) struct Node {
    children: Vec<(u8, usize)>,
    pub entry: Option<Entry>,
    pub term_prefix: bool,
}

pub(crate) struct Trie {
    nodes: Vec<Node>,
    products: Vec<(String, String)>,
}

pub(crate) fn short(name: &str) -> &str {
    name.strip_prefix("Amazon ")
        .or_else(|| name.strip_prefix("AWS "))
        .unwrap_or(name)
}

impl Trie {
    fn add(&mut self, key: &str, entry: Entry) {
        let mut at = 0;
        for byte in key.bytes() {
            if matches!(entry, Entry::Term(_)) {
                self.nodes[at].term_prefix = true;
            }
            let next = self.nodes[at].children.iter().find(|(b, _)| *b == byte);
            at = if let Some((_, index)) = next {
                *index
            } else {
                let next = self.nodes.len();
                self.nodes[at].children.push((byte, next));
                self.nodes.push(Node::default());
                next
            };
        }
        let slot = &mut self.nodes[at].entry;
        match (slot, entry) {
            (Some(Entry::Typo(existing)), Entry::Typo(terms)) => {
                for term in terms {
                    if !existing.contains(&term) {
                        existing.push(term);
                    }
                }
            }
            (Some(_), Entry::Typo(_)) => {}
            (Some(Entry::Term(term)), Entry::Term(other)) => {
                assert_eq!(*term, other, "辞書キーの衝突 {key}")
            }
            (Some(Entry::Term(_)), Entry::Brand(_)) | (Some(Entry::Brand(_)), Entry::Term(_)) => {
                panic!("ブランドの異なる表記と正式名が衝突しています")
            }
            (Some(Entry::Term(_)), Entry::Japanese(_)) => panic!("用語と一般語の衝突 {key}"),
            (Some(Entry::Japanese(word)), Entry::Japanese(new)) => {
                // Keep curated homophones first, then append generated ones.
                // Distinct readings sharing a romanization still require review.
                assert_eq!(word.reading, new.reading, "読みの衝突 {key}");
                for candidate in new.choices {
                    if !word.choices.contains(&candidate) {
                        word.choices.push(candidate);
                    }
                }
            }
            (slot, new) => *slot = Some(new),
        }
    }

    // Weaker matches never become the first choice. Restrict to single
    // words so a late correction cannot consume a following Japanese clause.
    pub fn suggestions(&self, word: &str) -> Vec<String> {
        if !(6..=32).contains(&word.len()) || !word.bytes().all(|b| b.is_ascii_lowercase()) {
            return vec![];
        }
        self.products
            .iter()
            .filter(|(product, _)| crate::typo::weak_match(word, product))
            .map(|(_, term)| term.clone())
            .collect()
    }

    pub fn matches<'a, 'b>(&'a self, input: &'b str) -> impl Iterator<Item = (usize, &'a Node)> + 'b
    where
        'a: 'b,
    {
        let mut at = 0;
        input.bytes().enumerate().map_while(move |(i, byte)| {
            at = self.nodes[at].children.iter().find(|(b, _)| *b == byte)?.1;
            Some((i + 1, &self.nodes[at]))
        })
    }
}

// Exact matches only. An organization can provide a non-ASCII display
// form with one or more explicit ASCII aliases. It cannot override a name.
fn add_terms(trie: &mut Trie, source: &str) {
    for (row, line) in source.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut cols = line.split('\t');
        let display = cols.next().unwrap();
        assert!(
            !display.is_empty()
                && !display.chars().any(char::is_control)
                && display.trim() == display
                && display.len() <= 512,
            "用語の表示名が不正です（{}行）",
            row + 1
        );
        let mut added = false;
        for key in display
            .is_ascii()
            .then_some(display)
            .into_iter()
            .chain(cols)
        {
            assert!(
                !key.is_empty()
                    && key.len() <= 128
                    && key.trim() == key
                    && key.bytes().all(|k| (b' '..=b'~').contains(&k)),
                "用語のキーが不正です（{}行）",
                row + 1
            );
            trie.add(&key.to_ascii_lowercase(), Entry::Term(display.into()));
            added = true;
        }
        assert!(added, "半角英数の別名が必要です（{}行）", row + 1);
    }
}

fn registered_terms() -> Vec<Term> {
    let mut terms: Vec<Term> =
        serde_json::from_str(include_str!("../reference/terms.json")).unwrap();
    terms.extend(serde_json::from_str::<Vec<Term>>(include_str!("../data/aws.json")).unwrap());
    for line in include_str!("../data/readings.tsv")
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap();
        let term = terms
            .iter_mut()
            .find(|t| t.display == name)
            .expect("追加の読みの表示名が用語辞書と一致しません");
        for reading in fields {
            assert!(!reading.is_empty() && !term.kana.iter().any(|r| r == reading));
            term.kana.push(reading.to_owned());
        }
    }
    terms
}

pub(crate) static DICT: LazyLock<Trie> = LazyLock::new(|| {
    let mut trie = Trie {
        nodes: vec![Node::default()],
        products: vec![],
    };
    for term in registered_terms() {
        let product = short(&term.display).to_ascii_lowercase();
        let compact = product.replace(' ', "");
        // Only fairly long products are autocorrected. Five-letter title
        // case names may be offered for an extra key, never abbreviations.
        let name = short(&term.display);
        let title = name.len() == 5
            && name.as_bytes()[0].is_ascii_uppercase()
            && name.bytes().skip(1).all(|b| b.is_ascii_lowercase());
        if (compact.len() >= 6 || title) && compact.bytes().all(|b| b.is_ascii_lowercase()) {
            trie.products.push((compact.clone(), term.display.clone()));
        }
        for spelling in std::iter::once(&product).chain((compact != product).then_some(&compact)) {
            crate::typo::variants(spelling, |k| {
                trie.add(k, Entry::Typo(vec![term.display.clone()]));
            });
        }
        let mut names = term.aliases;
        for reading in &term.kana {
            names.extend(crate::kana::spellings(reading));
        }
        for name in [&*term.display, short(&term.display)] {
            names.push(name.to_lowercase());
            names.push(name.replace(' ', "").to_lowercase());
        }
        if let Some((brand, service)) = term.display.split_once(' ') {
            if matches!(brand, "Amazon" | "AWS") {
                let other = if brand == "AWS" { "amazon" } else { "aws" };
                for alias in [
                    service.to_ascii_lowercase(),
                    service.replace(' ', "").to_ascii_lowercase(),
                ] {
                    for space in [" ", ""] {
                        trie.add(
                            &format!("{other}{space}{alias}"),
                            Entry::Brand(term.display.clone()),
                        );
                    }
                }
            }
        }
        for key in names {
            trie.add(&key, Entry::Term(term.display.clone()));
        }
    }
    for name in include_str!("../data/aws-sources.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split('\t').nth(2))
    {
        trie.add(&name.to_ascii_lowercase(), Entry::Term(name.into()));
    }
    add_terms(&mut trie, include_str!("../data/technical.tsv"));
    #[cfg(organization_terms)]
    add_terms(&mut trie, include_str!(env!("UCHITSUGI_ORG_TERMS")));
    for line in include_str!("../data/japanese.tsv")
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let mut cols = line.split('\t');
        let keys = cols.next().unwrap();
        let values: Vec<String> = cols.map(str::to_owned).collect();

        let reading = keys.split_whitespace().next().unwrap();
        for key in keys.split_whitespace().flat_map(crate::kana::spellings) {
            trie.add(
                &key,
                Entry::Japanese(Word {
                    reading: reading.to_owned(),
                    choices: values.clone(),
                }),
            );
        }
    }
    for (reading, surfaces) in crate::verbs::dictionary() {
        for key in crate::kana::spellings(&reading) {
            trie.add(
                &key,
                Entry::Japanese(Word {
                    reading: reading.clone(),
                    choices: surfaces.clone(),
                }),
            );
        }
    }
    trie
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn organization_terms_use_separate_exact_aliases() {
        let mut trie = Trie {
            nodes: vec![Node::default()],
            products: vec![],
        };
        add_terms(
            &mut trie,
            "# 社内辞書の合成例\n打継開発部\tutidev\nTestPortal\ttpdev",
        );
        for (key, name) in [
            ("utidev", "打継開発部"),
            ("testportal", "TestPortal"),
            ("tpdev", "TestPortal"),
        ] {
            assert!(
                matches!(&trie.matches(key).last().unwrap().1.entry, Some(Entry::Term(t)) if t == name)
            );
        }
        assert!(trie.suggestions("tesptortal").is_empty());
    }

    #[test]
    #[should_panic(expected = "辞書キーの衝突")]
    fn conflicts_are_never_silently_overridden() {
        let mut trie = Trie {
            nodes: vec![Node::default()],
            products: vec![],
        };
        add_terms(&mut trie, "Amazon ECS\tecs\nOther\tECS");
    }

    #[test]
    fn registered_readings_convert_alone_and_in_context() {
        let mut count = 0;
        let mut aws = 0;
        let mut failed = Vec::new();
        for term in registered_terms() {
            for reading in term.kana {
                for keys in crate::kana::spellings(&reading) {
                    count += 1;
                    if term.display.starts_with("AWS ")
                        || term.display.starts_with("Amazon ")
                        || matches!(term.display.as_str(), "AWS" | "IAM")
                    {
                        aws += 1;
                    }
                    for (suffix, expected) in [("", ""), ("wotsukau", "を使う")] {
                        let mut s = Session::default();
                        for c in keys.chars().chain(suffix.chars()) {
                            s.key(c);
                        }
                        let value = s.key("Enter").commit.unwrap();
                        if value != format!("{}{expected}", term.display) {
                            failed.push(format!("{keys}{suffix} → {value} （{}）", term.display));
                        }
                    }
                }
            }
        }
        println!("かな読み 単体と文中を各{count}件（うちAWS関連{aws}件）");
        assert!(
            failed.is_empty(),
            "未一致 {}件 {:?}",
            failed.len(),
            &failed[..failed.len().min(12)]
        );
    }
}
