#[path = "support/strict_json.rs"]
mod strict_json;
use ruat::physics::Physics;
use std::{fs, path::Path, process::Command};
use strict_json::Json;
const FILE: &str = "validation/fixtures/g2_free_directed_ring32/case.physics";
#[test]
fn directed_dynamic_circuit_uses_and_accounts_for_symbolic_graph() {
    let r = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .args(["physics", "--backend", "sparse-free-experimental", FILE])
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(3));
    assert!(r.stderr.is_empty());
    let j = Json::parse(std::str::from_utf8(&r.stdout).unwrap());
    let m = Physics::parse(&fs::read_to_string(FILE).unwrap()).unwrap();
    assert_eq!(
        Json::parse(m.simulate_sparse_free_experimental().unwrap().json()),
        j
    );
    assert_eq!(j.get("status").unwrap().string(), Some("unchecked"));
    let b = j.get("linear_backend").unwrap();
    assert_eq!(
        b.get("name").unwrap().string(),
        Some("sparse-free-experimental")
    );
    assert!(!b.boolean("fallback"));
    let q = b.get("free_order").unwrap();
    for (k, v) in [
        ("applied", 3.),
        ("ineligible", 1.),
        ("symbolic_work", 9216.),
        ("peak_symbolic_memberships", 331.),
        ("joint_required_slots", 331.),
        ("max_pinned", 32.),
        ("max_free", 64.),
    ] {
        assert_eq!(q.number_at(k), Some(v), "{k}");
    }
    assert_eq!(b.number_at("factor_slots_peak"), Some(330.));
    assert!(q.number_at("symbolic_work") <= b.number_at("linear_work"));
    assert!(b.get("verified_original_rows_work").is_none());
    let volt = j.get("final_voltages_v").unwrap();
    // Independent two-order SuperLU on original, directed physical equations (see fixture reference).
    for (k, v) in [
        ("N00", 0.21344227129118065),
        ("N03", 0.0417497066212394),
        ("N07", 0.0033172893141270605),
        ("N11", -0.006736111437748048),
        ("N21", 0.09477525304303332),
        ("N29", 0.03906062796688954),
    ] {
        assert!((volt.number_at(k).unwrap() - v).abs() < 2e-12, "{k}");
    }
}
#[test]
fn refusals_do_not_retry_or_publish() {
    let t = std::env::temp_dir().join(format!(
        "ruat-free-entry-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&t).unwrap();
    let tiny = t.join("tiny.physics");
    fs::write(&tiny,"ruat-physics 2\ntime 0.1 s 0.2 s\nground G\nnode N\ncurrent I G N 1e-90 A\nresistor R N G 1 ohm\n").unwrap();
    for (p, msg) in [
        (tiny.as_path(), "P_SOLVE_SPARSE_FREE Range"),
        (Path::new("docs/demo/rlc.physics"), "P_BACKEND"),
    ] {
        let dest = t.join("no-output");
        let r = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(["physics", "--backend", "sparse-free-experimental"])
            .arg(p)
            .arg(&dest)
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(2));
        assert!(!dest.exists() && r.stderr.is_empty());
        let j = Json::parse(std::str::from_utf8(&r.stdout).unwrap());
        assert!(
            j.get("message").unwrap().string().unwrap().contains(msg),
            "{j:?}"
        );
    }
    fs::remove_dir_all(t).unwrap();
}
