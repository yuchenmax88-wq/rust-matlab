//! Public native text route: real authored model, same native runner and explicit error.
#![cfg(feature = "runtime-scalable-value-experimental")]
use std::path::Path;
use std::process::{Command, Output};

fn run(path: &Path, format: Option<&str>, observe: &str) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ruat"));
    cmd.arg("native-physics").arg(path);
    if let Some(format) = format {
        cmd.args(["--format", format]);
    }
    cmd.args([
        "--observe",
        observe,
        "--resident-bytes",
        "134217728",
        "--work-credits",
        "1000000000",
        "--payload-bytes",
        "33554432",
        "--metadata-bytes",
        "1000000",
        "--owner-slots",
        "96",
        "--pin-slots",
        "128",
        "--reservation-slots",
        "48",
        "--input-bytes",
        "4096",
        "--response-bytes",
        "1048576",
    ])
    .output()
    .unwrap()
}

#[test]
fn public_native_physics_text_matches_actual_rc() {
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("projects");
    let text = project.join("native-rc-scheduled.nvmna.txt");
    let binary = project.join("native-rc-scheduled.nvmna");
    for observe in ["0", "1"] {
        let t = run(&text, Some("text"), observe);
        let b = run(&binary, None, observe);
        let explicit = run(&binary, Some("binary"), observe);
        for result in [&t, &b, &explicit] {
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert!(result.stderr.is_empty());
        }
        assert_eq!(b.stdout, explicit.stdout);
        let a = String::from_utf8(t.stdout).unwrap();
        let old = String::from_utf8(b.stdout).unwrap();
        let a: Vec<_> = a.lines().collect();
        let old: Vec<_> = old.lines().collect();
        assert_eq!(a.len(), 8);
        assert_eq!(old.len(), 8);
        assert!(a[0].contains("\"format\":\"NVMNATEXT1\""));
        // Typed literal-byte and output charges may differ by carrier; the actual accepted
        // states and physical/selection receipts must not.
        assert_eq!(&a[1..7], &old[1..7]);
        for (row, want) in a[1..7].iter().zip([0.0_f64, 1., 2., 2.5, 4., 5.5]) {
            let raw = row
                .split_once("\"value_bits\":\"")
                .unwrap()
                .1
                .split_once('"')
                .unwrap()
                .0;
            let actual = f64::from_bits(u64::from_str_radix(raw, 16).unwrap());
            let want = if observe == "0" { want } else { 1. };
            assert!(actual.is_finite());
            assert!((actual - want).abs() <= 64. * f64::EPSILON * want.abs().max(1.));
            assert!(row.contains("\"disposition\":\"moved-corrected\""));
        }
        assert!(a[7].contains("\"accepted_prefix\":6,\"emitted_prefix\":6"));
        assert!(a[7].contains("\"verified_external\":false,\"lte\":false"));
    }
}

#[test]
fn public_native_physics_text_unit_mismatch_before_output() {
    let original = include_str!("../projects/native-rc-scheduled.nvmna.txt");
    let bad = original.replacen("1000 mΩ", "1000 mV", 1);
    let offset = bad.find("mV").unwrap();
    let path = std::env::temp_dir().join(format!(
        "ruat-native-physics-text-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&path, bad).unwrap();
    let result = run(&path, Some("text"), "0");
    std::fs::remove_file(path).unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(error.contains("stage=Parameters cause=TextUnit"), "{error}");
    assert!(error.contains(&format!("offset={offset}")), "{error}");
    assert!(error.contains("accepted_prefix=0 emitted_prefix=0 response_bytes=0"));
}
