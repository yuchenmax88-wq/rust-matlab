//! Numeric queries must not erase authored nonzero decimals before analysis.
//! Old raw display parsing is an independent compatibility contract.
use std::{fs, path::PathBuf, process::Command};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn source_analysis_options_reject_lexical_underflow_before_output() {
    let dir =
        Scratch(std::env::temp_dir().join(format!("ruat-analysis-options-{}", std::process::id())));
    fs::create_dir(&dir.0).unwrap();
    let data = dir.0.join("data.csv");
    let mapped = dir.0.join("mapped.csv");
    let legacy = dir.0.join("legacy.csv");
    fs::write(
        &data,
        "time_s,T10[degC]@10m,T20[degC]@20m\n0,20,30\n1,22,29\n2,23,28\n",
    )
    .unwrap();
    fs::write(&mapped, "time,value\n0,20\n1,22\n2,23\n").unwrap();
    fs::write(&legacy, include_bytes!("v06_legacy_native_wide.csv")).unwrap();
    let f = data.to_str().unwrap();
    let m = mapped.to_str().unwrap();
    let l = legacy.to_str().unwrap();
    let bad = [
        vec!["data", f, "1e-999", "2", "2"],
        vec!["data", f, "-1", "-1e-999", "2"],
        vec![
            "data-mapped",
            m,
            "comma",
            "header",
            "1",
            "2",
            "V",
            "seconds",
            "none",
            "1e-999",
            "2",
            "2",
        ],
        vec!["fiber", f, "1e-999"],
        vec!["fiber", f, "0", "2", "1e-999", "100"],
        vec![
            "legacy-fiber",
            l,
            "10",
            "68",
            "+08:00",
            "degC",
            "-",
            "6",
            "1e-999",
            "100",
        ],
        vec![
            "workbench",
            "science-legacy",
            l,
            "10",
            "68",
            "+08:00",
            "degC",
            "--gap",
            "6",
            "--range",
            "1e-999",
            "100",
        ],
    ];
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(args)
            .current_dir(&dir.0)
            .output()
            .unwrap()
    };
    for args in bad {
        let rejected = run(&args);
        assert_eq!(rejected.status.code(), Some(2), "{args:?}");
        let message = String::from_utf8(rejected.stdout).unwrap();
        assert!(
            message.contains(r#""status":"error""#) && message.contains("underflow"),
            "{message}"
        );
        let good: Vec<_> = args
            .iter()
            .map(|&arg| match arg {
                "1e-999" => "0e-999",
                "-1e-999" => "-0e-999",
                _ => arg,
            })
            .collect();
        assert_eq!(run(&good).status.code(), Some(0), "{good:?}");
    }
    assert_eq!(run(&["fiber", f, "5e-324"]).status.code(), Some(0));
}
