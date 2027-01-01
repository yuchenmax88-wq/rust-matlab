//! N5b1b1 independent direct zero conductance diagnostics; no accepted open state.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type IC = NativeMnaInputCodeV1;
type IM = NativeMnaEvaluationMethodV1;
type Mode<'j> = NativeMnaEvaluationModeV1<'j>;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 512 << 20,
        work_credits: 2_000_000_000,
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
fn policy() -> NativeMnaNonlinearPolicyV1 {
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
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 64. * f64::EPSILON * b.abs().max(1.),
        "{a:?} != {b:?}"
    );
}
fn ph(p: NativeMnaPhysicalReceiptV1, w: [f64; 6]) {
    for (a, b) in [
        p.source_delivered_w,
        p.resistor_absorbed_w,
        p.capacitor_absorbed_w,
        p.inductor_absorbed_w,
        p.capacitor_stored_j,
        p.inductor_stored_j,
    ]
    .into_iter()
    .zip(w)
    {
        near(a, b);
    }
    assert!(
        p.max_kcl_relative <= 64. * f64::EPSILON
            && p.max_storage_relative <= 64. * f64::EPSILON
            && p.max_voltage_source_relative <= 64. * f64::EPSILON
    );
    assert!(
        p.power_balance_w.abs() <= 64. * f64::EPSILON * w[..4].iter().map(|x| x.abs()).sum::<f64>()
    );
}
type Method = NativeMnaEvaluationMethodV1;
type Outcome = NativeMnaVoltageGaugeOutcomeV1;
type Receipt = NativeMnaVoltageGaugeReceiptV1;
struct Case {
    name: &'static str,
    n: u64,
    mode: Method,
    t: &'static [u64],
    p: &'static [f64],
    unknowns: u64,
    records: u64,
    open: u64,
    edges: u64,
    merged: u64,
    checked: u64,
    ground: u64,
    node: Option<u64>,
    component: Option<u64>,
}
include!("../validation/native-mna-voltage-gauge-v/reference.rs");
fn plain() -> ResourceContextV1 {
    let l = limits();
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap()
}
fn clean(
    before: ResourceContextSnapshotV1,
    after: ResourceContextSnapshotV1,
    rc: &Receipt,
    n: u64,
) {
    let m = n + 1;
    assert_eq!(rc.requested_bytes, [u128::from(8 * m), u128::from(m)]);
    let p = rc.actual_capacity_bytes[0].unwrap();
    let r = rc.actual_capacity_bytes[1].unwrap();
    assert!(p >= 8 * m && r >= m);
    assert!(after.peak_resident_bytes >= before.committed_bytes + p + r);
    assert_eq!(after.live_owners, before.live_owners);
    assert_eq!(after.live_pin_slots, before.live_pin_slots);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(after.committed_bytes, before.committed_bytes);
    assert_eq!(after.pending_bytes, before.pending_bytes);
    assert_eq!(after.payload_spent, before.payload_spent);
    assert_eq!(after.accepted_allocations, before.accepted_allocations + 2);
    assert_eq!(after.work_spent, before.work_spent + rc.work.prepaid);
    assert_eq!(
        rc.work.prepaid,
        rc.work.authorized + u128::from(rc.work.unused)
    );
    assert_eq!(rc.work.barriers, 2);
}
#[inline(never)]
fn graph_case(c: &Case) {
    let ctx = plain();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(c.t, &NO).unwrap().0;
    let p = j.import_f64(c.p, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(c.n, &t, &p, &NO).unwrap();
    assert_eq!(
        src.receipt().descriptor.has_open_conductance,
        c.open > 0,
        "{}",
        c.name
    );
    assert_eq!(src.receipt().descriptor.unknowns, c.unknowns);
    assert_eq!(
        src.receipt().descriptor.source_owner_ids,
        [t.owner_id(), p.owner_id()]
    );
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&vec![0.; c.unknowns as usize], &NO).unwrap().0;
    let mode = match c.mode {
        Method::Static => Mode::Static,
        Method::Initial => Mode::Initial,
        Method::BackwardEuler => Mode::BackwardEuler {
            h: 1.,
            previous: &x,
        },
        Method::Bdf2 => Mode::Bdf2 {
            h: 1.,
            previous_h: 1.,
            previous: &x,
            older: &x,
        },
        Method::Event => Mode::Event { previous: &x },
    };
    let e = j.evaluate_native_mna_mode_v1(&s, &x, mode, &NO).unwrap();
    let descriptor = e.receipt().descriptor;
    assert_eq!(
        e.residual().as_slice(),
        vec![0.; c.unknowns as usize],
        "{}",
        c.name
    );
    let fp = e.residual().as_slice().to_vec();
    let jp = e.jacobian_values().as_slice().to_vec();
    let before = ctx.snapshot().unwrap();
    let rc = j.diagnose_native_mna_voltage_gauge_v1(&e, &NO).unwrap();
    let outcome = match c.node {
        None => Outcome::Referenced {
            ground_root: c.ground,
        },
        Some(node) => Outcome::Floating {
            node,
            component_root: c.component.unwrap(),
            ground_root: c.ground,
        },
    };
    assert_eq!(rc.outcome, outcome, "{}", c.name);
    assert_eq!(
        (
            rc.records_scanned,
            rc.open_devices,
            rc.constraint_edges,
            rc.merged_edges,
            rc.checked_nodes
        ),
        (c.records, c.open, c.edges, c.merged, c.checked),
        "{}",
        c.name
    );
    assert_eq!(rc.descriptor, descriptor);
    clean(before, ctx.snapshot().unwrap(), &rc, c.n);
    assert_eq!(e.receipt().descriptor, descriptor);
    assert_eq!(e.residual().as_slice(), fp);
    assert_eq!(e.jacobian_values().as_slice(), jp);
    assert_eq!(t.as_slice(), c.t);
    assert!(
        p.as_slice()
            .iter()
            .zip(c.p)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}
#[test]
fn actual_all_device_modes_and_graph_dependency() {
    assert_eq!(CASES.len(), 92);
    for c in CASES {
        graph_case(c);
    }
}
#[test]
fn v3_raw_zero_domain_and_old_profiles() {
    let ctx = plain();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    for g in [0., -0.] {
        let p = j.import_f64(&[g], &NO).unwrap().0;
        let old = j.bind_native_mna_source_v1(1, &t, &p, &NO).err().unwrap();
        assert!(matches!(
            old,
            NativeMnaErrorV1::Input {
                operand: NativeMnaOperandV1::Record,
                code: IC::Kind,
                raw_word: Some(10),
                field: Some(0),
                index: Some(0),
                ..
            }
        ));
        let old = j.bind_native_mna_source_v2(1, &t, &p, &NO).err().unwrap();
        assert!(
            matches!(old,NativeMnaErrorV1::Input{operand:NativeMnaOperandV1::Parameters,code:IC::NonPositiveConductance,index:Some(0),field:None,raw_word:Some(b),..}if b==g.to_bits())
        );
        let v3 = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
        assert!(v3.receipt().descriptor.has_open_conductance);
        assert_eq!(p.as_slice()[0].to_bits(), g.to_bits());
    }
    for g in [-1., -f64::from_bits(1)] {
        let p = j.import_f64(&[g], &NO).unwrap().0;
        assert!(
            matches!(j.bind_native_mna_source_v3(1,&t,&p,&NO).err().unwrap(),NativeMnaErrorV1::Input{operand:NativeMnaOperandV1::Parameters,code:IC::NegativeConductance,index:Some(0),field:None,raw_word:Some(b),..}if b==g.to_bits())
        );
    }
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(j.import_f64(&[v], &NO).is_err());
    }
    for g in [f64::from_bits(1), 0.5, f64::MAX] {
        let p = j.import_f64(&[g], &NO).unwrap().0;
        let a = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
        let b = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
        assert_eq!(a.receipt(), b.receipt());
        assert!(!b.receipt().descriptor.has_open_conductance);
    }
}
#[test]
fn zero_g_extreme_irrelevant_drop_noop_and_floating() {
    let ctx = plain();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let x = j.import_f64(&[f64::MAX, -f64::MAX], &NO).unwrap().0;
    for g in [0., -0.] {
        let p = j.import_f64(&[g], &NO).unwrap().0;
        let src = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
        let structure = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        assert_eq!(structure.col_ptr().as_slice(), [0, 2, 4]);
        assert_eq!(structure.row_idx().as_slice(), [0, 1, 0, 1]);
        for mode in [Mode::Static, Mode::Initial] {
            let e = j
                .evaluate_native_mna_mode_v1(&structure, &x, mode, &NO)
                .unwrap();
            assert_eq!(e.residual().as_slice(), [0., 0.]);
            assert_eq!(e.residual_sum_error().as_slice(), [0., 0.]);
            assert!(e.jacobian_values().as_slice().is_empty());
            assert_eq!(e.col_ptr().as_slice(), [0, 0, 0]);
            assert!(e.row_idx().as_slice().is_empty());
            let g = j.diagnose_native_mna_voltage_gauge_v1(&e, &NO).unwrap();
            assert_eq!(
                g.outcome,
                Outcome::Floating {
                    node: 0,
                    component_root: 0,
                    ground_root: 2
                }
            );
            assert_eq!(
                (
                    g.records_scanned,
                    g.open_devices,
                    g.constraint_edges,
                    g.merged_edges,
                    g.checked_nodes
                ),
                (1, 1, 0, 0, 1)
            );
            if matches!(mode, Mode::Initial) {
                let a = j.audit_native_mna_physical_v1(&e, &NO).unwrap();
                ph(a.physical, [0.; 6]);
                assert_eq!(a.physical.energy, None);
            } else {
                assert!(matches!(
                    j.audit_native_mna_physical_v1(&e, &NO).unwrap_err().cause,
                    NativeMnaPhysicalAuditCauseV1::UnsupportedMode { method: IM::Static }
                ));
            }
        }
    }
}
#[test]
fn genuine_anchored_nonzero_voltage_across_open_g_has_no_current_or_power() {
    let ctx = plain();
    let j = ctx.open_job(limits(), &NO).unwrap();
    // V0=3, R01=2, R1g=1, G01=0. V1=1,I_V=-1. Exact source watts=3, resistor watts=2+1.
    let t = j
        .import_u64(
            &[1, 0, 2, X, X, 0, 0, 1, X, X, 0, 1, 2, X, X, 10, 0, 1, X, X],
            &NO,
        )
        .unwrap()
        .0;
    let p = j.import_f64(&[3., 2., 1., -0.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[3., 1., -1.], &NO).unwrap().0;
    let e = j
        .evaluate_native_mna_mode_v1(&a, &x, Mode::Initial, &NO)
        .unwrap();
    assert_eq!(e.residual().as_slice(), [0.; 3]);
    assert_eq!(e.col_ptr().as_slice(), [0, 3, 5, 6]);
    assert_eq!(e.row_idx().as_slice(), [0, 1, 2, 0, 1, 0]);
    assert_eq!(
        e.jacobian_values().as_slice(),
        [0.5, -0.5, 1., -0.5, 1.5, 1.]
    );
    let g = j.diagnose_native_mna_voltage_gauge_v1(&e, &NO).unwrap();
    assert_eq!(g.outcome, Outcome::Referenced { ground_root: 0 });
    assert_eq!(
        (
            g.records_scanned,
            g.open_devices,
            g.constraint_edges,
            g.merged_edges
        ),
        (4, 1, 3, 2)
    );
    let audit = j.audit_native_mna_physical_v1(&e, &NO).unwrap();
    ph(audit.physical, [3., 3., 0., 0., 0., 0.]);
    assert_eq!(audit.physical.energy, None);
}
#[inline(never)]
fn raw_transient(open_rl: bool) {
    let ctx = plain();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let (records, params, a, b, c) = if open_rl {
        (
            vec![1, 0, 2, X, X, 10, 0, 1, X, X, 5, 1, 2, X, X, 10, 1, 2, X, X],
            vec![2., 2., 1., 1., -0.],
            vec![2., 1.5, -1., 1.],
            vec![2., 1., -2., 2.],
            vec![2., 0.625, -2.75, 2.75],
        )
    } else {
        (
            vec![10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X, 10, 0, 1, X, X],
            vec![0.5, 1., 1., 2., 0.],
            vec![1., 1.5],
            vec![2., 1.],
            vec![2.75, 0.625],
        )
    };
    let t = j.import_u64(&records, &NO).unwrap().0;
    let p = j.import_f64(&params, &NO).unwrap().0;
    let src = j
        .bind_native_mna_source_v3(if open_rl { 2 } else { 1 }, &t, &p, &NO)
        .unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let a = j.import_f64(&a, &NO).unwrap().0;
    let b = j.import_f64(&b, &NO).unwrap().0;
    let c = j.import_f64(&c, &NO).unwrap().0;
    for (mode, x, w) in [
        (
            Mode::Initial,
            &a,
            if open_rl {
                [2., 0.5, 0., 1.5, 0., 0.5]
            } else {
                [2., 0.5, 1.5, 0., 0.5, 0.]
            },
        ),
        (
            Mode::BackwardEuler {
                h: 1.,
                previous: &a,
            },
            &b,
            if open_rl {
                [4., 2., 0., 2., 0., 2.]
            } else {
                [4., 2., 2., 0., 2., 0.]
            },
        ),
        (
            Mode::Bdf2 {
                h: 1.,
                previous_h: 1.,
                previous: &b,
                older: &a,
            },
            &c,
            if open_rl {
                [5.5, 121. / 32., 0., 55. / 32., 0., 121. / 32.]
            } else {
                [5.5, 121. / 32., 55. / 32., 0., 121. / 32., 0.]
            },
        ),
        (
            Mode::Event { previous: &b },
            &b,
            if open_rl {
                [4., 2., 0., 2., 0., 2.]
            } else {
                [4., 2., 2., 0., 2., 0.]
            },
        ),
    ] {
        let e = j.evaluate_native_mna_mode_v1(&s, x, mode, &NO).unwrap();
        assert!(e.residual().as_slice().iter().all(|v| *v == 0.));
        let g = j.diagnose_native_mna_voltage_gauge_v1(&e, &NO).unwrap();
        assert!(matches!(g.outcome, Outcome::Referenced { .. }));
        assert_eq!(g.open_devices, 1);
        let phs = j.audit_native_mna_physical_v1(&e, &NO).unwrap().physical;
        ph(phs, w);
        match mode {
            Mode::Initial | Mode::Event { .. } => assert_eq!(phs.energy, None),
            Mode::BackwardEuler { .. } => {
                let Some(NativeRlcIntervalEnergyV1::BackwardEuler(i)) = phs.energy else {
                    panic!("actual BE energy")
                };
                assert_eq!((i.source_work_j, i.resistor_work_j), (4., 2.));
                assert_eq!(
                    (i.capacitor_change_j, i.inductor_change_j),
                    (
                        if open_rl { 0. } else { 1.5 },
                        if open_rl { 1.5 } else { 0. }
                    )
                );
            }
            Mode::Bdf2 { .. } => {
                let Some(NativeRlcIntervalEnergyV1::Bdf2(i)) = phs.energy else {
                    panic!("actual raw BDF2 energy")
                };
                assert_eq!((i.source_work_j, i.resistor_work_j), (5.5, 121. / 32.));
                assert_eq!(
                    (
                        i.capacitor_change_j,
                        i.inductor_change_j,
                        i.capacitor_discrete_defect_j,
                        i.inductor_discrete_defect_j,
                        i.capacitor_g_change_j,
                        i.inductor_g_change_j,
                        i.capacitor_g_dissipation_j,
                        i.inductor_g_dissipation_j
                    ),
                    if open_rl {
                        (0., 57. / 32., 0., -1. / 16., 0., 109. / 64., 0., 1. / 64.)
                    } else {
                        (57. / 32., 0., -1. / 16., 0., 109. / 64., 0., 1. / 64., 0.)
                    }
                );
            }
            Mode::Static => unreachable!(),
        }
    }
}
#[test]
fn raw_c_l_initial_be_bdf2_event_audit_not_accepted() {
    raw_transient(false);
    raw_transient(true);
}
fn refusal(e: &NativeMnaInitialAcceptanceErrorV1) {
    assert_eq!(e.stage, NativeMnaInitialAcceptanceStageV1::Bind);
    assert!(matches!(
        e.cause,
        NativeMnaInitialAcceptanceCauseV1::Input {
            operand: NativeMnaInitialAcceptanceOperandV1::Structure,
            code: NativeMnaInitialAcceptanceCodeV1::OpenAdmissionRequired,
            raw_bits: None
        }
    ));
    assert_eq!(
        e.completed,
        NativeMnaInitialAcceptanceCompletedV1::default()
    );
    assert!(e.active_work.is_none());
}
#[test]
fn old_direct_admission_refuses_adequate_open_without_lineage() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[-0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let err = j
        .accept_native_mna_initial_v1(&mut permit, &s, &x, 0., gm(1), policy(), &NO)
        .err()
        .unwrap();
    refusal(&err);
    assert_eq!(ctx.snapshot().unwrap(), before);
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let (accepted, _) = j
        .accept_native_mna_initial_v1(&mut permit, &s, &x, 0., gm(1), policy(), &NO)
        .unwrap();
    assert_eq!(accepted.descriptor().lineage_id, 1);
}
#[test]
fn old_driven_admission_refuses_positive_override_of_open_base() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_driven_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[0.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let ord = j.import_u64(&[0], &NO).unwrap().0;
    let time = j.import_f64(&[0.], &NO).unwrap().0;
    let vals = j.import_f64(&[1.], &NO).unwrap().0;
    let program = j
        .bind_native_mna_drive_program_v2(&s, &ord, &time, &vals, &NO)
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let err = j
        .accept_native_mna_driven_initial_v1(
            &mut permit,
            &s,
            &x,
            &program,
            0.,
            gm(1),
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    let NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, sample } = err else {
        panic!("true common Bind error")
    };
    assert!(sample.is_none());
    refusal(&error);
    assert_eq!(ctx.snapshot().unwrap(), before);
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let program = j
        .bind_native_mna_drive_program_v2(&s, &ord, &time, &vals, &NO)
        .unwrap()
        .0;
    let (accepted, _) = j
        .accept_native_mna_driven_initial_v1(
            &mut permit,
            &s,
            &x,
            &program,
            0.,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(accepted.descriptor().state.lineage_id, 1);
}
#[inline(never)]
fn scale(disconnected: bool) {
    const N: u64 = 100_000;
    const CUT: u64 = N / 2 - 1;
    let ctx = plain();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let mut raw = Vec::new();
    let mut p = Vec::new();
    for i in 0..N - 1 {
        raw.extend([10, i, i + 1, X, X]);
        p.push(if disconnected && i == CUT { -0. } else { 1. });
    }
    // True anchor and source only at far end; open extra branch at node0.
    raw.extend([10, N - 1, N, X, X, 2, N, N - 1, X, X, 10, 0, N, X, X]);
    p.extend([1., 1., 0.]);
    let t = j.import_u64(&raw, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let x = j.import_f64(&vec![1.; N as usize], &NO).unwrap().0;
    let e = j
        .evaluate_native_mna_mode_v1(&s, &x, Mode::Initial, &NO)
        .unwrap();
    assert_eq!(e.residual().as_slice().len(), N as usize);
    assert!(e.residual().as_slice().iter().all(|v| *v == 0.));
    let cp = e.col_ptr().as_slice();
    let ri = e.row_idx().as_slice();
    let v = e.jacobian_values().as_slice();
    assert_eq!(v.len() as u64, 3 * N - 2 - if disconnected { 2 } else { 0 });
    for col in 0..N {
        let mut rr = vec![];
        let mut vv = vec![];
        if col > 0 && !(disconnected && col - 1 == CUT) {
            rr.push(col - 1);
            vv.push(-1.);
        }
        let right = col + 1 < N && !(disconnected && col == CUT);
        let diag = if col > 0 && !(disconnected && col - 1 == CUT) {
            1.
        } else {
            0.
        } + if right || col == N - 1 { 1. } else { 0. };
        rr.push(col);
        vv.push(diag);
        if right {
            rr.push(col + 1);
            vv.push(-1.);
        }
        let a = cp[col as usize] as usize;
        let b = cp[col as usize + 1] as usize;
        assert_eq!(&ri[a..b], rr);
        assert_eq!(&v[a..b], vv);
    }
    let before = ctx.snapshot().unwrap();
    let g = j.diagnose_native_mna_voltage_gauge_v1(&e, &NO).unwrap();
    clean(before, ctx.snapshot().unwrap(), &g, N);
    assert_eq!(g.descriptor, e.receipt().descriptor);
    assert_eq!(g.records_scanned, N + 2);
    assert_eq!(g.open_devices, 1 + u64::from(disconnected));
    assert_eq!(g.constraint_edges, N - u64::from(disconnected));
    assert_eq!(g.merged_edges, g.constraint_edges);
    if disconnected {
        assert_eq!(
            g.outcome,
            Outcome::Floating {
                node: 0,
                component_root: 0,
                ground_root: CUT + 1
            }
        );
        assert_eq!(g.checked_nodes, 1);
    } else {
        assert_eq!(g.outcome, Outcome::Referenced { ground_root: 0 });
        assert_eq!(g.checked_nodes, N);
    }
    let phs = j.audit_native_mna_physical_v1(&e, &NO).unwrap().physical;
    ph(phs, [1., 1., 0., 0., 0., 0.]);
    assert_eq!(phs.energy, None);
}
#[test]
#[ignore = "actual 100000 node connected positive chain plus open branch, explicit scale gate"]
fn actual_100k_connected_with_open_branch() {
    scale(false);
}
#[test]
#[ignore = "actual 100000 node disconnected by exact zero G, explicit scale gate"]
fn actual_100k_floating_after_open_bridge() {
    scale(true);
}
