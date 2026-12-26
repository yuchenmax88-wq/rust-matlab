#[path = "support/strict_json.rs"]
mod strict_json;
use std::{fs, process::Command};
use strict_json::Json;
#[test]
fn explicit_small_adjudication_refutes_the_same_bjt_correction_without_publishing() {
    // V2 deliberately uses platform-native arithmetic. These exact measured
    // cohorts are not interchangeable; an unvalidated target must fail here.
    let known_gnu_x64 = cfg!(all(target_arch = "x86_64", target_env = "gnu"));
    let small_expected = if known_gnu_x64 && cfg!(target_os = "linux") {
        "P_CERTIFICATE REFUTED SmallExact+determinants at correction 2 (work 5457 slots 259)"
    } else if known_gnu_x64 && cfg!(target_os = "windows") {
        "P_CERTIFICATE REFUTED SmallExact+determinants at correction 2 (work 5449 slots 259)"
    } else {
        panic!("native-v2 BJT certificate work: target cohort not validated");
    };
    let t = std::env::temp_dir().join(format!(
        "ruat-small-exact-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&t).unwrap();
    for (route, msg) in [
        (
            "sparse-certified-experimental",
            "P_CERTIFICATE UNPROVEN SparseLU+enclosure at correction 2 (work 3504 slots 255)",
        ),
        ("sparse-certified-small-exact-trial", small_expected),
    ] {
        let dst = t.join("absent");
        let r = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args([
                "physics",
                "--backend",
                route,
                "validation/fixtures/g2_bjt_deep/case.physics",
            ])
            .arg(&dst)
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(2));
        assert!(r.stderr.is_empty() && !dst.exists());
        let j = Json::parse(std::str::from_utf8(&r.stdout).unwrap());
        assert_eq!(j.number_at("schema"), Some(1.));
        assert_eq!(j.get("status").unwrap().string().unwrap(), "error");
        assert_eq!(
            j.get("message").unwrap().string().unwrap(),
            msg,
            "native-v2 exact certificate diagnostic for {route}"
        );
    }
    fs::remove_dir(t).unwrap();
}
#[test]
fn larger_certified_network_uses_no_small_determinants() {
    for (f, n) in [("g2_certified_holdout", 18.), ("g2_ordered_ring32", 192.)] {
        let p = format!("validation/fixtures/{f}/case.physics");
        let r = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args([
                "physics",
                "--backend",
                "sparse-certified-small-exact-trial",
                &p,
            ])
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(3));
        let j = Json::parse(std::str::from_utf8(&r.stdout).unwrap());
        let backend = j.get("linear_backend").unwrap();
        assert_eq!(
            backend
                .get("certificate")
                .unwrap()
                .number_at("proved_components"),
            Some(n)
        );
        let s = backend.get("small_exact").unwrap();
        assert_eq!(s.number_at("additional_work"), Some(0.));
        assert_eq!(s.number_at("adjudicated"), Some(0.));
    }
}
#[test]
fn actual_two_node_cancellation_is_proved_without_repair() {
    let run = |mode| {
        Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args([
                "physics",
                "--backend",
                mode,
                "validation/fixtures/g2_small_exact_paired/case.physics",
            ])
            .output()
            .unwrap()
    };
    let b6 = run("sparse-certified-experimental");
    assert_eq!(b6.status.code(), Some(2));
    assert!(
        std::str::from_utf8(&b6.stdout)
            .unwrap()
            .contains("UNPROVEN SparseLU+enclosure")
    );
    let z = run("sparse-certified-small-exact-trial");
    assert_eq!(z.status.code(), Some(3));
    let j = Json::parse(std::str::from_utf8(&z.stdout).unwrap());
    let b = j.get("linear_backend").unwrap();
    let s = b.get("small_exact").unwrap();
    assert_eq!(s.number_at("adjudicated"), Some(3.));
    assert_eq!(s.number_at("additional_work"), Some(960.));
    assert_eq!(
        b.get("certificate")
            .unwrap()
            .number_at("refined_corrections"),
        Some(0.)
    );
    // Original KCL gives (Y-X)=1 and 3*2^-20 Y=2^-20.
    let f = j.get("final_voltages_v").unwrap();
    assert!((f.number_at("X").unwrap() + 2. / 3.).abs() < 1e-10);
    assert!((f.number_at("Y").unwrap() - 1. / 3.).abs() < 1e-10);
    let natural = run("sparse-experimental");
    assert_eq!(natural.status.code(), Some(3));
    assert_eq!(
        Json::parse(std::str::from_utf8(&natural.stdout).unwrap()).get("final_voltages_v"),
        j.get("final_voltages_v")
    );
}
