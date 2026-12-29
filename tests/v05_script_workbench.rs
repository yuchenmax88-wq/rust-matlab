use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicU32, Ordering},
};

static NEXT: AtomicU32 = AtomicU32::new(0);

fn folder() -> PathBuf {
    loop {
        let candidate = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "ruat-v05-script-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        match fs::create_dir(&candidate) {
            Ok(()) => return candidate,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("unable to create isolated test directory: {e}"),
        }
    }
}

fn driver(command: &[&str], text: &[u8], destination: Option<&Path>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_ruat"));
    c.args(command);
    if let Some(path) = destination {
        c.arg(path);
    }
    let mut p = c
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let input = p.stdin.take().unwrap().write_all(text);
    let output = p.wait_with_output().unwrap();
    if let Err(error) = input {
        // An invalid command can reject its path or arity before reading stdin.
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
        assert!(!output.status.success(), "{output:?}");
    }
    output
}

#[cfg(feature = "runtime-foundation-experimental")]
fn run(text: &[u8]) -> Output {
    driver(&["workbench", "session-script-run"], text, None)
}

fn save(text: &[u8], path: &Path) -> Output {
    driver(&["workbench", "session-script-save"], text, Some(path))
}

#[cfg(feature = "runtime-scalable-value-experimental")]
fn computed(out: Output) -> Vec<u8> {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty());
    assert!(String::from_utf8_lossy(&out.stdout).contains(r#""status":"computed""#));
    out.stdout
}

fn refused(out: Output, part: &str) {
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let result = String::from_utf8(out.stdout).unwrap();
    assert!(result.contains(r#""status":"error""#), "{result}");
    assert!(result.contains(part), "{result}");
    assert!(!result.contains(r#""status":"computed""#), "{result}");
}

#[cfg(feature = "runtime-scalable-value-experimental")]
#[test]
fn raw_native_matches_primary_typed_calc_and_never_resumes() {
    let root = folder();
    let file = root.join("输入.m");
    let text = "% typed\r\nA=[1 2;3 4];\r\nB=gemm_f64(A,[1;2]);\r\nH=scale_f64(B,-1);\r\n";
    fs::write(&file, text.as_bytes()).unwrap();
    let actual = computed(run(text.as_bytes()));
    assert_eq!(actual, computed(driver(&["calc"], b"", Some(&file))));
    let content = String::from_utf8_lossy(&actual);
    assert!(
        content.contains(r#""bits":["4014000000000000","4026000000000000"]"#),
        "{content}"
    );
    assert!(
        content.contains(r#""bits":["c014000000000000","c026000000000000"]"#),
        "{content}"
    );
    refused(run(b"x=B;"), "R_UNKNOWN_NAME");
    refused(run(b"A=[1,2];B=cow_set_f64(A,1,1,9);"), "R_PLAN_PROFILE");
    refused(run(b"x=1;\nmissing(1);"), "R_PARSE");
    assert_eq!(computed(run(text.as_bytes())), actual);
}

#[cfg(feature = "runtime-scalable-value-experimental")]
#[test]
fn byte_bound_nul_arity_and_output_budget_fail_closed() {
    let mut maximum = vec![b'%'; 128 * 1024];
    maximum[..6].copy_from_slice(b"x=1;\n%");
    assert!(
        String::from_utf8_lossy(&computed(run(&maximum)))
            .contains(r#""bits":["3ff0000000000000"]"#)
    );
    refused(run(&[maximum, vec![b' ']].concat()), "R_CLI_SOURCE");
    refused(run(b"% comment\0\nx=1;"), "R_CLI_SOURCE");
    refused(run(b"\xffx=1;"), "R_CLI_SOURCE");
    refused(
        driver(
            &["workbench", "session-script-run", "unexpected"],
            b"",
            None,
        ),
        "standalone RUAT script",
    );
    let literal = |n: usize| {
        format!(
            "x=[{}];",
            std::iter::repeat_n("1", n).collect::<Vec<_>>().join(",")
        )
    };
    // Aliases share backing but their displayed components count.
    let mut maximum = literal(2048);
    maximum.push_str("y=x;");
    computed(run(maximum.as_bytes()));
    maximum.push_str("z=1;");
    refused(run(maximum.as_bytes()), "R5_RESPONSE_RESOURCE");
}

#[test]
fn draft_save_preserves_raw_m_syntax_and_refuses_overwrite() {
    let root = folder();
    let saved = root.join("草稿.M");
    let invalid = "\u{feff}% 还未有效\r\nA=[1,2\r\n";
    let result = save(invalid.as_bytes(), &saved);
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("script_saved"));
    assert_eq!(fs::read(&saved).unwrap(), invalid.as_bytes());
    #[cfg(feature = "runtime-scalable-value-experimental")]
    refused(run(invalid.as_bytes()), "R_SOURCE");
    refused(save(b"changed", &saved), "safe save refused");
    assert_eq!(fs::read(&saved).unwrap(), invalid.as_bytes());
    refused(save(b"no extension", &root.join("bad.ruaw")), "new .m path");
    refused(save(b"syntax\0", &root.join("bad.m")), "NUL");
    assert!(!root.join("bad.m").exists());
    assert!(!root.join("bad.ruaw").exists());
}

#[cfg(all(
    feature = "runtime-foundation-experimental",
    not(feature = "runtime-scalable-value-experimental")
))]
#[test]
fn disabled_native_workbench_does_not_fall_back() {
    refused(
        run(b"A=1;"),
        r#""code":"R_NATIVE_DISABLED","stage":"disabled""#,
    );
}
