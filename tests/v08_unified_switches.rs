//! Time-controlled ideal switches in the version-2 unified kernel. Schedules
//! describe authored finite-horizon steps, not measured events or arbitrary
//! zero-crossing detection. Independent time-domain ODEs are the references.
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
fn summary(result: &PhysicsRun) -> Json {
    Json::parse(result.json())
}
fn element<'a>(value: &'a Json, key: &str) -> &'a Json {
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
    element(value, key)
        .string()
        .unwrap_or_else(|| panic!("not a string: {key}"))
}
fn ledger(value: &Json, key: &str) -> f64 {
    number(element(value, "energy_ledger_j"), key)
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:.17e} vs {expected:.17e}, tolerance {tolerance:.3e}"
    );
}
fn rows<'a>(run: &'a PhysicsRun, time: f64, label: &str) -> Vec<Vec<&'a str>> {
    let rows: Vec<_> = run
        .audit_csv()
        .lines()
        .skip(1)
        .map(|line| line.split(',').collect::<Vec<_>>())
        .filter(|row| {
            row[1] == "branch"
                && row[2] == label
                && (row[0].parse::<f64>().unwrap() - time).abs() < 2e-13
        })
        .collect();
    assert!(!rows.is_empty(), "no branch row for {label} at {time}");
    if rows.len() == 2 {
        let first = rows[0][0].parse::<f64>().unwrap();
        let second = rows[1][0].parse::<f64>().unwrap();
        assert!(
            second - first < 2e-13,
            "multiple samples for {label} at {time}"
        );
    } else {
        assert_eq!(rows.len(), 1, "one branch row for {label} at {time}");
    }
    // The later row is the canonical endpoint state.
    rows
}
fn row<'a>(run: &'a PhysicsRun, time: f64, label: &str) -> Vec<&'a str> {
    rows(run, time, label)
        .pop()
        .unwrap_or_else(|| panic!("no branch row for {label}"))
}
fn node<'a>(run: &'a PhysicsRun, time: f64, name: &str) -> Vec<&'a str> {
    let rows: Vec<_> = run
        .audit_csv()
        .lines()
        .skip(1)
        .map(|line| line.split(',').collect::<Vec<_>>())
        .filter(|row| {
            row[1] == "node"
                && row[2] == name
                && (row[0].parse::<f64>().unwrap() - time).abs() < 2e-13
        })
        .collect();
    assert!(!rows.is_empty(), "no node row for {name} at {time}");
    rows.last().unwrap().clone()
}
fn metric(row: &[&str], column: usize) -> f64 {
    row[column].parse().unwrap()
}
fn signal<'a>(result: &'a PhysicsRun, name: &str) -> &'a [f64] {
    result.waves.signal(name).unwrap().values()
}

#[test]
fn rc_switch_open_off_grid_holds_voltage_and_matches_piecewise_ode_reference() {
    let result = run("time 0.0003 s 0.006 s
ground G
node C
node A
capacitor C C G 1e-6 F 2 V
resistor R C A 1000 ohm
switch Load A G schedule closed 1 ms open
");
    let times = result.waves.time();
    // 21 regular samples (0, 0.3, ..., 6 ms) plus the off-grid 1 ms event
    // and the 6 ms endpoint that the irregular grid did not otherwise emit.
    assert_eq!(
        times.len(),
        23,
        "21 regular samples plus the off-grid event boundary and final endpoint"
    );
    assert!(times.iter().any(|&t| (t - 1e-3).abs() < 1e-16));
    // The event sample is the right-continuous opened state, not a leftover
    // pre-event Newton iterate. The preceding output still conducts.
    // Fixed 0.3 ms steps leave a deterministic first-order numerical error at
    // the first sample (v=(1-h/tau)^1 from BE=0.7, versus exp(-0.3)). Check
    // the predicted discrete BE value and charge conservation ODE identity;
    // the analytic decaying waveform is checked against the later non-event
    // samples below. Neither a looser tolerance nor a fabricated reference.
    let v_first = metric(&row(&result, 0.0003, "C"), 6);
    near(v_first, 2. / (1. + 0.3), 1e-12);
    near(
        metric(&row(&result, 0.0003, "Load"), 8),
        (2. - v_first) * 1e-6 / 3e-4,
        1e-13,
    );
    near(metric(&row(&result, 1e-3, "Load"), 8), 0., 1e-14);
    near(metric(&row(&result, 1e-3, "R"), 8), 0., 1e-14);
    near(metric(&row(&result, 1e-3, "C"), 8), 0., 1e-11);
    near(
        metric(&row(&result, 1e-3, "Load"), 6),
        metric(&row(&result, 1e-3, "C"), 6),
        1e-12,
    );

    // Event rows are additional boundaries, not replacements for the regular
    // source-phase grid. Source phases themselves are unaffected.
    assert!(times.windows(2).all(|pair| pair[1] > pair[0]));
    let regular = times
        .iter()
        .filter(|&&t| t < 0.006 && ((t / 0.0003) - (t / 0.0003).round()).abs() < 1e-10)
        .count();
    assert_eq!(regular, 21);
    assert!(times.contains(&1e-3));
    // tau=1ms, initially discharging v=2 exp(-t/tau). At the internal
    // t=1ms event (not an output-grid point) the resistor loop opens and
    // the capacitor voltage is continuous and then constant.
    let switch_at = 1e-3;
    let held = 2. * (-1f64).exp();
    let held_energy = 0.5 * 1e-6 * held * held;
    let mut max_v_error = 0f64;
    let mut max_continuity = 0f64;
    let mut previous_after: Option<f64> = None;
    for ((&t, &storage_power), &storage_energy) in result
        .waves
        .time()
        .iter()
        .zip(signal(&result, "P_storage"))
        .zip(signal(&result, "E_storage"))
    {
        let v = if t < switch_at {
            2. * (-t / 1e-3).exp()
        } else {
            held
        };
        let cap = row(&result, t, "C");
        let resistor = row(&result, t, "R");
        let load = row(&result, t, "Load");
        let v_actual = metric(&cap, 6);
        // BDF2 is L-stable but not A-stable for every damping mode; coarse
        // 0.3 ms steps near tau=1 ms can produce an O(h^2) startup transient.
        // At h/tau=0.3 the declared coarse backward-Euler startup can differ
        // from the continuum solution by up to 0.06 V (the exact discrete
        // first step is checked separately above). Once opened, voltage must
        // not change at all between subsequent rows.
        if t < switch_at {
            near(v_actual, v, 6e-2);
        } else {
            near(v_actual, held, 6e-2);
        }
        max_v_error = max_v_error.max((v_actual - v).abs());
        near(metric(&cap, 8) * v_actual, storage_power, 1e-12);
        // E_storage is the integrated change from the authored initial
        // charge, while final_stored_energy_j is the absolute stored energy.
        near(storage_energy, 0.5e-6 * v_actual * v_actual - 2e-6, 1e-13);
        if t < switch_at {
            near(metric(&resistor, 8), v_actual / 1000., 1e-6);
            near(metric(&load, 8), v_actual / 1000., 1e-6);
            near(metric(&load, 6), 0., 1e-13);
            near(storage_power, -(v_actual * v_actual) / 1000., 2e-6);
        } else {
            near(metric(&resistor, 8), 0., 1e-13);
            near(metric(&load, 8), 0., 1e-13);
            near(metric(&load, 6), v_actual, 1e-12);
            near(storage_power, 0., 1e-14);
            if let Some(old) = previous_after {
                max_continuity = max_continuity.max((v_actual - old).abs());
            }
            previous_after = Some(v_actual);
        }
    }
    assert!(
        max_v_error < 6e-2,
        "RC numerical reference error {max_v_error:e}"
    );
    assert!(
        max_continuity < 1e-12,
        "locked voltage drifted by {max_continuity:e}"
    );
    let value = summary(&result);
    let solver = element(&value, "solver");
    near(number(solver, "switch_events"), 1., 0.);
    near(number(solver, "switch_transitions"), 1., 0.);
    let final_stored = number(&value, "final_stored_energy_j");
    near(final_stored, held_energy, 4e-8);
    // The exact hold state is carried unchanged after opening; its value can
    // differ from the continuum reference by the documented O(h) BE startup.
    near(
        final_stored,
        0.5e-6 * metric(&row(&result, 0.006, "C"), 6).powi(2),
        1e-13,
    );
    near(ledger(&value, "source_delivered"), 0., 0.);
    near(ledger(&value, "ideal_absorbed"), 0., 1e-13);
    assert!(number(&value, "max_kcl_a") < 1e-11);
    assert!(number(&value, "max_abs_power_balance_w") < 1e-11);
    assert!(number(&value, "max_abs_energy_defect_j") < 2.5e-7);
    let switched = element(element(&value, "final_branches"), "Load");
    assert_eq!(string(switched, "kind"), "scheduled_switch");
    near(number(switched, "current_a"), 0., 1e-13);
    near(
        number(switched, "voltage_v"),
        metric(&row(&result, 0.006, "Load"), 6),
        0.,
    );
}

#[test]
fn rc_switch_charge_then_open_matches_analytic_charging_and_right_continuous_event() {
    let result = run("time 0.00005 s 0.006 s
ground G
node S
node A
node C
voltage Drive S G 12 V
switch Charge S A schedule open 1 ms closed 3 ms open
resistor R A C 1000 ohm
capacitor C C G 1e-6 F 0 V
");
    let end_charge = 12. * (1. - (-2f64).exp());
    // A short fine-grid reference check also guards the zero-current branch
    // of both sides of the switch at a sampled event row.
    let switch_at_one = row(&result, 1e-3, "Charge");
    assert!(metric(&switch_at_one, 8) > 0.);
    let switch_at_three = row(&result, 3e-3, "Charge");
    assert!(metric(&switch_at_three, 8).abs() < 1e-13);
    let mut max_error = 0f64;
    for (&t, &storage_power) in result.waves.time().iter().zip(signal(&result, "P_storage")) {
        // At a transition the table reports the right-continuous new topology.
        // The t=1 ms row is the newly closed branch, not the old open state.
        // The event row is right-continuous: at opening the stored voltage is
        // carried unchanged and the branch currents drop to zero. Do not use
        // the pre-event formula at t=3 ms or charge(3ms)!=end_charge.
        let v = if t < 1e-3 {
            0.
        } else if t < 3e-3 {
            12. * (1. - (-(t - 1e-3) / 1e-3).exp())
        } else {
            end_charge
        };
        let cap = row(&result, t, "C");
        let res = row(&result, t, "R");
        let sw = row(&result, t, "Charge");
        let actual = metric(&cap, 6);
        max_error = max_error.max((actual - v).abs());
        if t < 1e-3 {
            near(actual, 0., 1e-13);
            near(metric(&res, 8), 0., 1e-10);
            near(metric(&sw, 8), 0., 1e-10);
            near(storage_power, 0., 1e-13);
        } else if t < 3e-3 {
            let current = (12. - actual) / 1000.;
            // Fine near t=1ms+, where the circuit starts with a 12 mA jump:
            // the declared 50 us grid yields a first-step charging increment
            // of about 1.6e-3 V, within the stated backward-Euler first-order
            // bound. Later steps are BDF2 and much closer.
            near(metric(&res, 8), current, 1e-6);
            near(metric(&sw, 8), current, 1e-6);
            near(storage_power, actual * current, 2e-5);
        } else {
            // After the opening event the solved state is held exactly by
            // the open branch: compare with the known approximate capacitor
            // voltage reached by the declared BDF2 integration, never with
            // the exact continuum end_charge at 1e-11.
            near(actual, end_charge, 2e-2);
            near(metric(&res, 8), 0., 1e-13);
            near(metric(&sw, 8), 0., 1e-11);
            near(storage_power, 0., 1e-15);
        }
    }
    assert!(
        max_error < 2e-2,
        "piecewise charging numerical error {max_error:e}"
    );
    // Right-continuous state at the event sample: compare against the last
    // pre-event output and verify that later samples hold the same voltage.
    let at_open = metric(&row(&result, 0.003, "C"), 6);
    let after_open = metric(&row(&result, 0.0035, "C"), 6);
    let final_v = metric(&row(&result, 0.006, "C"), 6);
    near(after_open, at_open, 1e-11);
    near(at_open, end_charge, 2e-2);
    near(final_v, at_open, 1e-11);
    let value = summary(&result);
    let solver = element(&value, "solver");
    near(number(solver, "switch_events"), 2., 0.);
    near(number(solver, "switch_transitions"), 2., 0.);
    near(ledger(&value, "ideal_absorbed"), 0., 1e-12);
    near(
        number(&value, "final_stored_energy_j"),
        0.5e-6 * end_charge * end_charge,
        0.04 * 1e-6 * end_charge,
    );
    assert!(number(&value, "max_kcl_a") < 1e-10);
    assert!(number(&value, "max_abs_power_balance_w") < 1e-10);
    assert!(number(&value, "max_abs_energy_defect_j") < 1e-7);
    assert!(ledger(&value, "source_delivered") > 0.);
    assert!(ledger(&value, "resistor_absorbed") > 0.);
    near(
        ledger(&value, "source_delivered") - ledger(&value, "resistor_absorbed"),
        ledger(&value, "capacitor_absorbed"),
        1e-9,
    );
}

#[test]
fn rl_switch_holds_inductor_current_at_close_and_open_events() {
    let result = run("time 0.0001 s 0.006 s
ground G
node S
node A
voltage Src S G 12 V
resistor R S A 100 ohm
inductor L A G 0.1 H 0 A
switch Shunt A G schedule open 3 ms closed 5 ms open
");
    let tau = 0.1 / 100.;
    let after_close = 0.12 * (1. - (-3f64).exp());
    let mut max_error = 0f64;
    for &t in result.waves.time() {
        let expected = if t < 3e-3 {
            0.12 * (1. - (-t / tau).exp())
        } else if t < 5e-3 {
            after_close
        } else {
            0.12 + (after_close - 0.12) * (-(t - 5e-3) / tau).exp()
        };
        let l = row(&result, t, "L");
        let i_l = metric(&l, 8);
        max_error = max_error.max((i_l - expected).abs());
        near(i_l, expected, 1e-3);
        let r = row(&result, t, "R");
        if t < 3e-3 {
            near(metric(&r, 8), i_l, 1e-7);
        } else if t < 5e-3 {
            // Switch shorts A to G, so vA=0 and the inductor voltage is zero:
            // IL is held without changing stored energy. The resistor
            // supplies 12/100 A and the shunt carries only their difference.
            near(metric(&r, 8), 0.12, 1e-7);
            near(metric(&r, 6), 12., 1e-10);
            near(
                metric(&row(&result, t, "Shunt"), 8),
                0.12 - after_close,
                1e-3,
            );
        } else {
            near(metric(&r, 8), i_l, 1e-7);
            near(metric(&row(&result, t, "Shunt"), 8), 0., 1e-11);
        }
    }
    assert!(max_error < 1e-3, "RL piecewise error {max_error:e}");
    // Event samples are right-continuous; ideal shorting gives dIL/dt=0
    // and therefore preserves the carried current rather than resetting it.
    let close_i = metric(&row(&result, 0.003, "L"), 8);
    near(close_i, after_close, 1e-3);
    for t in [0.0035, 0.004, 0.0049, 0.005] {
        near(metric(&row(&result, t, "L"), 8), close_i, 1e-10);
    }
    let open_i = metric(&row(&result, 0.005, "L"), 8);
    near(open_i, close_i, 1e-10);
    let final_i = metric(&row(&result, 0.006, "L"), 8);
    near(final_i, 0.12 + (after_close - 0.12) * (-1f64).exp(), 1e-3);
    let value = summary(&result);
    let solver = element(&value, "solver");
    near(number(solver, "switch_events"), 2., 0.);
    near(number(solver, "switch_transitions"), 2., 0.);
    near(
        number(&value, "final_stored_energy_j"),
        0.5 * 0.1 * final_i * final_i,
        1e-10,
    );
    assert!(number(&value, "max_kcl_a") < 1e-10);
    assert!(number(&value, "max_abs_power_balance_w") < 1e-9);
    assert!(number(&value, "max_abs_energy_defect_j") < 3e-6);
    near(
        ledger(&value, "source_delivered") - ledger(&value, "resistor_absorbed"),
        ledger(&value, "inductor_absorbed"),
        1e-8,
    );
}

#[test]
fn scheduled_switch_rejects_invalid_programs_and_unbounded_topology() {
    let circuit = "\
time 0.001 s 0.010 s
ground G
node S
node A
node C
voltage Drive S G 10 V
switch Load S A schedule open PROGRAM
resistor R A C 100 ohm
capacitor C C G 1e-6 F 0 V
";
    let program = |tail: &str| error(&circuit.replace("PROGRAM", tail));
    // Only explicit finite-horizon `initial (time unit state)+` triples are
    // interpreted. No schedule is guessed from a literal fixed state.
    assert!(program("").contains("P_SYNTAX"));
    assert!(program("1 ms").contains("P_SYNTAX"));
    assert!(program("1 ms closed 2 ms").contains("P_SYNTAX"));
    assert!(program("1 ms closed 2 ms open spurious").contains("P_SYNTAX"));
    // State literal, units, powers, and ordering are checked before solving.
    assert!(program("1 ms maybe").contains("P_SWITCH_STATE"));
    assert!(program("1 fortnight closed").contains("P_UNIT"));
    assert!(program("1 ms open").contains("P_SWITCH_SCHEDULE"));
    assert!(program("0 ms closed").contains("P_SWITCH_SCHEDULE"));
    assert!(program("-1 ms closed").contains("P_SWITCH_SCHEDULE"));
    assert!(program("1 ms closed 1 ms open").contains("P_SWITCH_SCHEDULE"));
    assert!(program("2 ms closed 1 ms open").contains("P_SWITCH_SCHEDULE"));
    assert!(program("1 ms closed 11 ms open").contains("P_SWITCH_SCHEDULE"));
    assert!(program("1e308 s closed").contains("P_SWITCH_SCHEDULE"));
    // A scheduled switch is not silently downgraded to an always-open branch
    // in the legacy v1 language: the user must choose the v2 language.
    let legacy = format!(
        "ruat-physics 1\n{}",
        circuit
            .replace("ruat-physics 2\n", "ruat-physics 1\n")
            .replace("PROGRAM", "1 ms closed")
    );
    // This is deliberately parsed directly, without try_run's v2 header.
    let old = Physics::parse(&legacy)
        .and_then(|m| m.simulate())
        .unwrap_err()
        .to_string();
    assert!(old.contains("P_VERSION scheduled switches require ruat-physics 2"));
    // At an opening event the charged capacitor node loses its only reference
    // path; the whole schedule, not merely t=0, must have a valid topology.
    let floating = "\
time 0.0001 s 0.001 s
ground G
node A
node B
voltage Drive A G 10 V
switch Bridge A B schedule closed 0.2 ms open
current Bias B G 1 mA
";
    let message = error(floating);
    assert!(message.contains("P_FLOATING"), "{message}");
    assert!(message.contains("scheduled time"), "{message}");
    assert!(message.contains("B"), "{message}");
    // An initial open switch which closes later cannot be inserted as t=0
    // conductance and thereby create a false initial operating point.
    let delayed = run("\
time 0.0001 s 0.001 s
ground G
node A
node C
capacitor C C G 1e-6 F 1 V
resistor R C A 1 kohm
switch Connect A G schedule open 0.2 ms closed
");
    near(metric(&row(&delayed, 0., "C"), 6), 1., 1e-12);
    near(metric(&row(&delayed, 0., "Connect"), 8), 0., 1e-12);
    near(metric(&row(&delayed, 0.0001, "C"), 6), 1., 1e-12);
    near(metric(&row(&delayed, 0.0002, "C"), 6), 1., 1e-12);
    near(metric(&node(&delayed, 0.0002, "A"), 6), 0., 1e-12);
    near(metric(&row(&delayed, 0.0002, "R"), 6), 1., 1e-12);
    let closed = row(&delayed, 0.0002, "Connect");
    near(metric(&closed, 6), 0., 1e-12);
    near(
        metric(&closed, 6),
        metric(&row(&delayed, 0.0002, "R"), 6) - metric(&row(&delayed, 0.0002, "C"), 6),
        1e-12,
    );
    near(
        metric(&closed, 8),
        -metric(&row(&delayed, 0.0002, "C"), 8),
        1e-12,
    );
}

#[test]
fn scheduled_switch_transition_limits_are_reported_not_truncated() {
    // The source-line cap bounds a single declaration to fewer than the
    // nominal per-switch transition limit. Reject such a line explicitly
    // instead of silently truncating its event list.
    let mut program = String::new();
    let mut state = "open";
    for index in 1..=129 {
        program.push_str(&format!("{} us {state} ", index));
        state = if state == "open" { "closed" } else { "open" };
    }
    let too_many = format!(
        "\
time 0.001 s 0.003 s
ground G
node S
node C
resistor R S C 100 ohm
capacitor C C G 1e-6 F 0 V
resistor Load C G 1 kohm
switch Bypass C G schedule open {program}
"
    );
    let message = error(&too_many);
    assert!(
        message.contains("P_LIMIT line exceeds 1024 bytes"),
        "{message}"
    );
    // Two 64-event switches are individually legal and their coincident event
    // instants are coalesced into one output boundary. Both physical branches
    // still contribute one transition each to the diagnostic total.
    let one = {
        let mut s = String::new();
        let mut state = "closed";
        for index in 1..=64 {
            s.push_str(&format!("{} us {state} ", index));
            state = if state == "closed" { "open" } else { "closed" };
        }
        s
    };
    let two = format!(
        "\
time 0.001 s 0.065 s
ground G
node A
node B
resistor R A B 10 ohm
capacitor CA A G 1e-6 F 0 V
capacitor CB B G 1e-6 F 0 V
resistor Load A G 1 kohm
resistor Leak B G 1 kohm
switch S1 A G schedule open {one}
switch S2 B G schedule open {one}
"
    );
    // Closing the ideal contacts directly across the held capacitor voltages
    // makes their event-instant branch currents indeterminate, even at 0 V.
    let rejection = error(&two);
    assert!(rejection.contains("non-unique"), "{rejection}");
    // Series contact resistances separate those equations; event counting
    // is still exercised on all 64 simultaneous transitions, same schedule.
    let determinate = two
        .replace(
            "switch S1 A G",
            "node X1\nresistor Contact1 A X1 1 ohm\nswitch S1 X1 G",
        )
        .replace(
            "switch S2 B G",
            "node X2\nresistor Contact2 B X2 1 ohm\nswitch S2 X2 G",
        );
    let run = run(&determinate);
    let value = summary(&run);
    let solver = element(&value, "solver");
    near(number(solver, "switch_events"), 64., 0.);
    near(number(solver, "switch_transitions"), 128., 0.);
    assert!(run.waves.time().iter().any(|t| (t - 0.064).abs() < 1e-12));
    // The global cap is shared by all scheduled switches and is enforced
    // before simulation; per-switch limits alone are not the total budget.
    let many = "\
time 0.001 s 0.005 s
ground G
node A
resistor Load A G 1 kohm
";
    // Sixteen scheduled switches are allowed. Give each 65 transitions, so
    // the shared total is 1040 > 1024 even though every single switch meets
    // its individual quota and every line meets the source-line cap.
    let mut longer = String::new();
    let mut state = "closed";
    for index in 1..=65 {
        longer.push_str(&format!("{index} us {state} "));
        state = if state == "closed" { "open" } else { "closed" };
    }
    let numbered = (0..16)
        .map(|index| format!("switch Bypass{index} A G schedule open {longer}"))
        .collect::<Vec<_>>()
        .join("\n");
    let message = error(&(many.to_owned() + &numbered));
    assert!(
        message.contains("P_LIMIT at most 1024 scheduled switch transitions"),
        "{message}"
    );
}
fn error(deck: &str) -> String {
    match try_run(deck) {
        Ok(_) => panic!("expected rejection:\n{deck}"),
        Err(error) => error,
    }
}

#[test]
fn simultaneous_switch_swap_is_right_continuous_and_input_order_independent() {
    let head = "time 0.2 ms 2 ms
ground G
node Supply
node A
node B
voltage Drive Supply G 2 V
resistor RA A G 1000 ohm
resistor RB B G 1000 ohm
";
    let a = "switch ToA Supply A schedule closed 1.1 ms open\n";
    let b = "switch ToB Supply B schedule open 1.1 ms closed\n";
    let first = run(&format!("{head}{a}{b}"));
    let reversed = run(&format!("{head}{b}{a}"));
    assert_eq!(first.audit_csv(), reversed.audit_csv());
    assert_eq!(first.waves.time(), reversed.waves.time());
    let result = summary(&first);
    let solver = element(&result, "solver");
    near(number(solver, "switch_events"), 1., 0.);
    near(number(solver, "switch_transitions"), 2., 0.);
    for (at, va, vb) in [(0.0008, 2., 0.), (0.0011, 0., 2.), (0.0012, 0., 2.)] {
        near(metric(&node(&first, at, "A"), 6), va, 1e-12);
        near(metric(&node(&first, at, "B"), 6), vb, 1e-12);
        near(metric(&row(&first, at, "ToA"), 8), va / 1000., 1e-13);
        near(metric(&row(&first, at, "ToB"), 8), vb / 1000., 1e-13);
        near(metric(&row(&first, at, "Drive"), 8), -0.002, 1e-13);
    }
}
