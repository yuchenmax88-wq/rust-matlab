#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{resource_context_v1::ResourceLimitsV1, runtime_experimental::calc_native_json};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
};
static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "ruat-native-calc-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn write_input(p: &std::path::Path, shape: [u64; 2], data: impl Iterator<Item = f64>) {
    let mut f = fs::File::create(p).unwrap();
    f.write_all(b"NVDENSE1").unwrap();
    for d in shape {
        f.write_all(&d.to_le_bytes()).unwrap();
    }
    for x in data {
        f.write_all(&x.to_bits().to_le_bytes()).unwrap();
    }
}
#[test]
fn actual_primary_cli_large_nonconstant() {
    let s = Scratch::new();
    let n = 100_002u64;
    let x = |i: u64| {
        if i.is_multiple_of(997) {
            -0.0
        } else {
            (i % 4093) as f64 - 2046.0
        }
    };
    write_input(&s.path("x.nvdense"), [50_001, 2], (0..n).map(x));
    fs::write(s.path("code.rscript"), "Alias=A;Y=scale_f64(Alias,-2);").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .current_dir(&s.0)
        .args([
            "calc",
            "code.rscript",
            "--native-input",
            "x.nvdense",
            "--resident-bytes",
            &(16 * n).to_string(),
            "--work-credits",
            &(8 * n).to_string(),
            "--payload-bytes",
            &(8 * n).to_string(),
            "--result",
            "Y",
        ])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
    assert!(o.stderr.is_empty());
    let text = std::str::from_utf8(&o.stdout).unwrap();
    assert!(text.contains("\"plan\":\"native-dense-v1\""));
    assert!(text.contains("\"accepted_allocations\":2"));
    assert!(text.contains(&format!("\"resident_peak_bytes\":{}", 16 * n)));
    assert!(text.contains(&format!("\"work_spent\":{}", 8 * n)));
    assert!(text.contains(&format!("\"payload_spent\":{}", 8 * n)));
    let data = text
        .split_once("\"bits\":[")
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0;
    let mut words = data.split(',');
    for i in 0..n {
        assert_eq!(
            words.next().unwrap(),
            format!("\"{:016x}\"", (x(i) * -2.0).to_bits())
        );
    }
    assert!(words.next().is_none());
}
#[test]
fn native_calc_preflight_nonfinite_cancel_no_partial() {
    let s = Scratch::new();
    let p = s.path("x.nvdense");
    write_input(&p, [1, 2], [2.0, f64::INFINITY].into_iter());
    let limit = ResourceLimitsV1 {
        resident_bytes: 32,
        work_credits: 16,
        payload_bytes: 16,
        disk_bytes: 0,
        workers: 1,
    };
    let cancel = AtomicBool::new(false);
    let source = "Y=scale_f64(A,-2);";
    let e = calc_native_json(
        source,
        Some("Y"),
        &p,
        ResourceLimitsV1 {
            resident_bytes: 31,
            ..limit
        },
        &cancel,
    )
    .unwrap_err();
    assert_eq!(
        (e.code, e.stage, e.kernels_started),
        ("R_NATIVE_RESIDENT_LIMIT", "admission", 0)
    );
    let e = calc_native_json(source, Some("Y"), &p, limit, &cancel).unwrap_err();
    assert_eq!(
        (e.code, e.input_offset, e.element_index, e.raw_bits),
        (
            "R_NATIVE_NONFINITE",
            Some(32),
            Some(1),
            Some(f64::INFINITY.to_bits())
        )
    );
    cancel.store(true, Ordering::Release);
    let e = calc_native_json(source, Some("Y"), &p, limit, &cancel).unwrap_err();
    assert_eq!(e.code, "R_CANCELLED");
}
