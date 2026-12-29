//! Curated labels are embedded at build time. No network requests or runtime files.
use std::{collections::HashMap, sync::LazyLock};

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
pub fn correctable(key: &str) -> bool {
    matches!(
        key,
        "sagemaker"
            | "quicksight"
            | "kinesis"
            | "documentdb"
            | "memorydb"
            | "lightsail"
            | "directconnect"
            | "transitgateway"
            | "privatelink"
            | "datasync"
            | "bigquery"
            | "bigtable"
            | "cloudrun"
            | "cloudstorage"
            | "cloudsql"
            | "firestore"
            | "firebase"
            | "cloudbuild"
            | "cloudlogging"
            | "computeengine"
            | "vertexai"
            | "azurefunctions"
            | "cosmosdb"
            | "azurecosmosdb"
            | "azureblobstorage"
            | "azuredevops"
            | "azuremonitor"
            | "azurekeyvault"
            | "ocicompute"
            | "ocifunctions"
            | "ociobjectstorage"
            | "fastconnect"
            | "oracledatabase"
    )
}

pub fn successor(name: &str) -> Option<&'static str> {
    static RENAMED: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
        include_str!("../data/renames.tsv")
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .map(|line| line.split_once('\t').unwrap())
            .collect()
    });
    RENAMED.get(name).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{convert, Segment};
    use std::collections::{BTreeMap, HashSet};

    #[test]
    fn labels_and_readings_work_in_sentences() {
        let mut errors = Vec::new();
        let mut counts = BTreeMap::new();
        let mut checked = 0;
        for label in labels() {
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
