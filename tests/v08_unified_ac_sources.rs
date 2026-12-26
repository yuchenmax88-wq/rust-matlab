//! Independent analytical checks for the unified sinusoidal current source.
use ruat::physics::{Physics, PhysicsRun};

#[path = "support/strict_json.rs"]
mod strict_json;
use strict_json::Json;

fn try_run(deck: &str) -> Result<PhysicsRun, String> {
    Physics::parse(&format!("ruat-physics 2\n{deck}"))
        .and_then(|model| model.simulate())
        .map_err(|error| error.to_string())
}
fn run(deck: &str) -> PhysicsRun {
    try_run(deck).unwrap_or_else(|error| panic!("circuit failed: {error}\n{deck}"))
}
fn error(deck: &str) -> String {
    match try_run(deck) {
        Ok(_) => panic!("expected rejection:\n{deck}"),
        Err(error) => error,
    }
}
fn trace<'a>(run: &'a PhysicsRun, name: &str) -> &'a [f64] {
    run.waves.signal(name).unwrap().values()
}
fn number(value: &Json, key: &str) -> f64 {
    value
        .number_at(key)
        .unwrap_or_else(|| panic!("missing JSON number {key}: {value:?}"))
}
fn text<'a>(value: &'a Json, key: &str) -> &'a str {
    value
        .get(key)
        .unwrap_or_else(|| panic!("missing JSON field {key}: {value:?}"))
        .string()
        .unwrap_or_else(|| panic!("JSON field {key} is not a string"))
}
fn branch<'a>(result: &'a Json, label: &str) -> &'a Json {
    result
        .get("final_branches")
        .unwrap_or_else(|| panic!("missing final_branches"))
        .get(label)
        .unwrap_or_else(|| panic!("missing branch {label}"))
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:.17e} vs {expected:.17e}, tolerance {tolerance:.3e}"
    );
}

// G is the reference. KCL at A gives V_A/R = i(t), independently of the
// parallel branch that the current source is connected across.
const SHUNT: &str = "time 2.5e-5 s 0.0200025 s
ground G
node A
node B
current-sine Drive G A 1 mA 2 mA 50 Hz 30 deg
resistor R A G 100 ohm
resistor Rparallel A B 100 ohm
resistor Rreturn B G 100 ohm
";

#[test]
fn sinusoidal_current_drives_a_shunt_and_parallel_path_with_exact_signed_power() {
    let result = run(SHUNT);
    let report = Json::parse(result.json());
    assert_eq!(text(&report, "format"), "ruat-physics 2");
    assert_eq!(text(&report, "status"), "unchecked");
    assert_eq!(number(&report, "samples"), 802.);
    let solver = report.get("solver").unwrap();
    assert_eq!(text(solver, "method"), "unified_mna");
    assert_eq!(number(solver, "bdf2_steps"), 0.);
    assert_eq!(number(solver, "backward_euler_steps"), 0.);
    assert!(number(&report, "max_kcl_a") < 1e-15);
    assert!(number(&report, "max_abs_power_balance_w") < 1e-15);
    assert!(number(&report, "max_abs_energy_defect_j") < 1e-16);

    let omega = std::f64::consts::TAU * 50.;
    let phase = std::f64::consts::FRAC_PI_6;
    let times = result.waves.time();
    let expected = |t: f64| {
        let angle = omega * t + phase;
        0.001 + 0.002 * angle.sin()
    };
    let expected_energy = |t: f64| {
        let angle = omega * t + phase;
        // R is in parallel with Rparallel+Rreturn: 100||200 = 200/3 ohm.
        // P(t)=150*(1mA + 2mA*sin(wt+phi))^2; 150 ohm is the parallel load.
        let dc = 1e-6 * t;
        let first = 2e-3 * 2e-3 * (phase.cos() - angle.cos()) / omega;
        let ac = 4e-6 * t / 2. - 4e-6 * ((2. * angle).sin() - (2. * phase).sin()) / (4. * omega);
        (200. / 3.) * (dc + first + ac)
    };
    let last = *times.last().unwrap();
    near(
        *trace(&result, "E_source").last().unwrap(),
        expected_energy(last),
        1e-12,
    );
    near(
        *trace(&result, "E_resistor").last().unwrap(),
        expected_energy(last),
        1e-12,
    );
    for (i, &t) in times.iter().enumerate() {
        let i_source = expected(t);
        // R=100 ohm in parallel with Rparallel+Rreturn=200 ohm.
        let va = (200. / 3.) * i_source;
        let source_power = va * i_source;
        // Near a current zero crossing the absolute power is tiny; use an
        // absolute solver tolerance rather than a relative one there.
        near(trace(&result, "P_source")[i], source_power, 1e-12);
        near(trace(&result, "P_resistor")[i], source_power, 1e-12);
        // Trapezoidal quadrature over a finite 40 kHz output grid introduces
        // integration error near the zero crossing; the first trapezoid has
        // only one endpoint at t=0. The conformance budget for this analytical
        // power integral is 1e-8 J (not an exact equality).
        near(trace(&result, "E_source")[i], expected_energy(t), 1e-8);
        near(trace(&result, "E_resistor")[i], expected_energy(t), 1e-8);
        assert!(trace(&result, "E_balance")[i].abs() < 1e-16);
    }
    let drive = branch(&report, "Drive");
    assert_eq!(text(drive, "kind"), "sine_current_source");
    assert_eq!(text(drive, "a"), "G");
    assert_eq!(text(drive, "b"), "A");
    assert_eq!(drive.get("c"), Some(&Json::Null));
    near(number(drive, "current_a"), expected(last), 1e-12);
    near(
        number(drive, "voltage_v"),
        -(200. / 3.) * expected(last),
        1e-12,
    );
    near(
        number(drive, "power_w"),
        -(200. / 3.) * expected(last) * expected(last),
        1e-12,
    );
    // R carries 2/3 of the drive current; each 100-ohm return resistor on the
    // parallel 200-ohm path carries the remaining 1/3.
    near(
        number(branch(&report, "R"), "current_a"),
        (2. / 3.) * expected(last),
        1e-12,
    );
    for label in ["Rparallel", "Rreturn"] {
        let current = (1. / 3.) * expected(last);
        let b = branch(&report, label);
        near(number(b, "current_a"), current, 1e-12);
        near(number(b, "voltage_v"), 100. * current, 1e-12);
        near(number(b, "power_w"), 100. * current * current, 1e-12);
    }
}

#[test]
fn current_sine_is_affine_and_does_not_define_an_unconnected_voltage() {
    let deck = "time 0.001 s 0.02 s
ground G
node A
current-sine I A G 0 A 1 A 1 Hz 0 rad
";
    let message = error(deck);
    assert!(message.contains("P_FLOATING"), "{message}");

    // With an ideal voltage clamp, the current source has no redundant
    // branch-current equation and contributes no extra MNA dimension.
    let clamped = run("time 0.001 s 0.02 s
ground G
node N
voltage Clamp N G 2 V
current-sine I G N 0.5 A 0.25 A 5 Hz 0 rad
resistor R N G 1 ohm
");
    let json = Json::parse(clamped.json());
    assert!(number(&json, "max_kcl_a") < 1e-15);
    assert!(number(&json, "max_abs_power_balance_w") < 1e-15);
    assert!(number(&json, "max_abs_energy_defect_j") < 1e-16);
    let drive = branch(&json, "I");
    // v(N,G) is +2 V. The measured source voltage is v(G)-v(N)=-2 V.
    near(number(drive, "voltage_v"), -2., 1e-12);
    near(
        number(drive, "current_a"),
        0.5 + 0.25 * (std::f64::consts::TAU * 5. * 0.02).sin(),
        1e-12,
    );
    // Branch power is measured as absorbed power in the declared a-to-b
    // direction. This branch has a negative absorbing voltage, so it delivers.
    assert!(number(drive, "power_w") < 0.);
    near(number(branch(&json, "R"), "current_a"), 2., 1e-12);
    // The clamp supplies exactly what the sinusoidal source does not.
    near(
        number(branch(&json, "Clamp"), "current_a"),
        -(2. - number(drive, "current_a")),
        1e-12,
    );
}

#[test]
fn current_sine_can_charge_a_capacitor_and_ring_with_an_inductor() {
    // R=1 ohm, C=0.01 F: Vc' = 10(1-Vc), Vc(0)=0. The current source
    // current is (1 mA + 0.5 mA sin(100 rad/s * t)); the numerical solution
    // is compared to the ODE's exact solution, not to the energy defect.
    let rc = run("time 0.0005 s 0.2 s
ground G
node N
current-sine Drive G N 1 mA 0.5 mA 100 rad/s 0 deg
resistor R N G 1 ohm
capacitor C N G 0.01 F 0 V
");
    let omega: f64 = 100.;
    let a = 0.5e-3;
    let exact = |t: f64| {
        let tau = 1. / omega;
        let gain = a / (1. + omega * omega * tau * tau);
        let steady = 1e-3 + gain * (omega * t).sin() - omega * tau * gain * (omega * t).cos();
        steady + (1e-3 - omega * tau * gain) * (-t / tau).exp()
    };
    let csv = rc.audit_csv();
    let last_row = csv.lines().rfind(|line| line.contains(",node,N,")).unwrap();
    let vc: f64 = last_row.split(',').nth(6).unwrap().parse().unwrap();
    near(vc, exact(0.2), 1e-6);
    let report = Json::parse(rc.json());
    near(number(&report, "initial_stored_energy_j"), 0., 0.);
    let expected_storage = 0.5 * 0.01 * vc * vc;
    near(
        number(&report, "final_stored_energy_j"),
        expected_storage,
        1e-12,
    );
    assert!(number(&report, "max_abs_energy_defect_j") < 1e-10);
    let solver = report.get("solver").unwrap();
    assert_eq!(number(solver, "bdf2_steps"), 399.);
    assert_eq!(number(solver, "backward_euler_steps"), 1.);
    let ledger = report.get("energy_ledger_j").unwrap();
    near(
        number(ledger, "source_delivered"),
        number(ledger, "capacitor_absorbed") + number(ledger, "resistor_absorbed"),
        2e-10,
    );

    // Lossless parallel LC driven by a sinusoidal current at 100 rad/s:
    // C=10 mF, L=10 H, i(t)=I sin(wt). With V(0)=0 and iL(0)=0:
    // V(t) = (I*w/C)/(w0^2-w^2) * (cos(wt) - cos(w0 t)).
    let lc = run("time 0.0005 s 0.02 s
ground G
node N
current-sine Pump G N 0 A 1 A 100 rad/s 0 rad
capacitor C N G 0.01 F 0 V
inductor L N G 10 H 0 A
");
    let w = 100.;
    let w0 = 1. / (0.01_f64 * 10.).sqrt();
    let v_exact = |t: f64| (w / 0.01) / (w0 * w0 - w * w) * ((w * t).cos() - (w0 * t).cos());
    let rows: Vec<Vec<&str>> = lc
        .audit_csv()
        .lines()
        .skip(1)
        .filter(|line| line.contains(",node,N,"))
        .map(|line| line.split(',').collect())
        .collect();
    for row in rows.iter().step_by(10) {
        let t: f64 = row[0].parse().unwrap();
        let v: f64 = row[6].parse().unwrap();
        near(v, v_exact(t), 2e-3);
    }
    let report = Json::parse(lc.json());
    assert!(number(&report, "max_kcl_a") < 1e-12);
    assert!(number(&report, "max_abs_power_balance_w") < 1e-10);
    // The oscillatory LC grid is deliberately stiff. Its BDF2 dissipation
    // and trapezoidal ledger residual are bounded relative to the delivered
    // energy, and shrink under grid refinement (checked separately).
    let delivered = number(report.get("energy_ledger_j").unwrap(), "source_delivered");
    assert!(
        number(&report, "max_abs_energy_defect_j") < 1e-3 * delivered,
        "delivered {delivered:e}, defect {:e}",
        number(&report, "max_abs_energy_defect_j")
    );
}

#[test]
fn readme_rc_demo_is_a_valid_bounded_reference_case() {
    // Kept byte-for-byte equivalent to the fenced example in README.md.
    let deck = "time 0.0001 s 0.1 s
ground G
node N
current-sine Drive G N 1 mA 2 mA 50 Hz 30 deg
resistor R N G 100 ohm
capacitor C N G 10 uF 0 V
";
    let result = run(deck);
    let report = Json::parse(result.json());
    assert_eq!(text(&report, "status"), "unchecked");
    assert_eq!(number(&report, "samples"), 1001.);
    let solver = report.get("solver").unwrap();
    assert_eq!(number(solver, "bdf2_steps"), 999.);
    assert_eq!(number(solver, "backward_euler_steps"), 1.);

    // Independent analytical solution of RC dV/dt + V = R i(t), V(0)=0.
    let (r, c) = (100.0_f64, 10e-6_f64);
    let tau = r * c;
    let omega = std::f64::consts::TAU * 50.;
    let phase = std::f64::consts::FRAC_PI_6;
    let i0 = 1e-3;
    let amp = r * 2e-3 / (1. + (omega * tau).powi(2)).sqrt();
    let steady = |t: f64| r * i0 + amp * (omega * t + phase - (omega * tau).atan()).sin();
    let exact = |t: f64| steady(t) - steady(0.) * (-t / tau).exp();
    let rows: Vec<f64> = result
        .audit_csv()
        .lines()
        .skip(1)
        .filter(|line| line.contains(",node,N,"))
        .map(|line| line.split(',').nth(6).unwrap().parse().unwrap())
        .collect();
    assert_eq!(rows.len(), 1001);
    let times = result.waves.time();
    let mut max_error = 0.0_f64;
    for (&t, &v) in times.iter().zip(&rows) {
        max_error = max_error.max((v - exact(t)).abs());
    }
    assert!(
        max_error < 1e-3,
        "README demo maximum transient error {max_error:e} V"
    );
    near(rows[1000], exact(0.1), 5e-5);
    let storage = 0.5 * c * exact(0.1).powi(2);
    near(
        number(&report, "final_stored_energy_j"),
        0.5 * c * rows[1000].powi(2),
        1e-13,
    );
    near(number(&report, "final_stored_energy_j"), storage, 1e-10);
    assert!(number(&report, "max_kcl_a") < 1e-15);
    assert!(number(&report, "max_abs_power_balance_w") < 1e-15);
    assert!(number(&report, "max_abs_energy_defect_j") < 1e-9);
    let ledger = report.get("energy_ledger_j").unwrap();
    near(
        number(ledger, "source_delivered"),
        number(ledger, "resistor_absorbed") + number(ledger, "capacitor_absorbed"),
        2e-10,
    );
    // A coarse output grid must be rejected, not integrated as if valid.
    let message = error(&deck.replace("time 0.0001 s 0.1 s", "time 0.1 s 4 s"));
    assert!(message.contains("P_AC_STEP"), "{message}");
}

#[test]
fn current_sine_accepts_prefixes_and_orientation_but_rejects_bad_units_and_sampling() {
    let reference = run(SHUNT);
    let variants = [
        SHUNT.replace(
            "1 mA 2 mA 50 Hz 30 deg",
            "0.001 A 2000 uA 0.05 kHz 0.5235987755982988 rad",
        ),
        SHUNT.replace(
            "current-sine Drive G A 1 mA 2 mA 50 Hz 30 deg",
            "current-sine Drive A G -1 mA 2 mA 50 Hz 210 deg",
        ),
    ];
    for (index, deck) in variants.into_iter().enumerate() {
        let candidate = run(&deck);
        let candidate_report = Json::parse(candidate.json());
        let drive = branch(&candidate_report, "Drive");
        near(
            number(drive, "current_a"),
            (if index == 0 { 1. } else { -1. })
                * number(branch(&Json::parse(reference.json()), "Drive"), "current_a"),
            1e-12,
        );
        for (actual, expected) in trace(&reference, "P_source")
            .iter()
            .zip(trace(&candidate, "P_source"))
        {
            // Power absorbed by the source is invariant under the reversal
            // of the declared branch orientation.
            near(*actual, *expected, 1e-12);
        }
        near(
            number(&candidate_report, "max_abs_energy_defect_j"),
            0.,
            1e-12,
        );
        assert!(number(&candidate_report, "max_kcl_a") < 1e-15);
    }

    let bad = [
        (SHUNT.replace("1 mA 2 mA", "1 mA 0 A"), "P_AC_RANGE"),
        (SHUNT.replace("2 mA 50 Hz", "2 mA 0 Hz"), "P_AC_RANGE"),
        (SHUNT.replace("2 mA 50 Hz", "2 mA 1.1 MHz"), "P_AC_RANGE"),
        (SHUNT.replace("50 Hz 30 deg", "50 Hz 361 deg"), "P_AC_RANGE"),
        (SHUNT.replace("50 Hz 30 deg", "50 1/s 30 deg"), "P_UNIT"),
        (SHUNT.replace("50 Hz 30 deg", "50 Hz 30 V"), "P_UNIT"),
        (SHUNT.replace("1 mA 2 mA", "1 V 2 V"), "P_UNIT"),
        (SHUNT.replace("time 2.5e-5 s", "time 0.0025 s"), "P_AC_STEP"),
        (
            SHUNT.replace("current-sine Drive", "current-sine R"),
            "P_ID duplicate branch R",
        ),
        (SHUNT.replace("node B", "node Z"), "P_PORT"),
        (SHUNT.replace("node B", "node G"), "P_ID"),
    ];
    for (deck, expected) in bad {
        let message = error(&deck);
        assert!(message.contains(expected), "{message:?} vs {expected:?}");
    }
    // New source syntax is version 2 only: version 1 must not reinterpret
    // it as a voltage source or silently drop it.
    let legacy = format!("ruat-physics 1\n{SHUNT}");
    let message = Physics::parse(&legacy).unwrap_err().to_string();
    assert!(
        message.contains("P_VERSION independent current sources require ruat-physics 2"),
        "{message}"
    );
}
