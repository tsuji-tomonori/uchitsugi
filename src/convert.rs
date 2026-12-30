use crate::{
    catalog::short,
    dictionary::{Entry, Word, DICT},
    kana, lexicon, protect, Kind, Options, Segment,
};
use std::ops::Range;

#[derive(Clone, Copy)]
enum Edge<'a> {
    Term(&'a str),
    Brand(&'a str),
    Japanese(&'a Word),
    Count(usize, &'a Word),
    General(lexicon::Lexeme),
    Raw,
    Kana(&'static str),
    Fix(&'a [&'a str], bool),
    Prefix,
}

fn term_choices(display: &str, raw: &str, opts: Options) -> Vec<String> {
    let shorter = short(display);
    let mut choices = if shorter == display {
        vec![display.into()]
    } else if opts.short
        || (raw == shorter && !display.starts_with("AWS ") && !display.starts_with("Amazon "))
    {
        vec![shorter.into(), display.into()]
    } else {
        vec![display.into(), shorter.into()]
    };
    if let Some(&new_name) = crate::catalog::RELATED.get(display) {
        choices.push(new_name.into());
    }
    choices
}

pub(crate) fn append(
    out: &mut Vec<Segment>,
    raw: &str,
    range: Range<usize>,
    opts: Options,
    commit: bool,
) {
    if range.is_empty() {
        return;
    }
    let mut start = 0;
    let base = range.start;
    let keys = &raw[range];
    let lower = keys.to_ascii_lowercase();
    for protect::Span {
        range: span,
        display,
    } in protect::spans(&lower)
    {
        decode(
            out,
            &keys[start..span.start],
            &lower[start..span.start],
            base + start,
            opts,
            commit,
        );
        start = span.end;
        out.push(Segment::new(
            base + span.start,
            &keys[span],
            if display.is_some() {
                Kind::Term
            } else {
                Kind::Protected
            },
            display.into_iter().collect(),
        ));
    }
    decode(
        out,
        &keys[start..],
        &lower[start..],
        base + start,
        opts,
        commit,
    );
}

type Path = Vec<(usize, Edge<'static>)>;

fn starts_particle(keys: &str, path: &Path, at: usize) -> bool {
    matches!(path.get(at), Some((after, Edge::Japanese(_)))
        if matches!(&keys[at..*after], "no" | "wo" | "de" | "ni" | "to" | "ha" |
            "wa" | "ga" | "mo" | "kara" | "desu"))
}

// Prefer an exact pair of technical terms to a correction unless they
// spell the same product minus its final s. For example, the second half
// of Kinesis Data Streams is also a distinct service called Datastream.
// Preserve case boundaries in identifiers and keep both brands intact.
fn correction_penalty(keys: &str, path: &Path, range: Range<usize>, terms: &[&str]) -> i64 {
    let end = range.end;
    let (middle, first) = path[range.start];
    if keys[range.clone()].bytes().any(|b| b.is_ascii_uppercase()) {
        return 3;
    }
    if let (Edge::Term(a), Some((last, Edge::Term(b)))) = (first, path.get(middle)) {
        // PostgreSQL + SQL repeats the same suffix and supplies no
        // independent evidence for the second term.
        if *last == end && !a.ends_with(b) {
            if let [name] = terms {
                let tail = name
                    .strip_prefix(a)
                    .and_then(|s| s.strip_prefix(' '))
                    .and_then(|s| s.strip_suffix('s'));
                if tail.is_some_and(|s| {
                    s.bytes()
                        .filter(|&c| c != b' ')
                        .map(|c| c.to_ascii_lowercase())
                        .eq(b.bytes().map(|c| c.to_ascii_lowercase()))
                }) {
                    return 1;
                }
            }
            return 3;
        }
    }
    // A particle with more text after it supports a product reading.
    if range.start == 0 && starts_particle(keys, path, end) && path[end].0 < keys.len() {
        return 1;
    }
    // A complete first word of the target name supplies some context.
    // Rank its continuation above two incidental fragments (AlloyDB +
    // も + に), but leave a single complete word or particle ahead on ties.
    if let (Edge::Term(_), [name]) = (first, terms) {
        // Only use this tie-break at the end, where the suffix is
        // complete. A partial correction must not hide a doubled key.
        if name
            .split_once(' ')
            .is_some_and(|(head, _)| keys[range.start..middle].eq_ignore_ascii_case(head))
            && end == keys.len()
        {
            return 2;
        }
    }
    3
}

const ORDINAL: Word = Word {
    reading: "だい",
    choices: &["第", "台", "大", "だい"],
    technical: false,
    volitional: false,
};

/// Best suffix at each key position. Scores are per ASCII byte, with a small
/// penalty per segment so a multi-word name beats a chain of shorter names.
fn search(keys: &str, lower: &str, commit: bool, continuation: bool) -> Path {
    let n = keys.len();
    // Each position is shared by the kana fallback and every reading
    // starting before it. Only lowercase spellings can form general words.
    let syllables: Vec<_> = (0..n)
        .map(|i| kana::syllable(&lower[i..], commit))
        .collect();
    let lowercase: Vec<_> = if keys != lower {
        (0..n).map(|i| kana::syllable(&keys[i..], commit)).collect()
    } else {
        vec![]
    };
    let general = if lowercase.is_empty() {
        &syllables
    } else {
        &lowercase
    };
    let mut best = vec![0i64; n + 1];
    let mut path = vec![(0, Edge::Raw); n];
    for i in (0..n).rev() {
        best[i] = best[i + 1];
        path[i] = (i + 1, Edge::Raw);
        if let Some((len, kana)) = syllables[i] {
            best[i] = best[i + len] + 3 * len as i64 - 1;
            path[i] = (i + len, Edge::Kana(kana));
        }
        // A complete word can span several kana or a short embedded
        // acronym. A curated exact match always has a smaller penalty.
        lexicon::matches(&general[i..], |len, word| {
            let end = i + len;
            // Longer readings tend to be compounds. Prefer them over two
            // fragments (会議室 versus 会議 + 質), while preserving the
            // smaller penalty for an exact technical or curated word.
            let kana = (word.reading.len() / 3) as i64;
            let penalty = (9 + word.cost / 500 - 4 * (kana - 2)).max(4);
            let score = best[end] + 12 * len as i64 - penalty;
            if score > best[i] {
                best[i] = score;
                path[i] = (end, Edge::General(word));
            }
        });
        // Look up the product only once. Do not generate copies of the typo
        // trie with each brand prefix, and never auto-change a typed brand.
        if let Some(brand) = ["aws ", "amazon ", "aws", "amazon"]
            .into_iter()
            .find(|prefix| lower[i..].starts_with(prefix))
        {
            for (len, node) in DICT.matches(&lower[i + brand.len()..]) {
                let Some(Entry::Typo(terms)) = &node.entry else {
                    continue;
                };
                let end = i + brand.len() + len;
                let mismatch = !terms.iter().all(|t| {
                    t.get(..brand.len())
                        .is_some_and(|b| b.eq_ignore_ascii_case(brand))
                });
                // A product already selected for correction should consume
                // its matching brand, not render the same brand twice.
                let same = matches!(path[i + brand.len()], (last, Edge::Fix(names, _))
                    if last == end && names == *terms);
                let penalty = if same && !mismatch { 2 } else { 3 };
                let score = 12 * (end - i) as i64 - penalty + best[end];
                if score > best[i] {
                    best[i] = score;
                    path[i] = (
                        end,
                        Edge::Fix(terms, mismatch || (node.term_prefix && end == n && !commit)),
                    );
                }
            }
        }
        for (len, node) in DICT.matches(&lower[i..]) {
            let end = i + len;
            let weight = len as i64;
            if let Some(name) = node.verbatim.iter().find(|&&name| name == &keys[i..end]) {
                // Keep the standalone keyword and goto + particle. A
                // following verb or product can instead complete Go + と.
                if *name == "goto"
                    && i == 0
                    && matches!(path.get(end), Some((after, Edge::Japanese(_) | Edge::Term(_)))
                        if after - end >= 4 && !starts_particle(keys, &path, end))
                {
                    continue;
                }
                // A lowercase language keyword embedded inside a romanized
                // word is not a reliable code boundary (nihongo + to).
                // Two surrounding particles can delimit a branch or a
                // lower-case language token (Git + で + main + に).
                if i != 0
                    && name.as_bytes()[0].is_ascii_lowercase()
                    && keys.as_bytes()[i - 1].is_ascii_alphanumeric()
                    && !(["de", "ni", "no", "wo", "ha", "kara"]
                        .iter()
                        .any(|p| keys[..i].ends_with(p))
                        && ["ni", "wo", "ga", "de", "no", "ha", "kara", "he", "to"]
                            .iter()
                            .any(|p| keys[end..].starts_with(p)))
                {
                    continue;
                }
                let score = 12 * weight - 1 + best[end];
                if score > best[i] {
                    best[i] = score;
                    path[i] = (end, Edge::Term(name));
                }
                continue;
            }
            let (score, edge) = match &node.entry {
                // Lower-case go also occurs in everyday Japanese. Only
                // expand it at the start of a phrase before a particle.
                Some(Entry::Term(t))
                    if *t == "Go"
                        && &keys[i..end] != *t
                        && n > 2
                        && !(i == 0 && starts_particle(keys, &path, end)) =>
                {
                    continue
                }
                Some(Entry::Term(t)) => {
                    // A two-letter abbreviation followed immediately by another
                    // product is weak evidence. "ciobjectstorage" can be OCI
                    // with its first letter missing. Preserve explicit casing.
                    let fragment = len == 2
                        && keys[i..end] == lower[i..end]
                        && matches!(path.get(end), Some((_, Edge::Term(_))));
                    (12 * weight - if fragment { 3 } else { 1 }, Edge::Term(t))
                }
                Some(Entry::Brand(t)) => (12 * weight - 1, Edge::Brand(t)),
                Some(Entry::Japanese(word)) if &lower[i..end] == "wa" => {
                    // Only use the phonetic spelling after a word. Allow a
                    // lock immediately before this span to supply the word.
                    if (i == 0 && !continuation) || lower[..i].ends_with("no") {
                        continue;
                    }
                    (12 * weight - 1, Edge::Japanese(word))
                }
                Some(Entry::Japanese(words)) => {
                    // An incidental verb prefix must not displace a
                    // longer noun (e.g. 引こう + き instead of 飛行機).
                    if words.volitional
                        && end < n
                        && keys.as_bytes()[end].is_ascii_alphanumeric()
                        && !["ka", "yo", "ne", "to", "na", "ze"]
                            .iter()
                            .any(|p| lower[end..].starts_with(p))
                    {
                        continue;
                    }
                    // An English noun inside a longer word is a weak
                    // boundary: event + acr should not split Eventarc's
                    // transposition. A complete noun at the end can be
                    // intentional (e.g. "azurefunction" as an identifier).
                    let embedded = len > 2
                        && end < n
                        && keys.as_bytes()[end].is_ascii_alphabetic()
                        && protect::english_word(&lower[i..end])
                        // Two complete nouns can form an identifier like
                        // cloudTask. Don't supply the plural "s" on commit.
                        && !(i == 0
                            && path[end].0 == n
                            && matches!(path[end].1, Edge::Japanese(_))
                            && protect::english_word(&lower[end..]));
                    (
                        12 * weight - if embedded { 3 } else { 1 },
                        Edge::Japanese(words),
                    )
                }
                Some(Entry::Typo(terms)) => {
                    let pending = node.term_prefix && end == n && !commit;
                    let penalty = correction_penalty(keys, &path, i..end, terms);
                    (12 * weight - penalty, Edge::Fix(terms, pending))
                }
                None if end == n && node.term_prefix && !commit && len > 1 => {
                    (5 * weight, Edge::Prefix)
                }
                _ => continue,
            };
            // For tied segmentations prefer a longer exact product with a
            // particle (OCIR + と), over adjacent labels (OCI + RTO).
            if score + best[end] > best[i]
                || (score + best[end] == best[i]
                    && matches!(edge, Edge::Term(_))
                    && starts_particle(keys, &path, end))
            {
                best[i] = score + best[end];
                path[i] = (end, edge);
            }
        }
        // Consider digits + a counter as one unit, only at the first
        // digit. Keep any exact term of the same length ahead of it.
        // Lowercase keys are required so "2FA" and identifiers stay intact.
        if keys.as_bytes()[i].is_ascii_digit()
            && (i == 0 || !keys.as_bytes()[i - 1].is_ascii_digit())
        {
            let digits = keys[i..].bytes().take_while(u8::is_ascii_digit).count();
            for (len, word) in DICT.counters(&keys[i + digits..]) {
                let end = i + digits + len;
                let score = best[end] + 12 * (digits + len) as i64 - 1;
                if score > best[i] {
                    best[i] = score;
                    path[i] = (end, Edge::Count(digits, word));
                }
            }
        }
        if keys[i..].starts_with("dai") && matches!(path.get(i + 3), Some((_, Edge::Count(..)))) {
            let score = best[i + 3] + 12 * 3 - 1;
            if score > best[i] {
                best[i] = score;
                path[i] = (i + 3, Edge::Japanese(&ORDINAL));
            }
        }
    }
    // A complete name provides context for a following particle. Prefer
    // [name] + で + [noun] over a homophonous foreign noun at that boundary.
    let mut i = 0;
    while i < n {
        let (end, edge) = path[i];
        if matches!(edge, Edge::Term(_) | Edge::Fix(..))
            && end + 2 < n
            && matches!(path[end].1, Edge::Japanese(w) if w.technical)
            && lower[end..].starts_with("de")
            && path[end + 2].0 == path[end].0
            && matches!(path[end + 2].1, Edge::Japanese(_))
        {
            if let Some(Entry::Japanese(particle)) = DICT
                .matches("de")
                .last()
                .and_then(|(_, node)| node.entry.as_ref())
            {
                path[end] = (end + 2, Edge::Japanese(particle));
            }
        }
        i = end;
    }
    path
}

fn separator(edge: Edge, c: u8) -> bool {
    matches!(edge, Edge::Raw) && !c.is_ascii_alphanumeric() && !b"-'".contains(&c)
}

// A known substring alone is not evidence of a technical term in prose.
// Classify only the chosen path, never matches inside a better scoring edge.
fn keep_word(keys: &str, lower: &str, path: &Path, range: Range<usize>, commit: bool) -> bool {
    let word = &keys[range.clone()];
    let first = path[range.start];
    if first.0 == range.end && matches!(first.1, Edge::Term(_) | Edge::Brand(_) | Edge::Fix(..)) {
        return false;
    }
    // "Open" also starts OpenID Connect and OpenAPI. A registered name
    // followed by a Japanese word still supplies a valid term boundary.
    if protect::action_identifier(word, &lower[range.clone()])
        && !(matches!(first.1, Edge::Term(_) | Edge::Brand(_) | Edge::Fix(..))
            && first.0 < range.end
            && matches!(path[first.0].1, Edge::Japanese(_) | Edge::Count(..)))
    {
        return true;
    }
    // A single registered Japanese reading can itself be segmented as
    // two English words (your + you, 容量). Prefer the full reading.
    if first.0 != range.end && protect::english_pair(&lower[range.clone()]) {
        return true;
    }
    if protect::english_word(&lower[range.clone()]) {
        return !(first.0 == range.end && matches!(first.1, Edge::Japanese(w) if w.technical));
    }
    let mut i = range.start;
    let mut loose_hyphen = false;
    let mut unmatched_letter = false;
    let mut english_alias = false;
    let (mut japanese, mut tech, mut unknown, mut odd_case) = (false, false, false, false);
    while i < range.end {
        let (next, edge) = path[i];
        let part = &keys[i..next];
        match edge {
            Edge::Term(_) | Edge::Brand(_) | Edge::Fix(..) => tech = true,
            Edge::Japanese(_) => {
                // Japanese particles can also be English words. A preceding
                // technical term provides context even before punctuation.
                let english = protect::english_word(&lower[i..next]);
                japanese |= !english || (tech && matches!(part, "no" | "to"));
                english_alias |= english && part.len() > 2;
                odd_case |= part.bytes().any(|b| b.is_ascii_uppercase())
                    && !matches!(edge, Edge::Japanese(w) if w.technical && w.reading.contains(|c: char| c.is_ascii_alphanumeric()));
            }
            Edge::General(_) | Edge::Count(..) => japanese = true,
            Edge::Kana(kana) => {
                odd_case |= part.bytes().any(|b| b.is_ascii_uppercase());
                loose_hyphen |= kana == "ー" && next < range.end;
            }
            Edge::Raw | Edge::Prefix => {
                let trailing = !commit && next == keys.len();
                unknown |= !trailing;
                // A consonant that neither starts a syllable nor belongs to
                // any term often comes from the *middle* of an identifier.
                // E.g. the "cli" in objectstorageclient is not a new AWS
                // product. Keep unfinished input at the caret live.
                unmatched_letter |= !trailing && part.bytes().any(|c| c.is_ascii_alphabetic());
                odd_case |= part.bytes().any(|c| c.is_ascii_uppercase());
            }
        }
        i = next;
    }
    if unmatched_letter
        || (tech && loose_hyphen)
        || odd_case
        || word
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    {
        return true;
    }
    if unknown
        && (!japanese
            || (!tech && word.contains('-'))
            || word.bytes().any(|b| b.is_ascii_uppercase()))
    {
        return true;
    }
    // Concatenated English nouns such as eventhandler or bucketpolicy
    // can be identifiers. Wait for evidence of Japanese like "wo" or
    // "suru" before rendering those nouns as Japanese.
    if english_alias && !japanese {
        return true;
    }
    if tech && !japanese {
        // If a service is followed by a new, unfinished word, keep the visible prefix.
        return commit
            || !matches!(first.1, Edge::Term(_) | Edge::Fix(..))
            || first.0 + 2 < range.end;
    }
    false
}

// Only change the order of candidates for an unlocked Japanese segment.
// The host never supplies surrounding document text. At most two prior
// segments of the current composition and the following keys are inspected.
fn rank_japanese(before: &[Segment], choices: &mut [String], rest: &str) {
    if choices.len() < 2 {
        return;
    }
    let previous = before.last().map(Segment::text).unwrap_or_default();
    let topic = match previous {
        "を" | "に" | "へ" | "が" | "は" | "で" | "より" | "も" | "の" => before
            .iter()
            .rev()
            .nth(1)
            .map(Segment::text)
            .unwrap_or_default(),
        _ => previous,
    };
    let head = choices[0].as_str();
    // A product or standard followed by の strongly favors a noun.
    // Leave volitional しよう and proofreading 校正 alone elsewhere.
    let term_noun = previous == "の"
        && before
            .iter()
            .rev()
            .nth(1)
            .is_some_and(|s| matches!(s.kind, Kind::Term | Kind::Correction));
    let end_of_phrase = rest.is_empty() || rest.starts_with(['.', '!', '?', ',']);
    let destination = matches!(
        topic,
        "学校" | "公園" | "駅" | "会社" | "東京" | "大阪" | "買い物" | "海" | "家"
    );
    let preferred = match head {
        "誤字" if matches!(previous, "午前" | "午後") => "五時",
        "しよう" if term_noun => "仕様",
        "見よう" if previous.ends_with('て') || (previous != "で" && previous.ends_with('で')) => {
            "みよう"
        }
        "移行"
            if matches!(previous, "に" | "へ")
                && (destination || topic == "一緒")
                && end_of_phrase =>
        {
            "行こう"
        }
        "並行" if destination && previous == topic && end_of_phrase => "へ行こう",
        "移行" if previous.ends_with(['年', '月', '日', '時', '分']) => "以降",
        "加工"
            if previous == "を"
                && end_of_phrase
                && matches!(
                    topic,
                    "コード"
                        | "ソースコード"
                        | "関数"
                        | "文章"
                        | "プログラム"
                        | "テスト"
                        | "メモ"
                        | "手紙"
                        | "メール"
                        | "コメント"
                        | "記事"
                        | "日記"
                        | "資料"
                ) =>
        {
            "書こう"
        }
        "多層" if previous == "を" && end_of_phrase => "足そう",
        "不利" if matches!(topic, "雨" | "雪" | "みぞれ" | "あられ") => "降り",
        "不利" if matches!(topic, "手" | "首" | "旗") && previous == "を" => "振り",
        // A missing n in gennin is plausible in an incident report.
        // Never replace an isolated genin (げにん) automatically.
        "げにん"
            if previous == "の"
                && matches!(topic, "障害" | "エラー" | "不具合" | "事故" | "失敗") =>
        {
            "原因"
        }
        "き" if rest.starts_with("wotsuke") || rest.starts_with("wotuke") => "気",
        "相手"
            if matches!(
                topic,
                "日" | "時間"
                    | "予定"
                    | "席"
                    | "会議室"
                    | "部屋"
                    | "明日"
                    | "今日"
                    | "午前"
                    | "午後"
                    | "週末"
                    | "今"
            ) || topic.ends_with("曜日") =>
        {
            "空いて"
        }
        "相手" if matches!(topic, "窓" | "ドア" | "店" | "ファイル" | "ポート") => {
            "開いて"
        }
        "温かい" | "温かく"
            if matches!(
                topic,
                "気候" | "天気" | "気温" | "外" | "季節" | "冬" | "春"
            ) || (previous == "より" && matches!(topic, "昨日" | "今日" | "去年" | "先週")) =>
        {
            "暖"
        }
        "クラス"
            if previous == "で"
                && matches!(
                    topic,
                    "日本" | "東京" | "大阪" | "地方" | "海外" | "ここ" | "一人"
                ) =>
        {
            "暮らす"
        }
        "校正"
            if term_noun
                || matches!(
                    topic,
                    "システム"
                        | "ネットワーク"
                        | "サーバー"
                        | "クラスタ"
                        | "クラスター"
                        | "インフラ"
                ) =>
        {
            "構成"
        }
        _ if head.starts_with('取')
            && previous == "を"
            && matches!(topic, "写真" | "動画" | "映像" | "ビデオ" | "記念写真") =>
        {
            "撮"
        }
        "て" if rest.starts_with("wofu") || rest.starts_with("woara") => "手",
        _ if head.starts_with('降') && matches!(topic, "手" | "首" | "旗" | "番号") => "振",
        _ if (head.starts_with("おき") || head.starts_with("起き"))
            && previous.ends_with(['て', 'で']) =>
        {
            "おき"
        }
        _ if head.starts_with("おき")
            && (matches!(topic, "朝" | "早く" | "毎朝") || topic.ends_with('時')) =>
        {
            "起き"
        }
        _ if (head.starts_with('お') || head.starts_with("起き"))
            && matches!(previous, "を" | "に") =>
        {
            "置"
        }
        _ => return,
    };
    if let Some(pos) = choices.iter().position(|s| s.starts_with(preferred)) {
        choices[..=pos].rotate_right(1);
    }
}

fn decode(
    out: &mut Vec<Segment>,
    keys: &str,
    lower: &str,
    base: usize,
    opts: Options,
    commit: bool,
) {
    if keys.is_empty() {
        return;
    }
    let continuation = out.last().is_some_and(|part| {
        part.end == base && (part.locked || matches!(part.kind, Kind::Term | Kind::Protected))
    });
    let path = search(keys, lower, commit, continuation);
    let mut start = 0;
    // Rendering resumes after every pinned segment. A locked conversion
    // still gives a following period Japanese context, including when the
    // converter returned the whole reading without its punctuation.
    let mut japanese = out.last().is_some_and(|part| {
        part.end == base
            && part.locked
            && matches!(part.kind, Kind::Japanese | Kind::Kana)
            && !part.text().is_ascii()
    });
    while start < keys.len() {
        let (end, edge) = path[start];
        if separator(edge, keys.as_bytes()[start]) {
            let raw = &keys[start..end];
            let symbol = match raw {
                "." => Some("。"),
                "," => Some("、"),
                "!" => Some("！"),
                "?" => Some("？"),
                _ => None,
            };
            if let Some(symbol) = symbol.filter(|_| japanese) {
                out.push(Segment::new(
                    base + start,
                    raw,
                    Kind::Japanese,
                    vec![symbol.into()],
                ));
            } else {
                out.push(Segment::new(base + start, raw, Kind::Literal, vec![]));
            }
            if raw != "," {
                japanese = false;
            }
            start = end;
            continue;
        }
        let mut limit = end;
        while limit < keys.len() && !separator(path[limit].1, keys.as_bytes()[limit]) {
            limit = path[limit].0;
        }
        let whole_match = end == limit
            && matches!(
                edge,
                Edge::Term(_)
                    | Edge::Japanese(_)
                    | Edge::Count(..)
                    | Edge::General(_)
                    | Edge::Brand(_)
                    | Edge::Fix(..)
            );
        // The extra key in "lambdad" may be the start of a particle.
        // Keep the preceding term stable until the next syllable is complete.
        let typing_suffix = !commit
            && limit == keys.len()
            && end + 1 == limit
            && matches!(edge, Edge::Term(_))
            && b"dngwthmk".contains(&keys.as_bytes()[end]);
        // A complete product followed by a particle can itself be one
        // letter off a different product, e.g. SageMaker + に vs SageMaker AI.
        let with_particle = matches!(edge, Edge::Term(_) | Edge::Brand(_))
            && starts_particle(keys, &path, end)
            && path[end].0 == limit;
        if opts.fix
            && !whole_match
            && !typing_suffix
            && !with_particle
            && !protect::english_word(&lower[start..limit])
        {
            let mut bound = limit;
            let mut suggestions = DICT.suggestions(&lower[start..limit]);
            // A weak misspelling before a particle is a separate choice.
            // Never consume a valid term or automatically discard a letter.
            if suggestions.is_empty() {
                // The start of a misspelling can itself be a shorter
                // dictionary match. Try the longest eligible word first,
                // without splitting a complete spelling or a strong fix.
                for pos in (start + 6..limit.min(start + 33)).rev() {
                    if end >= pos
                        || path[pos].0 > limit
                        || !starts_particle(keys, &path, pos)
                        || protect::english_word(&lower[start..pos])
                    {
                        continue;
                    }
                    let alternatives = DICT.suggestions(&lower[start..pos]);
                    if !alternatives.is_empty() {
                        bound = pos;
                        suggestions = alternatives;
                        break;
                    }
                }
            }
            if !suggestions.is_empty() {
                let raw = &keys[start..bound];
                suggestions.insert(0, raw.to_owned());
                out.push(Segment::new(
                    base + start,
                    raw,
                    Kind::Suggestion,
                    suggestions,
                ));
                start = bound;
                continue;
            }
        }
        let attached = (continuation && start == 0
            || out
                .last()
                .is_some_and(|p| p.end == base + start && p.kind == Kind::Suggestion))
            && matches!(&keys[start..end], "no" | "to")
            && (end == limit || (path[end].0 == limit && matches!(path[end].1, Edge::Term(_))));
        if !attached && keep_word(keys, lower, &path, start..limit, commit) {
            out.push(Segment::new(
                base + start,
                &keys[start..limit],
                Kind::Protected,
                vec![],
            ));
            start = limit;
            continue;
        }
        while start < limit {
            let (end, edge) = path[start];
            let raw = &keys[start..end];
            let (kind, mut choices) = match edge {
                Edge::Fix(_, _) if !opts.fix => (Kind::Literal, vec![]),
                Edge::Fix(terms, pending)
                    if pending || terms.len() != 1 || protect::english_word(&lower[start..end]) =>
                {
                    let mut choices = vec![raw.to_owned()];
                    choices.extend(terms.iter().copied().map(str::to_owned));
                    (Kind::Suggestion, choices)
                }
                Edge::Fix(terms, _) => (Kind::Correction, term_choices(terms[0], raw, opts)),
                // Lower-case "backup" also denotes the data being saved.
                // Never reinterpret the explicitly branded service name.
                Edge::Term(term @ "AWS Backup") if raw == "backup" => {
                    let mut choices = term_choices(term, raw, opts);
                    let object = [
                        "wotor",
                        "wotot",
                        "wohozon",
                        "kararestore",
                        "kararisutoa",
                        "karafukugen",
                    ]
                    .iter()
                    .any(|prefix| keys[end..].starts_with(prefix));
                    choices.insert(
                        if object { 0 } else { choices.len() },
                        "バックアップ".into(),
                    );
                    (if object { Kind::Japanese } else { Kind::Term }, choices)
                }
                Edge::Term(term) => (Kind::Term, term_choices(term, raw, opts)),
                Edge::Brand(display) => (Kind::Suggestion, vec![raw.to_owned(), display.into()]),
                Edge::Japanese(word)
                    if word.technical && protect::english_word(&lower[start..end]) =>
                {
                    let mut choices = vec![raw.to_owned()];
                    choices.extend(
                        word.choices
                            .iter()
                            .copied()
                            .filter(|v| *v != raw)
                            .map(str::to_owned),
                    );
                    (Kind::Suggestion, choices)
                }
                Edge::Japanese(word) => (
                    Kind::Japanese,
                    word.choices.iter().copied().map(str::to_owned).collect(),
                ),
                Edge::Count(digits, word) => (
                    Kind::Japanese,
                    word.choices
                        .iter()
                        .map(|surface| format!("{}{surface}", &raw[..digits]))
                        .collect(),
                ),
                Edge::General(word) => {
                    // A single short reading lacks grammatical context. Keep a
                    // phonetic first choice, with kanji available by selection.
                    // Explicit small kana are also a strong spelling signal.
                    let phonetic = (start == 0
                        && end == keys.len()
                        && !continuation
                        && word.reading.len() <= 4 * 3)
                        || raw.contains(['x', 'l']);
                    let mut choices: Vec<_> =
                        word.surfaces.split('\t').map(str::to_owned).collect();
                    let index = if phonetic { 0 } else { choices.len() };
                    choices.insert(index, word.reading.to_owned());
                    (Kind::Japanese, choices)
                }
                Edge::Kana(kana) => (Kind::Kana, vec![kana.into()]),
                Edge::Raw => (Kind::Literal, vec![]),
                Edge::Prefix => (Kind::Partial, vec![]),
            };
            if kind == Kind::Japanese {
                rank_japanese(out, &mut choices, &lower[end..]);
            }
            japanese |= matches!(kind, Kind::Japanese | Kind::Kana);
            let mut segment = Segment::new(base + start, raw, kind, choices);
            segment.reading = match edge {
                Edge::Japanese(word) if !word.technical => Some(word.reading),
                Edge::General(word) => Some(word.reading),
                Edge::Kana(kana) => Some(kana),
                _ => None,
            };
            out.push(segment);
            start = end;
        }
    }
}
