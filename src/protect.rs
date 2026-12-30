//! Conservative literal spans. Run before kana and typo candidates are considered.
use crate::dictionary::{Entry, DICT};
use regex::Regex;
use std::{collections::HashSet, ops::Range, sync::LazyLock};

// All patterns run on an ASCII lowercase copy and index the unmodified input.
static CODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^ *(?:[$>] +)?(?:(?:import|export|def|class|const|var|let|fn|return|function|from) +",
        // Source lines can arrive one character at a time. Protect the
        // declaration or structured value before a closing delimiter exists.
        r"|(?:public|private|protected|internal|static|void|func|package|interface|enum|struct|impl|pub) +",
        r"|(?:async|unsafe) +(?:fn|func|function) +|(?:int|long|char|bool|auto) +[a-z_*]",
        r#"|(?:\{|\[) *(?:["'\[{]|[a-z_][a-z_0-9]* *:)"#,
        r#"|(?:"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*') *[:,]|[a-z_][a-z_0-9-]* *: *["'\[{]"#,
        // A product name in a SQL statement can be a table, a column or data.
        r"|(?:explain +(?:analyze +)?)?(?:select |insert +into |update |delete +from |",
        r"(?:create|drop|alter|truncate) +(?:unique +)?(?:table|index|view|schema|database) )",
        r"|(?:psql|mysql|mysqldump|pg_dump|pg_restore|sqlite3|sqlcmd) +",
        r"|(?:git|npm|pnpm|yarn|cargo|kubectl|docker|curl|cd|ssh|sudo|pip|brew|terraform|ls|cat|pwd|cp|mv|echo|rg|grep|make) +",
        r"|(?:gcloud|gsutil|az|bq|oci-cli|kubectx|azcopy|helm|pulumi|tofu|ansible|packer) +",
        r"|(?:eksctl|kustomize|gh|jq|aws-vault|awslocal|npx|rustup) +",
        r"|cdk +(?:--|(?:bootstrap|deploy|destroy|diff|doctor|docs|import|init|list|ls|metadata|migrate|notices|synth|synthesize|watch)(?: |$))",
        r"|sam +(?:--|(?:build|deploy|init|local|logs|package|pipeline|publish|remote|sync|validate)(?: |$))",
        r"|(?:systemctl|journalctl|dotnet|pip3|mvn|cmake|gradle|openssl|shasum|sha(?:224|256|384|512)sum) +",
        r"|(?:powershell|pwsh) +(?:-|[a-z]+-)|go +(?:build|env|fmt|get|install|list|mod|run|test|tool|vet|version)(?: |$)",
        // OCI CLI uses service, resource, operation. Match the command
        // structure, keeping "oci speech" available as a product name.
        r"|oci +(?:--|(?:setup|session) +(?:config|authenticate|validate|refresh|terminate)(?: |$))",
        r"|oci +[a-z0-9-]+ +[a-z0-9-]+ +(?:--|(?:list|get|put|create|delete|update|start|stop|launch|",
        r"describe|upload|download|generate|invoke|submit|cancel|help|[a-z]+-[a-z0-9-]+)(?: |$))",
        r"|aws +(?:--|configure(?: |$)|help(?: |$)|logs +tail(?: |$))",
        r"|aws +(?:(?:sso +)?(?:login|logout)|history|version)(?: |$)",
        r"|aws +[a-z0-9-]+ +(?:[a-z]+-[a-z0-9-]+|ls|cp|mv|rm|sync|mb|rb|help|invoke|query|scan|wait|presign)(?: |$)",
        r"|aws +[a-z0-9-]+ +[a-z0-9-]+ +--",
        r"|lambda +[a-z0-9_, *]*:|[a-z_][a-z_0-9.]* *=|[a-z_][a-z_0-9.]*\(",
        r"|(?:python[0-9.]*|node|bash|sh) +(?:-|[^ ]+\.)",
        r"|(?:http|https) +[0-9]{3}(?: |$))"
    ))
    .unwrap()
});

static LITERAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"`[^`]*`?",                                // inline code, including unfinished spans
        r"|[a-z][a-z0-9+.\-]*://[^ `]+|arn:[^ `]+", // URLs, S3 URIs, ARNs
        r"|[a-z0-9._%+\-]+@[a-z0-9.\-]+",           // mail
        r"|[a-z]{2,4}-(?:[a-z]+-)+[0-9]+",
        r"|[a-z]+-(?:north|south|east|west|central|northeast|southeast|southwest|northwest)[0-9]+(?:-[a-z])?", // regions
        // Keep the edition and any trailing identifier together. Otherwise
        // a path match can stop just before the colon in ISO/IEC27001:2022.
        r"|iso/iec(?:/ieee)?[0-9][0-9-]*:[a-z0-9_./-]+",
        r"|[a-z][a-z0-9_-]*:[a-z0-9_*?\-]+", // IAM action / condition / service:port
        r"|[a-z0-9_.\-]+\.\*",               // dotted wildcard
        r"|(?:::[a-z_][a-z0-9_]*)+",         // global C++ namespace
        r"|[a-z_][a-z0-9_]*(?:::[a-z_][a-z0-9_]*)+", // C++ and CloudFormation names
        // A pathname containing underscores takes precedence over a
        // partial snake_case match at the start of the first component.
        r"|[a-z0-9._-]+(?:/[a-z0-9_~.-]+)+",
        r"|[a-z0-9.\-]*_[a-z0-9_.\-]*", // snake_case, including dotted/hyphenated prefixes
        r"|(?:[a-z]:\\|[.~]/|/)[^ `]+", // paths
        r"|[a-z0-9\-]+(?:\.[a-z0-9\-]+)+(?:/[^ `]*)?", // file, domain, version
        r"|--[a-z0-9\-]+(?:=[^ ]+)?",
    ))
    .unwrap()
});

static ENGLISH: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    include_str!("../data/english.txt")
        .split_whitespace()
        .collect()
});

// "sha" is also しゃ. Avoid translating part of an unlisted document
// number or inferring a newer edition from a known shorter identifier.
static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^(?:iso(?:[ /]?iec(?:[ /]?ieee)?)?|iec|ieee|jis[ -]?[xq]|rfc|",
        r"sha|fips|nist[ -]?(?:csf|sp)|pci[ -]?dss[ -]?v?)[ -]?",
        r"[0-9]+(?:[.:-][0-9]+)*(?:[a-z]{1,3})?$",
    ))
    .unwrap()
});

pub(crate) fn english_word(word: &str) -> bool {
    ENGLISH.contains(word)
}

// Filenames and identifiers often concatenate English words. Require
// both halves in full, so a Japanese particle or a partial dictionary
// match cannot turn off live conversion. Limit lookups on long text.
pub(crate) fn english_pair(word: &str) -> bool {
    static LONGEST: LazyLock<usize> =
        LazyLock::new(|| ENGLISH.iter().map(|w| w.len()).max().unwrap());
    if word.len() < 6 || word.len() > 2 * *LONGEST {
        return false;
    }
    (word.len().saturating_sub(*LONGEST).max(3)..=(*LONGEST).min(word.len() - 3)).any(|i| {
        if !english_word(&word[..i]) {
            return false;
        }
        // A suffix like API can also complete an identifier. It is not
        // an English function word in a spaced label such as API Gateway.
        let tail = &word[i..];
        english_word(tail)
            || DICT.matches(tail).any(|(len, n)| {
                len == tail.len()
                    && matches!(n.entry, Some(Entry::Term(t))
                if t.eq_ignore_ascii_case(tail) && t.bytes().all(|b| b.is_ascii_uppercase()))
            })
    })
}

// Product acronyms can occur inside method names. In readMessage the
// initial letters are also a case-insensitive match for README. Recognize
// the verb boundary in the original case, not the normalized spelling.
pub(crate) fn action_identifier(word: &str, lower: &str) -> bool {
    let Some(pos) = word.bytes().skip(1).position(|c| c.is_ascii_uppercase()) else {
        return false;
    };
    matches!(
        &lower[..pos + 1],
        "get"
            | "set"
            | "create"
            | "delete"
            | "update"
            | "check"
            | "is"
            | "has"
            | "parse"
            | "post"
            | "handle"
            | "use"
            | "add"
            | "read"
            | "start"
            | "stop"
            | "test"
            | "fetch"
            | "write"
            | "remove"
            | "list"
            | "find"
            | "load"
            | "save"
            | "validate"
            | "send"
            | "put"
            | "open"
            | "close"
            | "run"
            | "copy"
            | "reset"
    )
}

fn english(text: &str) -> bool {
    if !text.contains(' ') {
        return false;
    }
    if text
        .split_ascii_whitespace()
        .filter(|token| english_word(token.trim_matches(|c: char| !c.is_ascii_alphabetic())))
        .count()
        >= 2
    {
        return true;
    }
    // Standalone English nouns which follow a product (e.g. Lambda functions).
    // Explicit multiword service names were already checked by the caller.
    if let Some((head, tail)) = text.split_once(' ') {
        let term = DICT
            .matches(head)
            .any(|(len, node)| len == head.len() && matches!(node.entry, Some(Entry::Term(_))));
        let tail = tail.trim_matches(|c: char| !c.is_ascii_alphabetic());
        if term && tail.len() > 2 && english_word(tail) && !matches!(head, "aws" | "amazon") {
            return true;
        }
    }
    text.split_ascii_whitespace().any(|token| {
        matches!(
            token.trim_matches(|c: char| !c.is_ascii_alphabetic()),
            "i" | "we"
                | "you"
                | "our"
                | "my"
                | "your"
                | "it"
                | "they"
                | "please"
                | "this"
                | "that"
                | "these"
                | "those"
                | "the"
                | "an"
                | "and"
                | "with"
                | "for"
                | "is"
                | "to"
                | "from"
                | "of"
                | "on"
                | "in"
                | "at"
                | "are"
                | "was"
                | "can"
                | "how"
                | "what"
                | "when"
                | "where"
                | "why"
                | "do"
                | "does"
                | "use"
                | "using"
                | "morning"
                | "function"
                | "works"
                | "hello"
                | "thanks"
                | "welcome"
                | "run"
                | "vs"
                | "deploy"
                | "create"
                | "update"
                | "delete"
        )
    })
}

// A file-shaped token may contain two complete terms joined by a
// particle, e.g. GCP + で + Pub/Sub. Require the entire match to be
// accounted for, including every separator and any Japanese ending.
fn connected_terms(matched: &str) -> bool {
    let text = matched.strip_suffix('.').unwrap_or(matched);
    if !text.contains(['.', '/', '_']) || text.contains(['@', ':', '`']) {
        return false;
    }
    fn terms(s: &str) -> impl Iterator<Item = usize> + '_ {
        DICT.matches(s)
            .filter_map(|(len, node)| matches!(node.entry, Some(Entry::Term(_))).then_some(len))
    }
    terms(text).any(|first| {
        let rest = &text[first..];
        !english_word(rest)
            && ["to", "kara", "de", "ni", "no", "wo", "ha", "ga", "mo"]
                .iter()
                .filter_map(|p| rest.strip_prefix(p))
                .any(|right| {
                    terms(right).any(|second| {
                        let tail = &right[second..];
                        tail.is_empty() || technical_suffix(tail)
                    })
                })
    })
}

// A dotted dictionary spelling can straddle whitespace (OAuth 2.0).
// Only allow an exact name or a following Japanese word, never a path or URL.
fn punctuated_term(lower: &str, range: Range<usize>) -> bool {
    let matched = &lower[range.clone()];
    // A partial match before a port, edition or path must stay opaque.
    if !lower[range.end..].starts_with([':', '/', '\\']) && connected_terms(matched) {
        return true;
    }
    // Long vowel marks in an initialism can look like a region when a
    // number follows (eichi-thi-thi-pi-2). Only a fully registered term
    // spanning the entire match can override that particular shape.
    if matched.ends_with(|c: char| c.is_ascii_digit())
        && matched
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        && matched.matches('-').count() >= 2
    {
        return (range.start.saturating_sub(128)..=range.start)
            .rev()
            .any(|at| {
                DICT.matches(&lower[at..]).any(|(n, node)| {
                    at + n >= range.end
                        && matches!(node.entry, Some(Entry::Term(_)))
                        && (at + n == lower.len()
                            || matches!(lower.as_bytes()[at + n], b' ' | b',' | b'.' | b'?' | b'!')
                            || DICT.matches(&lower[at + n..]).any(|(_, following)| {
                                matches!(following.entry, Some(Entry::Japanese(_)))
                            }))
                })
            });
    }
    // Only a complete catalog identifier can make a colon or underscore
    // part of a display name. Never open up a service:action, port, or path.
    if ((matched.starts_with("iso") || matched.starts_with("iec")) && matched.contains(':'))
        || matched.starts_with("shift_jis")
    {
        return DICT.matches(matched).any(|(len, node)| {
            matches!(node.entry, Some(Entry::Term(_)))
                && matched[..len].contains([':', '_'])
                && (len == matched.len() || technical_suffix(&matched[len..]))
        });
    }
    if matched.contains('/') && !matched.contains([':', '@', '_', '`']) {
        return DICT.matches(matched).any(|(len, node)| {
            matches!(node.entry, Some(Entry::Term(_)))
                && matched[..len].contains('/')
                && (len == matched.len() || technical_suffix(&matched[len..]))
        });
    }
    if !matched.contains('.') || matched.contains(['/', ':', '@', '_', '`']) {
        return false;
    }
    if sentence_boundary(matched) {
        return true;
    }
    (range.start.saturating_sub(32)..=range.start).any(|s| {
        DICT.matches(&lower[s..]).any(|(len, node)| {
            let end = s + len;
            if !matches!(node.entry, Some(Entry::Term(_) | Entry::Brand(_)))
                || end <= range.start
                || end > range.end
                || !lower[s..end].contains('.')
            {
                return false;
            }
            // "node" starts with の and "define" starts with で. A full
            // English word or another extension is stronger evidence for
            // an identifier than a particle at the start of that word.
            let tail = &lower[end..range.end];
            tail.is_empty()
                || ((tail.len() <= 2 || !english_word(tail))
                    && (!tail.contains('.') || sentence_boundary(tail))
                    && DICT
                        .matches(tail)
                        .any(|(_, next)| matches!(next.entry, Some(Entry::Japanese(_)))))
        })
    })
}

// A period between Japanese sentences can look like part of a filename.
fn sentence_boundary(text: &str) -> bool {
    text.split_once('.').is_some_and(|(left, right)| {
        left.len() > 5
            && ["desu", "masu", "suru", "shita", "kudasai", "shimasu", "tai"]
                .iter()
                .any(|ending| left.ends_with(ending))
            // A file extension may itself be a registered term (JSON,
            // SQL). Look for a Japanese word in the next sentence.
            && right.len() >= 4
            && !english_word(right)
            && DICT.matches(right).any(|(len, node)| match node.entry {
                Some(Entry::Japanese(_)) if len == right.len() => true,
                Some(Entry::Term(_) | Entry::Japanese(_)) => DICT
                    .matches(&right[len..])
                    .any(|(_, next)| matches!(next.entry, Some(Entry::Japanese(_)))),
                _ => false,
            })
    })
}

// Accept a language plus dotted version only if an attached Japanese clause
// provides a boundary. A standalone binary name, filename or URL stays literal.
static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(python|java|go|rust|typescript|postgresql|mysql|v)?([0-9]+(?:\.[0-9]+)+)")
        .unwrap()
});

pub(crate) struct Span {
    pub range: Range<usize>,
    pub display: Option<String>,
}

// Only separate known slash/underscore tokens from an unambiguous Japanese
// continuation. Never split a path, identifier, URL, or version at a mere prefix.
fn technical_suffix(text: &str) -> bool {
    // Only called after a known punctuated label. A bare particle can
    // end a composition, but a longer path must pass the whole-clause test.
    matches!(text, "de" | "ni" | "no" | "wo" | "to" | "ha" | "ga" | "mo")
        || (!english_word(text) && clause_after_term(text, false))
}

fn clause_after_term(text: &str, allow_terms: bool) -> bool {
    let text = text.strip_suffix('.').unwrap_or(text);
    if text.len() < 4 {
        return false;
    }
    [
        "wo", "de", "no", "ni", "to", "ha", "ga", "kara", "desu", "made", "mo",
    ]
    .iter()
    .any(|p| {
        // Test the actual boundary too. The longest match at the start
        // of "totsunagu" is 凸, but と + つなぐ is the intended clause.
        text.strip_prefix(p)
            .is_some_and(|tail| known_clause(tail, allow_terms) || known_clause(text, allow_terms))
    })
}

fn known_clause(text: &str, allow_terms: bool) -> bool {
    let mut rest = text;
    while !rest.is_empty() {
        let Some((used, _)) = DICT
            .matches(rest)
            .filter(|(len, n)| {
                matches!(n.entry, Some(Entry::Japanese(_)))
                    || (allow_terms
                        && matches!(n.entry, Some(Entry::Term(_)))
                        && rest[..*len].bytes().all(|b| b.is_ascii_alphanumeric()))
            })
            .last()
        else {
            return false;
        };
        rest = &rest[used..];
    }
    true
}

// Unit symbols are case sensitive. Use the lowercase copy only to locate
// a boundary, and retain the original digits, spacing and case verbatim.
static QUANTITY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"[0-9]+(?:\.[0-9]+)? ?(?:[kmgtpe]i?(?:bits?|bytes?|b)(?:/s|ps)?",
        r"|[kmgt]?hz|[munp]s|bps|bit/s|b/s)"
    ))
    .unwrap()
});

// Accept only simple clauses of known words, terms and quantities.
// A possible unit in a path, version or identifier is not a
// reason to break the protection of the surrounding literal.
fn quantities(lower: &str) -> Option<Vec<Span>> {
    let mut found = Vec::new();
    let mut end = 0;
    for item in QUANTITY.find_iter(lower) {
        let before = &lower[end..item.start()];
        let valid = if end == 0 {
            before.is_empty()
                || (["wo", "no", "ni", "ha", "ga", "de", "wa"]
                    .iter()
                    .any(|particle| before.ends_with(particle))
                    && known_clause(before, true))
        } else {
            matches!(before, "kara" | "to" | "ha" | "ni" | "de") || clause_after_term(before, true)
        };
        if !valid {
            return None;
        }
        end = item.end();
        found.push(Span {
            range: item.range(),
            display: None,
        });
    }
    let tail = &lower[end..];
    (end > 0 && (tail.is_empty() || clause_after_term(tail, true))).then_some(found)
}

fn literal_span(lower: &str, mut range: Range<usize>) -> Span {
    let mut display = None;
    let matched = &lower[range.clone()];
    if matched.contains(['/', '_']) && !matched.contains([':', '@', '`']) {
        for (len, node) in DICT.matches(matched) {
            let is_term = matches!(node.entry, Some(Entry::Term(_))) || !node.verbatim.is_empty();
            if is_term && matched[..len].contains(['/', '_']) && technical_suffix(&matched[len..]) {
                range.end = range.start + len;
                break;
            }
        }
    }
    if !matched.contains(['/', ':', '@', '_', '`', '-']) {
        if let Some(capture) = VERSION.captures(matched) {
            let rest = &matched[capture[0].len()..];
            let boundary = [
                "de", "no", "ni", "to", "ha", "wa", "wo", "ga", "kara", "desu", "made", "mo",
            ]
            .iter()
            .any(|word| {
                rest.strip_prefix(word).is_some_and(|suffix| {
                    suffix.is_empty()
                        || DICT.matches(suffix).any(|(_, next)| {
                            matches!(next.entry, Some(Entry::Japanese(_) | Entry::Term(_)))
                        })
                })
            });
            if boundary && !rest.contains('.') && (rest.len() <= 2 || !english_word(rest)) {
                range.end = range.start + capture[0].len();
                if let Some(name) = capture.get(1).map(|m| m.as_str()).filter(|s| *s != "v") {
                    if let Some(Entry::Term(term)) = DICT
                        .matches(name)
                        .last()
                        .filter(|(len, _)| *len == name.len())
                        .and_then(|(_, node)| node.entry.as_ref())
                    {
                        display = Some(format!("{term} {}", &capture[2]));
                    }
                }
            }
        }
    }
    Span { range, display }
}

pub(crate) fn spans(lower: &str) -> Vec<Span> {
    // English articles and conjunctions can be part of an official name.
    let explicit_name = DICT.matches(lower).any(|(len, n)| {
        matches!(n.entry, Some(Entry::Term(_) | Entry::Brand(_)))
            && (len == lower.len()
                || DICT
                    .matches(&lower[len..])
                    .any(|(_, next)| matches!(next.entry, Some(Entry::Japanese(_)))))
    });
    // "Docker Compose" is a product label in prose. A command with
    // arguments still remains opaque, as do all keys in a shell context.
    if !explicit_name && (CODE.is_match(lower) || REFERENCE.is_match(lower) || english(lower)) {
        return vec![Span {
            range: 0..lower.len(),
            display: None,
        }];
    }
    if lower.bytes().any(|c| c.is_ascii_digit()) {
        if let Some(measures) = quantities(lower) {
            return measures;
        }
    }
    LITERAL
        .find_iter(lower)
        .map(|m| m.range())
        .filter(|span| !punctuated_term(lower, span.clone()))
        .map(|range| literal_span(lower, range))
        .collect()
}

pub(crate) fn warm_up() {
    LazyLock::force(&QUANTITY);
    LazyLock::force(&VERSION);
    LazyLock::force(&CODE);
    LazyLock::force(&REFERENCE);
    LazyLock::force(&ENGLISH);
    LazyLock::force(&LITERAL);
}
