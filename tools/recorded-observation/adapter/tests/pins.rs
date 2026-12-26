use ruat_recording_ingress::{AuthorizedCatalog, Case, Recording};
fn authority() -> AuthorizedCatalog {
    AuthorizedCatalog::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../authority/catalog-v2.tsv"),
    )
    .unwrap()
}
use std::{
    fs,
    path::{Path, PathBuf},
};
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../studied/g305multi")
        .join(name)
}
#[test]
fn both_families_typed_endpoint_agree() {
    for (id, key, n) in [(Case::Rc, "rc", 201), (Case::Rlc, "rlc", 3001)] {
        let r = Recording::open(&authority(), &fixture(key), id).unwrap();
        let (v, i) = (r.voltage().unwrap(), r.current().unwrap());
        assert_eq!(v.endpoint(), ("C", "N2", "G", "voltage", "V"));
        assert_eq!(i.endpoint(), ("C", "N2", "G", "current", "A"));
        assert_eq!((v.review(), i.status()), ("pending", "unchecked"));
        assert_eq!(v.samples().samples().len(), n);
        assert_eq!(i.samples().samples().len(), n);
        assert_eq!(v.profile(), id);
        assert_eq!(
            v.bytes(),
            fs::read(fixture(key).join("voltage.csv")).unwrap()
        );
        assert_eq!(
            i.bytes(),
            fs::read(fixture(key).join("current.csv")).unwrap()
        );
    }
}
#[test]
fn other_profile_is_not_a_fallback() {
    assert!(Recording::open(&authority(), &fixture("rc"), Case::Rlc).is_err());
    assert!(Recording::open(&authority(), &fixture("rlc"), Case::Rc).is_err());
}
#[test]
fn pinned_return_value_is_a_snapshot() {
    let p = std::env::temp_dir().join(format!("ruat-g3-snapshot-test-{}", std::process::id()));
    fs::create_dir(&p).unwrap();
    fs::create_dir(p.join("raw")).unwrap();
    for f in [
        "record.json",
        "source.physics",
        "target.ruaw",
        "raw/result.json",
        "raw/audit.csv",
        "raw/waveforms.csv",
        "voltage.csv",
        "current.csv",
    ] {
        fs::copy(fixture("rc").join(f), p.join(f)).unwrap();
    }
    let r = Recording::open(&authority(), &p, Case::Rc).unwrap();
    fs::write(p.join("current.csv"), b"time_s,IC_A\n0,3\n").unwrap();
    assert_ne!(
        r.current().unwrap().bytes(),
        fs::read(p.join("current.csv")).unwrap()
    );
    assert!(Recording::open(&authority(), &p, Case::Rc).is_err());
    fs::remove_dir_all(p).unwrap();
}
