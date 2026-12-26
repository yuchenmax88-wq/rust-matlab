//! Independent references and failure boundaries for the topology kernel's
//! mixed source, storage, control and nonlinear-device equations.
use ruat::physics::{Physics, PhysicsRun};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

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
fn json_output(result: &PhysicsRun) -> Json {
    Json::parse(result.json())
}
fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value
        .get(key)
        .unwrap_or_else(|| panic!("missing JSON field {key}: {value:?}"))
}
fn number(value: &Json, key: &str) -> f64 {
    value
        .number_at(key)
        .unwrap_or_else(|| panic!("missing JSON number {key}: {value:?}"))
}
fn string<'a>(value: &'a Json, key: &str) -> &'a str {
    field(value, key)
        .string()
        .unwrap_or_else(|| panic!("JSON field {key} is not a string"))
}
fn node(result: &Json, name: &str) -> f64 {
    let voltages = field(result, "final_voltages_v");
    match voltages.get(name) {
        None | Some(Json::Null) => 0., // JSON omits the reference, fixed to zero by definition.
        Some(value) => value.number(),
    }
}
fn branch<'a>(result: &'a Json, label: &str) -> &'a Json {
    field(field(result, "final_branches"), label)
}
fn ledger(result: &Json, key: &str) -> f64 {
    number(field(result, "energy_ledger_j"), key)
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:.17e} vs {expected:.17e}, tolerance {tolerance:.3e}"
    );
}
fn check_branch_reading(result: &Json, label: &str, kind: &str, v: f64, i: f64, p: f64) {
    let b = branch(result, label);
    assert_eq!(string(b, "kind"), kind);
    near(number(b, "voltage_v"), v, 1e-12);
    near(number(b, "current_a"), i, 1e-12);
    near(number(b, "power_w"), p, 1e-11);
}

const NETWORK: &str = "time 0.1 s 0.5 s
ground G
node A
node B
node C
voltage Rail A G 12 V
resistor R0 A B 2 ohm
resistor R1 B G 4 ohm
resistor R2 B C 3 ohm
resistor R3 C G 1 ohm
current Inject G B 2 A
current Pull C G 1 A
";

#[test]
fn mixed_independent_source_network_matches_nodal_solution_and_power_signs() {
    let run = run(NETWORK);
    let result = json_output(&run);
    assert_eq!(string(&result, "format"), "ruat-physics 2");
    assert_eq!(string(&result, "status"), "unchecked");
    assert_eq!(number(&result, "samples"), 6.);
    assert_eq!(string(field(&result, "solver"), "method"), "unified_mna");
    assert_eq!(number(field(&result, "solver"), "algebraic_samples"), 5.);
    assert_eq!(number(field(&result, "solver"), "bdf2_steps"), 0.);
    assert_eq!(number(field(&result, "solver"), "backward_euler_steps"), 0.);

    // Independently solve the two nodal equations:
    //   6(V_B-12)+3V_B+4(V_B-V_C)=24,   V_C-V_B+3V_C=-3.
    let (vb, vc) = (31. / 4., 19. / 16.);
    near(node(&result, "A"), 12., 1e-12);
    near(node(&result, "B"), vb, 1e-12);
    near(node(&result, "C"), vc, 1e-12);
    near(node(&result, "G"), 0., 0.);
    let ir0 = (12. - vb) / 2.;
    let ir1 = vb / 4.;
    let ir2 = (vb - vc) / 3.;
    let ir3 = vc;
    check_branch_reading(&result, "R0", "resistor", 4.25, ir0, 4.25 * ir0);
    check_branch_reading(&result, "R1", "resistor", vb, ir1, vb * ir1);
    check_branch_reading(&result, "R2", "resistor", vb - vc, ir2, (vb - vc) * ir2);
    check_branch_reading(&result, "R3", "resistor", vc, ir3, vc * ir3);
    let voltage = branch(&result, "Rail");
    assert_eq!(string(voltage, "kind"), "dc_voltage_source");
    near(number(voltage, "voltage_v"), 12., 0.);
    near(number(voltage, "current_a"), -ir0, 1e-12);
    near(number(voltage, "power_w"), -12. * ir0, 1e-12);

    // Branch orientations are explicit: positive current enters terminal a
    // from the connected node. Hence a source delivering power has negative
    // absorbed power, independent of whether it is a voltage or current source.
    let inject = branch(&result, "Inject");
    assert_eq!(string(inject, "kind"), "dc_current_source");
    assert_eq!(string(inject, "a"), "G");
    assert_eq!(string(inject, "b"), "B");
    assert_eq!(field(inject, "c"), &Json::Null);
    near(number(inject, "voltage_v"), -vb, 1e-12);
    near(number(inject, "current_a"), 2., 0.);
    near(number(inject, "power_w"), -2. * vb, 1e-12);
    let pull = branch(&result, "Pull");
    assert_eq!(string(pull, "kind"), "dc_current_source");
    near(number(pull, "voltage_v"), vc, 1e-12);
    near(number(pull, "current_a"), 1., 0.);
    near(number(pull, "power_w"), vc, 1e-12);

    let heat = 2. * ir0 * ir0 + 4. * ir1 * ir1 + 3. * ir2 * ir2 + ir3 * ir3;
    let delivered = 12. * ir0 + 2. * vb - vc; // Rail + Inject - Pull.
    near(heat, delivered, 1e-11);
    near(ledger(&result, "source_delivered"), delivered * 0.5, 1e-11);
    near(ledger(&result, "resistor_absorbed"), heat * 0.5, 1e-11);
    assert_eq!(ledger(&result, "controlled_absorbed"), 0.);
    assert_eq!(ledger(&result, "capacitor_absorbed"), 0.);
    assert_eq!(ledger(&result, "inductor_absorbed"), 0.);
    near(number(&result, "energy_balance_defect_j"), 0., 1e-12);
    near(number(&result, "max_kcl_a"), 0., 1e-12);
    near(number(&result, "max_abs_power_balance_w"), 0., 1e-11);
    near(number(&result, "max_abs_energy_defect_j"), 0., 1e-12);
    near(number(&result, "initial_stored_energy_j"), 0., 0.);
    near(number(&result, "final_stored_energy_j"), 0., 0.);
    let signal = |name: &str| run.waves.signal(name).unwrap().values();
    for &p in signal("P_source") {
        near(p, delivered, 1e-11);
    }
    for (&e, &t) in signal("E_source").iter().zip(run.waves.time()) {
        near(e, delivered * t, 1e-11);
    }
    near(*signal("E_source").last().unwrap(), delivered * 0.5, 1e-11);
    near(*signal("E_resistor").last().unwrap(), heat * 0.5, 1e-11);
    for &defect in signal("E_balance") {
        near(defect, 0., 1e-12);
    }
}

#[test]
fn source_prefixes_sign_flips_and_zero_current_produce_the_same_solution() {
    let reference = json_output(&run(NETWORK));
    for deck in [
        NETWORK
            .replace("current Inject G B 2 A", "current Inject B G -2000 mA")
            .replace("current Pull C G 1 A", "current Pull G C -1000 mA"),
        NETWORK.replace(
            "current Pull C G 1 A",
            "current Pull C G 1 A\ncurrent Idle B C 0 uA",
        ),
    ] {
        let actual = json_output(&run(&deck));
        for name in ["A", "B", "C"] {
            near(node(&actual, name), node(&reference, name), 1e-12);
        }
        near(
            number(branch(&actual, "Inject"), "power_w"),
            number(branch(&reference, "Inject"), "power_w"),
            1e-11,
        );
        near(
            ledger(&actual, "source_delivered"),
            ledger(&reference, "source_delivered"),
            1e-11,
        );
        near(number(&actual, "energy_balance_defect_j"), 0., 1e-12);
    }
    let zero = json_output(&run(&NETWORK.replace(
        "current Pull C G 1 A",
        "current Pull C G 1 A\ncurrent Idle B C 0 uA",
    )));
    let idle = branch(&zero, "Idle");
    assert_eq!(string(idle, "kind"), "dc_current_source");
    near(number(idle, "voltage_v"), 31. / 4. - 19. / 16., 1e-12);
    assert_eq!(number(idle, "current_a"), 0.);
    assert_eq!(number(idle, "power_w"), 0.);
}

#[test]
fn current_source_clamped_by_voltage_source_has_no_redundant_current_equation() {
    let result = json_output(&run("time 0.1 s 0.2 s
ground G
node N
voltage Clamp N G 5 V
current Pump G N 2 A
"));
    let clamp = branch(&result, "Clamp");
    assert_eq!(string(clamp, "kind"), "dc_voltage_source");
    near(number(clamp, "voltage_v"), 5., 0.);
    near(number(clamp, "current_a"), 2., 1e-12);
    near(number(clamp, "power_w"), 10., 1e-11);
    let pump = branch(&result, "Pump");
    assert_eq!(string(pump, "kind"), "dc_current_source");
    near(number(pump, "voltage_v"), -5., 0.);
    near(number(pump, "current_a"), 2., 0.);
    near(number(pump, "power_w"), -10., 1e-11);
    near(node(&result, "N"), 5., 0.);
    near(ledger(&result, "source_delivered"), 0., 1e-12);
    near(ledger(&result, "resistor_absorbed"), 0., 0.);
    near(number(&result, "max_kcl_a"), 0., 1e-12);
    near(number(&result, "max_abs_power_balance_w"), 0., 1e-11);
    near(number(&result, "max_abs_energy_defect_j"), 0., 1e-12);
}

#[test]
fn current_source_charges_rc_and_the_ledger_uses_exact_storage_energy() {
    let deck = "time 1e-5 s 0.005 s
ground G
node N
current Drive G N 2 mA
resistor R N G 1000 ohm
capacitor C N G 1e-6 F 0 V
";
    let result_run = run(deck);
    let result = json_output(&result_run);
    let tau = 1e-3;
    let exact = |t: f64| 2. * (1. - (-t / tau).exp());
    assert_eq!(number(&result, "samples"), 501.);
    let solver = field(&result, "solver");
    assert_eq!(number(solver, "bdf2_steps"), 499.);
    assert_eq!(number(solver, "backward_euler_steps"), 1.);
    let final_v = node(&result, "N");
    near(final_v, exact(0.005), 2e-5);
    let cap = branch(&result, "C");
    assert_eq!(string(cap, "kind"), "capacitor");
    near(number(cap, "voltage_v"), final_v, 0.);
    let final_cap_current = 2e-3 * (-0.005 / tau).exp();
    near(number(cap, "current_a"), final_cap_current, 2e-8);

    let drive = branch(&result, "Drive");
    assert_eq!(string(drive, "kind"), "dc_current_source");
    near(number(drive, "voltage_v"), -final_v, 0.);
    near(number(drive, "current_a"), 2e-3, 0.);
    assert!(
        number(drive, "power_w") < 0.,
        "the source delivers positive power"
    );
    near(
        number(branch(&result, "R"), "current_a"),
        final_v / 1000.,
        1e-15,
    );
    let storage = 0.5 * 1e-6 * final_v * final_v;
    near(number(&result, "final_stored_energy_j"), storage, 1e-16);
    near(number(&result, "initial_stored_energy_j"), 0., 1e-34);
    let source_power = final_v * 2e-3;
    let source_work = 4e-3 * (0.005 - tau * (1. - (-0.005 / tau).exp()));
    near(ledger(&result, "source_delivered"), source_work, 2e-9);
    near(search_last(&result_run, "P_source"), source_power, 2e-8);
    near(
        search_last(&result_run, "P_resistor"),
        final_v * final_v / 1000.,
        2e-8,
    );
    near(
        search_last(&result_run, "P_storage"),
        final_v * final_cap_current,
        2e-8,
    );
    near(ledger(&result, "capacitor_absorbed"), storage, 2e-9);
    assert!(number(&result, "energy_balance_defect_j").abs() < 2e-9);
    assert!(number(&result, "max_abs_energy_defect_j").abs() < 2e-9);
    assert!(number(&result, "max_kcl_a") < 1e-12);
    assert!(number(&result, "max_abs_power_balance_w") < 1e-12);
    near(search_first(&result_run, "E_storage"), 0., 1e-34);
    near(ledger(&result, "inductor_absorbed"), 0., 0.);

    // Reversing both the orientation and the sign is the same physical source.
    let reversed = run(&deck.replace("current Drive G N 2 mA", "current Drive N G -2 mA"));
    let alternative = json_output(&reversed);
    near(node(&alternative, "N"), final_v, 1e-13);
    near(
        ledger(&alternative, "capacitor_absorbed"),
        ledger(&result, "capacitor_absorbed"),
        1e-16,
    );
}

fn search_last(run: &PhysicsRun, name: &str) -> f64 {
    *run.waves.signal(name).unwrap().values().last().unwrap()
}
fn search_first(run: &PhysicsRun, name: &str) -> f64 {
    run.waves.signal(name).unwrap().values()[0]
}

#[test]
fn current_source_drives_rl_without_replacing_the_inductor_initial_current() {
    let run = run("time 1e-6 s 0.0005 s
ground G
node N
current Drive G N 0.1 A
inductor L N G 1 mH 0 A
resistor R N G 10 ohm
");
    let result = json_output(&run);
    let (current, tau) = (0.1, 1e-4);
    let exact_i = |t: f64| current * (1. - (-t / tau).exp());
    let exact_v = |t: f64| current * 10. * (-t / tau).exp();
    assert_eq!(number(&result, "samples"), 501.);
    let i = number(branch(&result, "L"), "current_a");
    let v = node(&result, "N");
    near(i, exact_i(0.0005), 1e-6);
    near(v, exact_v(0.0005), 1e-6);
    near(number(branch(&result, "R"), "current_a"), v / 10., 1e-14);
    let stored = 0.5 * 1e-3 * i * i;
    near(number(&result, "initial_stored_energy_j"), 0., 0.);
    near(number(&result, "final_stored_energy_j"), stored, 1e-12);
    // At t=0 the prescribed inductor current is zero, so the entire source
    // current flows through the resistor and the inductor voltage is one volt.
    near(search_first(&run, "P_source"), exact_v(0.) * current, 1e-12);
    near(search_first(&run, "P_resistor"), 0.1, 1e-12);
    near(search_first(&run, "P_storage"), 0., 1e-21);
    near(search_last(&run, "P_source"), v * current, 1e-12);
    near(search_last(&run, "P_resistor"), v * v / 10., 1e-12);
    near(search_last(&run, "P_storage"), v * i, 1e-12);
    let source_work = current * current * 10. * tau * (1. - (-0.0005 / tau).exp());
    let heat = current * current * 10. * (tau / 2.) * (1. - (-0.001 / tau).exp());
    near(ledger(&result, "source_delivered"), source_work, 2e-9);
    near(ledger(&result, "resistor_absorbed"), heat, 2e-9);
    near(ledger(&result, "inductor_absorbed"), stored, 2e-9);
    near(ledger(&result, "capacitor_absorbed"), 0., 0.);
    assert!(number(&result, "energy_balance_defect_j").abs() < 2e-9);
    assert!(number(&result, "max_kcl_a") < 1e-12);
    assert!(number(&result, "max_abs_power_balance_w") < 1e-12);
    let solver = field(&result, "solver");
    assert_eq!(number(solver, "backward_euler_steps"), 1.);
    assert_eq!(number(solver, "bdf2_steps"), 499.);
}

#[test]
fn current_source_feeds_a_current_meter_and_cccs_through_the_shared_mna() {
    let result = json_output(&run("time 0.1 s 0.5 s
ground G
node S
node A
node X
current Feed G S 1 A
resistor Up S A 4 ohm
resistor Down A X 2 ohm
current-sensor Meter X G
current-controlled-current F G A Meter 0.5 1
"));
    assert_eq!(string(field(&result, "solver"), "method"), "unified_mna");
    let ground = node(&result, "G");
    assert_eq!(ground, 0.);
    // I_m = 1 + 0.5 I_m gives a meter current of 2 A, an up current of 1 A
    // and V_S = 4*1 + 2*2 = 8 V. The ideal meter and its control read 2 A.
    near(node(&result, "X"), 0., 1e-12);
    near(node(&result, "A"), 4., 1e-12);
    near(node(&result, "S"), 8., 1e-12);
    check_branch_reading(&result, "Up", "resistor", 4., 1., 4.);
    check_branch_reading(&result, "Down", "resistor", 4., 2., 8.);
    check_branch_reading(&result, "Meter", "current_sensor", 0., 2., 0.);
    check_branch_reading(&result, "F", "cccs", -4., 1., -4.);
    let feed = branch(&result, "Feed");
    assert_eq!(string(feed, "kind"), "dc_current_source");
    near(number(feed, "voltage_v"), -8., 1e-12);
    near(number(feed, "current_a"), 1., 0.);
    near(number(feed, "power_w"), -8., 1e-12);
    near(ledger(&result, "source_delivered"), 8. * 0.5, 1e-12);
    near(ledger(&result, "resistor_absorbed"), 12. * 0.5, 1e-12);
    near(ledger(&result, "controlled_absorbed"), -4. * 0.5, 1e-12);
    near(ledger(&result, "ideal_absorbed"), 0., 0.);
    near(number(&result, "energy_balance_defect_j"), 0., 1e-12);
    near(number(field(&result, "solver"), "iterations"), 1., 0.);
}

#[test]
fn ideal_switches_meters_and_a_vccs_coexist_in_one_dc_operating_point() {
    let result = json_output(&run("time 0.1 s 0.3 s
ground G
node S
node A
node X
node B
node O
voltage Drive S G 10 V
resistor R S A 1000 ohm
switch SW A X closed
current-sensor Meter X B
resistor RL B G 1000 ohm
voltage-sensor VP A G
switch Open O G open
voltage-controlled-current F G O S G 2 mS
resistor RO O G 500 ohm
"));
    near(node(&result, "S"), 10., 1e-12);
    near(node(&result, "A"), 5., 1e-12);
    near(node(&result, "X"), 5., 1e-12);
    near(node(&result, "B"), 5., 1e-12);
    near(node(&result, "O"), 10., 1e-12);
    check_branch_reading(&result, "R", "resistor", 5., 0.005, 0.025);
    check_branch_reading(&result, "SW", "closed_switch", 0., 0.005, 0.);
    check_branch_reading(&result, "Meter", "current_sensor", 0., 0.005, 0.);
    check_branch_reading(&result, "RL", "resistor", 5., 0.005, 0.025);
    check_branch_reading(&result, "VP", "voltage_sensor", 5., 0., 0.);
    check_branch_reading(&result, "Open", "open_switch", 10., 0., 0.);
    check_branch_reading(&result, "F", "vccs", -10., 0.02, -0.2);
    check_branch_reading(&result, "RO", "resistor", 10., 0.02, 0.2);
    let drive = branch(&result, "Drive");
    assert_eq!(string(drive, "kind"), "dc_voltage_source");
    near(number(drive, "current_a"), -0.005, 1e-14);
    near(number(drive, "power_w"), -0.05, 1e-12);
    near(ledger(&result, "source_delivered"), 0.05 * 0.3, 1e-12);
    near(ledger(&result, "resistor_absorbed"), 0.25 * 0.3, 1e-12);
    near(ledger(&result, "controlled_absorbed"), -0.2 * 0.3, 1e-12);
    near(ledger(&result, "ideal_absorbed"), 0., 0.);
    near(number(&result, "energy_balance_defect_j"), 0., 1e-12);
    near(number(&result, "max_kcl_a"), 0., 1e-13);
    near(number(&result, "max_abs_power_balance_w"), 0., 1e-12);
    near(number(&result, "max_abs_energy_defect_j"), 0., 1e-12);
}

#[test]
fn current_source_biases_shockley_diode_and_independent_root_agrees() {
    let result = json_output(&run("time 0.1 s 0.4 s
ground G
node N
current Feed G N 1 mA
resistor R N G 1000 ohm
diode D N G 1e-12 A 0.026 V
"));
    let (is, vt, r, current) = (1e-12, 0.026, 1000., 1e-3);
    let diode_current = |v: f64| is * (v / vt).exp_m1();
    let evaluate = |v: f64| v / r + diode_current(v) - current;
    let (mut low, mut high) = (0., 2.);
    assert!(evaluate(low) < 0. && evaluate(high) > 0.);
    for _ in 0..80 {
        let middle = 0.5 * (low + high);
        if evaluate(middle) < 0. {
            low = middle;
        } else {
            high = middle;
        }
    }
    let expected = 0.5 * (low + high);
    let v = node(&result, "N");
    near(v, expected, 1e-11);
    assert!(evaluate(v).abs() < 1e-13, "independent KCL residual");
    let diode = branch(&result, "D");
    assert_eq!(string(diode, "kind"), "shockley_diode");
    near(number(diode, "voltage_v"), v, 0.);
    let id = diode_current(v);
    near(number(diode, "current_a"), id, 1e-15);
    near(number(branch(&result, "R"), "current_a"), v / r, 1e-15);
    near(id + v / r, current, 1e-15);
    near(number(diode, "power_w"), v * id, 1e-16);
    let source_p = v * current;
    let heat = v * v / r + v * id;
    near(source_p, heat, 1e-13);
    near(ledger(&result, "source_delivered"), source_p * 0.4, 1e-13);
    near(ledger(&result, "resistor_absorbed"), v * v / r * 0.4, 1e-13);
    near(ledger(&result, "diode_absorbed"), v * id * 0.4, 1e-13);
    near(number(&result, "energy_balance_defect_j"), 0., 1e-13);
    near(number(&result, "max_kcl_a"), 0., 1e-13);
    near(number(&result, "max_abs_power_balance_w"), 0., 1e-13);
    near(number(&result, "max_abs_energy_defect_j"), 0., 1e-13);
    assert!(number(field(&result, "solver"), "iterations") <= 64.);
    near(
        search_last(
            &run("time 0.1 s 0.4 s
ground G
node N
current Feed G N 1 mA
resistor R N G 1000 ohm
diode D N G 1e-12 A 0.026 V
"),
            "P_diode",
        ),
        v * id,
        1e-16,
    );
}

#[test]
fn current_source_biases_a_reciprocal_ebers_moll_npn_in_the_same_kernel() {
    let run = run("time 0.1 s 0.3 s
ground G
node C
node B
node CC
voltage Collector CC G 5 V
resistor RC CC C 100 ohm
current BIAS G B 10 uA
bjt-npn Q C B G 1 pA 26 mV 0.99 1 0.5 1
");
    let result = json_output(&run);
    assert_eq!(string(field(&result, "solver"), "method"), "unified_mna");
    let transistor = branch(&result, "Q");
    assert_eq!(string(transistor, "kind"), "ebers_moll_npn");
    let (vb, vc) = (node(&result, "B"), node(&result, "C"));
    near(node(&result, "CC"), 5., 0.);
    near(node(&result, "G"), 0., 0.);
    assert!(vb > 0. && vb < 0.8 && vc > 1. && vc < 5.);
    let (is, vt, af, ar) = (1e-12, 0.026, 0.99, 0.5);
    let exponent = |v: f64| is * (v / vt).exp_m1();
    let f = exponent(vb);
    let reverse = exponent(vb - vc);
    let ic = f - reverse / ar;
    let ib = (1. / af - 1.) * f + (1. / ar - 1.) * reverse;
    let ie = reverse - f / af;
    near(ib, 10e-6, 5e-16);
    near(ib + ic + ie, 0., 1e-15);
    near((5. - vc) / 100., ic, 1e-15);
    near(number(transistor, "collector_current_a"), ic, 1e-15);
    near(number(transistor, "collector_emitter_voltage_v"), vc, 1e-14);
    let dissipation = vc * ic + vb * ib;
    assert!(dissipation > 0.);
    near(number(transistor, "power_w"), dissipation, 1e-15);
    near(number(branch(&result, "RC"), "current_a"), ic, 1e-15);
    near(
        ledger(&result, "source_delivered"),
        (5. * ic + vb * 10e-6) * 0.3,
        2e-14,
    );
    near(
        ledger(&result, "resistor_absorbed"),
        (5. - vc) * ic * 0.3,
        2e-14,
    );
    near(ledger(&result, "bjt_absorbed"), dissipation * 0.3, 2e-14);
    near(number(&result, "energy_balance_defect_j"), 0., 1e-13);
    near(number(&result, "max_kcl_a"), 0., 1e-10);
    near(number(&result, "max_abs_power_balance_w"), 0., 1e-12);
}

#[test]
fn invalid_current_sources_are_rejected_before_publication_or_silent_conversion() {
    let base = "time 0.1 s 0.1 s\nground G\nnode N\nresistor R N G 1 ohm\n";
    for (statement, token) in [
        ("current I G N 1 V", "P_UNIT"),
        ("current I G N 1 degC", "P_UNIT"),
        ("current I G N 1", "P_SYNTAX"),
        ("current I G N 1e-400 A", "P_NUMERIC"),
        ("current I G N NaN A", "P_NUMERIC"),
        ("current I G G 1 A", "P_PORT"),
        ("current I G Missing 1 A", "P_PORT"),
        ("current R G N 1 A", "P_ID duplicate branch R"),
        (
            "current I G N 1 A\ncurrent I N G 1 A",
            "P_ID duplicate branch I",
        ),
        ("current I G N -1e308 A\ncurrent J N G 1e308 A", "P_NUMERIC"),
    ] {
        let message = error(&format!("{base}{statement}\n"));
        assert!(
            message.contains(token),
            "{statement:?}: expected {token:?}, got {message:?}"
        );
    }
    for deck in [
        "ground G\nnode N\ncurrent I N G 1 A\n",
        "ground G\nnode A\nnode B\nresistor R A G 1 ohm\ncurrent I G B 1 A\n",
    ] {
        let message = error(&format!("time 0.1 s 0.1 s\n{deck}"));
        assert!(
            message.contains("P_FLOATING"),
            "ideal current source must not anchor a voltage: {message}"
        );
        for name in ["A", "B", "N"] {
            if deck.contains(&format!("node {name}\n")) {
                assert!(
                    message.contains(name),
                    "offending floating node {name} missing: {message}"
                );
            }
        }
    }
}

#[test]
fn independent_source_budget_counts_voltage_and_current_sources_together() {
    let mut sixteen = String::from("time 0.1 s 0.1 s\nground G\n");
    for i in 0..16 {
        sixteen.push_str(&format!(
            "node N{i}\nresistor R{i} N{i} G 1000 ohm\ncurrent I{i} G N{i} 1 mA\n"
        ));
    }
    let accepted = json_output(&run(&sixteen));
    near(node(&accepted, "N0"), 1., 1e-12);
    near(node(&accepted, "N15"), 1., 1e-12);
    near(
        ledger(&accepted, "source_delivered"),
        16e-3 * 1. * 0.1,
        1e-12,
    );
    near(
        ledger(&accepted, "resistor_absorbed"),
        16e-3 * 1. * 0.1,
        1e-12,
    );
    assert_eq!(string(field(&accepted, "solver"), "method"), "unified_mna");
    let over = format!("{sixteen}node N16\nresistor R16 N16 G 1000 ohm\ncurrent I16 G N16 1 mA\n");
    let message = error(&over);
    assert!(
        message.contains("P_LIMIT at most 16 independent sources"),
        "{message}"
    );
    // The shared limit is not a current-source-only or voltage-source-only quota.
    let mixed = over
        .replace("current I16 G N16 1 mA", "voltage V16 N16 G 1 V")
        .replace("current I15 G N15 1 mA", "voltage V15 N15 G 1 V");
    assert!(error(&mixed).contains("P_LIMIT at most 16 independent sources"));
    // Legacy version 1 still rejects the new statement, with its own diagnostic.
    let legacy = Physics::parse(
        "ruat-physics 1\ntime 0.1 s 0.1 s\nground G\nnode N\nresistor R N G 1 ohm\ncurrent I G N 1 A\n",
    )
    .unwrap_err()
    .to_string();
    assert!(legacy.contains("P_VERSION independent current sources require ruat-physics 2"));
}

static NEXT: AtomicU64 = AtomicU64::new(0);
fn scratch() -> PathBuf {
    loop {
        let ticket = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "ruat-unified-source-test-{}-{ticket}",
            std::process::id()
        ));
        match std::fs::create_dir(&path) {
            Ok(()) => return path,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("scratch: {error}"),
        }
    }
}

#[test]
fn version_two_cli_publishes_current_source_results_and_never_overwrites() {
    let dir = scratch();
    let input = dir.join("network.physics");
    let output = dir.join("new-output");
    let text = format!("ruat-physics 2\n{NETWORK}");
    std::fs::write(&input, &text).unwrap();
    let invoke = |src: &std::path::Path, out: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_ruat"))
            .arg("physics")
            .arg(src)
            .arg(out)
            .output()
            .unwrap()
    };
    let reference = run(NETWORK);
    let got = invoke(&input, &output);
    assert_eq!(got.status.code(), Some(3));
    assert!(got.stderr.is_empty());
    assert_eq!(got.stdout, format!("{}\n", reference.json()).as_bytes());
    let waves = reference.waves.csv();
    let artifacts = [
        ("result.json", reference.json()),
        ("audit.csv", reference.audit_csv()),
        ("waveforms.csv", waves.as_str()),
    ];
    for (name, expected) in artifacts {
        assert_eq!(
            std::fs::read(output.join(name)).unwrap(),
            expected.as_bytes()
        );
    }
    let before = std::fs::read(output.join("result.json")).unwrap();
    let again = invoke(&input, &output);
    assert_eq!(again.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&again.stdout).contains("P_OUTPUT"));
    assert_eq!(std::fs::read(output.join("result.json")).unwrap(), before);
    let invalid = dir.join("invalid-current.physics");
    let forbidden = dir.join("must-not-exist");
    std::fs::write(&invalid, text.replace("2 A", "2 V")).unwrap();
    let rejected = invoke(&invalid, &forbidden);
    assert_eq!(rejected.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&rejected.stdout).contains("P_UNIT"));
    assert!(!forbidden.exists());
}
