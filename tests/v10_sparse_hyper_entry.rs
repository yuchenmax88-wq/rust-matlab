#[path = "support/strict_json.rs"]
mod strict_json;
use std::process::Command;
use strict_json::Json;
fn invoke(mode: &str, file: &str) -> (i32, Json) {
    let x = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .args(["physics", "--backend", mode, file])
        .output()
        .unwrap();
    assert!(x.stderr.is_empty());
    (
        x.status.code().unwrap(),
        Json::parse(std::str::from_utf8(&x.stdout).unwrap()),
    )
}
const H: &str = "sparse-hyper-experimental";
const A4: &str = "sparse-free-experimental";
#[test]
fn decimal_transconductance_wide_and_overlapping_circuits_have_independent_reference() {
    for (file, joint, old, w, vals) in [
        (
            "one",
            374.,
            1093.,
            82442.,
            [
                0.24818823475115467,
                0.055496261882818754,
                -0.0005472881851843754,
                0.033634619185111285,
                0.00013474006959827585,
                0.21686768602481063,
            ],
        ),
        (
            "overlap",
            413.,
            755.,
            87013.,
            [
                0.24818050825257484,
                0.05544461965833286,
                -0.0004964781446941899,
                0.03363475155596932,
                0.00013473964742120143,
                0.2168647225980794,
            ],
        ),
    ] {
        let f = format!("validation/fixtures/g2_hyper_wide/{file}.physics");
        let (c, a) = invoke(H, &f);
        assert_eq!(c, 3);
        let (c, b) = invoke(A4, &f);
        assert_eq!(c, 3);
        assert_eq!(a.get("status").unwrap().string(), Some("unchecked"));
        let hb = a.get("linear_backend").unwrap();
        assert_eq!(hb.get("name").unwrap().string(), Some(H));
        assert!(!hb.boolean("fallback"));
        let h = hb.get("hyper_order").unwrap();
        for (k, v) in [
            ("wide_corrections", 3.),
            ("tree_corrections", 0.),
            ("ineligible", 1.),
            ("max_hyperedge_bank_u64_words", 64.),
            ("peak_hyperedge_payload_bytes", 656.),
            ("peak_probe_payload_bytes", 128.),
            ("peak_symbolic_budget_units", 82.),
            ("joint_required_slots", joint),
            ("max_correction_work", w),
        ] {
            assert_eq!(h.number_at(k), Some(v), "{k}")
        }
        let bb = b.get("linear_backend").unwrap();
        assert!(bb.get("hyper_order").is_none());
        assert_eq!(
            bb.get("free_order")
                .unwrap()
                .number_at("joint_required_slots"),
            Some(old)
        );
        assert!(hb.number_at("linear_work").unwrap() > bb.number_at("linear_work").unwrap());
        assert_eq!(a.get("final_voltages_v"), b.get("final_voltages_v"));
        let volts = a.get("final_voltages_v").unwrap();
        for (key, x) in ["N00", "N03", "N08", "N15", "N23", "N31"]
            .into_iter()
            .zip(vals)
        {
            assert!((volts.number_at(key).unwrap() - x).abs() < 2e-12)
        }
    }
}
#[test]
fn narrow_corrections_keep_original_tree_without_relabeling_its_units() {
    let f = "validation/fixtures/g2_free_directed_ring32/case.physics";
    let (x, a) = invoke(H, f);
    let (y, b) = invoke(A4, f);
    assert_eq!((x, y), (3, 3));
    let ha = a.get("linear_backend").unwrap();
    let hb = b.get("linear_backend").unwrap();
    let h = ha.get("hyper_order").unwrap();
    for (k, v) in [
        ("wide_corrections", 0.),
        ("tree_corrections", 3.),
        ("peak_hyperedge_payload_bytes", 0.),
        ("peak_tree_memberships", 331.),
        ("joint_required_slots", 331.),
    ] {
        assert_eq!(h.number_at(k), Some(v), "{k}")
    }
    for k in [
        "linear_work",
        "charged_work",
        "row_swaps",
        "factor_slots_peak",
    ] {
        assert_eq!(ha.get(k), hb.get(k))
    }
}
#[test]
fn unsupported_physics_format_is_not_retried_or_published() {
    let out = std::env::temp_dir().join(format!("ruat-hyper-refuse-{}", std::process::id()));
    assert!(!out.exists());
    let r = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .args(["physics", "--backend", H, "docs/demo/rlc.physics"])
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(2));
    assert!(!out.exists());
    assert!(r.stderr.is_empty());
    assert!(
        Json::parse(std::str::from_utf8(&r.stdout).unwrap())
            .get("message")
            .unwrap()
            .string()
            .unwrap()
            .contains("P_BACKEND sparse-hyper-experimental")
    );
}
