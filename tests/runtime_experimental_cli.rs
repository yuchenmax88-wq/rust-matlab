#[cfg(feature = "runtime-foundation-experimental")]
use std::path::Path;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

static SERIAL: AtomicU64 = AtomicU64::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "ruat-runtime-cli-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("scratch create: {e}"),
            }
        }
    }
    fn write(&self, name: &str, data: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, data).unwrap();
        path
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const COMMAND: &str = "runtime-experimental";
fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ruat"))
        .args(args)
        .output()
        .unwrap()
}

#[cfg(not(feature = "runtime-foundation-experimental"))]
#[test]
fn experimental_runtime_is_not_a_default_command() {
    let help = invoke(&["--help"]);
    assert!(help.status.success());
    assert!(!String::from_utf8(help.stdout).unwrap().contains(COMMAND));
    let denied = invoke(&[
        COMMAND,
        "--profile",
        "ordinary-f64-v1",
        "not-a-source.rvs",
        "--result",
        "Y",
    ]);
    assert_eq!(denied.status.code(), Some(2));
    assert!(denied.stderr.is_empty());
    let text = String::from_utf8(denied.stdout).unwrap();
    assert!(text.contains("\"status\":\"error\""));
    assert!(!text.contains("dense-runtime-experimental"));
}

#[cfg(feature = "runtime-scalable-value-experimental")]
#[test]
fn primary_calc_ordinary_typed_and_no_legacy_fallback() {
    let scratch = Scratch::new();
    let source = scratch.write(
        "typed.rscript",
        b"A=[1 2;3 4];Saved=A;B=scale_f64(A,2);Y=gemm_f64(B,[2;3]);",
    );
    let out = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("calc")
        .arg(&source)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains(r#""schema":3,"status":"computed","scope":"typed-calc-v1""#));
    assert!(text.contains(r#""Y":{"kind":"dense","dtype":"f64","shape":[2,1],"encoding":"ieee754-binary64-hex-word","bits":["4030000000000000","4042000000000000"]}"#),"{text}");
    assert!(text.contains(r#""Saved":{"kind":"dense","dtype":"f64","shape":[2,2],"encoding":"ieee754-binary64-hex-word","bits":["3ff0000000000000","4008000000000000","4000000000000000","4010000000000000"]}"#),"{text}");
    assert!(text.contains(r#""plan":"native-dense-v1""#));
    let old = scratch.write("legacy.m", b"A=[1 2;3 4];Y=A*A;");
    let denied = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("calc")
        .arg(&old)
        .output()
        .unwrap();
    assert_eq!(denied.status.code(), Some(2));
    let error = String::from_utf8(denied.stdout).unwrap();
    assert!(error.contains(r#""scope":"typed-calc-v1""#));
    assert!(error.contains(r#""kernels_started":0"#));
    assert!(!error.contains(r#""variables""#));
}

#[cfg(feature = "runtime-foundation-experimental")]
#[test]
fn primary_calc_native_sparse_single_carrier() {
    let scratch = Scratch::new();
    let script = scratch.write(
        "sparse.rscript",
        b"S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);",
    );
    let mut b = b"NVCOO1\0\0".to_vec();
    for w in [
        3u64,
        2,
        4,
        2,
        1,
        1,
        2.0f64.to_bits(),
        2,
        2,
        4.0f64.to_bits(),
        1,
        1,
        (-1.0f64).to_bits(),
        3,
        1,
        0,
        3.0f64.to_bits(),
        7.0f64.to_bits(),
    ] {
        b.extend(w.to_le_bytes());
    }
    let carrier = scratch.write("input.nvcoo", &b);
    let out = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("calc")
        .arg(&script)
        .arg("--input")
        .arg(&carrier)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains(r#""plan":"sparse-v1""#));
    assert!(text.contains(r#""S":{"kind":"csc","dtype":"f64","shape":[3,2],"encoding":"ieee754-binary64-hex-word","ptr":[0,1,2],"row":[0,1],"bits":["3ff0000000000000","4010000000000000"]}"#),"{text}");
    assert!(text.contains(r#""Y":{"kind":"dense","dtype":"f64","shape":[3,1],"encoding":"ieee754-binary64-hex-word","bits":["4008000000000000","403c000000000000","0000000000000000"]}"#),"{text}");
    assert!(text.contains(r#""kernels_started":2"#) && text.contains(r#""csr_adapter_builds":0"#));
    let chosen = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("calc")
        .arg(&script)
        .arg("--input")
        .arg(&carrier)
        .args(["--result", "T"])
        .output()
        .unwrap();
    assert!(chosen.status.success());
    let selected = String::from_utf8(chosen.stdout).unwrap();
    assert!(selected.contains(r#""triples":[[1,1,"4000000000000000"]"#));
    assert!(!selected.contains(r#""Y":{"kind""#));
}

#[cfg(not(feature = "runtime-foundation-experimental"))]
#[test]
fn disabled_typed_calc_does_not_fall_back() {
    let scratch = Scratch::new();
    let source = scratch.write("old.m", b"A=1;");
    let denied = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("calc")
        .arg(&source)
        .output()
        .unwrap();
    assert_eq!(denied.status.code(), Some(2));
    let expected = concat!(
        r#"{"schema":3,"status":"error","scope":"typed-calc-v1","code":"R_NATIVE_DISABLED","stage":"disabled","start":0,"end":0,"kernels_started":0,"case":0,"input_offset":null}"#,
        "\n"
    );
    assert_eq!(denied.stdout, expected.as_bytes());
    assert!(denied.stderr.is_empty());
    for args in [&["repl"][..], &["workbench", "session-script-run"][..]] {
        let out = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(out.stdout, expected.as_bytes());
        assert!(out.stderr.is_empty());
    }
}

#[cfg(feature = "runtime-foundation-experimental")]
mod feature {
    use super::*;
    fn run(path: &Path, result: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ruat"))
            .arg(COMMAND)
            .args(["--profile", "ordinary-f64-v1"])
            .arg(path)
            .args(["--result", result])
            .output()
            .unwrap()
    }
    fn record(out: Output, code: i32) -> String {
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        let s = String::from_utf8(out.stdout).unwrap();
        assert!(s.ends_with('\n'));
        assert_eq!(s.lines().count(), 1, "{s}");
        assert!(s.starts_with('{') && s.trim_end().ends_with('}'));
        s
    }
    fn error(out: Output, code: Option<&str>) -> String {
        let text = record(out, 2);
        assert!(text.contains("\"status\":\"error\""), "{text}");
        if let Some(code) = code {
            assert!(text.contains(code), "{text}");
        }
        assert!(!text.contains("\"status\":\"computed\""), "{text}");
        text
    }

    #[test]
    fn runtime_feature_help_and_dense_view_execution() {
        let help = invoke(&["--help"]);
        assert!(help.status.success());
        assert!(
            String::from_utf8(help.stdout).unwrap().contains(
                "ruat runtime-experimental --profile ordinary-f64-v1 SCRIPT --result NAME"
            )
        );
        let scratch = Scratch::new();
        let p = scratch.write(
            "demo.rvs",
            b"A=[1 2 3;4 5 6]; B=[7 8;9 10;11 12]; Y=gemm_f64(A,B); P=Y(:); C=A(:,end); Z=gemm_f64(C,[2 -1]);",
        );
        let before = fs::read(&p).unwrap();
        let first = record(run(&p, "P"), 0);
        assert!(first.contains("\"status\":\"computed\""), "{first}");
        for field in [
            "\"scope\":\"dense-runtime-experimental\"",
            "\"profile\":\"ordinary-f64-v1\"",
            "\"plan_version\":4",
            "\"shape\":[4,1]",
            "\"order\":\"column-major\"",
            "\"encoding\":\"ieee754-binary64-hex-word\"",
            "\"gemm_calls\":2",
            "\"gemm_input_copy_bytes\":0",
            "\"gemm_scratch_heap_peak\":0",
            "\"gemm_adopted_buffers\":2",
        ] {
            assert!(first.contains(field), "{first}");
        }
        for (previous, next) in [
            ("404d000000000000", "4061600000000000"), // 58, 139
            ("4061600000000000", "4050000000000000"), // 139, 64
            ("4050000000000000", "4063400000000000"), // 64, 154
        ] {
            assert!(
                first.find(previous).unwrap() < first.find(next).unwrap(),
                "{first}"
            );
        }
        assert_eq!(record(run(&p, "P"), 0), first);
        let z = record(run(&p, "Z"), 0);
        for bits in [
            "4018000000000000", // 6
            "4028000000000000", // 12
            "c008000000000000", // -3
            "c018000000000000", // -6
        ] {
            assert!(z.contains(bits), "{z}");
        }
        assert_eq!(fs::read(&p).unwrap(), before);
    }

    #[test]
    fn runtime_cli_refuses_without_partial_or_private_source() {
        let scratch = Scratch::new();
        let p = scratch.write("private-source-name.rvs", b"A=[1 2;3 4];Y=gemm_f64(A,A);");
        error(run(&p, "Missing"), Some("R5_RESULT_NAME"));
        let wrong_profile = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .arg(COMMAND)
            .args(["--profile", "automatic"])
            .arg(&p)
            .args(["--result", "Y"])
            .output()
            .unwrap();
        error(wrong_profile, Some("R_CLI_USAGE"));
        let utf = scratch.write("private-invalid.rvs", &[0xff, 0xfe]);
        let too_big = scratch.write("private-large.rvs", &vec![b'a'; 128 * 1024 + 1]);
        for (path, code) in [
            (utf, "R_CLI_SOURCE_UTF8"),
            (too_big, "R_CLI_SOURCE_LIMIT"),
            (scratch.0.join("private-missing.rvs"), "R_CLI_IO"),
        ] {
            let text = error(run(&path, "Y"), Some(code));
            assert!(!text.contains("private-"), "{text}");
        }
        let syntax = scratch.write("unsupported.rvs", b"privateSecret=\"text\";");
        let text = error(run(&syntax, "privateSecret"), None);
        assert!(!text.contains("privateSecret"), "{text}");
        let overflow = scratch.write(
            "late-failure.rvs",
            b"A=[1;1.7976931348623157e308]; B=[1 2]; Y=gemm_f64(A,B);",
        );
        let text = error(run(&overflow, "Y"), Some("R4_GEMM_NONFINITE_OUTPUT"));
        assert!(!text.contains("7fefffffffffffff"), "{text}");
        let sparse = scratch.write("sparse.rvs", b"T=[1 1 2]; S=sparse(T,1,1);");
        error(run(&sparse, "S"), Some("R5_SCOPE"));
    }
}
