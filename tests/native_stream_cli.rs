#![cfg(feature = "runtime-scalable-value-experimental")]
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
};
const N: u64 = 1_000_000;
const BYTES: u64 = 24 + 8 * N;
struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn x(i: u64) -> f64 {
    if i.is_multiple_of(997) {
        -0.0
    } else {
        ((i % 65537) as i64 - 32768) as f64 * 0.125
    }
}
fn header() -> [u8; 24] {
    let mut h = [0; 24];
    h[..8].copy_from_slice(b"NVDENSE1");
    h[8..16].copy_from_slice(&(N / 2).to_le_bytes());
    h[16..].copy_from_slice(&2u64.to_le_bytes());
    h
}
fn input(path: &Path) {
    let mut f = File::create(path).unwrap();
    f.write_all(&header()).unwrap();
    let mut pack = [0u8; 8192];
    let mut i = 0u64;
    while i < N {
        let count = (N - i).min(1024) as usize;
        for (j, w) in pack.as_chunks_mut::<8>().0[..count].iter_mut().enumerate() {
            *w = x(i + j as u64).to_le_bytes();
        }
        f.write_all(&pack[..count * 8]).unwrap();
        i += count as u64;
    }
}
fn verify(path: &Path, alpha: f64) {
    let mut f = File::open(path).unwrap();
    let mut h = [0; 24];
    f.read_exact(&mut h).unwrap();
    assert_eq!(h, header());
    let mut pack = [0u8; 8192];
    let mut i = 0u64;
    while i < N {
        let count = (N - i).min(1024) as usize;
        f.read_exact(&mut pack[..count * 8]).unwrap();
        for (j, w) in pack.as_chunks::<8>().0[..count].iter().enumerate() {
            assert_eq!(
                u64::from_le_bytes(*w),
                (x(i + j as u64) * alpha).to_bits(),
                "index {}",
                i + j as u64
            );
        }
        i += count as u64;
    }
    assert_eq!(f.read(&mut [0]).unwrap(), 0);
}
fn run(dir: &Path, script: &str, input: &str, output: &str, sha: &str) {
    let result = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .current_dir(dir)
        .args([
            "calc",
            script,
            "--native-input",
            input,
            "--result",
            "Y",
            "--output",
            output,
            "--resident-bytes",
            &(16 * N).to_string(),
            "--work-credits",
            &(10 * N + 3).to_string(),
            "--payload-bytes",
            &(16 * N + 24).to_string(),
            "--disk-bytes",
            &BYTES.to_string(),
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(result.stderr.is_empty());
    let record = std::str::from_utf8(&result.stdout).unwrap();
    assert!(record.len() < 2048 && !record.contains("\"bits\""));
    for field in [
        format!("\"sha256\":\"{sha}\""),
        format!("\"output_bytes\":{BYTES}"),
        format!("\"disk_reserved_bytes\":{BYTES}"),
        format!("\"resident_peak_bytes\":{}", 16 * N),
        format!("\"work_spent\":{}", 10 * N + 3),
        format!("\"payload_spent\":{}", 16 * N + 24),
        "\"accepted_allocations\":2".to_string(),
        "\"temporary_cleanup_pending\":false".to_string(),
    ] {
        assert!(record.contains(&field), "{field}: {record}");
    }
}
#[test]
fn one_million_native_cli_stream_roundtrip_all_words() {
    let path = std::env::temp_dir().join(format!("ruat-native-stream-cli-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let dir = Scratch(path);
    input(&dir.0.join("input.nvdense"));
    fs::write(
        dir.0.join("scale.rscript"),
        "Alias=A;Y=scale_f64(Alias,-2);",
    )
    .unwrap();
    fs::write(
        dir.0.join("inverse.rscript"),
        "Alias=A;Y=scale_f64(Alias,-0.5);",
    )
    .unwrap();
    // Independent Python hashlib / struct-generated reference digests for the
    // whole canonical file, including the 24-byte header. All values are
    // also checked individually against the simple exact dyadic formula.
    run(
        &dir.0,
        "scale.rscript",
        "input.nvdense",
        "scaled.nvdense",
        "b839e009f41c4878b4ec5050b9c8f9ca21864fd7b8aaa0a5e9eb7e4bdbc33557",
    );
    verify(&dir.0.join("scaled.nvdense"), -2.);
    run(
        &dir.0,
        "inverse.rscript",
        "scaled.nvdense",
        "returned.nvdense",
        "2000da16b8f3da72210770e4534f0161fe3dd27987839af86af370ebb9e5c765",
    );
    verify(&dir.0.join("returned.nvdense"), 1.);
    assert!(fs::read_dir(&dir.0).unwrap().all(|e| {
        !e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".ruat-nvdense-")
    }));
}
