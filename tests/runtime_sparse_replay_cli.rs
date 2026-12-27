#![cfg(feature = "runtime-foundation-experimental")]
use std::{fs, path::Path, process::Command};
#[test]
fn native_sparse_cli_pair_and_second_failure() {
    let root = std::env::temp_dir().join(format!("ruat-a02-cli-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let source = root.join("s.rscript");
    fs::write(&source, "S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n").unwrap();
    let write = |path: &Path, x: u64| {
        let mut b = Vec::from(b"NVCOO1\0\0".as_slice());
        for w in [1, 1, 1, 1, 1, 1, 1.0_f64.to_bits(), x] {
            b.extend_from_slice(&w.to_le_bytes());
        }
        fs::write(path, b).unwrap();
    };
    let a = root.join("a");
    let b = root.join("b");
    write(&a, 1.0_f64.to_bits());
    write(&b, 2.0_f64.to_bits());
    let run = |cap: &str| {
        Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(["runtime-experimental", "--profile", "ordinary-f64-v1"])
            .arg(&source)
            .args(["--result", "Y", "--plan", "sparse-replay-v1", "--input"])
            .arg(&a)
            .arg("--input")
            .arg(&b)
            .args(["--emit-case", "2", "--sparse-bytes", cap])
            .output()
            .unwrap()
    };
    // B=24+8+16+16+4+16=84
    let o = run("84");
    assert!(o.status.success(), "{o:?}");
    assert!(o.stderr.is_empty());
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.contains("\"compile_count\":1,\"execute_count\":2"));
    assert!(s.contains("\"bits\":[\"4000000000000000\"]"));
    let o = run("83");
    assert_eq!(o.status.code(), Some(2));
    assert!(
        String::from_utf8(o.stdout)
            .unwrap()
            .contains("R_A02_BACKING_LIMIT")
    );
    write(&b, f64::INFINITY.to_bits());
    let o = run("84");
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stderr.is_empty());
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.contains("\"kernels_started\":2,\"case_kernels_started\":0"));
    assert!(!s.contains("\"result\":"));
    fs::remove_dir_all(root).unwrap();
}
