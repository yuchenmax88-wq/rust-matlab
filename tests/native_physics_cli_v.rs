//! User-visible native scheduled solve with no authored solution hints.
#![cfg(feature = "runtime-scalable-value-experimental")]
use std::path::Path;
use std::process::{Command, Output};

fn command(path: &Path, observe: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ruat"));
    cmd.arg("native-physics").arg(path).args([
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
    ]);
    cmd
}

#[test]
fn public_native_physics_rc_current_predictor() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/native-rc-scheduled.nvmna");
    let voltages = [0.0_f64, 1.0, 2.0, 2.5, 4.0, 5.5];
    for (observe, unit) in [("0", "V"), ("1", "A")] {
        let result = command(&file, observe).output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(result.stderr.is_empty());
        let actual = String::from_utf8(result.stdout).unwrap();
        let lines: Vec<_> = actual.lines().collect();
        assert_eq!(lines.len(), 8);
        assert!(lines[0].contains("\"scope\":\"native-scheduled-discrete-v1\""));
        assert!(lines[0].contains(&format!("\"unit\":\"{unit}\"")));
        for (i, v) in voltages.iter().copied().enumerate() {
            let row = lines[i + 1];
            assert!(row.contains("\"kind\":\"accepted\""));
            assert!(row.contains(&format!("\"ordinal\":{i},")));
            let want = if observe == "0" { v } else { 1.0 };
            // The independent analytical oracle uses 64 epsilon; binary64
            // iteration can differ by a few ULP from the exact current.
            let raw = row
                .split_once("\"value_bits\":\"")
                .unwrap()
                .1
                .split_once('"')
                .unwrap()
                .0;
            assert_eq!(raw.len(), 16);
            let value = f64::from_bits(u64::from_str_radix(raw, 16).unwrap());
            assert!(value.is_finite());
            assert!((value - want).abs() <= 64. * f64::EPSILON * want.abs().max(1.));
            assert!(row.contains("\"disposition\":\"moved-corrected\""));
        }
        assert!(lines[7].contains("\"kind\":\"end\""));
        assert!(lines[7].contains("\"accepted_prefix\":6,\"emitted_prefix\":6"));
        assert!(lines[7].contains("\"verified_external\":false,\"lte\":false"));
    }
}

fn assert_nonregular(result: Output) {
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    let diagnostic = String::from_utf8(result.stderr).unwrap();
    assert!(
        diagnostic.contains("stage=Open cause=FileFormat"),
        "{diagnostic}"
    );
    assert!(diagnostic.contains("accepted_prefix=0 emitted_prefix=0 response_bytes=0"));
}

#[test]
fn public_native_physics_rejects_nonregular_input() {
    let dir = std::env::temp_dir().join(format!(
        "ruat-native-physics-kind-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    assert_nonregular(command(&dir, "0").output().unwrap());
    #[cfg(unix)]
    {
        // Stable FIFO: the corrected program must reject before a blocking
        // open. The process is supervised and killed if that regresses.
        let pipe = dir.join("pipe");
        assert!(
            Command::new("mkfifo")
                .arg(&pipe)
                .status()
                .unwrap()
                .success()
        );
        let mut child = command(&pipe, "0")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let start = std::time::Instant::now();
        while child.try_wait().unwrap().is_none() {
            if start.elapsed() > std::time::Duration::from_secs(5) {
                child.kill().unwrap();
                let _ = child.wait();
                std::fs::remove_file(&pipe).unwrap();
                std::fs::remove_dir(&dir).unwrap();
                panic!("native physics blocked opening stable FIFO");
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_nonregular(child.wait_with_output().unwrap());
        std::fs::remove_file(pipe).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}
