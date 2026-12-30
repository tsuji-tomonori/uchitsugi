//! Deterministic regression measurements. These synthetic variations are not a holdout set.
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    hint::black_box,
    time::Instant,
};
use uchitsugi::{Event, Session};

#[derive(Deserialize)]
struct Term {
    display: String,
    aliases: Vec<String>,
}

fn type_keys(s: &mut Session, keys: &str) {
    for ch in keys.chars() {
        s.key(ch);
    }
}

fn latency() {
    let mut s = Session::default();
    let before = Instant::now();
    black_box(s.key('l'));
    println!(
        "初回1打（辞書初期化込み） {:.3} ms",
        before.elapsed().as_secs_f64() * 1e3
    );
    s.key("Escape");
    for (input, reps) in [
        ("lambdades3nifairuwohozonsuru".to_owned(), 100),
        (
            "lambdadedynamodbkarade-tawoshutokushi,cloudwatchniroguwoshutsuryokusuru.".to_owned(),
            100,
        ),
        ("lambdades3ni".repeat(50), 5),
        ("nihongowonyuuryokusuru".repeat(60), 2),
    ] {
        let mut times = Vec::with_capacity(input.len() * reps);
        for _ in 0..reps {
            for c in input.chars() {
                let start = Instant::now();
                black_box(s.key(c));
                times.push(start.elapsed().as_secs_f64() * 1e6);
            }
            black_box(s.apply(Event::Commit));
        }
        times.sort_by(f64::total_cmp);
        let pct = |n: usize| times[(times.len() * n).div_ceil(100) - 1];
        println!(
            "{}打 × {}回（計{}打） p50 {:.2} / p95 {:.2} / p99 {:.2} µs",
            input.len(),
            reps,
            times.len(),
            pct(50),
            pct(95),
            pct(99)
        );
    }
}

#[derive(Default)]
struct Score {
    total: usize,
    exact: usize,
    top3: usize,
    missed: Vec<String>,
    preserved: Vec<String>,
}

impl Score {
    fn add(&mut self, key: &str, expected: &str) {
        let mut s = Session::default();
        type_keys(&mut s, key);
        // First three selectable alternatives on the leading segment, with
        // the rest unmodified. This is not a full sentence n-best search.
        let parts = &s.state().segments;
        let present = parts.first().is_some_and(|part| {
            let suffix = &s.state().preedit[part.text().len()..];
            part.choices
                .iter()
                .take(3)
                .any(|choice| expected.strip_prefix(choice) == Some(suffix))
        });
        let result = s.apply(Event::Commit).commit.unwrap();
        let exact = result == expected;
        self.total += 1;
        self.exact += usize::from(exact);
        self.top3 += usize::from(exact || present);
        if !exact && !present {
            self.missed.push(format!("{key}→{result} ({expected})"));
        } else if !exact {
            self.preserved.push(format!("{key}→{result} ({expected})"));
        }
    }

    fn report(&self, label: &str, verbose: bool) {
        println!(
            "{label} 第1候補 {}/{} 上位3候補 {}/{}",
            self.exact, self.total, self.top3, self.total
        );
        if verbose && !self.preserved.is_empty() && self.preserved.len() <= 10 {
            println!("  候補のみ {}", self.preserved.join(", "));
        }
        if verbose && !self.missed.is_empty() {
            println!(
                "  圏外 {}",
                self.missed[..self.missed.len().min(10)].join(", ")
            );
        }
    }
}

fn mutations(word: &str) -> BTreeSet<(&'static str, String)> {
    let mut out = BTreeSet::new();
    let bytes = word.as_bytes();
    for (i, &c) in bytes.iter().enumerate() {
        let mut key = word.to_owned();
        key.remove(i);
        out.insert(("脱字", key));
        let mut key = word.to_owned();
        key.insert(i, c as char);
        out.insert(("重複", key));
        let mut key = word.to_owned();
        // Inserting next to the same letter is already measured as duplication.
        let extra = ['x', 'z', 'q']
            .into_iter()
            .find(|&x| x as u8 != c && (i == 0 || bytes[i - 1] != x as u8))
            .unwrap();
        key.insert(i, extra);
        out.insert(("余分な1打", key));
        let mut key = bytes.to_vec();
        key[i] = if b"qwertasdfgzxcvb".contains(&c) {
            b'p'
        } else {
            b'z'
        };
        out.insert(("離れたキー", String::from_utf8(key).unwrap()));
        for row in ["qwertyuiop", "asdfghjkl", "zxcvbnm"] {
            if let Some(pos) = row.find(c as char) {
                let mut key = bytes.to_vec();
                key[i] = row.as_bytes()[if pos + 1 < row.len() {
                    pos + 1
                } else {
                    pos - 1
                }];
                out.insert(("隣接キー", String::from_utf8(key).unwrap()));
            }
        }
        if i + 1 < bytes.len() && bytes[i + 1] != c {
            let mut key = bytes.to_vec();
            key.swap(i, i + 1);
            out.insert(("転置", String::from_utf8(key).unwrap()));
        }
    }
    out
}

fn validation(title: &str, data: &str, total: usize, verbose: bool) {
    let mut groups = BTreeMap::<&str, Score>::new();
    let mut ids = BTreeSet::new();
    println!("{title}（文章モード）");
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let mut fields = line.split('\t');
        let id = fields.next().unwrap();
        let key = fields.next().unwrap();
        let expected = fields.next().unwrap();
        assert!(fields.next().is_none() && ids.insert(id));
        assert!(key.bytes().all(|k| (b' '..=b'~').contains(&k)));
        let group = id.split_once('-').unwrap().0;
        let score = groups.entry(group).or_default();
        let before = score.exact;
        score.add(key, if expected == "=" { key } else { expected });
        if verbose && score.exact == before {
            println!("  未一致 {id}");
        }
    }
    assert_eq!(ids.len(), total);
    for (group, score) in groups {
        score.report(group, verbose);
    }
}

// A correctly spelled service is still a literal inside a variable, URI,
// command or source line. Exercise the prose detector without a context hint.
fn literal_report(known: &BTreeMap<String, String>, verbose: bool, check: bool) {
    let mut stems = BTreeSet::new();
    for name in known.values() {
        let short = name
            .strip_prefix("AWS ")
            .or_else(|| name.strip_prefix("Amazon "))
            .unwrap_or(name);
        for spelling in [name.as_str(), short] {
            let stem: String = spelling
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .collect();
            if !stem.is_empty() {
                stems.insert(stem);
            }
        }
    }
    let mut rows = BTreeMap::new();
    for stem in stems {
        let key = stem.to_ascii_lowercase();
        for (category, input) in [
            (
                "URL・メール",
                format!("https://example.org/api/{key}/v1?service={stem}"),
            ),
            ("URL・メール", format!("{key}@example.com")),
            ("パス・ファイル", format!("./infra/{key}/main.tf")),
            ("パス・ファイル", format!("packages/{key}/README.md")),
            ("パス・ファイル", format!("{stem}Handler.ts")),
            ("パス・ファイル", format!("{key}-config.yaml")),
            ("識別子", format!("{}_ENDPOINT", key.to_ascii_uppercase())),
            ("識別子", format!("get{stem}Client")),
            ("識別子", format!("{stem}Client")),
            ("識別子", format!("service.{key}.name")),
            ("コード・JSON", format!(r#"{{"name":"{stem}"}}"#)),
            ("コード・JSON", format!(r#"const service = "{stem}";"#)),
            ("コード・JSON", format!("new {stem}Client()")),
            ("コマンド・引数", format!("export EXAMPLE_SERVICE={key}")),
            ("コマンド・引数", format!("--service={key}")),
            (
                "コマンド・引数",
                format!("aws dynamodb query --table-name {stem}"),
            ),
            ("SQL", format!("SELECT * FROM {stem}")),
            ("SQL", format!("alter table {key} add column id int;")),
        ] {
            rows.insert(input, category);
        }
    }
    let mut groups = BTreeMap::<&str, (usize, usize)>::new();
    let mut changed = 0;
    for (input, category) in &rows {
        let mut session = Session::default();
        type_keys(&mut session, input);
        let result = session.key("Enter").commit.unwrap();
        let (errors, count) = groups.entry(category).or_default();
        *count += 1;
        if result != *input {
            *errors += 1;
            changed += 1;
            if verbose && changed <= 10 {
                println!("  改変 {input} → {result}");
            }
        }
    }
    for (category, (errors, count)) in groups {
        println!("  {category} 改変 {errors}/{count}");
    }
    println!("保護文字列の改変 {changed}/{}（文章モード）", rows.len());
    if check {
        assert!(rows.len() >= 19_836, "保護対象の評価件数が減少しました");
        assert_eq!(changed, 0, "技術名を含む保護対象の文字列が変化しました");
    }
}

// Every separator in a name must also work when the name occurs in the
// middle of a sentence. Turn the same keys into a filename and a path to
// ensure the punctuation exception stays local to the prose case.
fn punctuated_pairs(verbose: bool, check: bool) {
    let names: BTreeSet<_> = include_str!("../data/aws-sources.tsv")
        .lines()
        .filter(|row| !row.starts_with('#'))
        .filter_map(|row| row.split_once('\t').map(|(name, _)| name))
        .chain(
            include_str!("../data/cloud.tsv")
                .lines()
                .filter(|row| !row.starts_with('#'))
                .filter_map(|row| row.split('\t').nth(1)),
        )
        .collect();
    let compact = |s: &str| s.replace(' ', "").to_ascii_lowercase();
    let mut prose = Score::default();
    let mut paths = Score::default();
    for name in names {
        let key = compact(name);
        for other in [
            "Pub/Sub",
            "Google Cloud Pub/Sub",
            "Amazon AppStream 2.0",
            "AWS SDK for .NET",
            "Node.js",
            "CI/CD",
            "HTTP/3",
            "Shift_JIS",
            "ISO/IEC 27001",
            "TCP/IP",
        ] {
            if name == other {
                continue;
            }
            let symbol = compact(other);
            for (raw, expected) in [
                (
                    format!("{key}to{symbol}nochigai"),
                    format!("{name}と{other}の違い"),
                ),
                (
                    format!("{symbol}kara{key}niikousuru."),
                    format!("{other}から{name}に移行する。"),
                ),
            ] {
                prose.add(&raw, &expected);
                let stem = raw.trim_end_matches('.');
                for path in [format!("{stem}.json"), format!("src/{stem}/config")] {
                    paths.add(&path, &path);
                }
            }
        }
    }
    prose.report("記号を含む技術語とクラウド名をつなぐ文", verbose);
    paths.report("同じ打鍵を含むファイル・パスの維持", verbose);
    if check {
        assert!(prose.total >= 10_172 && paths.total == 2 * prose.total);
        assert_eq!(prose.exact, prose.total);
        assert_eq!(paths.exact, paths.total);
    }
}

// Exercise the same punctuation and word boundaries from both sides:
// known Japanese continuations vs. literal English suffixes.
fn boundary_report(known: &BTreeMap<String, String>, verbose: bool, check: bool) {
    let mut prose = Score::default();
    for (key, name) in known {
        for (keys, expected) in [
            ("de", "で"),
            ("ni", "に"),
            ("no", "の"),
            ("wotsukau", "を使う"),
            ("nosettei", "の設定"),
            ("desu.", "です。"),
            ("totsunagu", "とつなぐ"),
        ] {
            prose.add(&format!("{key}{keys}"), &format!("{name}{expected}"));
        }
    }
    let mut literals = Score::default();
    let words: BTreeSet<_> = include_str!("../data/english.txt")
        .split_ascii_whitespace()
        .filter(|word| word.len() >= 3)
        .collect();
    let mut prefixes: BTreeSet<_> = [
        "pub/sub",
        "shift_jis",
        "HTTP/3",
        "iso/iec",
        "tcp/ip",
        "ISO/IEC27001:2022",
        "http/1.1",
        "v1.2.3",
        "python3.12",
        "s3:",
        "lambda:",
        "awsappstream2.0",
        "amazonsdkfor.net",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    // A file-like token such as node.jsnode must not be split at "no".
    // Cover every compact dotted catalog name, including future additions.
    prefixes.extend(
        known
            .values()
            .filter(|name| name.contains('.'))
            .map(|name| name.replace(' ', "").to_ascii_lowercase()),
    );
    println!(
        "記号を含む接頭部 {} 種類 × 英単語 {} 語",
        prefixes.len(),
        words.len()
    );
    for prefix in prefixes {
        for word in &words {
            let input = format!("{prefix}{word}");
            literals.add(&input, &input);
        }
    }
    prose.report("技術語・別名に続く助詞・文", verbose);
    literals.report("記号に続く英単語の維持", verbose);
    if check {
        assert!(prose.total >= 15_372 && literals.total >= 36_608);
        assert_eq!(prose.exact, prose.total);
        assert_eq!(literals.exact, literals.total);
    }
}

// Combine the same English nouns that work next to Japanese particles.
// A compact service name (e.g. CodeCommit) is a separate positive case.
fn compound_report(known: &BTreeMap<String, String>, verbose: bool, check: bool) {
    let nouns: BTreeSet<_> = include_str!("../data/japanese.tsv")
        .lines()
        .filter_map(|row| row.split_once('\t'))
        .filter(|(keys, _)| !keys.starts_with('#'))
        .flat_map(|(keys, _)| keys.split_whitespace().skip(1))
        .filter(|k| k.len() > 2 && k.bytes().all(|c| c.is_ascii_lowercase()))
        .collect();
    let title = |word: &str| {
        let mut s = word.to_owned();
        s[..1].make_ascii_uppercase();
        s
    };
    let mut keys = BTreeSet::new();
    for noun in &nouns {
        let capitalized = title(noun);
        for other in &nouns {
            keys.insert(format!("{other}{noun}"));
            keys.insert(format!("{other}{capitalized}"));
            keys.insert(format!("{}{capitalized}", title(other)));
        }
        for prefix in [
            "lambda",
            "s3",
            "ecs",
            "eks",
            "sqs",
            "rds",
            "iam",
            "ec2",
            "azure",
            "gcp",
            "oci",
            "git",
            "github",
            "dynamodb",
            "swift",
            "swiftui",
            "redis",
            "cloudwatch",
        ] {
            keys.insert(format!("{prefix}{noun}"));
        }
        for verb in [
            "get", "create", "delete", "update", "check", "set", "is", "has", "parse", "post",
            "handle", "use", "add", "read", "start", "stop", "test",
        ] {
            keys.insert(format!("{verb}{capitalized}"));
        }
    }
    check_compounds(keys, known, "英字をつないだ識別子", verbose, check);
    if check {
        assert!(nouns.len() >= 83);
    }

    let mut identifiers = BTreeSet::new();
    for word in include_str!("../data/english.txt")
        .split_ascii_whitespace()
        .filter(|w| w.len() >= 3)
    {
        for tail in [
            "API",
            "Service",
            "Client",
            "Job",
            "Id",
            "Status",
            "Model",
            "Handler",
            "Key",
            "Name",
            "Recognition",
        ] {
            identifiers.insert(format!("{word}{tail}"));
            identifiers.insert(format!("{word}{}", tail.to_ascii_lowercase()));
        }
    }
    if check {
        assert!(identifiers.len() >= 18_304);
    }
    check_compounds(identifiers, known, "英単語から始まる識別子", verbose, check);
}

fn check_compounds(
    keys: BTreeSet<String>,
    known: &BTreeMap<String, String>,
    title: &str,
    verbose: bool,
    check: bool,
) {
    let mut literals = Score::default();
    let mut labels = Score::default();
    for key in keys {
        if let Some(name) = known.get(&key.to_ascii_lowercase()) {
            labels.add(&key, name);
        } else {
            literals.add(&key, &key);
        }
    }
    literals.report(&format!("{title}の維持"), verbose);
    labels.report(
        &format!("{title}のうち登録済みの技術名に一致する複合語"),
        verbose,
    );
    if check {
        assert!(labels.total > 0);
        assert_eq!(literals.exact, literals.total);
        assert_eq!(labels.exact, labels.total);
    }
}

fn main() {
    let verbose = std::env::args().any(|s| s == "--verbose");
    let check = std::env::args().any(|s| s == "--check");
    latency();
    validation(
        "別集計の合成例",
        include_str!("../tests/validation.tsv"),
        60,
        verbose,
    );
    validation(
        "日常・業務の追加例",
        include_str!("../tests/workday.tsv"),
        60,
        verbose,
    );
    validation(
        "4社のクラウド・情報工学・規格・英文・コマンド",
        include_str!("../tests/engineering.tsv"),
        80,
        verbose,
    );
    validation(
        "AWS の読みを含む文と保護文字列",
        include_str!("../tests/operations.tsv"),
        60,
        verbose,
    );
    validation(
        "数字と章節・時刻・回数・技術表記",
        include_str!("../tests/numbers.tsv"),
        60,
        verbose,
    );
    validation(
        "英字の技術名詞を含む混在文と英文・識別子",
        include_str!("../tests/mixed.tsv"),
        70,
        verbose,
    );
    validation(
        "データベース・CI・運用と英文・SQL・コマンド",
        include_str!("../tests/development.tsv"),
        60,
        verbose,
    );
    validation(
        "クラウドのサービス名と同じ綴りの英文・コマンド",
        include_str!("../tests/services.tsv"),
        70,
        verbose,
    );
    let mut terms: Vec<Term> =
        serde_json::from_str(include_str!("../reference/terms.json")).unwrap();
    terms.extend(serde_json::from_str::<Vec<Term>>(include_str!("../data/aws.json")).unwrap());
    let mut known = BTreeMap::new();
    let mut targets = vec![];
    for term in &terms {
        let name = &term.display;
        let short = name
            .strip_prefix("AWS ")
            .or_else(|| name.strip_prefix("Amazon "))
            .unwrap_or(name);
        for word in [name.as_str(), short]
            .into_iter()
            .chain(term.aliases.iter().map(String::as_str))
        {
            for key in [
                word.to_ascii_lowercase(),
                word.to_ascii_lowercase().replace(' ', ""),
            ] {
                known.insert(key, name.clone());
            }
        }
        let key = short.to_ascii_lowercase().replace(' ', "");
        if key.len() >= 6 && key.bytes().all(|c| c.is_ascii_lowercase()) {
            targets.push((key, name.as_str()));
        }
    }
    for line in include_str!("../data/technical.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let name = line.split('\t').next().unwrap();
        for key in line.split('\t') {
            known.insert(key.to_ascii_lowercase(), name.to_owned());
        }
    }
    let mut correct = Score::default();
    for (key, expected) in &known {
        correct.add(key, expected);
    }
    correct.report("正しい表記・別名", verbose);
    let mut additional = Score::default();
    for row in include_str!("../data/cloud.tsv")
        .lines()
        .chain(include_str!("../data/standards.tsv").lines())
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let mut fields = row.split('\t');
        let name = fields.nth(1).unwrap();
        let aliases = fields.next().unwrap();
        for key in [
            name.to_ascii_lowercase(),
            name.to_ascii_lowercase().replace(' ', ""),
        ]
        .into_iter()
        .chain(
            aliases
                .split('|')
                .filter(|v| v.is_ascii() && *v != "-")
                .map(str::to_owned),
        ) {
            if let Some(previous) = known.get(&key) {
                assert_eq!(previous, name, "別名の衝突 {key}");
            } else {
                additional.add(&key, name);
                known.insert(key, name.to_owned());
            }
        }
    }
    additional.report("追加クラウドと規格の英字・別名", verbose);
    if check {
        assert_eq!(correct.exact, correct.total, "正しい技術語が変化しました");
        assert_eq!(
            additional.exact, additional.total,
            "クラウド・規格の表記が変化しました"
        );
    }
    literal_report(&known, verbose, check);
    boundary_report(&known, verbose, check);
    punctuated_pairs(verbose, check);
    compound_report(&known, verbose, check);
    // A legitimate English word (e.g. extract) may be one keystroke away
    // from a product. Count it as a preservation case before generating
    // errors, just as we do for existing aliases of other services.
    let mut english = Score::default();
    for word in include_str!("../data/english.txt").split_ascii_whitespace() {
        if !known.contains_key(word) {
            english.add(word, word);
            known.insert(word.to_owned(), word.to_owned());
        }
    }
    english.report("技術名と重ならない英単語の維持", verbose);
    if check {
        assert_eq!(english.exact, english.total);
    }
    mutation_report("元辞書・AWS追加語", targets, &known, verbose, check);
    let mut cloud = Vec::new();
    for line in include_str!("../data/cloud-typos.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let mut fields = line.split('\t');
        let key = fields.nth(1).unwrap();
        let display = fields.next().unwrap();
        assert_eq!(known.get(key).map(String::as_str), Some(display));
        cloud.push((key.to_owned(), display));
    }
    mutation_report("4社の追加英字キー", cloud, &known, verbose, check);
}

fn mutation_report(
    title: &str,
    targets: Vec<(String, &str)>,
    known: &BTreeMap<String, String>,
    verbose: bool,
    check: bool,
) {
    println!("{title} 1打変異の対象 {}語", targets.len());
    let mut groups = BTreeMap::<&str, Score>::new();
    let mut clauses = BTreeMap::<&str, Score>::new();
    let mut correct_collisions = BTreeSet::new();
    for (word, name) in targets {
        for (label, key) in mutations(&word) {
            if let Some(expected) = known.get(&key) {
                correct_collisions.insert(format!("{key} → {expected}"));
                continue;
            }
            groups.entry(label).or_default().add(&key, name);
            for (keys, text) in [("wotsukau", "を使う"), ("nosettei", "の設定")] {
                clauses
                    .entry(label)
                    .or_default()
                    .add(&format!("{key}{keys}"), &format!("{name}{text}"));
            }
        }
    }
    println!(
        "正しい別語に一致したため誤打集計から除外 {}件 {:?}",
        correct_collisions.len(),
        correct_collisions
    );
    for (mode, scores) in [("単体", groups), ("文中", clauses)] {
        for (label, score) in scores {
            score.report(&format!("{mode} {label}"), verbose);
            if check {
                assert!(score.total > 0);
                assert_eq!(
                    score.top3, score.total,
                    "{title} {mode} {label} の回帰試験で上位3候補から消えた正解があります"
                );
            }
        }
    }
}
