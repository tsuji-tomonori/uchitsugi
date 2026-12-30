//! Shared by build.rs and dictionary tests only. Generate mixed-language
//! spellings, reject collisions, and compile an immutable prefix index.
use crate::catalog::short;
use serde::Deserialize;

fn adjacent(a: u8, b: u8) -> bool {
    fn point(c: u8) -> Option<(i8, i8)> {
        [("qwertyuiop", 0), ("asdfghjkl", 1), ("zxcvbnm", 3)]
            .iter()
            .enumerate()
            .find_map(|(row, (keys, stagger))| {
                keys.find(c as char)
                    .map(|col| (row as i8, col as i8 * 4 + stagger))
            })
    }
    match (point(a), point(b)) {
        (Some((y, x)), Some((v, u))) => {
            if y == v {
                (x - u).abs() == 4
            } else {
                (y - v).abs() == 1 && (x - u).abs() <= 3
            }
        }
        _ => false,
    }
}

fn variants(name: &str, mut add: impl FnMut(&str)) {
    let letters = name.as_bytes();
    if name.len() < 6
        || !letters
            .iter()
            .all(|b| b.is_ascii_alphabetic() || *b == b' ')
    {
        return;
    }
    for (i, &c) in letters.iter().enumerate() {
        if c == b' ' {
            continue;
        }
        let mut key = name.to_owned();
        key.remove(i);
        add(&key);
        key.insert(i, c as char);
        key.insert(i, c as char);
        add(&key);
        if i + 1 < letters.len() && c != letters[i + 1] && letters[i + 1] != b' ' {
            let mut key = letters.to_vec();
            key.swap(i, i + 1);
            add(std::str::from_utf8(&key).unwrap());
        }
        let mut key = letters.to_vec();
        for replacement in b'a'..=b'z' {
            if adjacent(c, replacement) {
                key[i] = replacement;
                add(std::str::from_utf8(&key).unwrap());
            }
        }
    }
}

#[derive(Deserialize)]
struct Term {
    display: String,
    kana: Vec<String>,
    aliases: Vec<String>,
}

#[derive(Debug, Hash, PartialEq, Eq)]
enum Entry {
    Term(String),
    Brand(String),
    Typo(Vec<String>),
    Japanese(Word),
}

#[derive(Debug, Hash, PartialEq, Eq)]
struct Word {
    pub reading: String,
    pub choices: Vec<String>,
    pub technical: bool,
    pub volitional: bool,
}

#[derive(Default)]
struct Node {
    children: Vec<(u8, usize)>,
    pub entry: Option<Entry>,
    pub verbatim: Vec<&'static str>,
    pub term_prefix: bool,
}

struct Trie {
    nodes: Vec<Node>,
    products: Vec<(String, String)>,
}

impl Trie {
    fn insert_path(&mut self, key: &str, term: bool) -> &mut Node {
        let mut at = 0;
        for byte in key.bytes() {
            if term {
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
        &mut self.nodes[at]
    }

    fn add(&mut self, key: &str, entry: Entry) {
        let slot = &mut self.insert_path(key, matches!(entry, Entry::Term(_))).entry;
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
            // A hypothetical brand correction must never replace a real label.
            // Both Amazon QuickSight and AWS Quick Sight occur in documents.
            (Some(Entry::Term(_)), Entry::Brand(_)) => {}
            (Some(Entry::Term(term)), Entry::Japanese(word)) if word.choices.contains(term) => {}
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

    fn offer_aws_brand(&mut self, name: &str) {
        let Some((brand @ ("Amazon" | "AWS"), service)) = name.split_once(' ') else {
            return;
        };
        let other = if brand == "AWS" { "amazon" } else { "aws" };
        for alias in [
            service.to_ascii_lowercase(),
            service.replace(' ', "").to_ascii_lowercase(),
        ] {
            for space in [" ", ""] {
                self.add(&format!("{other}{space}{alias}"), Entry::Brand(name.into()));
            }
        }
    }

    // Weaker matches never become the first choice. Restrict to single
    // words so a late correction cannot consume a following Japanese clause.
    #[cfg(test)]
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

    #[cfg(test)]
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

// Common English words, short connectives, and case-sensitive language
// tokens retain their spelling. A reading may still offer them as choices.
fn case_sensitive(name: &str) -> bool {
    matches!(
        name,
        "AI" | "OR"
            | "Low"
            | "High"
            | "PATH"
            | "Key"
            | "Value"
            | "Query"
            | "Network"
            | "Precision"
            | "Recall"
            | "Accuracy"
            | "Performance"
            | "Elements"
            | "Promise"
            | "Momentum"
            | "Adam"
            | "Attention"
            | "Encoder"
            | "Decoder"
            | "Chrome"
            | "Safari"
            | "AS"
            | "AND"
            | "NOT"
            | "NOR"
            | "FIN"
            | "SYN"
            | "GET"
            | "POST"
            | "PUT"
            | "DELETE"
            | "REST"
            | "ACK"
            | "NAT"
            | "F1"
            | "V8"
    ) || (name.chars().all(|c| !c.is_ascii_uppercase()) && !name.contains(' '))
}

fn add_glossary(trie: &mut Trie, source: &'static str) {
    // Load Japanese spellings first so a phonetic reading such as そふとまっくす
    // leads with ソフトマックス. The ASCII form is available as another choice.
    let rows = source
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 3, "用語集の書式 {line}");
            (fields[1], fields[2])
        });
    for ascii in [false, true] {
        for (display, readings) in rows.clone().filter(|(s, _)| s.is_ascii() == ascii) {
            assert!(!display.is_empty() && !readings.is_empty());
            if ascii {
                let lower = display.to_ascii_lowercase();
                if case_sensitive(display) {
                    let forms = &mut trie.insert_path(&lower, false).verbatim;
                    if !forms.contains(&display) {
                        forms.push(display);
                    }
                } else {
                    trie.add(&lower, Entry::Term(display.into()));
                }
                let compact = lower.replace([' ', '-', '/'], "");
                if compact != lower && compact.len() > 3 {
                    trie.add(&compact, Entry::Term(display.into()));
                }
            }
            for reading in readings.split_whitespace() {
                for key in crate::kana::spellings(reading) {
                    let mut choices = Vec::new();
                    if reading.chars().count() == 1
                        || (ascii && reading.chars().count() <= 2 && !reading.contains('ー'))
                    {
                        choices.push(reading.into());
                    }
                    choices.push(display.to_owned());
                    trie.add(
                        &key,
                        Entry::Japanese(Word {
                            reading: reading.into(),
                            choices,
                            technical: true,
                            volitional: false,
                        }),
                    );
                }
            }
        }
    }
}

pub struct Label {
    pub source: &'static str,
    pub display: &'static str,
    pub aliases: &'static str,
}

impl Label {
    pub fn keys(&self) -> impl Iterator<Item = String> + '_ {
        let lower = self.display.to_ascii_lowercase();
        let compact = lower.replace(' ', "");
        let extra = self
            .aliases
            .split('|')
            .filter(|s| *s != "-")
            .flat_map(|key| {
                assert!(
                    !key.is_empty() && key.trim() == key,
                    "別名が空か余白があります"
                );
                crate::kana::spellings(key)
            });
        [lower, compact].into_iter().chain(extra)
    }
}

pub fn labels() -> impl Iterator<Item = Label> {
    concat!(
        include_str!("../data/cloud.tsv"),
        "\n",
        include_str!("../data/standards.tsv")
    )
    .lines()
    .filter(|s| !s.is_empty() && !s.starts_with('#'))
    .map(|line| {
        let mut fields = line.split('\t');
        let label = Label {
            source: fields.next().unwrap(),
            display: fields.next().unwrap(),
            aliases: fields.next().unwrap(),
        };
        assert!(
            fields.next().is_none()
                && label.display.is_ascii()
                && !label.display.is_empty()
                && label.display == label.display.trim(),
            "不正な表示名 {line}"
        );
        label
    })
}

// Limit automatic spelling fixes to distinctive, unambiguous product spellings.
// Acronyms, shorthand and phonetic aliases are exact matches only.
fn correction_targets() -> std::collections::BTreeMap<&'static str, (&'static str, &'static str)> {
    let mut keys = std::collections::BTreeMap::new();
    for line in include_str!("../data/cloud-typos.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let mut fields = line.split('\t');
        let provider = fields.next().unwrap();
        let key = fields.next().unwrap();
        let display = fields.next().unwrap();
        assert!(
            fields.next().is_none()
                && matches!(provider, "aws" | "google" | "oci" | "azure")
                && (6..=31).contains(&key.len())
                && key.bytes().all(|b| b.is_ascii_lowercase())
                && keys.insert(key, (provider, display)).is_none(),
            "誤打補正の対象を確認してください {line}"
        );
    }
    keys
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

fn collect(organization: Option<&str>) -> Trie {
    let mut trie = Trie {
        nodes: vec![Node::default()],
        products: vec![],
    };
    let mut base = std::collections::HashSet::new();
    for term in registered_terms() {
        base.insert(term.display.clone());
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
            variants(spelling, |k| {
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
        trie.offer_aws_brand(&term.display);
        for key in names {
            trie.add(&key, Entry::Term(term.display.clone()));
        }
    }
    for name in include_str!("../data/aws-sources.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split('\t').nth(2))
    {
        let lower = name.to_ascii_lowercase();
        trie.offer_aws_brand(name);
        trie.add(&lower, Entry::Term(name.into()));
        trie.add(&lower.replace(' ', ""), Entry::Term(name.into()));
        base.insert(name.to_owned());
    }
    add_terms(&mut trie, include_str!("../data/technical.tsv"));
    let mut names = std::collections::HashSet::new();
    let mut corrections = correction_targets();
    for label in labels() {
        let name = label.display;
        assert!(names.insert(name), "表示名の重複 {name}");
        if label.source == "aws" {
            trie.offer_aws_brand(name);
        }
        for key in label.keys() {
            assert!(
                key.is_ascii() && key == key.to_ascii_lowercase() && key.len() <= 128,
                "不正なキー {key}"
            );
            if let Some(expected) = corrections.remove(key.as_str()) {
                assert_eq!(expected, (label.source, name), "誤打補正の対象が変化 {key}");
                assert!(
                    name.replace(' ', "").eq_ignore_ascii_case(&key)
                        || label.aliases.split('|').any(|a| a == key),
                    "誤打補正にかな読みを使えません {key}"
                );
                assert!(
                    !trie.products.iter().any(|(k, _)| k == &key),
                    "補正の重複 {key}"
                );
                trie.products.push((key.clone(), name.into()));
                variants(&key, |k| trie.add(k, Entry::Typo(vec![name.into()])));
            }
            trie.add(&key, Entry::Term(name.into()));
        }
    }
    assert!(
        corrections.is_empty(),
        "未登録の誤打補正キー {corrections:?}"
    );
    for (&name, &alternative) in crate::catalog::RELATED.iter() {
        assert!(
            names.contains(name) || base.contains(name),
            "関連表記の入力名が未登録 {name}"
        );
        assert!(
            names.contains(alternative) || base.contains(alternative),
            "関連表記の候補が未登録 {alternative}"
        );
    }
    if let Some(terms) = organization {
        add_terms(&mut trie, terms);
    }
    for line in include_str!("../data/japanese.tsv")
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let mut cols = line.split('\t');
        let keys = cols.next().unwrap();
        let values: Vec<String> = cols.map(str::to_owned).collect();

        // An asterisk scopes these readings to decimal counters. Store
        // them under a byte that printable ASCII can never supply, so
        // "kai" alone doesn't silently become a count, floor or episode.
        let counter = keys.starts_with('*');
        let keys = keys.strip_prefix('*').unwrap_or(keys);
        let reading = keys.split_whitespace().next().unwrap();
        assert!(
            !values.is_empty() && values.iter().all(|s| !s.is_empty()),
            "{keys}"
        );
        for key in keys.split_whitespace().flat_map(crate::kana::spellings) {
            assert!(
                !key.contains('\0'),
                "NUL は数字専用の辞書のために予約されています"
            );
            let key = if counter { format!("\0{key}") } else { key };
            trie.add(
                &key,
                Entry::Japanese(Word {
                    reading: reading.to_owned(),
                    choices: values.clone(),
                    technical: false,
                    volitional: false,
                }),
            );
        }
    }
    for (reading, surfaces, volitional) in crate::verbs::dictionary() {
        for key in crate::kana::spellings(&reading) {
            trie.add(
                &key,
                Entry::Japanese(Word {
                    reading: reading.clone(),
                    choices: surfaces.clone(),
                    technical: false,
                    volitional,
                }),
            );
        }
    }
    add_glossary(&mut trie, include_str!("../data/cs-doc.tsv"));
    add_glossary(&mut trie, include_str!("../data/related.tsv"));
    // A complete English word can precede a Japanese particle. Keep its
    // spelling without overriding technical names, readings or suggestions.
    for word in include_str!("../data/english.txt").split_ascii_whitespace() {
        if word.len() >= 4 {
            let node = trie.insert_path(word, false);
            if node.entry.is_none() && !node.verbatim.contains(&word) {
                node.verbatim.push(word);
            }
        }
    }
    trie
}

// End of the index builder. The runtime only traverses the result.
pub struct Image {
    pub letters: Vec<u8>,
    pub states: Vec<u8>,
    pub values: String,
}

fn literal(entry: &Option<Entry>) -> String {
    match entry {
        None => "None".into(),
        Some(Entry::Term(t)) => format!("Some(Entry::Term({t:?}))"),
        Some(Entry::Brand(t)) => format!("Some(Entry::Brand({t:?}))"),
        Some(Entry::Typo(t)) => format!("Some(Entry::Typo(&{t:?}))"),
        Some(Entry::Japanese(Word {reading, choices, technical, volitional})) =>
            format!("Some(Entry::Japanese(Word{{reading:{reading:?}, choices:&{choices:?}, technical:{technical}, volitional:{volitional}}}))"),
    }
}

pub fn compile(organization: Option<&str>) -> Image {
    use std::{collections::HashMap, fmt::Write};
    let mut trie = collect(organization);
    for node in &mut trie.nodes {
        node.children.sort_unstable_by_key(|(ch, _)| *ch);
    }
    // Breadth-first order places each node's children in a contiguous sorted
    // slice. Its end is the next node's start. Values shared by spelling
    // variants are emitted just once, using escaped Rust string literals.
    let mut states = Vec::with_capacity(8 * (trie.nodes.len() + 1));
    let mut letters = vec![0];
    let mut values = String::from("static VALUES: &[Node] = &[\n");
    let mut seen = HashMap::new();
    let mut queue = vec![0usize];
    for i in 0..trie.nodes.len() {
        let node = &trie.nodes[queue[i]];
        let next = u32::try_from(seen.len()).unwrap();
        let value = seen
            .entry((&node.entry, node.term_prefix, &node.verbatim))
            .or_insert_with(|| {
                writeln!(
                    values,
                    "Node{{entry:{}, term_prefix:{}, verbatim:&{:?}}},",
                    literal(&node.entry),
                    node.term_prefix,
                    node.verbatim
                )
                .unwrap();
                next
            });
        states.extend(u32::try_from(letters.len()).unwrap().to_le_bytes());
        states.extend(value.to_le_bytes());
        for &(letter, child) in &node.children {
            letters.push(letter);
            queue.push(child);
        }
    }
    assert_eq!(letters.len(), trie.nodes.len());
    states.extend(u32::try_from(letters.len()).unwrap().to_le_bytes());
    states.extend(0u32.to_le_bytes());
    writeln!(
        values,
        "];\nstatic PRODUCTS: &[(&str, &str)] = &{:?};",
        trie.products
    )
    .unwrap();
    Image {
        letters,
        states,
        values,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn numeric_counters_preserve_leading_zeroes_and_choices() {
        let mut count = 0;
        let mut groups = 0;
        for row in include_str!("../data/japanese.tsv")
            .lines()
            .filter_map(|row| row.strip_prefix('*'))
        {
            groups += 1;
            let (reading, surfaces) = row.split_once('\t').unwrap();
            let mut expected: Vec<_> = surfaces.split('\t').map(|s| format!("007{s}")).collect();
            for key in reading.split_whitespace().flat_map(crate::kana::spellings) {
                let input = format!("007{key}");
                let mut session = Session::default();
                for c in input.chars() {
                    session.key(c);
                }
                expected.push(input.clone());
                let state = session.state();
                assert_eq!(state.segments.len(), 1, "{input}");
                assert_eq!(state.segments[0].choices, expected, "{input}");
                assert_eq!(
                    session.key("Enter").commit.as_ref(),
                    expected.first(),
                    "{input}"
                );
                expected.pop();
                count += 1;
            }
        }
        println!("数字に続く読み {groups} 項目 {count} 通り");
        assert!(groups >= 56 && count >= groups);
    }

    #[test]
    fn generated_index_agrees_with_source_and_is_reproducible() {
        let raw = option_env!("UCHITSUGI_ORG_TERMS")
            .filter(|s| !s.is_empty())
            .map(|file| std::fs::read_to_string(file).unwrap());
        let image = compile(raw.as_deref());
        assert_eq!(image.letters.len() + 1, image.states.len() / 8);
        assert!(
            image.letters.as_slice()
                == &include_bytes!(concat!(env!("OUT_DIR"), "/letters.bin"))[..]
        );
        assert!(
            image.states.as_slice() == &include_bytes!(concat!(env!("OUT_DIR"), "/states.bin"))[..]
        );
        assert!(image.values == include_str!(concat!(env!("OUT_DIR"), "/terms.rs")));
    }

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
    fn cs_doc_coverage() {
        glossary_coverage("cs-doc", include_str!("../data/cs-doc.tsv"), 958);
    }

    #[test]
    fn related_terms_coverage() {
        let labels = |data: &'static str| {
            data.lines()
                .filter(|line| !line.starts_with('#'))
                .map(|line| line.split('\t').nth(1).unwrap())
                .collect::<std::collections::BTreeSet<_>>()
        };
        let course = labels(include_str!("../data/cs-doc.tsv"));
        let related = labels(include_str!("../data/related.tsv"));
        assert!(course.is_disjoint(&related), "関連語と見出しの重複");
        glossary_coverage("関連用語", include_str!("../data/related.tsv"), 700);
    }

    fn glossary_coverage(label: &str, source: &str, count: usize) {
        let mut total = 0;
        let mut top = 0;
        let mut absent = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for line in source.lines().filter(|s| !s.starts_with('#')) {
            let fields: Vec<_> = line.split('\t').collect();
            let name = fields[1];
            assert!(seen.insert(name), "見出しの重複 {name}");
            let mut readings: std::collections::BTreeSet<String> = fields[2]
                .split_whitespace()
                .flat_map(crate::kana::spellings)
                .collect();
            if name.is_ascii() {
                readings.insert(name.to_owned());
            }
            for keys in readings {
                for (suffix, expected) in [("", ""), ("wotsukau", "を使う")] {
                    let input = format!("{keys}{suffix}");
                    let mut parts = Vec::new();
                    crate::convert::append(
                        &mut parts,
                        &input,
                        0..input.len(),
                        Default::default(),
                        true,
                    );
                    let result = parts.iter().map(|s| s.text()).collect::<String>();
                    total += 1;
                    if result == format!("{name}{expected}") {
                        top += 1;
                    } else if keys == name
                        || parts[0].end != keys.len()
                        || !parts[0].choices.iter().any(|c| c == name)
                        || parts[1..].iter().map(|s| s.text()).collect::<String>() != expected
                    {
                        absent.push(format!("{name} / {input} → {result}"));
                    }
                }
            }
        }
        println!(
            "{label} {}語 第一候補 {top}/{total} 候補なし {}件",
            seen.len(),
            absent.len()
        );
        assert_eq!(seen.len(), count);
        assert!(absent.is_empty(), "{}", absent.join("\n"));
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
