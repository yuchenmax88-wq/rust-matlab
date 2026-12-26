#[path = "support/strict_json.rs"]
mod strict_json;
use ruat::{
    engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject},
    physics::{CANONICAL_ARITHMETIC, Physics},
};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use strict_json::Json;

const DEEP: &str = include_str!("../validation/fixtures/g2_bjt_deep/case.physics");
const DEEP_ID: &str = "a9f22307241cc86ed7bfe9e3b006c86156233f988b291d7a01bf95be83edeefe";
const BIAS: &str = include_str!("../validation/fixtures/g3_bjt_sources/bias.physics");
const DB: &str = include_str!("../validation/fixtures/g3_bjt_sources/bias.tsv");
const MAP: &str = include_str!("../validation/fixtures/g3_bjt_sources/bias.lock");
const LINEAR: &str = "ruat-physics 2\ntime 0.01 s 0.03 s\nground G\nnode N\ncurrent Feed G N 1 A\nresistor R N G 1 ohm\n";

fn v3(deck: &str) -> String {
    format!(
        "ruat-physics 3\narithmetic {CANONICAL_ARITHMETIC}\n{}",
        deck.strip_prefix("ruat-physics 2\n").unwrap()
    )
}
fn text(v: &Json, name: &str) -> String {
    v.get(name).unwrap().string().unwrap().to_owned()
}
struct Scratch(PathBuf);
static NEXT_SCRATCH: AtomicUsize = AtomicUsize::new(0);
impl Scratch {
    fn new() -> Self {
        Self::new_with_stamp(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        )
    }
    fn new_with_stamp(stamp: u128) -> Self {
        // Clock resolution is not a process-local uniqueness guarantee (notably
        // Windows under parallel tests). Reserve a new directory atomically.
        for _ in 0..128 {
            let sequence = NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed);
            let p = std::env::temp_dir().join(format!(
                "ruat-canonical-{}-{stamp}-{sequence}",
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
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn explicit_contract_does_not_infer_or_retry_legacy_profile() {
    let old = Physics::parse(DEEP).unwrap();
    assert_eq!(old.canonical_source_identity(), None);
    // Legacy native still submits the original equations and genuinely refuses.
    // Original v10 test retains its original exact frozen historical work gate.
    let legacy = old.simulate_sparse_certified_small().unwrap_err();
    assert!(legacy.contains("REFUTED SmallExact+determinants"));
    assert!(!legacy.contains("profile=canonical-npn-expm1-fma-v1"));
    let declared = v3(DEEP);
    let model = Physics::parse(&declared).unwrap();
    assert_eq!(model.canonical_source_identity(), Some(DEEP_ID));
    for bad in [
        declared.replacen("arithmetic canonical-npn-expm1-fma-v1\n", "", 1),
        declared.replacen(CANONICAL_ARITHMETIC, "platform-native", 1),
        declared.replacen("arithmetic ", "arithmetic arithmetic ", 1),
        declared.replacen(
            "time ",
            &format!("arithmetic {CANONICAL_ARITHMETIC}\ntime "),
            1,
        ),
        declared.replacen("ruat-physics 3", "ruat-physics 2", 1),
    ] {
        assert!(Physics::parse(&bad).is_err());
    }
    assert!(
        model
            .simulate_original_trial()
            .unwrap_err()
            .contains("P_ARITHMETIC_SCOPE")
    );
    assert!(
        model
            .simulate_sparse_experimental()
            .unwrap_err()
            .contains("P_ARITHMETIC_SCOPE")
    );
    assert!(
        model
            .simulate_sparse_ordered_experimental()
            .unwrap_err()
            .contains("P_ARITHMETIC_SCOPE")
    );
    assert!(
        model
            .simulate_sparse_hyper_experimental()
            .unwrap_err()
            .contains("P_ARITHMETIC_SCOPE")
    );
    assert!(
        model
            .simulate_sparse_free_experimental()
            .unwrap_err()
            .contains("P_ARITHMETIC_SCOPE")
    );
}

#[test]
fn explicit_original_bjt_certificate_refusals_bind_profile_and_source_without_result() {
    let t = Scratch::new();
    let p = t.0.join("original-equations-explicit.physics");
    fs::write(&p, v3(DEEP)).unwrap();
    for (mode, expected) in [
        (
            "sparse-certified-experimental",
            "UNPROVEN SparseLU+enclosure at correction 2 (work 3504 slots 255)",
        ),
        (
            "sparse-certified-small-exact-trial",
            "REFUTED SmallExact+determinants at correction 2 (work 5457 slots 259)",
        ),
    ] {
        let dst = t.0.join(mode);
        let actual = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(["physics", "--backend", mode])
            .arg(&p)
            .arg(&dst)
            .output()
            .unwrap();
        assert_eq!(actual.status.code(), Some(2));
        assert!(actual.stderr.is_empty() && !dst.exists());
        let j = Json::parse(std::str::from_utf8(&actual.stdout).unwrap());
        let msg = text(&j, "message");
        assert!(msg.contains(expected), "{msg}");
        assert!(msg.contains(&format!(
            "profile={CANONICAL_ARITHMETIC} source={DEEP_ID} backend={mode}"
        )));
    }
}

#[test]
fn canonical_receipt_is_new_content_only_and_tampering_never_relabels() {
    let t = Scratch::new();
    let p = t.0.join("new.physics");
    let text3 = v3(LINEAR);
    fs::write(&p, &text3).unwrap();
    let a = Physics::parse(LINEAR).unwrap().simulate().unwrap();
    let b = Physics::parse(&text3).unwrap().simulate().unwrap();
    assert!(a.publication().unwrap().1.is_none());
    assert_eq!(a.waves.csv(), b.waves.csv());
    assert_eq!(a.audit_csv(), b.audit_csv());
    let dst = t.0.join("new-result");
    let go = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("physics")
        .arg(&p)
        .arg(&dst)
        .output()
        .unwrap();
    assert_eq!(go.status.code(), Some(3));
    let read = |name| fs::read_to_string(dst.join(name)).unwrap();
    let result = read("result.json");
    let receipt = read("receipt.json");
    let audit = read("audit.csv");
    let wave = read("waveforms.csv");
    let j = Json::parse(&receipt);
    let pin = text(&j, "identity");
    let check = |expected: &str| {
        Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(["workbench", "physical-project-result-check"])
            .arg(&dst)
            .arg(expected)
            .output()
            .unwrap()
    };
    let ok = check(&pin);
    assert_eq!(ok.status.code(), Some(3));
    let out = Json::parse(std::str::from_utf8(&ok.stdout).unwrap());
    assert!(!out.boolean("executed") && !out.boolean("author_authenticated"));
    assert!(!out.boolean("semantic_validated"));
    assert_eq!(text(&out, "numerical_status"), "unchecked");
    assert_eq!(check(&"0".repeat(64)).status.code(), Some(2));
    for (name, bytes) in [
        ("result.json", result),
        ("receipt.json", receipt),
        ("audit.csv", audit),
        ("waveforms.csv", wave),
    ] {
        let altered = format!("{bytes}\n");
        fs::write(dst.join(name), altered).unwrap();
        assert_eq!(check(&pin).status.code(), Some(2), "tamper {name}");
        fs::write(dst.join(name), bytes).unwrap();
    }
    assert_eq!(check(&pin).status.code(), Some(3));
    let retry = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("physics")
        .arg(&p)
        .arg(&dst)
        .output()
        .unwrap();
    assert_eq!(retry.status.code(), Some(2));
    let changed = format!("\u{feff}# same model new source bytes\n{text3}");
    let c = Physics::parse(&changed).unwrap();
    let d = Physics::parse(&text3).unwrap();
    assert_ne!(c.canonical_source_identity(), d.canonical_source_identity());
    let x = c.simulate().unwrap();
    assert_eq!(x.waves.csv(), b.waves.csv());
    assert_ne!(x.publication().unwrap().1, b.publication().unwrap().1);
}

#[test]
fn new_mixed_wrapper_cannot_be_loaded_as_old_feedback_and_migration_is_input_only() {
    let old = MixedWorkspace::pack(DB, BIAS, MAP).unwrap().encode();
    let src = v3(BIAS);
    let prefix = format!(
        "ruat-mixed-bindings 4\nprofile native-oriented-scalars\nsolver native-unified-default\narithmetic {CANONICAL_ARITHMETIC}\n"
    );
    let suffix=MAP.strip_prefix("ruat-mixed-bindings 2\nprofile native-oriented-scalars\nsolver native-unified-default\n").unwrap();
    let new_map = format!("{prefix}{suffix}");
    assert!(MixedWorkspace::pack(DB, &src, &new_map).is_err());
    assert!(MixedWorkspace::pack_canonical(DB, &src, MAP).is_err());
    let author = MixedWorkspace::pack_canonical(DB, &src, &new_map).unwrap();
    let encoded = author.encode();
    assert!(MixedWorkspace::open(&encoded).is_err());
    assert!(MixedWorkspace::open_canonical(&old).is_err());
    let g = include_str!("../validation/fixtures/g3_sampled_feedback/controller.graph");
    let binds = include_str!("../validation/fixtures/g3_sampled_feedback/feedback.lock");
    assert!(ClosedProject::pack(&encoded, g, binds).is_err());
    let reopened = MixedWorkspace::open_canonical(&encoded).unwrap();
    assert_eq!(reopened.database_bytes(), DB);
    assert_eq!(reopened.encode(), encoded);
    let moved = MixedWorkspace::migrate_canonical(&old).unwrap();
    assert_ne!(moved, encoded);
    let new = MixedWorkspace::open_canonical(&moved).unwrap();
    assert_eq!(new.database_bytes(), DB);
    let view = Json::parse(&new.inspect().unwrap());
    assert_eq!(
        text(&view, "lineage"),
        "predecessor legacy-v2 bb7b327b03e36ffb889fa0602d88f8d543b89345154ffd51259b137a6b4c210b\nlegacy-result-not-replayed\n"
    );
    assert!(!view.boolean("lineage_authenticated") && !view.boolean("executed"));
    assert_eq!(text(&view, "numerical_status"), "unchecked");
    let run = new.run_native().unwrap();
    let j = Json::parse(run.json());
    assert_eq!(
        text(&j, "locked_project_identity"),
        text(&view, "project_identity")
    );
    assert!(run.publication().unwrap().1.is_some());
    assert!(MixedWorkspace::migrate_canonical(&moved).is_err());
    let changed_db = DB.replace(".85\tV", ".86\tV");
    assert_ne!(changed_db, DB);
    assert!(MixedWorkspace::pack_canonical(&changed_db, &src, &new_map).is_err());
}

#[test]
fn original_m1_and_meter_profiles_migrate_only_within_original_bounds() {
    let m1 = (
        include_str!("../validation/fixtures/native_m1_workspace/locked.tsv"),
        include_str!("../validation/fixtures/g2_mixed_m1/case.physics"),
        include_str!("../validation/fixtures/native_m1_workspace/parameters.lock"),
        "native-oriented-scalars",
    );
    let meter = (
        include_str!("../validation/fixtures/g3_meter_control/meter.tsv"),
        include_str!("../validation/fixtures/g3_meter_control/meter.physics"),
        include_str!("../validation/fixtures/g3_meter_control/meter.lock"),
        "native-oriented-with-meters",
    );
    for (db, deck, map, profile) in [m1, meter] {
        let old = MixedWorkspace::pack(db, deck, map).unwrap();
        let packed = old.encode();
        let converted = MixedWorkspace::migrate_canonical(&packed).unwrap();
        let new = MixedWorkspace::open_canonical(&converted).unwrap();
        assert_eq!(new.database_bytes(), db);
        assert_eq!(
            text(&Json::parse(&new.inspect().unwrap()), "profile"),
            profile
        );
        let legacy_run = old.run_native().unwrap();
        let canonical_run = new.run_native().unwrap();
        assert_eq!(legacy_run.audit_csv(), canonical_run.audit_csv());
        assert_eq!(legacy_run.waves.csv(), canonical_run.waves.csv());
        assert_eq!(old.encode(), packed);
    }
    // A formerly legal deck at exact old capacity cannot gain a declaration
    // implicitly and the old locked project remains unchanged.
    let mut large = BIAS.to_owned();
    while large.len() < ruat::physics::PHYSICS_LIMIT {
        let remaining = ruat::physics::PHYSICS_LIMIT - large.len();
        if remaining == 1 {
            large.push('#');
        } else {
            let count = remaining.min(1024);
            large.push('#');
            large.push_str(&"x".repeat(count - 2));
            large.push('\n');
        }
    }
    let old = MixedWorkspace::pack(DB, &large, MAP).unwrap().encode();
    assert_eq!(MixedWorkspace::open(&old).unwrap().encode(), old);
    assert!(MixedWorkspace::migrate_canonical(&old).is_err());
}

#[test]
fn scratch_reservation_is_unique_for_parallel_identical_clock_ticks() {
    // A fixed timestamp deterministically models a coarse/identical clock tick.
    // Hold all reservations alive until after every producer finishes.
    let dirs = std::thread::scope(|scope| {
        let workers = (0..16)
            .map(|_| scope.spawn(|| Scratch::new_with_stamp(0)))
            .collect::<Vec<_>>();
        workers
            .into_iter()
            .map(|w| w.join().unwrap())
            .collect::<Vec<_>>()
    });
    let paths = dirs
        .iter()
        .map(|v| &v.0)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(paths.len(), 16);
    assert!(dirs.iter().all(|d| d.0.is_dir()));
}
