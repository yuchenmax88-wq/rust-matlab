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
#[cfg(feature = "runtime-scalable-value-experimental")]
#[test]
fn persistent_real_native_cli_alias_gemm_and_recover() {
    let (code,lines,stderr)=run(&[],b"A=[1 2;3 4];B=A;\r\nA=scale_f64(A,2);\nY=gemm_f64(A,B);\nA=99;Q=missing;\n:get B\n:get A\n:get Y\n:vars\n:clear\n:get A\n:quit\nZ=1;\n");
    assert_eq!(code, 0);
    assert_eq!(stderr, "");
    assert_eq!(lines.len(), 10);
    require(
        &lines[0],
        &[
            "\"plan\":\"native-repl-v1\"",
            "\"variables\":{\"B\"",
            "\"encoding\":\"native-array-descriptor-v1\"",
            "\"operation_accepted_allocations\":1",
            "\"operation_payload_spent\":0",
        ],
    );
    require(
        &lines[1],
        &[
            "\"variables\":{\"A\"",
            "\"scale_calls\":1",
            "\"operation_accepted_allocations\":1",
        ],
    );
    require(&lines[2], &["\"variables\":{\"Y\"", "\"gemm_calls\":1"]);
    require(
        &lines[3],
        &[
            "\"status\":\"error\"",
            "\"code\":\"R_UNKNOWN_NAME\"",
            "\"kernels_started\":0",
        ],
    );
    // Independent exact small integer products: 2A * B = [[14,20],[30,44]].
    require(
        &lines[4],
        &[
            "\"variables\":{\"B\"",
            "\"3ff0000000000000\",\"4008000000000000\",\"4000000000000000\",\"4010000000000000\"",
            "\"kernels_started\":0",
        ],
    );
    require(
        &lines[5],
        &[
            "\"variables\":{\"A\"",
            "\"4000000000000000\",\"4018000000000000\",\"4010000000000000\",\"4020000000000000\"",
        ],
    );
    require(
        &lines[6],
        &[
            "\"variables\":{\"Y\"",
            "\"402c000000000000\",\"403e000000000000\",\"4034000000000000\",\"4046000000000000\"",
            "\"kernels_started\":0",
        ],
    );
    require(&lines[7], &["\"variables\":{\"A\"", "\"B\"", "\"Y\""]);
    require(
        &lines[8],
        &["\"variables\":{}", "\"response_bound_bytes\":2048"],
    );
    require(
        &lines[9],
        &["\"code\":\"R5_RESULT_NAME\"", "\"stage\":\"serialize\""],
    );
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[test]
fn physical_alias_limit_and_response_rollback() {
    let (code, lines, err) = run(
        &["--resident-bytes", "8"],
        b"A=1;\nB=A;\nF=nd_reshape(A,1,1);\nA=scale_f64(A,3);\n:get A\n:get B\n",
    );
    assert_eq!(code, 0);
    assert!(err.is_empty());
    assert_eq!(lines.len(), 6);
    for s in &lines[..3] {
        require(s, &["\"status\":\"computed\""]);
    }
    require(&lines[1], &["\"operation_accepted_allocations\":0"]);
    require(
        &lines[2],
        &["\"operation_accepted_allocations\":0", "\"view_calls\":1"],
    );
    require(
        &lines[3],
        &[
            "\"code\":\"R_NATIVE_RESIDENT_LIMIT\"",
            "\"kernels_started\":0",
        ],
    );
    require(&lines[4], &["\"3ff0000000000000\""]);
    require(&lines[5], &["\"3ff0000000000000\""]);
    // A one-character descriptor requires 2048+1024+1 bytes. A later
    // longer last name fails before executing any statement of that frame.
    let (code, lines, err) = run(
        &["--response-bytes", "3073"],
        b"A=1;\nA=2;Long=[1 2;3 4];\n:get A\n",
    );
    assert_eq!(code, 0);
    assert!(err.is_empty());
    assert_eq!(lines.len(), 3);
    require(&lines[0], &["\"status\":\"computed\""]);
    require(
        &lines[1],
        &[
            "\"code\":\"R5_RESPONSE_RESOURCE\"",
            "\"stage\":\"compile\"",
            "\"kernels_started\":0",
        ],
    );
    require(&lines[2], &["\"3ff0000000000000\""]);
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[test]
fn invalid_and_oversized_line_recover_without_legacy() {
    let mut in_bytes = vec![b'a'; 128 * 1024 + 1];
    in_bytes.extend_from_slice(b"\n");
    in_bytes.extend_from_slice(&[0xff, b'\n']);
    in_bytes.extend_from_slice(b":history\nA=1+2;\nA=7;\n:get A\n");
    let (code, lines, err) = run(&[], &in_bytes);
    assert_eq!(code, 0);
    assert!(err.is_empty());
    assert_eq!(lines.len(), 6);
    for s in &lines[..2] {
        require(s, &["\"code\":\"R_SOURCE\"", "\"stage\":\"compile\""]);
    }
    require(&lines[2], &["\"code\":\"R_REPL_COMMAND\""]);
    require(&lines[3], &["\"status\":\"error\""]);
    require(
        &lines[4],
        &["\"status\":\"computed\"", "\"plan\":\"native-repl-v1\""],
    );
    require(&lines[5], &["\"401c000000000000\""]);
    let (code, lines, err) = run(&["--response-bytes", "2047"], b"");
    assert_eq!(code, 2);
    assert!(err.is_empty());
    require(&lines[0], &["\"code\":\"R_CLI_USAGE\""]);
}
#[cfg(not(feature = "runtime-scalable-value-experimental"))]
#[test]
fn native_default_repl_disabled_without_scalable_feature() {
    let (code, lines, err) = run(&[], b"");
    assert_eq!(code, 2);
    assert!(err.is_empty());
    require(
        &lines[0],
        &["\"code\":\"R_NATIVE_DISABLED\"", "\"stage\":\"disabled\""],
    );
}
