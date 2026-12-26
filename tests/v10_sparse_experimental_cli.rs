//! Frozen small affine, rank, and backward-compatibility checks at the explicit CLI boundary.
#[path = "support/strict_json.rs"]
mod strict_json;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};
use strict_json::Json;
struct Scratch(PathBuf);
static NEXT_SCRATCH: AtomicUsize = AtomicUsize::new(0);
impl Scratch {
    fn new() -> Self {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Self::new_with_stamp(t)
    }
    fn new_with_stamp(stamp: u128) -> Self {
        // Windows can give concurrent tests the same clock tick. Reserve the
        // directory instead of assuming a timestamp implies uniqueness.
        for _ in 0..128 {
            let seq = NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed);
            let p = std::env::temp_dir().join(format!(
                "ruat-sparse-entry-{}-{stamp}-{seq}",
                std::process::id()
            ));
            match fs::create_dir(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("reserve test scratch: {e}"),
            }
        }
        panic!("could not reserve test scratch within bounded attempts");
    }
    fn input(&self, name: &str, deck: &str) -> PathBuf {
        let file = self.0.join(name);
        fs::write(&file, deck).unwrap();
        file
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn cli(args: &[&str], input: &Path, out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("physics")
        .args(args)
        .arg(input)
        .arg(out)
        .env("RUAT_SYNTHETIC_SPARSE_CAPTURE_REFUSAL", "1")
        .output()
        .unwrap()
}
fn refusal(o: &Output) -> String {
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stderr.is_empty());
    let j = Json::parse(std::str::from_utf8(&o.stdout).unwrap());
    assert_eq!(j.get("status").unwrap().string(), Some("error"));
    assert_eq!(j.number_at("schema"), Some(1.));
    let Json::Object(ref fields) = j else {
        panic!()
    };
    assert_eq!(fields.len(), 3);
    let message = j.get("message").unwrap().string().unwrap();
    assert!(!message.contains("REFUSAL_BEGIN"));
    message.to_owned()
}
const SEL: [&str; 2] = ["--backend", "sparse-experimental"];
const DECK: &str = "ruat-physics 2\ntime 0.1 s 0.2 s\nground G\nnode N\ncurrent I G N 1 mA\nresistor R N G 1 kohm\n";
#[test]
fn explicit_selection_and_honest_resource_receipt() {
    let s = Scratch::new();
    let file = s.input("a.physics", DECK);
    let po = s.0.join("sparse");
    let o = cli(&SEL, &file, &po);
    assert_eq!(o.status.code(), Some(3), "{:?}", o.stderr);
    let j = Json::parse(std::str::from_utf8(&o.stdout).unwrap());
    assert_eq!(
        j,
        Json::parse(&fs::read_to_string(po.join("result.json")).unwrap())
    );
    assert_eq!(j.get("status").unwrap().string(), Some("unchecked"));
    let b = j.get("linear_backend").unwrap();
    assert_eq!(b.get("name").unwrap().string(), Some("sparse-experimental"));
    assert!(!b.boolean("fallback"));
    for (name, v) in [
        ("corrections", 3.),
        ("stamp_slots_peak", 1.),
        ("jacobian_nnz_peak", 1.),
        ("factor_slots_peak", 1.),
        ("row_swaps", 0.),
        ("stamp_slot_limit", 2048.),
        ("factor_slot_limit", 131072.),
        ("per_correction_work_limit", 8e6),
        ("run_work_limit", 1e8),
    ] {
        assert_eq!(b.number_at(name), Some(v), "{name}");
    }
    let work = b.number_at("linear_work").unwrap();
    assert!(work > 0. && b.number_at("charged_work").unwrap() > work);
    assert!(
        b.number_at("max_normalized_original_row_backward_error")
            .unwrap()
            <= 1e-12
    );
    assert!(b.number_at("max_condition_proxy").unwrap() >= 1.);
    let pd = s.0.join("dense");
    let d = cli(&[], &file, &pd);
    assert_eq!(d.status.code(), Some(3));
    let dj = Json::parse(std::str::from_utf8(&d.stdout).unwrap());
    assert!(dj.get("linear_backend").is_none());
    for name in ["audit.csv", "waveforms.csv"] {
        assert_eq!(
            fs::read(po.join(name)).unwrap(),
            fs::read(pd.join(name)).unwrap()
        );
    }
}
#[test]
fn original_affine_row_witness_or_unclassified_pivot() {
    let s = Scratch::new();
    for (k, rows, expected) in [
        (
            "dep",
            "node N\nvoltage V1 N G 0 V\nvoltage V2 G N 0 V",
            "dependent affine rows",
        ),
        (
            "inc",
            "node N\nvoltage V1 N G 1 V\nvoltage V2 G N -2 V",
            "inconsistent affine rows",
        ),
        (
            "amb",
            "node N\nnode M\nvoltage V1 N G 1 V\nvoltage V2 M N 1 V\nvoltage V3 M G 2 V",
            "rank or numerical scale unresolved",
        ),
    ] {
        let file = s.input(
            &format!("{k}.physics"),
            &format!("ruat-physics 2\ntime 0.1 s 0.1 s\nground G\n{rows}\n"),
        );
        let po = s.0.join(k);
        let o = cli(&SEL, &file, &po);
        let e = refusal(&o);
        assert_eq!(o.status.code(), Some(2), "{e}");
        assert!(e.contains(expected), "{e}");
        assert!(e.contains("RankOrScale"), "{e}");
        if k == "amb" {
            assert!(!e.contains("P_SOLVE_RANK"), "{e}");
        }
        assert!(!po.exists());
    }
}
#[test]
fn legacy_scope_unknown_selector_and_unit_refused_before_publication() {
    let s = Scratch::new();
    for (k, flag, deck, reason) in [
        (
            "old",
            &SEL[..],
            include_str!("../docs/demo/rlc.physics").to_owned(),
            "P_BACKEND",
        ),
        (
            "wrong",
            &["--backend", "auto"][..],
            DECK.into(),
            "P_BACKEND",
        ),
        ("unit", &SEL[..], DECK.replace("1 kohm", "1 A"), ""),
    ] {
        let file = s.input(&format!("{k}.physics"), &deck);
        let po = s.0.join(k);
        let o = cli(flag, &file, &po);
        assert_eq!(o.status.code(), Some(2));
        assert!(!po.exists());
        let e = refusal(&o);
        assert!(!e.trim().is_empty() && e.contains(reason), "{e}");
    }
}

#[test]
fn sparse_refusal_does_not_substitute_a_successful_dense_solution() {
    // This well-scaled 1x1 A accepts a perfectly representable answer in
    // ordinary dense mode; its RHS is outside the admitted sparse RHS range.
    let scratch = Scratch::new();
    let text = DECK.replace("1 mA", "1e-90 A").replace("1 kohm", "1 ohm");
    let file = scratch.input("tiny.physics", &text);
    let dense = cli(&[], &file, &scratch.0.join("dense"));
    assert_eq!(dense.status.code(), Some(3));
    let j = Json::parse(std::str::from_utf8(&dense.stdout).unwrap());
    assert_eq!(
        j.get("final_voltages_v").unwrap().number_at("N"),
        Some(1e-90)
    );
    let dir = scratch.0.join("sparse");
    assert!(refusal(&cli(&SEL, &file, &dir)).contains("P_SOLVE_SPARSE_TRIAL Range"));
    assert!(!dir.exists());
}

#[test]
fn parallel_scratch_reservation_survives_identical_clock_stamps() {
    let reserved = std::thread::scope(|scope| {
        (0..16)
            .map(|i| {
                scope.spawn(move || {
                    let scratch = Scratch::new_with_stamp(0);
                    fs::write(scratch.0.join("owner"), i.to_string()).unwrap();
                    (i, scratch)
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect::<Vec<_>>()
    });
    let paths = reserved
        .iter()
        .map(|(_, scratch)| &scratch.0)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(paths.len(), 16);
    for (owner, scratch) in &reserved {
        assert_eq!(
            fs::read_to_string(scratch.0.join("owner")).unwrap(),
            owner.to_string()
        );
    }
}
