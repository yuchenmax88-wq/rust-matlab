#![cfg(feature = "runtime-foundation-experimental")]
use std::{
    io::Write,
    process::{Command, Stdio},
};
fn run(args: &[&str], bytes: &[u8]) -> (i32, Vec<String>, String) {
    let mut p = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .args(["repl"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(bytes).unwrap();
    let output = p.wait_with_output().unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect(),
        String::from_utf8(output.stderr).unwrap(),
    )
}
fn require(s: &str, needles: &[&str]) {
    for n in needles {
        assert!(s.contains(n), "missing {n}: {s}");
    }
}
#[test]
fn persistent_real_cli_cow_gemm_and_recover() {
    let (code,lines,stderr)=run(&[],b"A=[1 2;3 4];B=A;\r\nA=cow_set_f64(A,1,1,9);\nY=gemm_f64(A,B);\nA=99;Q=missing;\n:get B\n:get A\n:get Y\n:vars\n:clear\n:get A\n:quit\nZ=1;\n");
    assert_eq!(code, 0);
    assert_eq!(stderr, "");
    assert_eq!(lines.len(), 10);
    require(
        &lines[0],
        &[
            "\"plan\":\"dense-repl-v1\"",
            "\"variables\":{\"B\"",
            "\"3ff0000000000000\",\"4008000000000000\",\"4000000000000000\",\"4010000000000000\"",
        ],
    );
    require(
        &lines[1],
        &[
            "\"variables\":{\"A\"",
            "\"4022000000000000\"",
            "\"cow_detaches\":1",
        ],
    );
    require(&lines[2], &["\"variables\":{\"Y\"", "\"gemm_calls\":1"]);
    require(
        &lines[3],
        &["\"status\":\"error\"", "\"code\":\"R_UNKNOWN_NAME\""],
    );
    require(
        &lines[4],
        &[
            "\"variables\":{\"B\"",
            "\"3ff0000000000000\"",
            "\"kernels_started\":0",
        ],
    );
    require(&lines[5], &["\"variables\":{\"A\"", "\"4022000000000000\""]);
    require(
        &lines[6],
        &["\"variables\":{\"Y\"", "\"kernels_started\":0"],
    );
    require(&lines[7], &["\"variables\":{\"A\"", "\"B\"", "\"Y\""]);
    require(
        &lines[8],
        &["\"variables\":{}", "\"response_bound_bytes\":512"],
    );
    require(
        &lines[9],
        &["\"code\":\"R5_RESULT_NAME\"", "\"stage\":\"serialize\""],
    );
}
#[test]
fn physical_alias_limit_and_response_rollback() {
    let (code, lines, err) = run(
        &["--resident-bytes", "8"],
        b"A=1;\nB=A;\nF=A(:);\nA=cow_set_f64(A,1,1,3);\n:get A\n:get B\n",
    );
    assert_eq!(code, 0);
    assert!(err.is_empty());
    assert_eq!(lines.len(), 6);
    for s in &lines[..3] {
        require(s, &["\"status\":\"computed\""]);
    }
    require(
        &lines[3],
        &["\"code\":\"R3_RESIDENT_LIMIT\"", "\"kernels_started\":0"],
    );
    require(&lines[4], &["\"3ff0000000000000\""]);
    require(&lines[5], &["\"3ff0000000000000\""]);
    let (_, lines, err) = run(
        &["--response-bytes", "700"],
        b"A=1;\nA=[1 2;3 4];\n:get A\n",
    );
    assert!(err.is_empty());
    assert_eq!(lines.len(), 3);
    require(
        &lines[1],
        &[
            "\"code\":\"R5_RESPONSE_RESOURCE\"",
            "\"stage\":\"serialize\"",
            "\"kernels_started\":1",
        ],
    );
    require(&lines[2], &["\"3ff0000000000000\""]);
}
#[test]
fn invalid_and_oversized_line_recover_without_legacy() {
    let mut in_bytes = vec![b'a'; 128 * 1024 + 1];
    in_bytes.extend_from_slice(b"\n");
    in_bytes.extend_from_slice(&[0xff, b'\n']);
    in_bytes.extend_from_slice(b":history\nA=1+2;\nA=7;");
    let (code, lines, err) = run(&[], &in_bytes);
    assert_eq!(code, 0);
    assert!(err.is_empty());
    assert_eq!(lines.len(), 5);
    for s in &lines[..2] {
        require(s, &["\"code\":\"R_SOURCE\"", "\"stage\":\"compile\""]);
    }
    require(&lines[2], &["\"code\":\"R_REPL_COMMAND\""]);
    require(&lines[3], &["\"status\":\"error\""]);
    require(&lines[4], &["\"401c000000000000\""]);
    let (code, lines, err) = run(&["--response-bytes", "511"], b"");
    assert_eq!(code, 2);
    assert!(err.is_empty());
    require(&lines[0], &["\"code\":\"R_CLI_USAGE\""]);
}
