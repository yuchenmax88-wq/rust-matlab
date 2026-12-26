#[path = "support/strict_json.rs"]
mod strict_json;
use std::{fs, path::Path, process::Command};
use strict_json::Json;

#[test]
fn full_physical_unknowns_proved_without_changing_primary() {
    for (fixture, components, certificate_work, slots) in [
        ("g2_certified_holdout", 18., 19_398., 385.),
        ("g2_ordered_ring32", 192., 147_487., 4_209.),
    ] {
        let p = format!("validation/fixtures/{fixture}/case.physics");
        let run = |mode| {
            Command::new(env!("CARGO_BIN_EXE_ruat"))
                .args(["physics", "--backend", mode, &p])
                .output()
                .unwrap()
        };
        let r = run("sparse-certified-experimental");
        let legacy = run("sparse-experimental");
        assert_eq!(r.status.code(), Some(3));
        assert_eq!(legacy.status.code(), Some(3));
        let j = Json::parse(std::str::from_utf8(&r.stdout).unwrap());
        let old = Json::parse(std::str::from_utf8(&legacy.stdout).unwrap());
        assert_eq!(j.get("status").unwrap().string(), Some("unchecked"));
        assert_eq!(j.get("final_voltages_v"), old.get("final_voltages_v"));
        let b = j.get("linear_backend").unwrap();
        let cert = b.get("certificate").unwrap();
        assert!(!b.boolean("fallback"));
        for (k, v) in [
            ("proved_corrections", 3.),
            ("proved_components", components),
            ("refined_corrections", 0.),
            ("certificate_work", certificate_work),
            ("joint_slots_peak", slots),
        ] {
            assert_eq!(cert.number_at(k), Some(v), "{fixture} {k}");
        }
        let old = old.get("linear_backend").unwrap();
        let retention = b.number_at("linear_work").unwrap() - old.number_at("linear_work").unwrap();
        assert_eq!(retention, if components == 18. { 24. } else { 195. });
        assert_eq!(
            b.number_at("charged_work").unwrap() - old.number_at("charged_work").unwrap(),
            retention + certificate_work
        );
    }
}
#[test]
fn refutes_or_refuses_before_creating_any_output() {
    let t = std::env::temp_dir().join(format!(
        "ruat-cert-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&t).unwrap();
    for (p, why) in [
        (
            "validation/fixtures/g2_bjt_deep/case.physics",
            "P_CERTIFICATE UNPROVEN SparseLU+enclosure at correction 2",
        ),
        ("docs/demo/rlc.physics", "P_BACKEND"),
    ] {
        let out = t.join("unpublished");
        let z = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(["physics", "--backend", "sparse-certified-experimental"])
            .arg(Path::new(p))
            .arg(&out)
            .output()
            .unwrap();
        assert_eq!(z.status.code(), Some(2));
        assert!(z.stderr.is_empty() && !out.exists());
        assert!(std::str::from_utf8(&z.stdout).unwrap().contains(why));
    }
    fs::remove_dir(t).unwrap();
}
