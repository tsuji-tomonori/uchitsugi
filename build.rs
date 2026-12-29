// An optional, private dictionary is selected only at compile time. Cargo tracks
// the chosen file via include_str!, and the variable via rerun-if-env-changed.
fn main() {
    index_lexicon();
    println!("cargo:rustc-check-cfg=cfg(organization_terms)");
    println!("cargo:rerun-if-env-changed=UCHITSUGI_ORG_TERMS");
    if let Some(file) = std::env::var_os("UCHITSUGI_ORG_TERMS").filter(|v| !v.is_empty()) {
        assert!(
            std::path::Path::new(&file).is_absolute(),
            "UCHITSUGI_ORG_TERMS には絶対パスを指定してください"
        );
        println!("cargo:rustc-cfg=organization_terms");
    }
}

// Flat byte offsets keep the common lexicon shareable between application
// processes. A CRLF checkout must have the same effective data on all hosts.
fn index_lexicon() {
    use std::{env, fs, path::PathBuf};
    let path = "data/mozc/general.tsv";
    println!("cargo:rerun-if-changed={path}");
    let data = fs::read_to_string(path).unwrap();
    assert!(data.ends_with('\n'));
    let mut previous = "";
    let mut offsets = Vec::new();
    let mut offset = 0usize;
    for line in data.split_inclusive('\n') {
        let mut cols = line.trim_end().split('\t');
        let key = cols.next().unwrap();
        assert!(key > previous && key.chars().all(|c| matches!(c, 'ぁ'..='ゔ' | 'ー')));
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
    let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("lexicon.idx");
    fs::write(dest, offsets).unwrap();
}
