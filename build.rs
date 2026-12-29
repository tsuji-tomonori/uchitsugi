// An optional, private dictionary is selected only at compile time. Cargo tracks
// the chosen file via include_str!, and the variable via rerun-if-env-changed.
fn main() {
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
