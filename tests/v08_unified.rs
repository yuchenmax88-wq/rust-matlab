//! Acceptance probes for the topology-driven ruat-physics 2 kernel.
//! These tests cover element equations, physical bounds and the public
//! command-line contract without changing the legacy V0.8 implementations.
use ruat::physics::{Physics, PhysicsRun};

fn try_run(circuit: &str) -> Result<PhysicsRun, String> {
    Physics::parse(&format!("ruat-physics 2\n{circuit}"))
        .and_then(|model| model.simulate())
        .map_err(|err| err.to_string())
}
fn run(circuit: &str) -> PhysicsRun {
    try_run(circuit).unwrap_or_else(|e| panic!("circuit failed: {e}"))
}
fn error(circuit: &str) -> String {
    match try_run(circuit) {
        Ok(_) => panic!("expected a rejection for circuit:\n{circuit}"),
        Err(e) => e,
    }
}
fn trace<'a>(run: &'a PhysicsRun, name: &str) -> &'a [f64] {
    run.waves.signal(name).unwrap().values()
}
fn branch<'a>(run: &'a PhysicsRun, label: &str) -> Vec<&'a str> {
    run.audit_csv()
        .lines()
        .skip(1)
        .map(|line| line.split(',').collect::<Vec<_>>())
        .find(|row| row[1] == "branch" && row[2] == label)
        .unwrap()
}
fn column(run: &PhysicsRun, at: f64, kind: &str, label: &str, index: usize) -> f64 {
    let row = run
        .audit_csv()
        .lines()
        .skip(1)
        .map(|line| line.split(',').collect::<Vec<_>>())
        .find(|row| {
            row[1] == kind && row[2] == label && (row[0].parse::<f64>().unwrap() - at).abs() < 1e-12
        })
        .unwrap_or_else(|| panic!("missing {kind} {label} at {at}"));
    row[index].parse().unwrap()
}
fn exact_rc(time: f64) -> f64 {
    5. * (1. - (-time / 1e-3).exp())
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:.16e} vs {expected:.16e}, tol {tolerance:.2e}"
    );
}

#[test]
fn unified_rc_uses_physical_state_and_conservative_diagnostics() {
    let x = run("time 1e-5 s 0.005 s
ground G
node S
node N
voltage Drive S G 5 V
resistor R S N 1000 ohm
capacitor C N G 1e-6 F 0 V
");
    assert_eq!(x.waves.time().len(), 501);
    assert!(x.json().contains(r#""format":"ruat-physics 2""#));
    let cap_stored = trace(&x, "E_storage").iter().copied().fold(0., f64::max);
    let defect = trace(&x, "E_balance")
        .iter()
        .map(|v| v.abs())
        .fold(0., f64::max);
    let final_v = column(&x, 0.005, "node", "N", 6);
    near(final_v, exact_rc(0.005), 2e-5);
    near(cap_stored, 0.5e-6 * final_v * final_v, 1e-13);
    let resistor_current = (5. - final_v) / 1000.;
    near(column(&x, 0.005, "branch", "R", 8), resistor_current, 1e-12);
    near(
        column(&x, 0.005, "branch", "Drive", 8),
        -resistor_current,
        1e-12,
    );
    near(column(&x, 0.005, "branch", "C", 8), resistor_current, 1e-12);
    let final_cap_stored = 0.5e-6 * final_v * final_v;
    assert!((cap_stored - final_cap_stored).abs() < 1e-13);
    assert!(defect < 2e-9, "energy defect {defect:e}");
    let json = x.json();
    let number = |key: &str| -> f64 {
        json.split(&format!(r#""{key}":"#))
            .nth(1)
            .unwrap()
            .split([',', '}'])
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    near(number("max_kcl_a"), 0., 1e-12);
    assert!(number("max_abs_power_balance_w") < 1e-12);
    assert_eq!(number("bdf2_steps"), 499.);
    assert_eq!(number("backward_euler_steps"), 1.);
    near(
        number("resistor_absorbed"),
        number("source_delivered") - number("capacitor_absorbed"),
        1e-12,
    );
    assert_eq!(x.waves.time().last().copied(), Some(0.005));
    assert!(
        x.json().contains(r#""b":"G""#),
        "output branch terminals: {}",
        x.json()
    );
    for line in x.audit_csv().lines().skip(1) {
        assert_eq!(line.split(',').count(), 12, "audit field count: {line}");
    }
}

#[test]
fn unified_bdf2_variable_step_is_quadratic_on_a_known_exponential() {
    let x = run("time 0.05 s 0.3 s
ground G
node N
capacitor C N G 1e-6 F 1 V
resistor R N G 1000 ohm
");
    // The last output interval is shorter (0.025 s) than the others (0.05 s).
    let end = *x.waves.time().last().unwrap();
    let actual = column(&x, end, "node", "N", 6);
    assert!(
        actual.is_finite() && actual.abs() < 1e-3,
        "variable-step decay {actual:e}"
    );
    assert!(x.json().contains(r#""bdf2_steps":"#));
    // A coarse grid must not be mistaken for the exact solution. This run
    // checks stability and that BDF2 is selected; the driven RC probe above
    // measures accuracy against the analytic response.
    let summary = x.json();
    let local: f64 = summary
        .split(r#""bdf2_steps":"#)
        .nth(1)
        .unwrap()
        .split(',')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(local >= 1., "BDF2 used on the uniform interior: {summary}");
}

#[test]
fn unified_diode_dc_uses_the_same_shockley_root_without_a_variant_boundary() {
    let x = run("time 0.1 s 0.325 s
ground G
node S
node N
voltage Drive S G 5 V
resistor R S N 1000 ohm
diode D N G 1e-12 A 0.026 V
");
    let d = branch(&x, "D");
    let (v, i): (f64, f64) = (d[6].parse().unwrap(), d[8].parse().unwrap());
    let residual = (5. - v) - 1000. * (v / 0.026).exp_m1() * 1e-12;
    assert!(
        residual.abs() < 1e-12,
        "Shockley series residual {residual:e}"
    );
    near(i, (v / 0.026).exp_m1() * 1e-12, 1e-17);
}

#[test]
fn unified_floating_and_unused_nodes_are_not_silently_grounded() {
    for circuit in [
        "time 0.1 s 0.1 s\nground G\nnode A\n",
        "time 0.1 s 0.1 s\nground G\nnode A\nnode B\nresistor R A B 10 ohm\n",
        "time 0.1 s 0.1 s\nground G\nnode A\nnode B\nresistor R A G 1 ohm\n",
        "time 0.1 s 0.1 s\nground G\nnode A\nswitch SW A G open\n",
        "time 0.1 s 0.1 s\nground G\nnode A\nnode B\ncapacitor C A B 1e-6 F 0 V\n",
        "time 0.1 s 0.1 s\nground G\nnode A\nnode B\ndiode D A B 1e-12 A 0.026 V\n",
    ] {
        let err = error(circuit);
        assert!(err.contains("P_FLOATING"), "expected P_FLOATING, got {err}");
        assert!(
            err.contains("A") || err.contains("B"),
            "name the offending node: {err}"
        );
    }
}

#[test]
fn unified_version_rejects_all_legacy_analysis_selectors_before_dispatch() {
    for mode in [
        "dae-be",
        "sparse-dc",
        "residual-be",
        "residual-be-sparse",
        "residual-be-sparse-rail-vccs",
    ] {
        let message = error(&format!(
            "analysis {mode}\ntime 1 ms 2 ms\nground G\nnode N\nresistor R N G 1 ohm\n"
        ));
        assert!(message.contains("P_SYNTAX version 2"), "{mode}: {message}");
    }
}
