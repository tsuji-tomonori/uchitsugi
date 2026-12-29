//! Curated labels are embedded at build time. No network requests or runtime files.
use std::{collections::HashMap, sync::LazyLock};

pub(crate) fn short(name: &str) -> &str {
    match name {
        "Google Kubernetes Engine" => return "GKE",
        "Compute Engine" => return "GCE",
        "Cloud Storage" => return "GCS",
        "Azure Kubernetes Service" => return "AKS",
        "OCI Kubernetes Engine" => return "OKE",
        "Azure Container Registry" => return "ACR",
        "OCI Virtual Cloud Network" => return "VCN",
        "Azure Virtual Network" => return "VNet",
        _ => {}
    }
    name.strip_prefix("Amazon ")
        .or_else(|| name.strip_prefix("AWS "))
        .unwrap_or(name)
}

pub(crate) static RELATED: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
    let mut entries = HashMap::new();
    for line in include_str!("../data/renames.tsv")
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let (given, alternative) = line.split_once('\t').unwrap();
        assert_ne!(given, alternative, "関連表記が同じです {given}");
        assert!(
            entries.insert(given, alternative).is_none(),
            "関連表記の重複 {given}"
        );
    }
    entries
});

#[cfg(test)]
mod tests {
    use crate::compiler::labels;
    use crate::{convert, Segment};
    use std::collections::{BTreeMap, HashSet};

    #[test]
    fn labels_and_readings_work_in_sentences() {
        let mut errors = Vec::new();
        let mut counts = BTreeMap::new();
        let mut checked = 0;
        for label in labels() {
            assert!(
                !label.aliases.is_ascii(),
                "読みがない見出し {}",
                label.display
            );
            *counts.entry(label.source).or_insert(0) += 1;
            let keys: HashSet<_> = label.keys().chain([label.display.to_owned()]).collect();
            for key in keys {
                for (suffix, expected) in [("", ""), ("wotsukau", "を使う"), ("desu.", "です。")]
                {
                    let input = format!("{key}{suffix}");
                    let mut out = Vec::new();
                    convert::append(&mut out, &input, 0..input.len(), Default::default(), true);
                    let result = out.iter().map(Segment::text).collect::<String>();
                    if result != format!("{}{expected}", label.display) {
                        errors.push(format!("{input} → {result} ({})", label.display));
                    }
                    checked += 1;
                }
            }
        }
        errors.sort();
        println!(
            "サービス・規格の第1候補 {}/{} 見出し {counts:?}",
            checked - errors.len(),
            checked
        );
        assert!(errors.is_empty(), "{}", errors.join("\n"));
    }
}
