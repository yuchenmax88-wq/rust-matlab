//! Production CLI acceptance for the explicit finite rank-two COW dialect.
#![cfg(feature = "runtime-foundation-experimental")]
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        for i in 0..1000 {
            let p = std::env::temp_dir().join(format!("numveris-a01-{}-{i}", std::process::id()));
            match fs::create_dir(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => panic!("{e}"),
            }
        }
        panic!("no vacant fixture directory")
    }
    fn run(&self, script: &str, name: &str, suffix: &[&str]) -> Output {
        let p = self.0.join("fixture.rvs");
        fs::write(&p, script).unwrap();
        invoke(&p, name, suffix)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn invoke(p: &std::path::Path, name: &str, suffix: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ruat"))
        .args(["runtime-experimental", "--profile", "ordinary-f64-v1"])
        .arg(p)
        .args(["--result", name])
        .args(suffix)
        .output()
        .unwrap()
}
fn record(o: Output, code: i32) -> String {
    assert_eq!(o.status.code(), Some(code), "{o:?}");
    assert!(o.stderr.is_empty());
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.ends_with('\n'));
    assert_eq!(s.lines().count(), 1);
    s
}
const PLAN: &[&str] = &["--plan", "cow-v1"];
fn refusal(o: Output, code: &str) -> String {
    let s = record(o, 2);
    assert!(s.contains(&format!("\"code\":\"{code}\"")), "{s}");
    assert!(s.contains("\"kernels_started\":0"));
    assert!(!s.contains("\"result\":"));
    s
}
#[test]
fn cow_cli_full_and_column_word_and_copy_contract() {
    let dir = Fixture::new();
    let cases = [
        (
            "A=[1,-0,3;4,5,6];B=A;\n",
            "B",
            0,
            0,
            0,
            48,
            "740b6d9af505fcc807bb58e2d533cc9c6d865f667ba3d8287d7611063b3db4ab",
        ),
        (
            "A=[1,-0,3;4,5,6];B=A;B=cow_set_f64(B,2,2,-7);\n",
            "B",
            1,
            48,
            8,
            96,
            "1520e2b2d072b7a157c990051b038850328157b55b0fb92a968e6c1aa8eb1598",
        ),
        (
            "A=[1,-0,3;4,5,6];C=A(:,2);D=cow_set_f64(C,2,1,-0);\n",
            "D",
            1,
            16,
            8,
            64,
            "8a5f16f43d7be9d5da1bb71656fa69fcc035482b234cfd571954d046f0ca954a",
        ),
    ];
    for (script, name, detaches, copied, written, cap, sha) in cases {
        let ok = record(
            dir.run(
                script,
                name,
                &["--plan", "cow-v1", "--resident-bytes", &cap.to_string()],
            ),
            0,
        );
        for token in [
            "\"plan_version\":5".into(),
            "\"plan\":\"cow-v1\"".into(),
            format!("\"raw_le_sha256\":\"{sha}\""),
            format!("\"cow_detaches\":{detaches}"),
            format!("\"cow_copied_bytes\":{copied}"),
            format!("\"cow_written_bytes\":{written}"),
            format!("\"retained_dense_backing_bound\":{cap},"),
        ] {
            assert!(ok.contains(&token), "{ok}");
        }
        refusal(
            dir.run(
                script,
                name,
                &[
                    "--plan",
                    "cow-v1",
                    "--resident-bytes",
                    &(cap - 1).to_string(),
                ],
            ),
            "R3_RESIDENT_LIMIT",
        );
    }
}
#[test]
fn cow_cli_profiles_operands_spans_and_limits() {
    let dir = Fixture::new();
    for (arg, token, code) in [
        ("0,1,7", "0", "R_INDEX"),
        ("1,4,7", "4", "R_INDEX"),
        ("j,1,7", "j", "R_A01_OPERAND"),
        ("1,1,j", "j", "R_A01_OPERAND"),
    ] {
        let s = format!("A=[1,2,3];B=cow_set_f64(A,{arg});");
        let o = refusal(dir.run(&s, "B", PLAN), code);
        let start = s.rfind(token).unwrap();
        assert!(
            o.contains(&format!(
                "\"start\":{start},\"end\":{}",
                start + token.len()
            )),
            "{o}"
        );
    }
    refusal(
        dir.run("cow_set_f64=1;A=cow_set_f64(1,1,1,3);", "A", PLAN),
        "R_INDEX_ARITY",
    );
    refusal(dir.run("A=3;", "Z", PLAN), "R5_RESULT_NAME");
    refusal(
        dir.run("A=3;B=cow_set_f64(A,1,1,2);", "A", &[]),
        "R_UNSUPPORTED_CALL",
    );
    let nonexistent = dir.0.join("does-not-exist.rvs");
    for suffix in [
        vec!["--plan"],
        vec!["--plan", "bad"],
        vec!["--plan", "cow-v1", "--plan", "cow-v1"],
        vec!["--foo", "0"],
        vec!["--resident-bytes", "45"],
    ] {
        refusal(invoke(&nonexistent, "A", &suffix), "R_CLI_USAGE");
    }
    for n in [
        "",
        "00",
        "09",
        "+3",
        "-1",
        " 1",
        "8388609",
        "18446744073709551616",
    ] {
        refusal(
            invoke(
                &nonexistent,
                "A",
                &["--plan", "cow-v1", "--resident-bytes", n],
            ),
            "R_CLI_USAGE",
        );
    }
    refusal(
        dir.run("A=1;", "A", &["--plan", "cow-v1", "--resident-bytes", "0"]),
        "R3_RESIDENT_LIMIT",
    );
}
