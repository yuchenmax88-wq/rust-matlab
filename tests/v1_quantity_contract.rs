use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Scratch(PathBuf);
impl Scratch {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("ruat-g1-{}-{label}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn put(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, text).unwrap();
        path
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn run(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ruat"))
        .args(args)
        .output()
        .unwrap()
}
fn check(out: Output, code: i32, needle: &str) {
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(code), "{text}");
    assert!(text.contains(needle), "{needle:?} absent in: {text}");
}
#[test]
fn model_named_rates_and_affine_point_intervals_use_public_units() {
    let t = Scratch::new("model");
    let db = t.put(
        "db.tsv",
        "id\tvalue\tunit\tsource\nSec\t1\ts\tanalytic\nCycle\t1\tHz\tanalytic\n",
    );
    let model = |body: &str, check_line: &str| {
        let p=t.put("case.ruat",&format!("ruat 1\nstep 1 1\nuse tau Sec\nuse f Cycle\nstate a 20 degC\nstate b 10 degC\nrate a = (a-a)/tau\nrate b = (b-b)/tau\n{body}\n{check_line}\n"));
        run(&[Path::new("run"), &db, &p])
    };
    check(
        model("let freq = f*2/2\ntrace freq rad/s", "check freq 0 1 0"),
        2,
        "unit mismatch",
    );
    check(
        model("let freq = f*2/2\ntrace freq kHz", "check freq 0 .001 0"),
        0,
        "\"status\":\"pass\"",
    );
    check(
        model(
            "let diff = a-b\ntrace diff degC",
            "check diff 0 -263.15 1e-12",
        ),
        2,
        "unit mismatch",
    );
    check(
        model(
            "let diff = (a-b)*2/2\ntrace diff K",
            "check diff 1 10 1e-12",
        ),
        0,
        "\"status\":\"pass\"",
    );
    check(
        model(
            "let total = b+(a-b)\ntrace total degF",
            "check total 0 68 1e-12",
        ),
        0,
        "\"status\":\"pass\"",
    );
    check(
        model("trace a K", "check a 0 293.15 1e-12"),
        0,
        "\"status\":\"pass\"",
    );
    check(
        model("let twice = a+b\ntrace twice degC", ""),
        2,
        "absolute temperature",
    );
    check(
        model("state phi 0 rad\nrate phi = f\ntrace phi rad", ""),
        2,
        "unit mismatch",
    );
    check(
        model(
            "let zero = a-b-(a-b)\ntrace zero K",
            "check zero 0 1e-400 0",
        ),
        2,
        "underflow",
    );
    let export = t.0.join("export");
    let case = t.put("wave.ruat", "ruat 1\nstep 1 1\nuse tau Sec\nstate w 2 rad/s\nrate w = (w-w)/tau\nstate phi 0 rad\nrate phi = w\ntrace phi rad\ncheck phi 1 2 0\n");
    check(
        run(&[Path::new("run"), &db, &case, &export]),
        0,
        "\"status\":\"pass\"",
    );
    assert_eq!(
        fs::read_to_string(export.join("waveforms.csv")).unwrap(),
        "time_s,phi_rad\n0,0\n1,2\n"
    );
    let bad = t.put(
        "bad.ruat",
        &fs::read_to_string(case)
            .unwrap()
            .replace("trace phi rad", "trace w Hz")
            .replace("check phi 1 2 0", "check w 1 2 0"),
    );
    let refused = t.0.join("must-not-exist");
    check(
        run(&[Path::new("run"), &db, &bad, &refused]),
        2,
        "unit mismatch",
    );
    assert!(!refused.exists());
    check(
        run(&[
            Path::new("convert"),
            Path::new("1"),
            Path::new("Hz"),
            Path::new("rad/s"),
        ]),
        0,
        "6.283185307179586",
    );
}
#[test]
fn graph_arithmetic_cannot_silently_relabel_frequency() {
    let t = Scratch::new("graph");
    let graph = |body: &str| {
        let p = t.put(
            "case.graph",
            &format!("ruat-graph 1\ntime 1 0\nblock x constant Hz 1\n{body}"),
        );
        run(&[Path::new("graph"), &p])
    };
    for op in [
        "gain rad/s 1 1 Hz",
        "product rad/s Hz 1",
        "divide rad/s Hz 1",
        "power rad/s Hz 1",
    ] {
        let extra = if op.starts_with("product") || op.starts_with("divide") {
            "block c constant 1 1\nwire c g.1\n"
        } else {
            ""
        };
        check(
            graph(&format!(
                "block g {op}\nblock y scope rad/s\nwire x g\n{extra}wire g y"
            )),
            2,
            "G_TYPE",
        );
    }
    check(
        graph("block g gain kHz 2 1 Hz\nblock y scope Hz\nwire x g\nwire g y"),
        3,
        "\"value\":2",
    );
    // The inferred input of angle/s times seconds is angular speed, not Hz.
    check(
        graph("block g gain rad 1 s\nblock y scope rad\nwire x g\nwire g y"),
        2,
        "G_TYPE",
    );
    check(
        graph(
            "block w constant rad/s 2\nblock g gain rad 1 s\nblock y scope rad\nwire w g\nwire g y",
        ),
        3,
        "\"value\":2",
    );
}
#[test]
fn reference_decimal_underflow_is_invalid_not_a_perfect_match() {
    let t = Scratch::new("numeric");
    let actual = t.put("a.csv", "time_s,x_V\n0,0\n");
    let verify = |val: &str| {
        let reference = t.put("r.csv", &format!("time_s,x_V\n0,{val}\n"));
        run(&[
            Path::new("verify"),
            &actual,
            &reference,
            Path::new("0"),
            Path::new("0"),
        ])
    };
    for v in ["1e-400", "-1e-400", "0.0000001E-400"] {
        check(verify(v), 2, "underflow");
    }
    check(verify("-0.000e-400"), 0, "\"status\":\"pass\"");
    check(verify("5e-324"), 1, "\"status\":\"fail\"");
    // Binary64 rounded the exact 0.75 * smallest subnormal up to a full
    // smallest subnormal. The reference is finite, nonzero, and must fail.
    let reference = t.put("subnormal.csv", "time_s,x_V\n0,5e-324\n");
    for (rel, code, status) in [("0.75", 1, "fail"), ("1", 0, "pass")] {
        check(
            run(&[
                Path::new("verify"),
                &actual,
                &reference,
                Path::new("0"),
                Path::new(rel),
            ]),
            code,
            &format!("\"status\":\"{status}\""),
        );
    }
}

#[test]
fn reports_distinguish_claimed_review_from_numerical_pass_and_identity() {
    let t = Scratch::new("evidence");
    let sample = include_str!("v05_bindings_locked.ruat");
    let project = t.put("evidence.ruat", &format!("{sample}\ncheck Vc 0 0 0\n"));
    let dest = t.0.join("report");
    let result = run(&[Path::new("project"), &project, &dest]);
    check(result, 0, "\"status\":\"pass\"");
    let json = fs::read_to_string(dest.join("result.json")).unwrap();
    assert!(json.contains("\"status_scope\":\"numerical_checks\""));
    for (record, evidence) in [
        ("Gap@3", "missing"),
        ("Feed@2", "provided"),
        ("Filter@7", "not_reviewed"),
        ("Load@1", "not_reviewed"),
    ] {
        let row = json
            .split_once(&format!("\"record\":\"{record}\""))
            .unwrap()
            .1
            .split('}')
            .next()
            .unwrap();
        assert_eq!(row.matches("\"review_evidence\":").count(), 1);
        assert!(
            row.contains(&format!("\"review_evidence\":\"{evidence}\""))
                && row.contains("\"identity_verified\":false"),
            "{row}"
        );
    }
    let db = t.put(
        "db.tsv",
        sample
            .split_once("[database]\n")
            .unwrap()
            .1
            .split_once("[model]\n")
            .unwrap()
            .0,
    );
    let inspect = run(&[
        Path::new("db"),
        Path::new("inspect"),
        &db,
        Path::new("Gap@3"),
    ]);
    let text = String::from_utf8(inspect.stdout).unwrap();
    assert!(inspect.status.success() && text.contains("\"review_evidence\":\"missing\""));
    assert_eq!(text.matches("\"review_evidence\":").count(), 1);
    assert_eq!(text.matches("\"identity_verified\":").count(), 1);
    let html = fs::read_to_string(dest.join("report.html")).unwrap();
    assert!(html.contains("数值检查通过（不代表输入已经核验）"));
    assert!(html.contains("Gap@3 [记录标签：reviewed；审核材料：缺失；身份未核验]"));
    assert!(html.contains("Feed@2 [记录标签：reviewed；审核材料：已提供；身份未核验]"));
}
