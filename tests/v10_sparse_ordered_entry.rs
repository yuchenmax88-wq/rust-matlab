//! A distinct selector: recover original coordinates; never substitute a successful dense result.
#[path = "support/strict_json.rs"]
mod strict_json;
use ruat::physics::Physics;
use std::fs;
use std::process::Command;
use strict_json::Json;
const RING: &str = include_str!("../validation/fixtures/g2_ordered_ring32/case.physics");
#[test]
fn ordinary_ring_exercises_the_selected_strategy_and_receipt() {
    let m = Physics::parse(RING).unwrap();
    let r = m.simulate_sparse_ordered_experimental().unwrap();
    let j = Json::parse(r.json());
    assert_eq!(j.get("status").unwrap().string(), Some("unchecked"));
    let b = j.get("linear_backend").unwrap();
    assert_eq!(
        b.get("name").unwrap().string(),
        Some("sparse-ordered-experimental")
    );
    assert!(!b.boolean("fallback"));
    let o = b.get("ordering").unwrap();
    for (field, val) in [
        ("ineligible", 1.),
        ("considered", 2.),
        ("applied", 2.),
        ("no_gain", 0.),
        ("asymmetric", 0.),
        ("work", 2302.),
        ("max_applied_input_semibandwidth", 63.),
        ("max_applied_used_semibandwidth", 2.),
    ] {
        assert_eq!(o.number_at(field), Some(val), "{field}");
    }
    assert!(b.number_at("linear_work").unwrap() >= 2302.);
    assert!(
        b.number_at("max_normalized_original_row_backward_error")
            .unwrap()
            <= 1e-12
    );
    let dense = Json::parse(m.simulate().unwrap().json());
    for k in ["N00", "N01", "N06", "N11", "N26"] {
        let expected = dense.get("final_voltages_v").unwrap().number_at(k).unwrap();
        let actual = j.get("final_voltages_v").unwrap().number_at(k).unwrap();
        assert!(
            (actual - expected).abs() <= 2e-12,
            "{k}: {actual} vs {expected}"
        );
    }
    let old = Json::parse(m.simulate_sparse_experimental().unwrap().json());
    assert!(old.get("linear_backend").unwrap().get("ordering").is_none());
    assert!(dense.get("linear_backend").is_none());
}
#[test]
fn selector_no_implicit_fallback_or_error_directory() {
    let folder = std::env::temp_dir().join(format!(
        "ruat-order-entry-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&folder).unwrap();
    let tiny = "ruat-physics 2\ntime 0.1 s 0.2 s\nground G\nnode N\ncurrent I G N 1e-90 A\nresistor R N G 1 ohm\n";
    for (idx, text, msg) in [
        (0, tiny, "P_SOLVE_SPARSE_ORDERED Range"),
        (1, include_str!("../docs/demo/rlc.physics"), "P_BACKEND"),
        (
            2,
            "ruat-physics 2\ntime 0.1 s 0.2 s\nground G\nnode N\nvoltage V1 N G 1 V\nvoltage V2 G N -2 V\n",
            "inconsistent affine rows",
        ),
    ] {
        let input = folder.join(format!("{idx}.physics"));
        let out = folder.join(format!("out{idx}"));
        fs::write(&input, text).unwrap();
        let r = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(["physics", "--backend", "sparse-ordered-experimental"])
            .arg(&input)
            .arg(&out)
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(2));
        assert!(r.stderr.is_empty() && !out.exists());
        let j = Json::parse(std::str::from_utf8(&r.stdout).unwrap());
        assert!(
            j.get("message").unwrap().string().unwrap().contains(msg),
            "{j:?}"
        );
    }
    fs::remove_dir_all(folder).unwrap();
}
