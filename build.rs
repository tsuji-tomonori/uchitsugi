//! Generate the immutable search indexes once, on the build host.
#[path = "src/catalog.rs"]
mod catalog;
#[path = "src/compiler.rs"]
mod compiler;
// The compiler uses reverse romanization, the runtime uses forward syllables.
#[allow(dead_code)]
#[path = "src/kana.rs"]
mod kana;
#[path = "src/verbs.rs"]
mod verbs;

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=data");
    println!("cargo:rerun-if-changed=reference/terms.json");
    println!("cargo:rerun-if-env-changed=UCHITSUGI_ORG_TERMS");
    let private = env::var_os("UCHITSUGI_ORG_TERMS")
        .filter(|v| !v.is_empty())
        .map(|path| {
            let path = PathBuf::from(path);
            assert!(
                path.is_absolute() && !path.to_string_lossy().contains(['\n', '\r']),
                "UCHITSUGI_ORG_TERMS には絶対パスを指定してください"
            );
            println!("cargo:rerun-if-changed={}", path.display());
            fs::read_to_string(path).expect("社内辞書を読めません")
        });
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let image = compiler::compile(private.as_deref());
    fs::write(out.join("states.bin"), image.states).unwrap();
    fs::write(out.join("letters.bin"), image.letters).unwrap();
    fs::write(out.join("terms.rs"), image.values).unwrap();
    index_lexicon();
}

// Flat byte offsets keep the common lexicon shareable between application
// processes. A CRLF checkout must have the same effective data on all hosts.
fn index_lexicon() {
    let path = "data/mozc/general.tsv";
    let data = fs::read_to_string(path).unwrap();
    assert!(data.ends_with('\n'));
    let mut previous = "";
    let mut offsets = Vec::new();
    let mut prefixes = Vec::new();
    let mut offset = 0usize;
    for line in data.split_inclusive('\n') {
        let mut cols = line.trim_end().split('\t');
        let key = cols.next().unwrap();
        assert!(key > previous && key.chars().all(|c| matches!(c, 'ぁ'..='ゔ' | 'ー')));
        let mut chars = key.chars();
        let pair = kana::initial_pair(chars.next().unwrap(), chars.next().unwrap());
        prefixes.resize(pair + 1, u32::try_from(offsets.len() / 4).unwrap());
        assert!(cols.next().unwrap().parse::<u16>().is_ok());
        assert!(
            cols.clone().next().is_some()
                && cols.all(|s| !s.is_empty() && !s.chars().any(char::is_control))
        );
        previous = key;
        offsets.extend(u32::try_from(offset).unwrap().to_le_bytes());
        offset += line.len();
    }
    offsets.extend(u32::try_from(offset).unwrap().to_le_bytes());
    let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    prefixes.resize(
        kana::initial_pair('ー', 'ー') + 2,
        u32::try_from(offsets.len() / 4 - 1).unwrap(),
    );
    let prefix_bytes: Vec<_> = prefixes.into_iter().flat_map(u32::to_le_bytes).collect();
    fs::write(dest.join("lexicon.idx"), offsets).unwrap();
    fs::write(dest.join("prefix.idx"), prefix_bytes).unwrap();
}
