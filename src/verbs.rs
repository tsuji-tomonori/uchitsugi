//! Small productive inflection table for the offline fallback. No sentence pairs.
use std::collections::BTreeMap;

type Surfaces = BTreeMap<String, Vec<String>>;

pub(crate) fn dictionary() -> Surfaces {
    let mut forms = Surfaces::new();
    let mut potentials = Vec::new();
    for line in include_str!("../data/verbs.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let mut fields = line.split('\t');
        let reading = fields.next().unwrap();
        let surface = fields.next().unwrap();
        let class = fields.next().unwrap();
        let last = reading.chars().last().unwrap();
        let base = reading.strip_suffix(last).unwrap();
        let stem = surface.strip_suffix(last).unwrap();
        assert!(fields.next().is_none() && !base.is_empty() && !stem.is_empty());
        // 連用形、未然形、て形、た形、可能の語幹
        let (i, a, te, ta, e) = match (class, last) {
            ("一段", 'る') => ("", "", "て", "た", "られ"),
            ("行く", 'く') => ("き", "か", "って", "った", "け"),
            ("五段", 'う') => ("い", "わ", "って", "った", "え"),
            ("五段", 'く') => ("き", "か", "いて", "いた", "け"),
            ("五段", 'ぐ') => ("ぎ", "が", "いで", "いだ", "げ"),
            ("五段", 'す') => ("し", "さ", "して", "した", "せ"),
            ("五段", 'つ') => ("ち", "た", "って", "った", "て"),
            ("五段", 'ぬ') => ("に", "な", "んで", "んだ", "ね"),
            ("五段", 'ぶ') => ("び", "ば", "んで", "んだ", "べ"),
            ("五段", 'む') => ("み", "ま", "んで", "んだ", "め"),
            ("五段", 'る') => ("り", "ら", "って", "った", "れ"),
            _ => panic!("動詞の活用を確認してください {reading}"),
        };
        let mut add = |end: &str| {
            let text = format!("{stem}{end}");
            let choices = forms.entry(format!("{base}{end}")).or_default();
            if !choices.contains(&text) {
                choices.push(text);
            }
        };
        add(&last.to_string());
        add(te);
        add(ta);
        add(&format!("{ta}ら"));
        add(&format!("{ta}り"));
        let conditional = if class == "一段" { "れ" } else { e };
        add(&format!("{conditional}ば"));
        add(&format!("{a}なければ"));
        for tail in ["ます", "ました", "ません", "ましょう", "たい", "ながら"] {
            add(&format!("{i}{tail}"));
        }
        for tail in ["ない", "なかった"] {
            add(&format!("{a}{tail}"));
        }
        for tail in ["る", "ます", "ません", "ない"] {
            potentials.push((format!("{base}{e}{tail}"), format!("{stem}{e}{tail}")));
        }
    }
    // A primary verb takes priority over a homophonous potential (遅れる / 送れる).
    for (key, form) in potentials {
        let choices = forms.entry(key).or_default();
        if !choices.contains(&form) {
            choices.push(form);
        }
    }
    forms
}
