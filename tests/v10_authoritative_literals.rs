//! Nonzero textual quantities never become authoritative zeros by decimal parsing.
use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn declared_nonzero_literals_cannot_become_passing_zero_results() {
    let d =
        Scratch(std::env::temp_dir().join(format!("ruat-strict-declared-{}", std::process::id())));
    fs::create_dir(&d.0).unwrap();
    let write = |name: &str, text: &str| {
        fs::write(d.0.join(name), text).unwrap();
    };
    let run = |args: &[&str], code: i32| {
        let r = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(args)
            .current_dir(&d.0)
            .output()
            .unwrap();
        assert_eq!(
            r.status.code(),
            Some(code),
            "{args:?}: {}",
            String::from_utf8_lossy(&r.stdout)
        );
        let out = String::from_utf8(r.stdout).unwrap();
        if code == 2 {
            assert!(out.contains("underflow"), "{args:?}: {out}")
        }
        out
    };
    write(
        "db.tsv",
        "id\trevision\tvalue\tunit\treview\tsource\tconditions\nTiny\t1\t1e-400\tV\tdemo\tsynthetic\tideal\n",
    );
    run(&["db", "inspect", "db.tsv", "Tiny@1"], 2);
    write(
        "db.tsv",
        "id\trevision\tvalue\tunit\treview\tsource\tconditions\nTiny\t1\tx=1e-400:V\tdevice\tdemo\tsynthetic\tideal\n",
    );
    run(&["db", "inspect", "db.tsv", "Tiny@1"], 2);
    write(
        "bad-catalog.tsv",
        "id\tvalue\tunit\tsource\nTiny\t1e-400\tV\tanalytic\nTau\t1\ts\tanalytic\n",
    );
    write(
        "catalog.tsv",
        "id\tvalue\tunit\tsource\nTau\t1\ts\tanalytic\n",
    );
    write(
        "state.ruat",
        "ruat 1\nstep 1 1\nuse tau Tau\nstate V 1e-400 V\nrate V = (V-V)/tau\ntrace V V\ncheck V 0 0 0\n",
    );
    write(
        "expr.ruat",
        "ruat 1\nstep 1 1\nuse tau Tau\nstate V 1 V\nrate V = V * 1e-400 / tau\ntrace V V\ncheck V 1 1 0\n",
    );
    run(&["run", "bad-catalog.tsv", "state.ruat", "new-output"], 2);
    run(&["run", "catalog.tsv", "state.ruat", "new-output"], 2);
    run(&["run", "catalog.tsv", "expr.ruat", "new-output"], 2);
    for s in ["x=1e-400;", "x=[5e-324 -1e-400];", "x=1e-400i;"] {
        // The legacy complex Workspace remains a mathematical consumer.
        assert!(ruat::Workspace::default().eval(s).is_err());
        write("script.m", s);
        let r = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(["calc", "script.m"])
            .current_dir(&d.0)
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(2));
        let out = String::from_utf8(r.stdout).unwrap();
        assert!(out.contains(r#""code":"R_LEX_NUMBER""#), "{out}");
        assert!(out.contains(r#""kernels_started":0"#), "{out}");
    }
    assert!(!d.0.join("new-output").exists());
    run(&["convert", "1e-400", "V", "V"], 2);
    // True zero with a very large exponent, and the smallest representable
    // nonzero binary64, still have their original semantics.
    let out = run(&["convert", "-0.000e-400", "V", "V"], 0);
    assert!(out.contains("\"status\":\"computed\""));
    write("script.m", "x=5e-324; y=-0e-400;");
    let out = run(&["calc", "script.m"], 0);
    assert!(out.contains("\"y\"") && out.contains("\"x\""));
}

#[test]
fn graph_can_be_inspected_but_cannot_execute_an_underflowing_literal() {
    use ruat::graph::{Graph, GraphSession};
    let g = "ruat-graph 1\ntime 1 0\nblock a constant V 1\nblock b gain V 1e-999\nblock out scope V\nwire a b\nwire b out\n";
    // Preserve source-level metadata for legacy draft repair.
    let parsed = Graph::parse(g).unwrap();
    assert!(parsed.run().unwrap_err().contains("underflows"));
    use ruat::engineering_project::{EngineeringProject, SourceAssets};
    let p = EngineeringProject::compile(SourceAssets::new(g.to_owned()).unwrap()).unwrap();
    let desc = p.inspection();
    assert!(desc.contains(r#""status":"inspect_only""#) && desc.contains("execution_blocker"));
    assert!(p.run().err().unwrap().contains("underflows"));

    assert!(
        GraphSession::new(parsed)
            .err()
            .unwrap()
            .contains("underflows")
    );
    let d = Scratch(std::env::temp_dir().join(format!("ruat-strict-graph-{}", std::process::id())));
    fs::create_dir(&d.0).unwrap();
    fs::write(d.0.join("legacy.graph"), g).unwrap();
    let r = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .args(["graph", "legacy.graph", "new-output"])
        .current_dir(&d.0)
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(2));
    assert!(!d.0.join("new-output").exists());
    assert!(String::from_utf8(r.stdout).unwrap().contains("underflows"));
    let valid = g.replace("1e-999", "-0e-999");
    assert!(Graph::parse(&valid).unwrap().run().is_ok());
}

#[test]
fn strict_native_csv_and_snapshot_values_do_not_execute_history() {
    use ruat::{Matrix, Workspace};
    assert!(
        Matrix::from_csv("1,1e-400\n")
            .unwrap_err()
            .contains("underflow")
    );
    assert_eq!(
        Matrix::from_csv("0e-400,5e-324\n").unwrap().values()[1].to_bits(),
        1
    );
    let bad = "ruat-workspace 1\nvar\tx\t1\t1\t1e-400\n";
    assert!(Workspace::parse(bad).unwrap_err().contains("underflow"));
    let old = "ruat-workspace 1\nvar\tx\t1\t1\t0\nhistory\tx=1e-400;\n";
    let w = Workspace::parse(old).unwrap();
    assert_eq!(w.get("x").unwrap().values(), [0.]);
    assert_eq!(w.history(), ["x=1e-400;"]);
}
