//! Operating-point checks exercise the executable, including no publication on rejection.
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static TICKET: AtomicU64 = AtomicU64::new(0);
fn cli(deck: &str, expected_error: Option<&str>) -> Option<String> {
    let root = loop {
        let p = std::env::temp_dir().join(format!(
            "ruat-g1-case-{}-{}",
            std::process::id(),
            TICKET.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::create_dir(&p) {
            Ok(()) => break p,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("{e}"),
        }
    };
    let src = root.join("case.physics");
    let dest = root.join("output");
    fs::write(
        &src,
        format!("ruat-physics 2\ntime 0.1 s 0.1 s\nground G\n{deck}\n"),
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("physics")
        .arg(&src)
        .arg(&dest)
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let got = if let Some(token) = expected_error {
        assert_eq!(
            out.status.code(),
            Some(2),
            "{deck}: expected {token}; {stdout}"
        );
        assert!(stdout.contains(token), "{deck}: {stdout}");
        assert_eq!(
            fs::read_dir(&root).unwrap().count(),
            1,
            "leftover artifacts: {deck}"
        );
        None
    } else {
        assert_eq!(out.status.code(), Some(3), "{deck}: {stdout}");
        assert!(dest.join("result.json").is_file() && dest.join("waveforms.csv").is_file());
        Some(fs::read_to_string(dest.join("audit.csv")).unwrap())
    };
    fs::remove_dir_all(root).unwrap();
    got
}
fn measured(csv: &str, kind: &str, name: &str, col: usize, value: f64) {
    let mut sampled = 0;
    for row in csv
        .lines()
        .skip(1)
        .map(|l| l.split(',').collect::<Vec<_>>())
        .filter(|r| r[1] == kind && r[2] == name)
    {
        let observed = row[col].parse::<f64>().unwrap();
        assert!(
            (observed - value).abs() <= 64. * f64::EPSILON * value.abs(),
            "{kind} {name}: {observed:e} vs {value:e}"
        );
        sampled += 1;
    }
    assert!(sampled >= 1);
}
#[test]
fn tiny_currents_require_the_correct_voltage_and_branch_current() {
    for &(current, resistance) in &[
        (1e-17, 1e17),
        (1e-16, 1e16),
        (1e-15, 1e15),
        (2e-15, 5e14),
        (2.1e-15, 4e14),
        (1e-12, 1e12),
        (1., 1.),
    ] {
        for (ends, sign) in [("G A", 1.), ("A G", -1.)] {
            for swap in [false, true] {
                let r = format!("resistor R A G {resistance:e} ohm");
                let i = format!("current I {ends} {:e} A", sign * current);
                let (first, second) = if swap { (i, r) } else { (r, i) };
                let audit = cli(&format!("node A\n{first}\n{second}"), None).unwrap();
                measured(&audit, "node", "A", 6, current * resistance);
                measured(&audit, "branch", "R", 8, current);
            }
        }
    }
}
#[test]
fn zero_equal_and_tiny_conflicting_ideal_constraints_do_not_publish() {
    for (v, w, e) in [
        ("0", "0", "non-unique"),
        ("1e-15", "1e-15", "non-unique"),
        ("1e-15", "0", "inconsistent"),
        ("0", "-1e-17", "inconsistent"),
        ("1", "1.000000000000001", "inconsistent"),
    ] {
        cli(
            &format!("node A\nvoltage V1 A G {v} V\nvoltage V2 A G {w} V\nresistor R A G 100 ohm"),
            Some(e),
        );
    }
}
#[test]
fn control_inputs_constrain_potentials_only_when_the_assembled_system_has_rank() {
    let single = cli(
        "node A\ncurrent I G A 1 A\nvoltage-controlled-current S A G A G 1 S",
        None,
    )
    .unwrap();
    measured(&single, "node", "A", 6, 1.);
    // Neither output is self-sensed: the off-diagonal equations are invertible.
    let crossed = cli("node A\nnode B\ncurrent IA G A 6 A\ncurrent IB G B 8 A\nvoltage-controlled-current SA A G B G 2 S\nvoltage-controlled-current SB B G A G 4 S",None).unwrap();
    measured(&crossed, "node", "A", 6, 2.);
    measured(&crossed, "node", "B", 6, 3.);
    // Sensor/reference connectivity is necessary, not a proof of rank.
    cli(
        "node A\nnode B\nvoltage-controlled-current SA A G B G 1 S\nvoltage-controlled-current SB B G B G 1 S",
        Some("P_FLOATING"),
    );
}

#[test]
fn materially_lost_stamps_are_not_published_as_zero_volts() {
    let deck = "node N\nresistor R N G 1 ohm\ncurrent IA G N 1e16 A\ncurrent IB G N 1 A\ncurrent IC N G 1e16 A";
    cli(deck, Some("P_NUMERIC unresolved cancellation"));
}

#[test]
fn structurally_observable_but_singular_control_network_is_rejected() {
    // Both controls see reference, but the two equation rows are proportional.
    let deck = "node A\nnode B\nvoltage-controlled-current AA A G A G 1 S\nvoltage-controlled-current AB A G B G 1 S\nvoltage-controlled-current BA B G A G 2 S\nvoltage-controlled-current BB B G B G 2 S";
    cli(deck, Some("non-unique"));
}
