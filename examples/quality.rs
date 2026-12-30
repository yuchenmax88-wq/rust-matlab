//! Local and CI verification share this entry point. Stop at the first failure.
use std::{fs, path::PathBuf, process::Command};
fn run(program: &str, args: &[&str]) {
    println!("+ {program} {}", args.join(" "));
    let status = Command::new(program)
        .args(args)
        .status()
        .unwrap_or_else(|e| panic!("{program}: {e}"));
    assert!(status.success(), "{program} returned {status}");
}
fn main() {
    let options: Vec<_> = std::env::args().skip(1).collect();
    let full = options.iter().any(|arg| arg == "--full");
    let no_bench = options.iter().any(|arg| arg == "--no-bench");
    assert!(
        options.len() == usize::from(full) + usize::from(no_bench),
        "expected --full and/or --no-bench, at most once each"
    );
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR")).unwrap();
    run("cargo", &["fmt", "--check"]);
    run("rustfmt", &["--edition", "2024", "--check", "ui/bridge.rs"]);
    run(
        "rustfmt",
        &[
            "--edition",
            "2024",
            "--check",
            "ui/native_physics_viewer_bridge.rs",
        ],
    );
    run(
        "cargo",
        &[
            "clippy",
            "--locked",
            "--offline",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    );
    run("cargo", &["test", "--locked", "--offline"]);
    run(
        "cargo",
        &["run", "--locked", "--offline", "--example", "acceptance"],
    );
    run(
        "cargo",
        &[
            "build",
            "--locked",
            "--offline",
            "--release",
            "--target-dir",
            "target",
        ],
    );
    let binary = format!("target/release/ruat{}", std::env::consts::EXE_SUFFIX);
    run(
        &binary,
        &["calc", "examples/typed-calc.rscript", "--result", "Y"],
    );
    run(&binary, &["project", "projects/filter.ruat"]);
    let dir = PathBuf::from(format!("target/quality-{}", std::process::id()));
    // Never reuse or remove an existing directory. Keep failed artifacts for diagnosis.
    fs::create_dir(&dir).unwrap();
    let output = dir.join("heating");
    run(
        &binary,
        &[
            "run",
            "data/thermal.tsv",
            "projects/heating.ruat",
            output.to_str().unwrap(),
        ],
    );
    run(
        &binary,
        &[
            "verify",
            output.join("waveforms.csv").to_str().unwrap(),
            "validation/heating.csv",
            "1e-10",
            "0",
        ],
    );
    if !no_bench {
        run(
            "cargo",
            &[
                "run",
                "--offline",
                "--locked",
                "--release",
                "--example",
                "bench",
            ],
        );
    }
    if full {
        run(
            "cargo",
            &["run", "--offline", "--locked", "--example", "offline"],
        );
        run("node", &["validation/offline.mjs"]);
        run(
            "node",
            &[
                "validation/native-physics-viewer/smoke.mjs",
                "target/native-physics-viewer.wasm",
            ],
        );
        run(
            "node",
            &[
                "validation/check_offline_open_events.mjs",
                "target/RUAT.html",
                "projects/filter.ruat",
                "new",
            ],
        );
        run(
            "node",
            &[
                "validation/check_offline_numeric_download.mjs",
                "target/RUAT.html",
                &binary,
                "new",
            ],
        );
        run(
            "node",
            &[
                "validation/check_offline_axis_reduction.mjs",
                "target/RUAT.html",
                &binary,
            ],
        );
        run(
            "node",
            &[
                "validation/check_offline_fft.mjs",
                "target/RUAT.html",
                &binary,
            ],
        );
    }
    for name in ["report.html", "waveforms.csv", "result.json"] {
        fs::remove_file(output.join(name)).unwrap()
    }
    fs::remove_dir(output).unwrap();
    fs::remove_dir(dir).unwrap();
    println!("RUAT quality gates passed (offline page tested: {full})");
}
