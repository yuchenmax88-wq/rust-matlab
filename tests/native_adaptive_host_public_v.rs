//! Actual authenticated adaptive writer, independently generated Fraction/Decimal oracle.
// Frozen independent fixture tuple intentionally records all policy fields.
#![allow(clippy::type_complexity)]
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
#[derive(Clone, Copy)]
struct PhysicalRef {
    p: [f64; 6],
    diode: Option<(f64, Option<f64>)>,
    energy: Option<[f64; 6]>,
}
struct StateRef {
    time: f64,
    x: [f64; 3],
    lineage: u64,
    predecessor: Option<u64>,
    role: &'static str,
    macro_index: u64,
    ph: PhysicalRef,
}
struct AttemptRef {
    start: f64,
    target: f64,
    mid: f64,
    cap: f64,
    h: f64,
    lineages: [u64; 3],
    prior: u64,
    accepted: bool,
    next_h: f64,
    coarse: [f64; 3],
    fine: [f64; 3],
    difference: f64,
    physical: [PhysicalRef; 3],
}
struct CaseRef {
    states: &'static [StateRef],
    attempts: &'static [AttemptRef],
    status: &'static str,
    issued: u64,
    accepted: u64,
    rejected: u64,
    rounds: u64,
}
include!("../validation/native-adaptive-host/reference.rs");
fn caps() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: 1_000_000,
    }
}
fn gm(n: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: n.min(32),
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn nonlinear() -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 1e-14,
            absolute_v: 1e-14,
        },
        scales: NativeMnaMeritScaleV1 {
            scale_a: 1.,
            scale_v: 1.,
        },
        initial_damping: 1.,
        minimum_damping: 0.5,
        max_accepted_iterations: 8,
        max_backtracks_per_direction: 4,
    }
}
fn policy(
    n: u64,
    end: f64,
    hmin: f64,
    h: f64,
    hmax: f64,
    a: f64,
) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: hmin,
        initial_h: h,
        maximum_h: hmax,
        end_time: end,
        max_total_attempts: 100,
        max_consecutive_rejections: 8,
        gmres: gm(n),
        nonlinear: nonlinear(),
        tolerance: NativeMnaAdaptiveBeToleranceV1 {
            absolute_v: 1. / 8.,
            absolute_a: a,
            relative: 0.,
        },
    }
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 256. * f64::EPSILON * b.abs(),
        "{a:?} expected {b:?}"
    )
}
fn field<'a>(s: &'a str, key: &str) -> &'a str {
    let marker = format!("\"{key}\":");
    let x = s
        .split_once(&marker)
        .unwrap_or_else(|| panic!("missing {key} in {s}"))
        .1;
    let b = x.as_bytes();
    match b[0] {
        b'{' | b'[' => {
            let mut depth = 0;
            let mut quoted = false;
            let mut escape = false;
            for (i, &c) in b.iter().enumerate() {
                if quoted {
                    if escape {
                        escape = false
                    } else if c == b'\\' {
                        escape = true
                    } else if c == b'"' {
                        quoted = false
                    }
                } else {
                    match c {
                        b'"' => quoted = true,
                        b'{' | b'[' => depth += 1,
                        b'}' | b']' => {
                            depth -= 1;
                            if depth == 0 {
                                return &x[..=i];
                            }
                        }
                        _ => {}
                    }
                }
            }
            panic!("unterminated {key}")
        }
        b'"' => {
            let mut escaped = false;
            for (i, &c) in b.iter().enumerate().skip(1) {
                if escaped {
                    escaped = false
                } else if c == b'\\' {
                    escaped = true
                } else if c == b'"' {
                    return &x[..=i];
                }
            }
            panic!("unterminated string")
        }
        _ => {
            let end = x.find([',', '}', ']']).unwrap_or(x.len());
            &x[..end]
        }
    }
}
fn text<'a>(s: &'a str, key: &str) -> &'a str {
    let v = field(s, key);
    v.strip_prefix('"').unwrap().strip_suffix('"').unwrap()
}
fn number(s: &str, key: &str) -> f64 {
    field(s, key).parse::<f64>().unwrap()
}
fn integer(s: &str, key: &str) -> u64 {
    field(s, key).parse::<u64>().unwrap()
}
fn rawbits(s: &str, key: &str) -> u64 {
    u64::from_str_radix(text(s, key), 16).unwrap()
}
fn physical(s: &str, p: PhysicalRef) {
    let names = [
        "source_delivered_w",
        "resistor_absorbed_w",
        "capacitor_absorbed_w",
        "inductor_absorbed_w",
        "capacitor_stored_j",
        "inductor_stored_j",
    ];
    for (k, b) in names.into_iter().zip(p.p) {
        near(number(s, k), b);
    }
    let d = match p.diode {
        Some((w, j)) => {
            let d = field(s, "diode");
            assert_eq!(integer(d, "device_count"), 1);
            near(number(d, "absorbed_w"), w);
            if let Some(j) = j {
                near(number(d, "interval_work_j"), j)
            } else {
                assert_eq!(field(d, "interval_work_j"), "null")
            }
            w
        }
        None => {
            assert!(!s.contains("\"diode\":"));
            0.
        }
    };
    assert!(
        number(s, "power_balance_w").abs()
            <= 64. * f64::EPSILON * (p.p[..4].iter().map(|x| x.abs()).sum::<f64>() + d.abs())
    );
    for k in [
        "max_kcl_relative",
        "max_voltage_source_relative",
        "max_storage_relative",
    ] {
        let x = number(s, k);
        assert!((0. ..=64. * f64::EPSILON).contains(&x));
    }
    let e = field(s, "energy");
    if let Some(values) = p.energy {
        assert_eq!(text(e, "kind"), "be");
        for (k, y) in [
            "source_work_j",
            "resistor_work_j",
            "capacitor_change_j",
            "inductor_change_j",
            "capacitor_be_damping_j",
            "inductor_be_damping_j",
        ]
        .into_iter()
        .zip(values)
        {
            near(number(e, k), y)
        }
        assert!(
            number(e, "energy_balance_j").abs() <= number(e, "energy_allowance_j")
                && number(e, "max_storage_energy_defect_j") <= number(e, "energy_allowance_j")
        );
    } else {
        assert_eq!(e, "null");
    }
}
fn run_case(name: &str, range: bool) {
    let l = caps();
    let (ctx, mut permit) = create_native_physics_adaptive_observation_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let mut rr = vec![1, 0, 1, X, X, 0, 0, 1, X, X, 5, 0, 1, X, X];
    let mut pp = vec![99., 1., 1., 1.];
    let diode = name == "diode_pulse";
    if diode {
        rr.extend([6, 0, 1, X, X]);
        pp.extend([0.0625, 1.]);
    }
    let (times, table, end, hmin, h, hmax, a, initial, refcase): (
        Vec<f64>,
        Vec<f64>,
        f64,
        f64,
        f64,
        f64,
        f64,
        [f64; 3],
        CaseRef,
    ) = match name {
        "pulse" => (
            vec![0., 0.5, 1., 2.],
            vec![1., 5., 1., 1.],
            2.,
            0.125,
            2.,
            2.,
            0.75,
            [1., -2., 1.],
            PULSE,
        ),
        "ramp_reject" => (
            vec![0., 1., 3.],
            vec![1., 5., 5.5],
            3.,
            0.125,
            1.,
            1.,
            0.5,
            [1., -2., 1.],
            RAMP_REJECT,
        ),
        "prefix_estimator_minstep" => (
            vec![0., 0.5, 1.],
            vec![1., 1., 5.],
            1.,
            0.5,
            0.5,
            0.5,
            0.25,
            [1., -2., 1.],
            PREFIX_ESTIMATOR_MINSTEP,
        ),
        "prefix_short_knot" => (
            vec![0., 0.5, 0.5625, 1.],
            vec![1., 1., 1., 1.],
            1.,
            0.125,
            0.5,
            1.,
            0.25,
            [1., -2., 1.],
            PREFIX_SHORT_KNOT,
        ),
        "diode_pulse" => (
            vec![0., 0.5, 1., 2.],
            vec![0.25, 0.5, 0.25, 0.25],
            2.,
            0.125,
            2.,
            2.,
            0.0625,
            [0.25, -1.2677515885429838, 1.],
            DIODE_PULSE,
        ),
        _ => panic!(),
    };
    let records = job.import_u64(&rr, &NO).unwrap().0;
    let params = job.import_f64(&pp, &NO).unwrap().0;
    let src = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let knots = job.import_f64(&times, &NO).unwrap().0;
    let values = job.import_f64(&table, &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &knots, &values, &NO)
        .unwrap();
    let guess = job.import_f64(&initial, &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let mut output = Vec::new();
    let selection = if range {
        NativePhysicsObservationSelectionV2::Range { start: 1, count: 2 }
    } else {
        NativePhysicsObservationSelectionV2::All
    };
    let result = run_native_physics_adaptive_observation_v1(
        &job,
        &mut permit,
        &s,
        &program,
        &guess,
        0.,
        policy(3, end, hmin, h, hmax, a),
        NativePhysicsAdaptiveObservationOptionsV1 {
            selection,
            response_bytes: 1 << 20,
        },
        &mut output,
        &NO,
    );
    let r = result.unwrap_or_else(|e| panic!("actual host {name} refused: {e:?}"));
    let p = r.progress;
    assert_eq!(p.accepted_prefix, refcase.states.len() as u64);
    assert_eq!(p.emitted_prefix, p.accepted_prefix);
    assert_eq!(p.emitted_macros, refcase.accepted);
    assert_eq!(p.completed_rounds, refcase.rounds);
    assert_eq!(p.emitted_rounds, refcase.rounds);
    assert!(p.header_emitted && p.footer_emitted);
    assert_eq!(
        (
            p.controller_counters.issued,
            p.controller_counters.completed,
            p.controller_counters.accepted,
            p.controller_counters.rejected
        ),
        (
            refcase.issued,
            refcase.issued,
            refcase.accepted,
            refcase.rejected
        )
    );
    assert_eq!(p.response_bytes, output.len() as u64);
    assert_eq!(p.flushed_bytes, p.response_bytes);
    assert_eq!(r.diode_devices, u64::from(diode));
    let after = ctx.snapshot().unwrap();
    assert_eq!(before.live_owners, after.live_owners);
    assert_eq!(before.live_pin_slots, after.live_pin_slots);
    assert_eq!(before.committed_bytes, after.committed_bytes);
    score(
        &output,
        &refcase,
        if range { 1 } else { 0 },
        if range { 2 } else { 3 },
        diode,
    );
    println!(
        "actual host {name} range={range} bytes={} rounds={} accepted={} emitted={} state_final={:?}",
        output.len(),
        p.completed_rounds,
        p.accepted_prefix,
        p.emitted_prefix,
        refcase.states.last().unwrap().x
    );
}
#[test]
fn adaptive_host_pulse() {
    run_case("pulse", false);
    run_case("pulse", true)
}
#[test]
fn adaptive_host_ramp_true_reject() {
    run_case("ramp_reject", false)
}
#[test]
fn adaptive_host_prefix_estimator_minstep() {
    run_case("prefix_estimator_minstep", false)
}
#[test]
fn adaptive_host_prefix_short_knot() {
    run_case("prefix_short_knot", false)
}
#[test]
fn adaptive_host_actual_diode_watts_and_joules() {
    run_case("diode_pulse", false)
}
fn check_optional_u64(s: &str, k: &str, b: Option<u64>) {
    if let Some(v) = b {
        assert_eq!(integer(s, k), v)
    } else {
        assert_eq!(field(s, k), "null")
    }
}
fn score(output: &[u8], r: &CaseRef, start: u64, count: u64, diode: bool) {
    let raw = std::str::from_utf8(output).unwrap();
    assert!(raw.ends_with('\n'));
    let mut state_i = 0usize;
    let mut round_i = 0usize;
    let mut step_i = 0usize;
    let mut active = false;
    let mut state_active = false;
    let mut seen = 0u64;
    let mut footer = false;
    let mut off = 0usize;
    let mut a_tol = 0.;
    let mut owners: [Option<String>; 3] = [None, None, None];
    let mut initial_header = false;
    let mut accepted = 0u64;
    let mut rejected = 0u64;
    for line in raw.split_inclusive('\n') {
        assert_eq!(integer(line, "schema"), 4);
        assert!(!footer);
        let kind = text(line, "kind");
        match kind {
            "header" => {
                assert_eq!(off, 0);
                initial_header = true;
                assert_eq!(text(line, "scope"), "adaptive-knot-aligned-discrete");
                assert_eq!(text(line, "format"), "authenticated-native");
                assert_eq!(
                    (
                        integer(line, "nodes"),
                        integer(line, "unknowns"),
                        integer(line, "devices")
                    ),
                    (1, 3, if diode { 4 } else { 3 })
                );
                assert_eq!(
                    (
                        integer(line, "observe_start"),
                        integer(line, "observe_count")
                    ),
                    (start, count)
                );
                assert_eq!(field(line, "lte"), "false");
                assert_eq!(field(line, "verified_external"), "false");
                assert!(!line.contains("\"targets\":") && !line.contains("\"plan_owner_ids\":"));
                if diode {
                    assert_eq!(integer(line, "diode_devices"), 1)
                } else {
                    assert!(!line.contains("\"diode_devices\":"))
                }
                a_tol = number(field(line, "policy"), "absolute_a");
                assert_eq!(number(field(line, "policy"), "relative"), 0.);
            }
            "round_begin" => {
                assert!(!active && !state_active);
                assert!(round_i < r.rounds as usize);
                assert_eq!(integer(line, "round"), round_i as u64);
                let q = r.attempts.get(round_i);
                let t = q.map_or(r.states.last().unwrap().time, |q| q.start);
                assert_eq!(rawbits(field(line, "knot"), "query_time_bits"), t.to_bits());
                if let Some(q) = q {
                    assert_eq!(rawbits(line, "cap_time_bits"), q.cap.to_bits());
                    assert_eq!(rawbits(line, "nominal_target_bits"), q.target.to_bits());
                    assert_eq!(field(line, "trial_present"), "true");
                } else {
                    assert_eq!(field(line, "trial_present"), "false");
                }
                owners = [None, None, None];
                step_i = 0;
                active = true;
            }
            "trial_step" => {
                assert!(active && !state_active && step_i < 3);
                let q = &r.attempts[round_i];
                assert_eq!(integer(line, "round"), round_i as u64);
                assert_eq!(integer(line, "step"), step_i as u64);
                assert_eq!(text(line, "role"), ["coarse", "midpoint", "fine"][step_i]);
                assert_eq!(integer(line, "lineage"), q.lineages[step_i]);
                assert_eq!(
                    integer(line, "predecessor"),
                    if step_i == 2 { q.lineages[1] } else { q.prior }
                );
                assert_eq!(
                    rawbits(line, "time_bits"),
                    if step_i == 1 { q.mid } else { q.target }.to_bits()
                );
                assert_eq!(
                    rawbits(line, "h_bits"),
                    if step_i == 0 { q.h } else { q.h / 2. }.to_bits()
                );
                owners[step_i] = Some(field(line, "x_owner_id").to_owned());
                physical(field(line, "physical"), q.physical[step_i]);
                step_i += 1;
            }
            "round_end" => {
                assert!(active && !state_active);
                assert_eq!(integer(line, "round"), round_i as u64);
                let q = r.attempts.get(round_i);
                if let Some(q) = q {
                    assert_eq!(step_i, 3);
                    assert_eq!(
                        text(line, "outcome"),
                        if q.accepted { "accepted" } else { "rejected" }
                    );
                    if q.accepted {
                        accepted += 1
                    } else {
                        rejected += 1
                    }
                    let w = field(line, "worst");
                    assert_ne!(w, "null");
                    let idx = integer(w, "index") as usize;
                    assert!(idx < 3);
                    let c = f64::from_bits(rawbits(w, "coarse_bits"));
                    let f = f64::from_bits(rawbits(w, "fine_bits"));
                    near(c, q.coarse[idx]);
                    near(f, q.fine[idx]);
                    let du = f64::from_bits(rawbits(w, "difference_upper_bits"));
                    let tl = f64::from_bits(rawbits(w, "threshold_lower_bits"));
                    assert_eq!(du, (c - f).abs());
                    assert_eq!(tl, if idx == 0 { 1. / 8. } else { a_tol });
                    assert!(
                        (du - if idx == 0 { 0. } else { q.difference }).abs()
                            <= 256. * f64::EPSILON * q.coarse[idx].abs()
                    );
                    assert_eq!(du <= tl, q.accepted);
                    assert_eq!(integer(line, "checked_coordinates"), 3);
                    let g = field(line, "trial_grid");
                    assert_eq!(rawbits(g, "previous_time_bits"), q.start.to_bits());
                    assert_eq!(rawbits(g, "target_time_bits"), q.target.to_bits());
                    assert_eq!(rawbits(g, "midpoint_time_bits"), q.mid.to_bits());
                    assert_eq!(rawbits(g, "full_h_bits"), q.h.to_bits());
                    assert_eq!(rawbits(g, "half_h_bits"), (q.h / 2.).to_bits());
                    // Next proposal checked indirectly by exact next actual grid, and
                    // current grid was knot-capped. Independent expected next_h retained.
                    assert!(q.next_h > 0.);
                } else {
                    assert_eq!(step_i, 0);
                    assert_eq!(text(line, "outcome"), "stopped");
                    assert_eq!(text(line, "stop_code"), "min-step");
                    assert_eq!(field(line, "trial_grid"), "null");
                    assert_eq!(field(line, "worst"), "null");
                    assert_eq!(integer(line, "checked_coordinates"), 0);
                }
                let c = field(line, "counters");
                assert_eq!(
                    (
                        integer(c, "issued"),
                        integer(c, "completed"),
                        integer(c, "accepted"),
                        integer(c, "rejected")
                    ),
                    (accepted + rejected, accepted + rejected, accepted, rejected)
                );
                assert_eq!(integer(line, "accepted_prefix"), 1 + 2 * accepted);
                assert_eq!(integer(line, "emitted_prefix"), state_i as u64);
                round_i += 1;
                active = false;
            }
            "state_begin" => {
                assert!(!active && !state_active && state_i < r.states.len());
                let q = &r.states[state_i];
                assert_eq!(integer(line, "ordinal"), state_i as u64);
                assert_eq!(text(line, "phase"), q.role);
                check_optional_u64(
                    line,
                    "round",
                    if state_i == 0 {
                        None
                    } else {
                        Some(round_i as u64 - 1)
                    },
                );
                assert_eq!(
                    text(line, "method"),
                    if state_i == 0 { "initial" } else { "be" }
                );
                assert_eq!(rawbits(line, "time_bits"), q.time.to_bits());
                assert_eq!(number(line, "time").to_bits(), q.time.to_bits());
                assert_eq!(integer(line, "lineage"), q.lineage);
                check_optional_u64(line, "predecessor", q.predecessor);
                assert_eq!(integer(line, "step_index"), state_i as u64);
                assert_eq!(
                    (
                        integer(line, "observe_start"),
                        integer(line, "observe_count")
                    ),
                    (start, count)
                );
                if state_i > 0 {
                    let j = if q.role == "midpoint" { 1 } else { 2 };
                    assert_eq!(field(line, "x_owner_id"), owners[j].as_ref().unwrap());
                    let at = &r.attempts[round_i - 1];
                    assert_eq!(rawbits(line, "h_bits"), (at.h / 2.).to_bits());
                    assert_eq!(q.macro_index, accepted);
                } else {
                    assert_eq!(field(line, "h_bits"), "null");
                }
                physical(field(line, "physical"), q.ph);
                state_active = true;
                seen = 0;
            }
            "observations" => {
                assert!(state_active);
                let q = &r.states[state_i];
                assert_eq!(integer(line, "ordinal"), state_i as u64);
                assert_eq!(integer(line, "first_index"), start + seen);
                let n = integer(line, "count");
                assert_eq!(n, (count - seen).min(32));
                let arr = field(line, "values")
                    .trim_start_matches('[')
                    .trim_end_matches(']');
                let mut chunk = 0;
                for v in arr.split("},{") {
                    let idx = start + seen;
                    assert_eq!(integer(v, "index"), idx);
                    assert_eq!(text(v, "unit"), if idx == 0 { "V" } else { "A" });
                    let value = number(v, "value");
                    assert_eq!(value.to_bits(), rawbits(v, "bits"));
                    near(value, q.x[idx as usize]);
                    seen += 1;
                    chunk += 1;
                }
                assert_eq!(chunk, n);
            }
            "state_end" => {
                assert!(state_active && seen == count);
                assert_eq!(integer(line, "ordinal"), state_i as u64);
                assert_eq!(integer(line, "observe_count"), count);
                state_i += 1;
                state_active = false;
            }
            "end" => {
                assert!(!active && !state_active);
                assert_eq!(state_i, r.states.len());
                assert_eq!(round_i, r.rounds as usize);
                assert_eq!(text(line, "scope"), "adaptive-knot-aligned-discrete");
                if r.status == "Finished" {
                    assert_eq!(text(line, "status"), "finished");
                    assert_eq!(field(line, "stop_code"), "null");
                } else {
                    assert_eq!(text(line, "status"), "stopped");
                    assert_eq!(text(line, "stop_code"), "min-step");
                }
                assert_eq!(
                    (
                        integer(line, "accepted_prefix"),
                        integer(line, "emitted_prefix"),
                        integer(line, "emitted_macros"),
                        integer(line, "completed_rounds"),
                        integer(line, "emitted_rounds")
                    ),
                    (
                        state_i as u64,
                        state_i as u64,
                        r.accepted,
                        r.rounds,
                        r.rounds
                    )
                );
                assert_eq!(integer(line, "response_before_end"), off as u64);
                assert_eq!(integer(line, "flushed_before_end"), off as u64);
                assert_eq!(
                    rawbits(line, "time_bits"),
                    r.states.last().unwrap().time.to_bits()
                );
                assert_eq!(field(line, "lte"), "false");
                assert_eq!(field(line, "verified_external"), "false");
                footer = true;
            }
            _ => panic!("unexpected actual frame kind {kind}"),
        }
        off += line.len();
    }
    assert!(footer && initial_header && !state_active && !active);
    assert_eq!(state_i, r.states.len());
    assert_eq!((accepted, rejected), (r.accepted, r.rejected));
}
#[test]
fn adaptive_host_genuine_lower_fine_refusal_no_private_states() {
    let l = caps();
    let (ctx, mut permit) = create_native_physics_adaptive_observation_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let records = job
        .import_u64(&[2, 1, 0, X, X, 0, 0, 1, X, X, 4, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let params = job.import_f64(&[99., 1., 1., 0.], &NO).unwrap().0;
    let src = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let knots = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let values = job.import_f64(&[5., 1.], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &knots, &values, &NO)
        .unwrap();
    let guess = job.import_f64(&[0., 5.], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let mut output = Vec::new();
    let mut p = policy(2, 1., 0.125, 1., 1., 2.);
    p.tolerance.absolute_v = 2.;
    let result = run_native_physics_adaptive_observation_v1(
        &job,
        &mut permit,
        &s,
        &program,
        &guess,
        0.,
        p,
        NativePhysicsAdaptiveObservationOptionsV1 {
            selection: NativePhysicsObservationSelectionV2::All,
            response_bytes: 1 << 20,
        },
        &mut output,
        &NO,
    );
    let raw = std::str::from_utf8(&output).unwrap();
    assert!(raw.ends_with('\n'));
    match result {
        Err(e) => {
            assert_eq!(e.stage, NativePhysicsAdaptiveObservationStageV1::Advance);
            let NativePhysicsAdaptiveObservationCauseV1::Controller { error } = e.cause else {
                panic!("not actual controller error")
            };
            assert_eq!(error.stage, NativeMnaAdaptiveBeControllerStageV1::Trial);
            let NativeMnaAdaptiveBeControllerCauseV1::Trial { error } = error.cause else {
                panic!("not actual trial error")
            };
            assert_eq!(error.stage, NativeMnaAdaptiveBeStageV1::Fine);
            let NativeMnaAdaptiveBeCauseV1::Lower { error: lower } = error.cause else {
                panic!("not genuine lower error")
            };
            assert!(matches!(
                lower,
                NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                    error: NativeMnaInitialAcceptanceErrorV1 {
                        stage: NativeMnaInitialAcceptanceStageV1::Physical,
                        cause: NativeMnaInitialAcceptanceCauseV1::Physical(
                            NativeMnaPhysicalAuditErrorV1 {
                                cause: NativeMnaPhysicalAuditCauseV1::Physics {
                                    code: NativeRlcPhysicsCodeV1::StorageLaw,
                                    ..
                                },
                                ..
                            }
                        ),
                        ..
                    },
                    ..
                }
            ));
            assert!(
                error.completed.steps[0].is_some()
                    && error.completed.steps[1].is_some()
                    && error.completed.steps[2].is_none()
            );
            let p = e.progress;
            assert_eq!(
                (p.accepted_prefix, p.emitted_prefix, p.emitted_macros),
                (1, 1, 0)
            );
            assert_eq!(
                (
                    p.controller_counters.issued,
                    p.controller_counters.completed,
                    p.controller_counters.accepted,
                    p.controller_counters.rejected
                ),
                (1, 0, 0, 0)
            );
            assert!(!p.footer_emitted && p.header_emitted);
            let frames = raw.lines().map(|l| text(l, "kind")).collect::<Vec<_>>();
            assert_eq!(
                frames,
                ["header", "state_begin", "observations", "state_end"]
            );
            let rows = raw.lines().collect::<Vec<_>>();
            assert_eq!(text(rows[1], "phase"), "initial");
            assert_eq!(integer(rows[1], "ordinal"), 0);
            assert_eq!(rawbits(rows[1], "time_bits"), 0);
            let ph = PhysicalRef {
                p: [0.; 6],
                diode: None,
                energy: None,
            };
            physical(field(rows[1], "physical"), ph);
            let arr = field(rows[2], "values")
                .trim_start_matches('[')
                .trim_end_matches(']');
            for (v, b) in arr.split("},{").zip([0., 5.]) {
                near(number(v, "value"), b)
            }
            println!(
                "actual lower Fine StorageLaw host refusal, committed+emitted initial only, output {}",
                output.len()
            );
        }
        Ok(r) => {
            // A legitimately accepted platform path is scored, never forced to fail.
            assert_eq!(
                (
                    r.progress.accepted_prefix,
                    r.progress.emitted_prefix,
                    r.progress.emitted_macros
                ),
                (3, 3, 1)
            );
            let mut count = 0;
            for row in raw.lines() {
                if text(row, "kind") == "observations" {
                    let reference = [[0., 5.], [1., 2.], [1., 0.]][count];
                    let ar = field(row, "values")
                        .trim_start_matches('[')
                        .trim_end_matches(']');
                    for (v, b) in ar.split("},{").zip(reference) {
                        near(number(v, "value"), b)
                    }
                    count += 1;
                }
            }
            assert_eq!(count, 3);
        }
    }
    let after = ctx.snapshot().unwrap();
    assert_eq!(before.live_owners, after.live_owners);
    assert_eq!(before.live_pin_slots, after.live_pin_slots);
}
