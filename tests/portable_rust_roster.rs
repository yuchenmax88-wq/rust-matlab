//! The portable builder fingerprints an explicit list, not a recursive user path.
//! Check both sides in normal cargo test/CI, including on Linux. Independent
//! exchange crates are intentionally outside the root package's src/ tree.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn walk(src: &Path, directory: &Path, files: &mut BTreeSet<String>) {
    for entry in fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let kind = entry.file_type().unwrap();
        assert!(!kind.is_symlink(), "redirected source: {}", path.display());
        if kind.is_dir() {
            walk(src, &path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            assert!(kind.is_file(), "non-file source: {}", path.display());
            let mut name = String::from("src");
            for part in path.strip_prefix(src).unwrap() {
                name.push('/');
                name.push_str(part.to_str().expect("non-UTF8 source name"));
            }
            files.insert(name);
        }
    }
}

fn check(actual: &BTreeSet<String>, roster: &str) -> Result<(), String> {
    let mut declared = BTreeSet::new();
    for line in roster.lines() {
        if !declared.insert(line.to_owned()) {
            return Err(format!("repeated source: {line}"));
        }
    }
    let missing: Vec<_> = actual.difference(&declared).collect();
    let stale: Vec<_> = declared.difference(actual).collect();
    if missing.is_empty() && stale.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "missing from roster: {missing:?}; stale in roster: {stale:?}"
        ))
    }
}

#[test]
fn portable_rust_inventory_matches_default_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = root.join("src");
    let mut actual = BTreeSet::new();
    walk(&src, &src, &mut actual);
    let roster = fs::read_to_string(root.join("desktop/portable-rust-inputs.txt")).unwrap();
    check(&actual, &roster).expect("Windows portable Rust inventory must match the source tree");
}

#[test]
fn portable_rust_inventory_rejects_stale_omitted_and_duplicate_entries() {
    let actual = BTreeSet::from(["src/lib.rs".to_owned(), "src/main.rs".to_owned()]);
    assert!(check(&actual, "src/lib.rs\r\nsrc/main.rs\r\n").is_ok());
    let replaced = check(&actual, "src/lib.rs\nsrc/missing.rs\n").unwrap_err();
    assert!(replaced.contains("missing from roster: [\"src/main.rs\"]"));
    assert!(replaced.contains("stale in roster: [\"src/missing.rs\"]"));
    let duplicate = check(&actual, "src/lib.rs\nsrc/main.rs\nsrc/lib.rs\n").unwrap_err();
    assert!(duplicate.contains("repeated source: src/lib.rs"));
}
