//! The starter's expected strings live only in this independent test runner.
use serde::Deserialize;
use std::collections::BTreeMap;
use uchitsugi::{Context, Event, Options, Session};

#[derive(Deserialize)]
struct Case {
    id: String,
    keys: String,
    expected: String,
    context: Context,
    options: Options,
}

fn replay(case: &Case) -> String {
    let mut session = Session::new(case.context, case.options);
    for (i, key) in case.keys.char_indices() {
        let reply = session.key(key);
        assert!(reply.handled && reply.commit.is_none(), "{}", case.id);
        assert_eq!(reply.state.raw, case.keys[..=i], "{}", case.id);
        assert_eq!(reply.state.cursor, i + 1, "{}", case.id);
        assert_eq!(
            reply.state.selection,
            [reply.state.preedit.encode_utf16().count(); 2],
            "{}",
            case.id
        );
    }
    let result = session.apply(Event::Commit).commit.unwrap();
    assert!(session.state().preedit.is_empty() && session.state().raw.is_empty());
    result
}

fn check(cases: &[Case]) {
    let mut failures = vec![];
    let mut groups = BTreeMap::new();
    for case in cases {
        let group = case.id.split('-').next().unwrap();
        let counts = groups.entry(group).or_insert((0, 0));
        counts.1 += 1;
        let actual = replay(case);
        if actual == case.expected {
            counts.0 += 1;
        } else {
            println!("{} {:?} → 期待値 {:?}", case.id, actual, case.expected);
            failures.push(&case.id);
        }
    }
    println!(
        "第1候補の完全一致 {}/{} {:?}",
        cases.len() - failures.len(),
        cases.len(),
        groups
    );
    assert!(failures.is_empty(), "未一致 {failures:?}");
}

#[test]
fn bundled_cases() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("cases.json")).unwrap();
    assert_eq!(cases.len(), 68);
    check(&cases);
}

#[test]
fn all_registered_names() {
    #[derive(Deserialize)]
    struct Term {
        display: String,
    }
    let terms: Vec<Term> = serde_json::from_str(include_str!("../reference/terms.json")).unwrap();
    assert_eq!(terms.len(), 76);
    let cases: Vec<Case> = terms
        .into_iter()
        .map(|term| Case {
            id: format!("TERM-{}", term.display),
            keys: term.display.clone(),
            expected: term.display,
            options: Options::default(),
            context: Context::Prose,
        })
        .collect();
    check(&cases);
}

#[test]
fn official_terms_with_particles_and_aliases() {
    #[derive(Deserialize)]
    struct Term {
        display: String,
        aliases: Vec<String>,
        kana: Vec<String>,
    }
    let terms: Vec<Term> = serde_json::from_str(include_str!("../reference/terms.json")).unwrap();
    assert_eq!(terms.iter().map(|t| t.aliases.len()).sum::<usize>(), 116);
    assert_eq!(terms.iter().map(|t| t.kana.len()).sum::<usize>(), 103);
    let mut cases = vec![];
    for t in &terms {
        for key in std::iter::once(&t.display).chain(&t.aliases) {
            for (suffix, expected) in [
                ("", ""),
                ("wotsukau", "を使う"),
                ("desu.", "です。"),
                ("de", "で"),
            ] {
                let group = if *key == t.display { "FORM" } else { "ALIAS" };
                cases.push(Case {
                    id: format!("{group}-{key}-{suffix}"),
                    keys: format!("{key}{suffix}"),
                    expected: format!("{}{expected}", t.display),
                    context: Context::Prose,
                    options: Options::default(),
                });
            }
        }
        let display = t
            .display
            .strip_prefix("Amazon ")
            .or_else(|| t.display.strip_prefix("AWS "))
            .unwrap_or(&t.display);
        cases.push(Case {
            id: format!("SHORT-{}", t.display),
            keys: t.display.clone(),
            expected: display.to_owned(),
            context: Context::Prose,
            options: Options {
                short: true,
                ..Options::default()
            },
        });
    }
    check(&cases);
}

#[test]
fn reviewed_aws_names_and_long_names() {
    use std::collections::BTreeSet;
    #[derive(Deserialize)]
    struct Term {
        display: String,
    }
    let mut names = BTreeSet::new();
    for text in [
        include_str!("../reference/terms.json"),
        include_str!("../data/aws.json"),
    ] {
        for term in serde_json::from_str::<Vec<Term>>(text).unwrap() {
            if term.display.starts_with("AWS ")
                || term.display.starts_with("Amazon ")
                || matches!(term.display.as_str(), "AWS" | "IAM")
            {
                assert!(names.insert(term.display));
            }
        }
    }
    let mut cases = vec![];
    let mut audited = BTreeSet::new();
    let source = include_str!("../data/aws-sources.tsv");
    assert!(source.starts_with("# revision "));
    for line in source.lines().filter(|r| !r.starts_with('#')) {
        let parts: Vec<_> = line.split('\t').collect();
        assert!(matches!(parts.len(), 2 | 3));
        assert!(
            parts[1].starts_with("https://aws.amazon.com/")
                || parts[1].starts_with("https://docs.aws.amazon.com/")
        );
        assert!(audited.insert(parts[0].to_owned()));
        for key in [
            parts[0],
            parts.last().filter(|_| parts.len() == 3).unwrap_or(&""),
        ] {
            if key.is_empty() {
                continue;
            }
            for typed in [key.to_owned(), key.to_ascii_lowercase()] {
                cases.push(Case {
                    id: format!("AWS-{typed}"),
                    keys: typed,
                    expected: key.into(),
                    context: Context::Prose,
                    options: Options::default(),
                });
            }
        }
    }
    assert_eq!(audited, names);
    check(&cases);
}

#[test]
fn additional_prose_samples() {
    let mut ids = std::collections::BTreeSet::new();
    let mut cases = Vec::new();
    for row in include_str!("additional.tsv")
        .lines()
        .filter(|r| !r.starts_with('#'))
    {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 3);
        let (id, keys, result) = (fields[0], fields[1], fields[2]);
        assert!(ids.insert(id));
        cases.push(Case {
            id: id.to_owned(),
            keys: keys.to_owned(),
            expected: if result == "=" { keys } else { result }.to_owned(),
            options: Options::default(),
            context: Context::Prose,
        });
    }
    assert_eq!(cases.len(), 72);
    check(&cases);
}

#[test]
fn additional_technical_terms_are_idempotent() {
    let mut cases = Vec::new();
    for line in include_str!("../data/technical.tsv")
        .lines()
        .filter(|r| !r.starts_with('#'))
    {
        let name = line.split('\t').next().unwrap();
        cases.push(Case {
            id: format!("TECH-{name}"),
            keys: name.to_owned(),
            expected: name.to_owned(),
            context: Context::Prose,
            options: Options::default(),
        });
    }
    check(&cases);
}
