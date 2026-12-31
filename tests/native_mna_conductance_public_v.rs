//! N5a1 independent pre-code positive finite direct G, not a switched-G claim.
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
#[inline(never)]
fn static_case(g: f64, b: f64, iv: f64, power: f64) {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_nonlinear_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[1, 0, 2, X, X, 0, 0, 1, X, X, 10, 1, 2, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[3., 2., g], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(2, &t, &p, &NO).unwrap();
    assert_eq!(
        s.receipt().descriptor.source_owner_ids,
        [t.owner_id(), p.owner_id()]
    );
    assert_eq!(
        (
            s.receipt().descriptor.nodes,
            s.receipt().descriptor.devices,
            s.receipt().descriptor.unknowns,
            s.receipt().descriptor.branch_unknowns
        ),
        (2, 3, 3, 1)
    );
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    assert_eq!(a.col_ptr().as_slice(), [0, 3, 5, 6]);
    assert_eq!(a.row_idx().as_slice(), [0, 1, 2, 0, 1, 0]);
    let x = j.import_f64(&[3., 0., -1.], &NO).unwrap().0;
    let e = j.evaluate_native_mna_v1(&a, &x, &NO).unwrap();
    assert_eq!(e.residual().as_slice(), [0.5, -1.5, 0.]);
    assert_eq!(
        e.jacobian_values().as_slice(),
        [0.5, -0.5, 1., -0.5, 0.5 + g, 1.]
    );
    assert_eq!(e.col_ptr().owner_id(), a.col_ptr().owner_id());
    assert_eq!(e.row_idx().owner_id(), a.row_idx().owner_id());
    assert!(matches!(
        j.audit_native_mna_physical_v1(&e, &NO).unwrap_err().cause,
        NativeMnaPhysicalAuditCauseV1::UnsupportedMode { method: IM::Static }
    ));
    let result = j
        .solve_native_mna_v1(&mut permit, &e, gm(3), policy(), &NO)
        .unwrap();
    let NativeMnaNonlinearOutcomeV1::WithinRepresentedTolerance { iterate, receipt } = result
    else {
        panic!("genuine static correction")
    };
    assert_eq!(receipt.final_x_owner_id, iterate.owner_id());
    assert!(receipt.counts.directions_completed > 0);
    for (x, y) in iterate.as_slice().iter().zip([3., b, iv]) {
        near(*x, y);
    }
    // The existing Static physical audit refuses; genuine Initial mode with
    // independent exact no-storage witness uses the same G physical law.
    let adequate = j.import_f64(&[3., b, iv], &NO).unwrap().0;
    let init = j
        .evaluate_native_mna_mode_v1(&a, &adequate, Mode::Initial, &NO)
        .unwrap();
    let aud = j.audit_native_mna_physical_v1(&init, &NO).unwrap();
    assert_eq!(aud.descriptor, init.receipt().descriptor);
    ph(aud.physical, [power, power, 0., 0., 0., 0.]);
    assert_eq!(aud.physical.energy, None);
    assert_eq!(aud.work.authorized, 272 * 3 + 3 * 2 + 1);
}
#[test]
fn g10_static_direct_fj_real_correction_physical_initial() {
    static_case(0.5, 1.5, -0.75, 2.25);
    static_case(1., 1., -1., 3.);
}
#[inline(never)]
fn exact_transient(drive: bool) {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    // RC dual: constant G=.5 S, C=1 F, I=2 A entering. RL dual:
    // constant V=2 V, R-equivalent G=2 S series L1. Same exact state law.
    let records = if drive {
        vec![1, 0, 2, X, X, 10, 0, 1, X, X, 5, 1, 2, X, X]
    } else {
        vec![10, 0, 1, X, X, 4, 0, 1, X, X, 2, 1, 0, X, X]
    };
    let params = if drive {
        vec![2., 2., 1., 1.]
    } else {
        vec![0.5, 1., 1., 2.]
    };
    let t = j.import_u64(&records, &NO).unwrap().0;
    let p = j.import_f64(&params, &NO).unwrap().0;
    let src = j
        .bind_native_mna_source_v2(if drive { 2 } else { 1 }, &t, &p, &NO)
        .unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let (a, b, c) = if drive {
        (
            vec![2., 1.5, -1., 1.],
            vec![2., 1., -2., 2.],
            vec![2., 0.625, -2.75, 2.75],
        )
    } else {
        (vec![1., 1.5], vec![2., 1.], vec![2.75, 0.625])
    };
    let x0 = j.import_f64(&a, &NO).unwrap().0;
    let x1 = j.import_f64(&b, &NO).unwrap().0;
    let x2 = j.import_f64(&c, &NO).unwrap().0;
    let n = a.len() as u64;
    let (i, r) = j
        .accept_native_mna_initial_v1(&mut permit, &s, &x0, 0., gm(n), policy(), &NO)
        .unwrap();
    assert_eq!(i.as_slice(), a);
    assert_eq!(i.descriptor().method, IM::Initial);
    ph(
        r.physical.physical,
        if drive {
            [2., 0.5, 0., 1.5, 0., 0.5]
        } else {
            [2., 0.5, 1.5, 0., 0.5, 0.]
        },
    );
    assert_eq!(r.physical.physical.energy, None);
    let (bstate, r) = j
        .accept_native_mna_be_v1(&mut permit, &s, &x1, &i, 1., gm(n), policy(), &NO)
        .unwrap();
    assert_eq!(bstate.as_slice(), b);
    assert_eq!(
        bstate.descriptor().predecessor_lineage_id,
        Some(i.descriptor().lineage_id)
    );
    assert_eq!(
        r.physical.history_owner_ids,
        [Some(i.values().owner_id()), None]
    );
    ph(
        r.physical.physical,
        if drive {
            [4., 2., 0., 2., 0., 2.]
        } else {
            [4., 2., 2., 0., 2., 0.]
        },
    );
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = r.physical.physical.energy else {
        panic!("actual BE energy")
    };
    assert_eq!((e.source_work_j, e.resistor_work_j), (4., 2.));
    assert_eq!(
        (
            e.capacitor_change_j,
            e.inductor_change_j,
            e.capacitor_be_damping_j,
            e.inductor_be_damping_j
        ),
        if drive {
            (0., 1.5, 0., 0.5)
        } else {
            (1.5, 0., 0.5, 0.)
        }
    );
    let (f, r) = j
        .accept_native_mna_bdf2_v1(&mut permit, &s, &x2, &bstate, &i, 2., gm(n), policy(), &NO)
        .unwrap();
    assert_eq!(f.as_slice(), c);
    assert_eq!(f.descriptor().method, IM::Bdf2);
    assert_eq!(
        r.acceptance.physical.history_owner_ids,
        [
            Some(bstate.values().owner_id()),
            Some(i.values().owner_id())
        ]
    );
    ph(
        r.acceptance.physical.physical,
        if drive {
            [5.5, 121. / 32., 0., 55. / 32., 0., 121. / 32.]
        } else {
            [5.5, 121. / 32., 55. / 32., 0., 121. / 32., 0.]
        },
    );
    let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = r.acceptance.physical.physical.energy else {
        panic!("actual BDF2 energy")
    };
    assert_eq!((e.source_work_j, e.resistor_work_j), (5.5, 121. / 32.));
    assert_eq!(
        (
            e.capacitor_change_j,
            e.inductor_change_j,
            e.capacitor_discrete_defect_j,
            e.inductor_discrete_defect_j,
            e.capacitor_g_change_j,
            e.inductor_g_change_j,
            e.capacitor_g_dissipation_j,
            e.inductor_g_dissipation_j
        ),
        if drive {
            (0., 57. / 32., 0., -1. / 16., 0., 109. / 64., 0., 1. / 64.)
        } else {
            (57. / 32., 0., -1. / 16., 0., 109. / 64., 0., 1. / 64., 0.)
        }
    );
}
#[test]
fn g10_actual_rc_rl_constant_be_bdf2() {
    exact_transient(false);
    exact_transient(true);
}
#[test]
fn g10_mixed_conductance_diode_vccs_storage_initial() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(
            &[
                1, 0, 2, X, X, 10, 0, 1, X, X, 6, 1, 2, X, X, 3, 1, 2, 0, 2, 4, 1, 2, X, X, 5, 0,
                2, X, X,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let p = j
        .import_f64(&[2., 0.5, 1., 1., 0.5, 1., 0., 1., 1.], &NO)
        .unwrap()
        .0;
    let s = j.bind_native_mna_source_v2(2, &t, &p, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[2., 0., -2., 0., 1.], &NO).unwrap().0;
    let (state, r) = j
        .accept_native_mna_initial_v1(&mut permit, &a, &x, 0., gm(5), policy(), &NO)
        .unwrap();
    assert_eq!(state.as_slice(), x.as_slice());
    ph(r.physical.physical, [4., 2., 0., 2., 0., 0.5]);
    assert_eq!(r.physical.physical.diode.unwrap().absorbed_w, 0.);
    assert_eq!(r.physical.physical.diode.unwrap().device_count, 1);
    assert_eq!(r.physical.physical.energy, None);
}
#[test]
fn g10_actual_non_ground_constant_event() {
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_driven_event_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(
            &[
                1, 0, 2, X, X, 10, 1, 2, X, X, 4, 0, 1, X, X, 5, 0, 2, X, X, 2, 2, 1, X, X,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let p = j.import_f64(&[3., 1., 1., 0., 1., 0., 1.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(2, &t, &p, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let ord = j.import_u64(&[0, 4], &NO).unwrap().0;
    let tl = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let vl = j.import_f64(&[2., 0., 2., 0.], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v1(&a, &ord, &tl, &vl, &NO)
        .unwrap()
        .0;
    let tr = j.import_f64(&[0., 2., 3.], &NO).unwrap().0;
    let vr = j.import_f64(&[2., -1., 4., 3., 4., 3.], &NO).unwrap().0;
    let right = j
        .bind_native_mna_drive_program_v1(&a, &ord, &tr, &vr, &NO)
        .unwrap()
        .0;
    let g0 = j.import_f64(&[2., 2., -2., 2., 0.], &NO).unwrap().0;
    let g1 = j.import_f64(&[2., 1., -3., 1., 2.], &NO).unwrap().0;
    let ge = j.import_f64(&[3., 2., -3., 1., 2.], &NO).unwrap().0;
    let (i, _) = j
        .accept_native_mna_driven_initial_v1(
            permit.driven_mut(),
            &a,
            &g0,
            &left,
            0.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    let (b, r) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &a,
            &g1,
            &left,
            &i,
            1.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    ph(r.acceptance.physical.physical, [6., 1., 1., 4., 0.5, 2.]);
    let (ev, r) = j
        .accept_native_mna_driven_event_v1(
            &mut permit,
            &a,
            &ge,
            &left,
            &right,
            &b,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(ev.as_slice(), ge.as_slice());
    let d = ev.descriptor();
    assert_eq!(d.state.method, IM::Event);
    assert_eq!(d.state.time_bits, b.descriptor().state.time_bits);
    assert_eq!(d.state.h_bits, None);
    assert_eq!(
        d.state.predecessor_lineage_id,
        Some(b.descriptor().state.lineage_id)
    );
    assert_eq!(d.program, right.descriptor());
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(
        ev.as_slice()[0] - ev.as_slice()[1],
        b.as_slice()[0] - b.as_slice()[1]
    );
    assert_eq!(ev.as_slice()[4], b.as_slice()[4]);
    assert_eq!(
        r.acceptance.acceptance.physical.history_owner_ids,
        [Some(b.values().owner_id()), None]
    );
    ph(
        r.acceptance.acceptance.physical.physical,
        [11., 4., 1., 6., 0.5, 2.],
    );
    assert_eq!(r.acceptance.acceptance.physical.physical.energy, None);
    assert_eq!(
        r.acceptance.acceptance.initial_evaluation.coefficient_work,
        None
    );
    let next = j.import_f64(&[4., 3., -6., 0., 6.], &NO).unwrap().0;
    let (be, br) = j
        .accept_native_mna_driven_be_v1(
            permit.driven_mut(),
            &a,
            &next,
            &right,
            &ev,
            2.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(be.as_slice(), next.as_slice());
    assert_eq!(
        be.descriptor().state.predecessor_lineage_id,
        Some(d.state.lineage_id)
    );
    ph(
        br.acceptance.physical.physical,
        [33., 9., 0., 24., 0.5, 18.],
    );
    let next2 = j.import_f64(&[4., 3., -10., 0., 10.], &NO).unwrap().0;
    let (bdf, br) = j
        .accept_native_mna_driven_bdf2_v1(
            permit.driven_mut(),
            &a,
            &next2,
            &right,
            &be,
            &ev,
            3.,
            gm(5),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(bdf.as_slice(), next2.as_slice());
    assert_eq!(
        br.acceptance.acceptance.physical.history_owner_ids,
        [Some(be.values().owner_id()), Some(ev.values().owner_id())]
    );
    // G is not driveable in this contract; no G amplitude override.
    let go = j.import_u64(&[1], &NO).unwrap().0;
    let gv = j.import_f64(&[1., 2.], &NO).unwrap().0;
    let e = j
        .bind_native_mna_drive_program_v1(&a, &go, &tl, &gv, &NO)
        .unwrap_err();
    assert!(matches!(
        e.cause,
        NativeMnaDriveCauseV1::Input {
            code: NativeMnaDriveCodeV1::UnsupportedDevice,
            ..
        }
    ));
}
#[test]
fn g10_domain_and_legacy_raw_refusal() {
    let l = limits();
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let e = j.bind_native_mna_source_v1(1, &t, &p, &NO).err().unwrap();
    assert!(matches!(
        e,
        NativeMnaErrorV1::Input {
            phase: NativeMnaPhaseV1::SourceBind,
            stage: NativeMnaStageV1::Validate,
            operand: NativeMnaOperandV1::Record,
            code: IC::Kind,
            index: Some(0),
            field: Some(0),
            raw_word: Some(10),
            ..
        }
    ));
    assert!(matches!(
        j.compile_linear_dc_v2(1, &t, &p, &NO).err().unwrap(),
        NativeDcCompileErrorV2::Input {
            code: NativeDcCompileCodeV2::Kind,
            raw_word: Some(10),
            ..
        }
    ));
    for g in [0., -0., -1., -f64::from_bits(1)] {
        let p = j.import_f64(&[g], &NO).unwrap().0;
        let e = j.bind_native_mna_source_v2(1, &t, &p, &NO).err().unwrap();
        assert!(
            matches!(e,NativeMnaErrorV1::Input{phase:NativeMnaPhaseV1::SourceBind,stage:NativeMnaStageV1::Validate,operand:NativeMnaOperandV1::Parameters,code:IC::NonPositiveConductance,index:Some(0),field:None,raw_word:Some(b),need:None,cap:None,..} if b==g.to_bits())
        );
    }
    for val in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(j.import_f64(&[val], &NO).is_err());
    }
    for (raw, code) in [
        ([10, 0, 2, X, X], IC::Port),
        ([10, 0, 1, 0, X], IC::Sense),
        ([11, 0, 1, X, X], IC::Kind),
    ] {
        let r = j.import_u64(&raw, &NO).unwrap().0;
        let e = j.bind_native_mna_source_v2(1, &r, &p, &NO).err().unwrap();
        assert!(matches!(e,NativeMnaErrorV1::Input{code:c,..} if c==code));
    }
    let r = j.import_u64(&[0, 0, 1, X, X], &NO).unwrap().0;
    let a = j.bind_native_mna_source_v1(1, &r, &p, &NO).unwrap();
    let b = j.bind_native_mna_source_v2(1, &r, &p, &NO).unwrap();
    assert_eq!(a.receipt(), b.receipt());
    // Smallest positive subnormal G admits as raw represented parameter,
    // genuine nonzero current product erasure refuses in actual evaluator.
    let p0 = j.import_f64(&[f64::from_bits(1)], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(1, &t, &p0, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[0.5], &NO).unwrap().0;
    let e = j.evaluate_native_mna_v1(&a, &x, &NO).err().unwrap();
    assert!(matches!(
        e,
        NativeMnaErrorV1::Physics {
            stage: NativeMnaStageV1::Stamp,
            code: NativeMnaEvaluationPhysicsCodeV1::Stamp,
            ..
        }
    ));
    let p1 = j.import_f64(&[f64::MAX], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(1, &t, &p1, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[2.], &NO).unwrap().0;
    assert!(matches!(
        j.evaluate_native_mna_v1(&a, &x, &NO).err().unwrap(),
        NativeMnaErrorV1::Physics {
            stage: NativeMnaStageV1::Stamp,
            code: NativeMnaEvaluationPhysicsCodeV1::Stamp,
            ..
        }
    ));
}
#[test]
#[ignore = "explicit actual connected 100k gate"]
fn g10_actual_connected_100k_active_mixed_sparse_initial() {
    const N: u64 = 100_000;
    let l = limits();
    let (ctx, mut permit) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let mut raw = Vec::with_capacity(15 * N as usize);
    let mut params = Vec::with_capacity(3 * N as usize);
    let mut values = vec![0.; N as usize];
    for i in (0..N).rev() {
        let even = i % 2 == 0;
        raw.extend([
            if even { 10 } else { 0 },
            i,
            N,
            X,
            X,
            10,
            i,
            (i + 1) % N,
            X,
            X,
            2,
            N,
            i,
            X,
            X,
        ]);
        params.extend([1., 0.5, if even { 0. } else { 3. }]);
        values[i as usize] = if even { 1. } else { 2. };
    }
    let t = j.import_u64(&raw, &NO).unwrap().0;
    let p = j.import_f64(&params, &NO).unwrap().0;
    drop(raw);
    drop(params);
    let x = j.import_f64(&values, &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(N, &t, &p, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    assert_eq!(
        (
            a.receipt().terms,
            a.receipt().structural_nnz,
            a.receipt().max_col_len
        ),
        (5 * N, 3 * N, 3)
    );
    let e = j
        .evaluate_native_mna_mode_v1(&a, &x, Mode::Initial, &NO)
        .unwrap();
    for c in 0..N as usize {
        assert_eq!(e.residual().as_slice()[c], 0.);
        let mut rows = [(c + N as usize - 1) % N as usize, c, (c + 1) % N as usize];
        rows.sort();
        for (k, row) in rows.into_iter().enumerate() {
            assert_eq!(e.row_idx().as_slice()[3 * c + k], row as u64);
            assert_eq!(
                e.jacobian_values().as_slice()[3 * c + k],
                if row == c { 2. } else { -0.5 }
            );
        }
        assert_eq!(e.col_ptr().as_slice()[c], 3 * c as u64);
    }
    assert_eq!(e.col_ptr().as_slice()[N as usize], 3 * N);
    drop(e);
    let (state, r) = j
        .accept_native_mna_initial_v1(&mut permit, &a, &x, 0., gm(32), policy(), &NO)
        .unwrap();
    assert_eq!(state.as_slice(), values);
    assert_eq!(state.values().owner_id(), x.owner_id());
    ph(r.physical.physical, [300_000., 300_000., 0., 0., 0., 0.]);
    assert_eq!(r.physical.physical.energy, None);
    assert_eq!(
        r.physical.work.authorized,
        u128::from(272 * 3 * N + 3 * N + 1)
    );
    assert!(ctx.snapshot().unwrap().peak_resident_bytes <= l.resident_bytes);
}

#[test]
fn g10_old_file_ingress_stays_explicitly_unavailable() {
    use std::process::Command;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-mna-conductance-v/fixtures");
    for (name, command, format) in [
        ("g10_fixed.nvmna", "native-physics", Some("binary")),
        ("g10_fixed.txt", "native-physics", Some("text")),
        (
            "g10_adaptive.nvmna",
            "native-physics-adaptive",
            Some("binary"),
        ),
        ("g10_adaptive.txt", "native-physics-adaptive", Some("text")),
        ("g10_event.txt", "native-physics-event-plan", None),
    ] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_ruat"));
        c.arg(command).arg(root.join(name));
        if let Some(f) = format {
            c.args(["--format", f]);
        }
        if command == "native-physics" {
            c.args(["--observe", "0"]);
        } else {
            c.arg("--observe-all");
        }
        if command == "native-physics-adaptive" {
            c.args([
                "--initial-time",
                "0",
                "--end-time",
                "1",
                "--minimum-h",
                "0.125",
                "--initial-h",
                "1",
                "--maximum-h",
                "1",
                "--absolute-v",
                "2",
                "--absolute-a",
                "2",
                "--relative",
                "0",
                "--max-total-attempts",
                "100",
                "--max-consecutive-rejections",
                "8",
            ]);
        }
        c.args([
            "--resident-bytes",
            "134217728",
            "--work-credits",
            "1000000000",
            "--payload-bytes",
            "67108864",
            "--metadata-bytes",
            "1000000",
            "--owner-slots",
            "96",
            "--pin-slots",
            "128",
            "--reservation-slots",
            "48",
            "--input-bytes",
            "1048576",
            "--response-bytes",
            "1048576",
        ]);
        let r = c.output().unwrap();
        assert_eq!(
            r.status.code(),
            Some(2),
            "{name}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        assert!(r.stdout.is_empty(), "{name}: no premature state");
        if name.ends_with(".nvmna") {
            assert!(
                String::from_utf8_lossy(&r.stderr).contains("Kind"),
                "{name}: {}",
                String::from_utf8_lossy(&r.stderr)
            );
        }
    }
}
