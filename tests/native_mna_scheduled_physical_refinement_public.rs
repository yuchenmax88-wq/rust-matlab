//! Public synthetic genuine direct/scheduled physical refinement regression.
//! Exact frozen independent numerical inputs and assertions; no test hooks.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
// Actual strict accepted prefix of independently authored public dynamic RC.
// SHA256 0ba4dbe96cf8147bfaded095747e112eccb6b7420da13d4803d43624190dccd7.
// Never supplied to the solver as a replacement for genuine history.
const PREFIX: [[u64; 2]; 8] = [
    [0x0000000000000000, 0x0000000000000000],
    [0x3fffffffffffffff, 0x4000000000000000],
    [0xbfeffffffffffffa, 0xc008000000000000],
    [0x4008000000000000, 0x4010000000000001],
    [0xc000000000000000, 0xc013ffffffffffff],
    [0x4008000000000000, 0x4014000000000001],
    [0xc000000000000000, 0xc013ffffffffffff],
    [0x3feffffffffffffc, 0x4007fffffffffffe],
];
type M = NativeMnaDrivenTrajectoryMethodV1;
type A<'j> = NativeMnaDrivenTrajectoryPhysicalRefinementAdvanceV1<'j>;
type R = NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1;
type SE = NativeMnaDrivenScheduledPhysicalRefinementErrorV1;
type TE = NativeMnaDrivenTrajectoryPhysicalRefinementErrorV1;
type P<'j> = NativeMnaDrivenScheduledPhysicalRefinementPullV1<'j>;
const RC: &[u64] = &[
    0,
    0,
    1,
    u64::MAX,
    u64::MAX,
    4,
    0,
    1,
    u64::MAX,
    u64::MAX,
    2,
    1,
    0,
    u64::MAX,
    u64::MAX,
];
const DR: [f64; 18] = [
    0., 4., -4., 7., -7., 8., -7., 4., 1., -9., 12., -12., 12., -4., 10., -15., 9., -2.,
];
fn caps(large: bool) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: if large { 1 << 30 } else { 128 << 20 },
        work_credits: if large {
            100_000_000_000
        } else {
            1_000_000_000
        },
        payload_bytes: if large { 512 << 20 } else { 32 << 20 },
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
fn gmres(large: bool) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: if large { 32 } else { 2 },
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn policy(max: u64) -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement,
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
        max_accepted_iterations: max,
        max_backtracks_per_direction: 4,
    }
}
fn bits(x: &[f64]) -> Vec<u64> {
    x.iter().map(|v| v.to_bits()).collect()
}
fn rel(a: f64, b: f64) {
    assert!(a.is_finite());
    assert!(
        (a - b).abs() <= 64. * f64::EPSILON * b.abs(),
        "actual {a:e}, oracle {b:e}"
    )
}
fn central(a: f64, b: f64, scale: f64) {
    assert!(a.is_finite());
    assert!(
        (a - b).abs() <= 128. * f64::EPSILON * scale,
        "actual {a:e}, oracle {b:e}, scale {scale:e}"
    )
}
macro_rules! connect {
    ($j:ident,$n:expr,$rr:expr,$pp:expr,$oo:expr,$tt:expr,$vv:expr,$st:ident,$p:ident) => {
        let rr = $j.import_u64($rr, &NO).unwrap().0;
        let pp = $j.import_f64($pp, &NO).unwrap().0;
        let source = $j.bind_native_mna_source_v1($n, &rr, &pp, &NO).unwrap();
        let $st = $j.compile_native_mna_structure_v1(&source, &NO).unwrap();
        let oo = $j.import_u64($oo, &NO).unwrap().0;
        let tt = $j.import_f64($tt, &NO).unwrap().0;
        let vv = $j.import_f64($vv, &NO).unwrap().0;
        let ($p, _) = $j
            .bind_native_mna_drive_program_v1(&$st, &oo, &tt, &vv, &NO)
            .unwrap();
    };
}
macro_rules! plan {
    ($j:ident,$permit:ident,$ts:expr,$ms:expr,$plan:ident) => {
        let tpin = $j.import_f64($ts, &NO).unwrap().0;
        let mpin = $j.import_u64($ms, &NO).unwrap().0;
        let ($plan, r) = $j
            .bind_native_mna_driven_schedule_v1(&$permit, &tpin, &mpin, &NO)
            .unwrap();
        assert_eq!(
            (r.scan_work.authorized, r.metadata_work.authorized),
            (16 * ($ts.len() as u128), 64)
        );
    };
}
fn common(
    r: &R,
) -> (
    &NativeMnaDrivenAcceptanceReceiptV1,
    Option<NativeMnaPhysicalRefinementEvidenceV1>,
) {
    match r {
        R::BackwardEuler(r) => (&r.acceptance, r.refinement),
        R::Bdf2(r) => (&r.acceptance.acceptance, r.refinement),
    }
}
fn sel(s: &NativeMnaDrivenScheduleSelectionReceiptV1, ord: u64, t: f64, tag: u64) {
    assert_eq!(s.work.prepaid, 16);
    assert_eq!(
        (
            s.ordinal,
            s.target_time_bits,
            s.method_tag,
            s.work.authorized,
            s.work.actions
        ),
        (ord, t.to_bits(), tag, 16, 1)
    );
}
fn accepted<'j>(r: P<'j>, ord: u64, t: f64, tag: u64) -> A<'j> {
    let P::Advanced { selection, advance } = r else {
        panic!("expected active step")
    };
    sel(&selection, ord, t, tag);
    advance
}
fn check(
    a: &A,
    now: NativeMnaDrivenAcceptedStateDescriptorV1,
    prev: NativeMnaDrivenAcceptedStateDescriptorV1,
    older: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
    actual_older: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
    t: f64,
    method: M,
) {
    let (r, _) = common(&a.receipt);
    assert_eq!(r.acceptance.state, now.state);
    assert_eq!(r.program, now.program);
    assert_eq!(now.state.step_index, prev.state.step_index + 1);
    assert_eq!(
        now.state.predecessor_lineage_id,
        Some(prev.state.lineage_id)
    );
    assert_eq!(now.state.time_bits, t.to_bits());
    assert_eq!(actual_older, Some(prev));
    assert_eq!(a.retired.as_ref().map(|x| x.descriptor()), older);
    match (&a.receipt, method) {
        (R::BackwardEuler(_), M::BackwardEuler) => assert_eq!(
            r.acceptance.physical.history_owner_ids,
            [Some(prev.state.x_owner_id), None]
        ),
        (R::Bdf2(r), M::Bdf2) => {
            let o = older.unwrap();
            assert_eq!(
                (
                    r.acceptance.previous_lineage_id,
                    r.acceptance.older_lineage_id
                ),
                (prev.state.lineage_id, o.state.lineage_id)
            );
            assert_eq!(
                r.acceptance
                    .acceptance
                    .acceptance
                    .physical
                    .history_owner_ids,
                [Some(prev.state.x_owner_id), Some(o.state.x_owner_id)]
            );
        }
        _ => panic!("method mismatch"),
    }
    if let Some(ret) = &a.retired {
        assert_eq!(ret.values().owner_id(), older.unwrap().state.x_owner_id);
    }
    for x in [
        r.acceptance.physical.physical.max_kcl_relative,
        r.acceptance.physical.physical.max_storage_relative,
        r.acceptance.physical.physical.max_voltage_source_relative,
    ] {
        assert!(x <= 64. * f64::EPSILON);
    }
    match r.sample {
        NativeMnaDrivePwlReceiptV1::Exact(s) => {
            assert_eq!(s.descriptor.target_time_bits, t.to_bits())
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(s) => {
            assert_eq!(s.descriptor.target_time_bits, t.to_bits())
        }
    }
}
fn repair_check(a: &A, expect: bool) {
    let (r, e) = common(&a.receipt);
    assert_eq!(e.is_some(), expect);
    if let Some(e) = e {
        assert!(e.repair_direction_issued);
        assert_eq!(e.decision_within, Some(true));
        assert_eq!(e.decision_strict_descent, Some(true));
        assert_eq!(e.eligibility_work.unwrap().authorized, 64);
        let c = r.acceptance.nonlinear.counts;
        assert_eq!(
            (c.directions_issued, c.trials_issued, c.accepted_iterations),
            (
                e.first_counts.directions_issued + 1,
                e.first_counts.trials_issued + 1,
                e.first_counts.accepted_iterations + 1
            )
        );
        assert_eq!(
            e.final_candidate_descriptor,
            Some(r.acceptance.physical.descriptor)
        );
    }
}
fn lower(e: &TE) -> &NativeMnaPhysicalRefinementErrorV1 {
    let TE::Lower { error, .. } = e else {
        panic!("actual lower error expected {e:?}")
    };
    error
}
fn be_physical(label: &str, k: usize, p: f64, x: &[f64], r: &NativeMnaDrivenAcceptanceReceiptV1) {
    let v = x[0];
    let z = x[1];
    let drive = DR[k];
    let wanted = (p + drive) / 2.;
    central(v, wanted, p.abs() + drive.abs());
    let delta = v - p;
    central(z, delta, z.abs() + delta.abs());
    let phy = r.acceptance.physical.physical;
    central(phy.source_delivered_w, drive * v, (drive * v).abs());
    central(phy.resistor_absorbed_w, v * v, v * v);
    central(phy.capacitor_absorbed_w, v * z, (v * z).abs());
    central(phy.capacitor_stored_j, v * v / 2., v * v / 2.);
    let NativeRlcIntervalEnergyV1::BackwardEuler(e) = phy.energy.unwrap() else {
        panic!("BE energy")
    };
    let change = delta * (v + p) / 2.;
    let damp = delta * delta / 2.;
    central(e.capacitor_change_j, change, change.abs());
    central(e.capacitor_be_damping_j, damp, damp);
    assert!(e.max_storage_energy_defect_j <= e.energy_allowance_j);
    println!(
        "N2D5B|{label}|{k}|{:016x}|{:016x}|{:016x}|{:016x}|{:016x}|{:016x}|{:016x}|{:016x}",
        p.to_bits(),
        v.to_bits(),
        z.to_bits(),
        phy.source_delivered_w.to_bits(),
        phy.resistor_absorbed_w.to_bits(),
        phy.capacitor_absorbed_w.to_bits(),
        e.capacitor_change_j.to_bits(),
        e.capacitor_be_damping_j.to_bits()
    );
}
fn t8(a: &A, x: &[f64]) {
    repair_check(a, true);
    let d = f64::from_bits(0x3cb0000000000000);
    rel(x[0], 1. - d);
    rel(x[1], d);
}
fn direct_small() -> (Vec<[u64; 2]>, Option<String>) {
    let (ctx, mut permit, repair) =
        create_native_mna_driven_trajectory_physical_refinement_context_v1(
            ResourceRequestV1::ExplicitV1(caps(false)),
            slots(),
            &NO,
        )
        .unwrap();
    let j = ctx.open_job(caps(false), &NO).unwrap();
    let ts = (0..18).map(|k| k as f64).collect::<Vec<_>>();
    connect!(j, 1, RC, &[1., 1., 0., 99.], &[2], &ts, &DR, st, p);
    let guess = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let (mut c, _) = j
        .start_native_mna_driven_trajectory_v1(
            &mut permit,
            &st,
            &guess,
            &p,
            0.,
            gmres(false),
            policy(8),
            &NO,
        )
        .unwrap();
    drop(guess);
    let (foreign, _fp, fr) = create_native_mna_driven_trajectory_physical_refinement_context_v1(
        ResourceRequestV1::ExplicitV1(caps(false)),
        slots(),
        &NO,
    )
    .unwrap();
    let snap = ctx.snapshot().unwrap();
    let before = c.current_descriptor();
    let e = j
        .advance_native_mna_driven_trajectory_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &mut c,
            &st,
            &p,
            None,
            M::Bdf2,
            1.,
            gmres(false),
            policy(8),
            &NO,
        )
        .unwrap_err();
    assert!(matches!(e, TE::MissingHistory));
    let e = j
        .advance_native_mna_driven_trajectory_with_physical_refinement_v1(
            &mut permit,
            &fr,
            &mut c,
            &st,
            &p,
            None,
            M::Bdf2,
            1.,
            gmres(false),
            policy(8),
            &NO,
        )
        .unwrap_err();
    assert!(matches!(
        &e,
        TE::Prework {
            method: M::Bdf2,
            ..
        }
    ));
    assert!(format!("{e:?}").contains("WrongPermitContext"));
    assert_eq!(ctx.snapshot().unwrap().work_spent, snap.work_spent);
    assert_eq!(c.current_descriptor(), before);
    drop((fr, foreign));
    let mut result = vec![PREFIX[0]];
    let mut refusal = None;
    for k in 1..18 {
        let old = c.older_descriptor();
        let prev = c.current_descriptor();
        let pv = c.current_values().as_slice()[0];
        let ptr = c.current_values().as_slice().as_ptr();
        if k == 8 {
            let err = j
                .advance_native_mna_driven_trajectory_v1(
                    &mut permit,
                    &mut c,
                    &st,
                    &p,
                    None,
                    M::BackwardEuler,
                    k as f64,
                    gmres(false),
                    policy(8),
                    &NO,
                )
                .unwrap_err();
            assert!(format!("{err:?}").contains("StorageLaw"));
            let cap = j
                .advance_native_mna_driven_trajectory_with_physical_refinement_v1(
                    &mut permit,
                    &repair,
                    &mut c,
                    &st,
                    &p,
                    None,
                    M::BackwardEuler,
                    k as f64,
                    gmres(false),
                    policy(1),
                    &NO,
                )
                .unwrap_err();
            assert_eq!(
                lower(&cap).refusal,
                NativeMnaPhysicalRefinementRefusalV1::IterationLimit
            );
            assert_eq!(c.current_descriptor(), prev);
            assert_eq!(c.older_descriptor(), old);
            assert_eq!(c.current_values().as_slice().as_ptr(), ptr);
        }
        match j.advance_native_mna_driven_trajectory_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &mut c,
            &st,
            &p,
            None,
            M::BackwardEuler,
            k as f64,
            gmres(false),
            policy(8),
            &NO,
        ) {
            Ok(a) => {
                check(
                    &a,
                    c.current_descriptor(),
                    prev,
                    old,
                    c.older_descriptor(),
                    k as f64,
                    M::BackwardEuler,
                );
                assert_eq!(
                    c.current_descriptor().state.lineage_id,
                    prev.state.lineage_id + 1
                );
                assert_eq!(c.older_values().unwrap().as_slice().as_ptr(), ptr);
                let x = c.current_values().as_slice();
                if let Some(expected) = PREFIX.get(k) {
                    assert_eq!(bits(x).as_slice(), expected.as_slice());
                    repair_check(&a, false);
                } else if k == 8 {
                    t8(&a, x);
                }
                be_physical("direct", k, pv, x, common(&a.receipt).0);
                result.push([x[0].to_bits(), x[1].to_bits()]);
                drop(a);
            }
            Err(e) => {
                assert!(k > 8, "mandatory t8 repair {e:?}");
                assert_eq!(c.current_descriptor(), prev);
                assert_eq!(c.older_descriptor(), old);
                assert_eq!(c.current_values().as_slice().as_ptr(), ptr);
                let er = lower(&e);
                let cause = format!("{:?}", er.refusal);
                println!("N2D5B|direct_refusal|{k}|{e:?}");
                refusal = Some(cause);
                break;
            }
        }
    }
    (result, refusal)
}
fn scheduled_small() -> (Vec<[u64; 2]>, Option<String>) {
    let (ctx, mut permit, repair) =
        create_native_mna_driven_scheduled_physical_refinement_context_v1(
            ResourceRequestV1::ExplicitV1(caps(false)),
            slots(),
            &NO,
        )
        .unwrap();
    let j = ctx.open_job(caps(false), &NO).unwrap();
    let ts = (0..18).map(|k| k as f64).collect::<Vec<_>>();
    let mut tags = [1u64; 18];
    tags[0] = 0;
    connect!(j, 1, RC, &[1., 1., 0., 99.], &[2], &ts, &DR, st, p);
    plan!(j, permit, &ts, &tags, schedule);
    let guess = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let (mut c, ir) = j
        .start_native_mna_driven_scheduled_trajectory_v1(
            &mut permit,
            &schedule,
            &st,
            &guess,
            &p,
            gmres(false),
            policy(8),
            &NO,
        )
        .unwrap();
    sel(&ir.selection, 0, 0., 0);
    drop(guess);
    let mut result = vec![PREFIX[0]];
    let mut refusal = None;
    for k in 1..18 {
        let old = c.older_descriptor();
        let prev = c.current_descriptor();
        let pv = c.current_values().as_slice()[0];
        let ptr = c.current_values().as_slice().as_ptr();
        if k == 8 {
            let err = j
                .pull_native_mna_driven_scheduled_trajectory_v1(
                    &mut permit,
                    &mut c,
                    &st,
                    &p,
                    None,
                    gmres(false),
                    policy(8),
                    &NO,
                )
                .unwrap_err();
            let NativeMnaDrivenScheduledTrajectoryErrorV1::Advance { selection, error } = err
            else {
                panic!("expected strict refusal")
            };
            sel(&selection, k as u64, k as f64, 1);
            assert!(format!("{error:?}").contains("StorageLaw"));
            let cap = j
                .pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                    &mut permit,
                    &repair,
                    &mut c,
                    &st,
                    &p,
                    None,
                    gmres(false),
                    policy(1),
                    &NO,
                )
                .unwrap_err();
            let SE::Advance { selection, error } = cap else {
                panic!("expected cap")
            };
            sel(&selection, k as u64, k as f64, 1);
            assert_eq!(
                lower(&error).refusal,
                NativeMnaPhysicalRefinementRefusalV1::IterationLimit
            );
            assert_eq!(c.current_descriptor(), prev);
            assert_eq!(c.older_descriptor(), old);
            assert_eq!(c.current_values().as_slice().as_ptr(), ptr);
        }
        match j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &mut c,
            &st,
            &p,
            None,
            gmres(false),
            policy(8),
            &NO,
        ) {
            Ok(r) => {
                let a = accepted(r, k as u64, k as f64, 1);
                check(
                    &a,
                    c.current_descriptor(),
                    prev,
                    old,
                    c.older_descriptor(),
                    k as f64,
                    M::BackwardEuler,
                );
                assert_eq!(
                    c.current_descriptor().state.lineage_id,
                    prev.state.lineage_id + 1
                );
                assert_eq!(c.older_values().unwrap().as_slice().as_ptr(), ptr);
                let x = c.current_values().as_slice();
                if let Some(expected) = PREFIX.get(k) {
                    assert_eq!(bits(x).as_slice(), expected.as_slice());
                    repair_check(&a, false);
                } else if k == 8 {
                    t8(&a, x);
                }
                be_physical("scheduled", k, pv, x, common(&a.receipt).0);
                result.push([x[0].to_bits(), x[1].to_bits()]);
                drop(a);
            }
            Err(e) => {
                assert!(k > 8, "mandatory t8 repair {e:?}");
                let SE::Advance { selection, error } = e else {
                    panic!("unexpected schedule refusal")
                };
                sel(&selection, k as u64, k as f64, 1);
                assert_eq!(c.current_descriptor(), prev);
                assert_eq!(c.older_descriptor(), old);
                assert_eq!(c.current_values().as_slice().as_ptr(), ptr);
                let er = lower(&error);
                refusal = Some(format!("{:?}", er.refusal));
                println!("N2D5B|scheduled_refusal|{k}|{error:?}");
                break;
            }
        }
    }
    if result.len() == 18 {
        let before = ctx.snapshot().unwrap();
        assert!(matches!(
            j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                &mut permit,
                &repair,
                &mut c,
                &st,
                &p,
                None,
                gmres(false),
                policy(8),
                &NO
            )
            .unwrap(),
            P::Finished {
                last_step_index: 17
            }
        ));
        assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
    }
    (result, refusal)
}
#[test]
fn small_rc_authentic_direct_and_scheduled_prefix() {
    let a = direct_small();
    let b = scheduled_small();
    assert_eq!(a, b);
    assert!(a.0.len() >= 9);
    println!("N2D5B|small_prefix|{}|{:?}", a.0.len(), a.1);
}
#[test]
fn small_scheduled_bdf2_nonzero_and_zero_center() {
    for zero in [false, true] {
        let (ctx, mut permit, repair) =
            create_native_mna_driven_scheduled_physical_refinement_context_v1(
                ResourceRequestV1::ExplicitV1(caps(false)),
                slots(),
                &NO,
            )
            .unwrap();
        let j = ctx.open_job(caps(false), &NO).unwrap();
        let d = f64::from_bits(0x3cc0000000000000);
        let (o2, old, v, i, prior_i, t) = if zero {
            (1. - 27. * d, 1. - 3. * d, 1., 0., 24. * d, 1.5)
        } else {
            (1. - 4. * d, 1. - d, 1. + d, 1.5 * d, 3. * d, 2.)
        };
        let ts = [0., 1., t];
        let amps = [o2, old + prior_i, v + i];
        connect!(j, 1, RC, &[1., 1., o2, 99.], &[2], &ts, &amps, st, p);
        plan!(j, permit, &ts, &[0, 1, 2], schedule);
        let x = j.import_f64(&[o2, 0.], &NO).unwrap().0;
        let (mut c, ir) = j
            .start_native_mna_driven_scheduled_trajectory_v1(
                &mut permit,
                &schedule,
                &st,
                &x,
                &p,
                gmres(false),
                policy(8),
                &NO,
            )
            .unwrap();
        sel(&ir.selection, 0, 0., 0);
        let g = j.import_f64(&[old, prior_i], &NO).unwrap().0;
        let prev = c.current_descriptor();
        let a = accepted(
            j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                &mut permit,
                &repair,
                &mut c,
                &st,
                &p,
                Some(&g),
                gmres(false),
                policy(8),
                &NO,
            )
            .unwrap(),
            1,
            1.,
            1,
        );
        check(
            &a,
            c.current_descriptor(),
            prev,
            None,
            c.older_descriptor(),
            1.,
            M::BackwardEuler,
        );
        repair_check(&a, false);
        drop(a);
        let prev = c.current_descriptor();
        let older = c.older_descriptor();
        let g = j
            .import_f64(&[v, if zero { 0. } else { i + d }], &NO)
            .unwrap()
            .0;
        if zero {
            let e = j
                .pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                    &mut permit,
                    &repair,
                    &mut c,
                    &st,
                    &p,
                    Some(&g),
                    gmres(false),
                    policy(8),
                    &NO,
                )
                .unwrap_err();
            let SE::Advance { selection, error } = e else {
                panic!("expected genuine variable BDF2 lower refusal")
            };
            sel(&selection, 2, t, 2);
            let err = lower(&error);
            assert_eq!(
                err.refusal,
                NativeMnaPhysicalRefinementRefusalV1::ZeroResidualCenter
            );
            let e = err.refinement.unwrap();
            assert!(!e.repair_direction_issued);
            assert!(e.decision.is_none());
            assert_eq!(e.eligibility_work.unwrap().authorized, 64);
            assert_eq!(c.current_descriptor(), prev);
            assert_eq!(c.older_descriptor(), older);
            println!("N2D5B|variable_zero|{error:?}");
        } else {
            let a = accepted(
                j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                    &mut permit,
                    &repair,
                    &mut c,
                    &st,
                    &p,
                    Some(&g),
                    gmres(false),
                    policy(8),
                    &NO,
                )
                .unwrap(),
                2,
                t,
                2,
            );
            check(
                &a,
                c.current_descriptor(),
                prev,
                older,
                c.older_descriptor(),
                t,
                M::Bdf2,
            );
            repair_check(&a, true);
            let x = c.current_values().as_slice();
            rel(x[0], v);
            rel(x[1], i);
            rel(x[1], 1.5 * (x[0] - old) - 0.5 * (old - o2));
            let (r, _) = common(&a.receipt);
            let NativeRlcIntervalEnergyV1::Bdf2(e) = r.acceptance.physical.physical.energy.unwrap()
            else {
                panic!("wrong energy")
            };
            central(
                e.capacitor_change_j,
                (x[0] - old) * (x[0] + old) / 2.,
                v.abs() * (x[0] - old).abs(),
            );
            assert!(e.max_storage_energy_defect_j <= e.energy_allowance_j);
            assert!(e.max_g_identity_defect_j.is_finite());
            println!("N2D5B|fixed_bdf2|{:?}|{e:?}", bits(x));
        }
    }
}
#[test]
fn small_same_plan_interleaved_foreign_done_no_work() {
    let (ctx, mut permit, repair) =
        create_native_mna_driven_scheduled_physical_refinement_context_v1(
            ResourceRequestV1::ExplicitV1(caps(false)),
            slots(),
            &NO,
        )
        .unwrap();
    let j = ctx.open_job(caps(false), &NO).unwrap();
    connect!(
        j,
        1,
        RC,
        &[1., 1., 1., 99.],
        &[2],
        &[0., 2.],
        &[1., 1.],
        st,
        p
    );
    plan!(j, permit, &[0., 1., 2.], &[0, 1, 2], schedule);
    let x = j.import_f64(&[1., 0.], &NO).unwrap().0;
    let key = x.owner_id();
    let (mut a, _) = j
        .start_native_mna_driven_scheduled_trajectory_v1(
            &mut permit,
            &schedule,
            &st,
            &x,
            &p,
            gmres(false),
            policy(8),
            &NO,
        )
        .unwrap();
    let (mut b, _) = j
        .start_native_mna_driven_scheduled_trajectory_v1(
            &mut permit,
            &schedule,
            &st,
            &x,
            &p,
            gmres(false),
            policy(8),
            &NO,
        )
        .unwrap();
    drop(x);
    let (_f, _fp, fr) = create_native_mna_driven_scheduled_physical_refinement_context_v1(
        ResourceRequestV1::ExplicitV1(caps(false)),
        slots(),
        &NO,
    )
    .unwrap();
    for k in 1..=2 {
        for c in [&mut a, &mut b] {
            let prev = c.current_descriptor();
            let older = c.older_descriptor();
            let before = ctx.snapshot().unwrap();
            let e = j
                .pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                    &mut permit,
                    &fr,
                    c,
                    &st,
                    &p,
                    None,
                    gmres(false),
                    policy(8),
                    &NO,
                )
                .unwrap_err();
            let SE::Schedule { error } = e else {
                panic!("foreign capability before selection")
            };
            assert_eq!(error.stage, NativeMnaDrivenScheduleStageV1::Entry);
            assert_eq!(
                error.cause,
                NativeMnaDrivenScheduleCauseV1::WrongPermitContext
            );
            assert!(error.active_work.is_none() && error.ordinal.is_none());
            assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
            let advance = accepted(
                j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                    &mut permit,
                    &repair,
                    c,
                    &st,
                    &p,
                    None,
                    gmres(false),
                    policy(8),
                    &NO,
                )
                .unwrap(),
                k,
                k as f64,
                k,
            );
            check(
                &advance,
                c.current_descriptor(),
                prev,
                older,
                c.older_descriptor(),
                k as f64,
                if k == 1 { M::BackwardEuler } else { M::Bdf2 },
            );
            repair_check(&advance, false);
            assert_eq!(c.current_values().owner_id(), key);
            assert_eq!(c.current_values().as_slice(), &[1., 0.]);
            if let Some(r) = &advance.retired {
                assert_eq!(r.values().owner_id(), key);
            }
            drop(advance);
        }
        assert_eq!(
            (
                a.current_descriptor().state.lineage_id,
                b.current_descriptor().state.lineage_id
            ),
            (2 * k + 1, 2 * k + 2)
        );
    }
    let before = ctx.snapshot().unwrap();
    let prev = a.current_descriptor();
    assert!(matches!(
        j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &mut a,
            &st,
            &p,
            None,
            gmres(false),
            policy(8),
            &NO
        )
        .unwrap(),
        P::Finished { last_step_index: 2 }
    ));
    assert!(matches!(
        j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
            &mut permit,
            &fr,
            &mut a,
            &st,
            &p,
            None,
            gmres(false),
            policy(8),
            &NO
        )
        .unwrap_err(),
        SE::Schedule { .. }
    ));
    assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
    assert_eq!(a.current_descriptor(), prev);
}
const N: usize = 100_000;
fn scale_model(initial: f64, end: f64) -> (Vec<u64>, Vec<f64>, Vec<u64>, Vec<f64>) {
    let mut rec = Vec::with_capacity((4 * N - 1) * 5);
    let mut pp = Vec::with_capacity(5 * N - 1);
    let mut ord = Vec::with_capacity(N);
    for k in 0..N as u64 {
        rec.extend([
            0,
            k,
            N as u64,
            u64::MAX,
            u64::MAX,
            4,
            k,
            N as u64,
            u64::MAX,
            u64::MAX,
            2,
            N as u64,
            k,
            u64::MAX,
            u64::MAX,
        ]);
        pp.extend([1., 1., initial, 99.]);
        ord.push(3 * k + 2);
    }
    for k in 1..N as u64 {
        rec.extend([0, k - 1, k, u64::MAX, u64::MAX]);
        pp.push(1.);
    }
    let mut drive = vec![initial; N];
    drive.extend(vec![end; N]);
    (rec, pp, ord, drive)
}
fn connected_structure(st: &NativeMnaStructureV1) {
    let ptr = st.col_ptr().as_slice();
    let rows = st.row_idx().as_slice();
    assert_eq!(ptr.len(), 2 * N + 1);
    for k in 0..N {
        let col = &rows[ptr[k] as usize..ptr[k + 1] as usize];
        assert!(col.contains(&(k as u64)) && col.contains(&((k + N) as u64)));
        if k > 0 {
            assert!(col.contains(&((k - 1) as u64)));
        }
        if k + 1 < N {
            assert!(col.contains(&((k + 1) as u64)));
        }
        let col = &rows[ptr[k + N] as usize..ptr[k + N + 1] as usize];
        assert!(col.contains(&(k as u64)) && col.contains(&((k + N) as u64)));
    }
}
fn eq_state(x: &[f64]) {
    assert_eq!(x.len(), 2 * N);
    assert!(x[..N].iter().all(|&v| v == 1.) && x[N..].iter().all(|&v| v == 0.));
}
fn eq_receipt(a: &A, t: f64, owner: ResourceOwnerIdV1) {
    repair_check(a, false);
    let (r, _) = common(&a.receipt);
    assert_eq!(r.acceptance.state.x_owner_id, owner);
    assert_eq!(
        r.acceptance.nonlinear.counts,
        NativeMnaNonlinearCountsV1::default()
    );
    let p = r.acceptance.physical.physical;
    assert_eq!(
        (
            p.source_delivered_w,
            p.resistor_absorbed_w,
            p.capacitor_absorbed_w,
            p.capacitor_stored_j
        ),
        (N as f64, N as f64, 0., N as f64 / 2.)
    );
    assert_eq!(p.max_storage_relative, 0.);
    assert_eq!(
        matches!(r.sample, NativeMnaDrivePwlReceiptV1::Exact(_)),
        t == 2.
    );
}
// Independent resource reconciliation: all accepted-path fees are taken
// from the genuine nested receipts. No count-based fitted total, copy of the
// numeric state, or second solve. First failed audit/eligibility are separate.
fn scale_paid(
    r: &NativeMnaDrivenAcceptanceReceiptV1,
    repair: Option<NativeMnaPhysicalRefinementEvidenceV1>,
) -> u128 {
    let sample = match r.sample {
        NativeMnaDrivePwlReceiptV1::Exact(x) => x.time_validation.prepaid + x.lookup_work.prepaid,
        NativeMnaDrivePwlReceiptV1::Interpolated(x) => {
            x.time_validation.prepaid + x.lookup_work.prepaid + x.interpolation_work.prepaid
        }
    };
    let a = &r.acceptance;
    let n = a.nonlinear.work;
    let nonlinear = n.validate
        + n.initial_check
        + n.direction_schedule
        + n.original_csc
        + n.negative_rhs
        + n.normalization
        + n.normalized_csc
        + n.solver
        + n.original_audit
        + n.trial_schedule
        + n.candidate_scale
        + n.candidate_add
        + n.reevaluation_coefficient
        + n.reevaluation
        + n.decision;
    sample
        + a.time_validation.prepaid
        + a.initial_evaluation.work.prepaid
        + a.initial_evaluation
            .coefficient_work
            .map_or(0, |w| w.prepaid)
        + nonlinear
        + a.physical.work.prepaid
        + a.publication.prepaid
        + repair.map_or(0, |e| {
            e.first_audit.work.prepaid
                + e.eligibility_work
                    .expect("actual successful eligibility")
                    .prepaid
        })
}
type ScaleResourcePair = (ResourceContextSnapshotV1, ResourceJobSnapshotV1);
fn scale_snapshot(ctx: &ResourceContextV1, j: &JobBudgetV1) -> ScaleResourcePair {
    (ctx.snapshot().unwrap(), j.snapshot().unwrap())
}
fn scale_check_paid(
    ctx: &ResourceContextV1,
    j: &JobBudgetV1,
    before: ScaleResourcePair,
    paid: u128,
    label: &str,
) {
    let after = scale_snapshot(ctx, j);
    assert_eq!(after.0.work_spent - before.0.work_spent, paid);
    assert_eq!(after.1.work_spent - before.1.work_spent, paid);
    assert_eq!(after.0.payload_spent, before.0.payload_spent);
    assert_eq!(after.1.payload_spent, before.1.payload_spent);
    assert_eq!((after.0.pending_bytes, after.0.live_reservations), (0, 0));
    assert_eq!((after.1.pending_bytes, after.1.live_reservations), (0, 0));
    assert_eq!(after.0.health, ResourceLedgerHealthV1::Ready);
    println!("N2D5B|scale_paid|{label}|{paid}");
}
fn scale_check_cleanup(
    ctx: &ResourceContextV1,
    job: &JobBudgetV1,
    before_drop: ScaleResourcePair,
    label: &str,
) {
    let (c, j) = scale_snapshot(ctx, job);
    assert_eq!(
        (
            c.committed_bytes,
            c.pending_bytes,
            c.live_owners,
            c.live_pin_slots,
            c.live_reservations,
            c.disk_reserved
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(
        (
            j.pinned_bytes,
            j.pending_bytes,
            j.distinct_pins,
            j.live_reservations,
            j.disk_reserved
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!((c.live_job_slots, c.active_jobs, c.workers_held), (1, 1, 1));
    assert_eq!(j.workers_held, 1);
    assert_eq!(c.health, ResourceLedgerHealthV1::Ready);
    assert_eq!(
        (
            c.work_spent,
            c.payload_spent,
            c.peak_resident_bytes,
            c.allocator_attempts,
            c.allocator_returns,
            c.accepted_allocations
        ),
        (
            before_drop.0.work_spent,
            before_drop.0.payload_spent,
            before_drop.0.peak_resident_bytes,
            before_drop.0.allocator_attempts,
            before_drop.0.allocator_returns,
            before_drop.0.accepted_allocations
        )
    );
    assert_eq!(
        (j.work_spent, j.payload_spent, j.peak_resident_bytes),
        (
            before_drop.1.work_spent,
            before_drop.1.payload_spent,
            before_drop.1.peak_resident_bytes
        )
    );
    println!("N2D5B|scale_cleanup|{label}|{c:?}|{j:?}");
}
#[test]
#[ignore = "actual connected 100k scale; execute explicitly"]
fn scale_100k_equilibrium_direct() {
    let (ctx, mut permit, repair) =
        create_native_mna_driven_trajectory_physical_refinement_context_v1(
            ResourceRequestV1::ExplicitV1(caps(true)),
            slots(),
            &NO,
        )
        .unwrap();
    let j = ctx.open_job(caps(true), &NO).unwrap();
    let before_drop = {
        let (rec, pp, ord, drive) = scale_model(1., 1.);
        connect!(j, N as u64, &rec, &pp, &ord, &[0., 2.], &drive, st, p);
        connected_structure(&st);
        drop((rec, pp, ord, drive));
        let mut raw = vec![1.; N];
        raw.resize(2 * N, 0.);
        let g = j.import_f64(&raw, &NO).unwrap().0;
        drop(raw);
        let owner = g.owner_id();
        let before_initial = scale_snapshot(&ctx, &j);
        let (mut c, initial_receipt) = j
            .start_native_mna_driven_trajectory_v1(
                &mut permit,
                &st,
                &g,
                &p,
                0.,
                gmres(true),
                policy(8),
                &NO,
            )
            .unwrap();
        scale_check_paid(
            &ctx,
            &j,
            before_initial,
            scale_paid(&initial_receipt, None),
            "direct_initial",
        );
        drop(g);
        let base = ctx.snapshot().unwrap();
        for k in 1..=4 {
            let prev = c.current_descriptor();
            let older = c.older_descriptor();
            let t = k as f64 / 2.;
            let m = if k % 2 == 0 {
                M::Bdf2
            } else {
                M::BackwardEuler
            };
            let before_step = scale_snapshot(&ctx, &j);
            let a = j
                .advance_native_mna_driven_trajectory_with_physical_refinement_v1(
                    &mut permit,
                    &repair,
                    &mut c,
                    &st,
                    &p,
                    None,
                    m,
                    t,
                    gmres(true),
                    policy(8),
                    &NO,
                )
                .unwrap();
            check(
                &a,
                c.current_descriptor(),
                prev,
                older,
                c.older_descriptor(),
                t,
                m,
            );
            eq_state(c.current_values().as_slice());
            eq_receipt(&a, t, owner);
            let (receipt, repair) = common(&a.receipt);
            scale_check_paid(
                &ctx,
                &j,
                before_step,
                scale_paid(receipt, repair),
                "direct_step",
            );
            drop(a);
            assert_eq!(ctx.snapshot().unwrap().live_owners, base.live_owners);
        }
        println!("N2D5B|scale100k_direct_eq|{:?}", ctx.snapshot().unwrap());
        let terminal = scale_snapshot(&ctx, &j);
        drop(c);
        terminal
    };
    scale_check_cleanup(&ctx, &j, before_drop, "direct_eq");
}
#[test]
#[ignore = "actual connected 100k scale; execute explicitly"]
fn scale_100k_equilibrium_scheduled() {
    let (ctx, mut permit, repair) =
        create_native_mna_driven_scheduled_physical_refinement_context_v1(
            ResourceRequestV1::ExplicitV1(caps(true)),
            slots(),
            &NO,
        )
        .unwrap();
    let j = ctx.open_job(caps(true), &NO).unwrap();
    let before_drop = {
        let (rec, pp, ord, drive) = scale_model(1., 1.);
        connect!(j, N as u64, &rec, &pp, &ord, &[0., 2.], &drive, st, p);
        connected_structure(&st);
        drop((rec, pp, ord, drive));
        plan!(
            j,
            permit,
            &[0., 0.5, 1., 1.5, 2.],
            &[0, 1, 2, 1, 2],
            schedule
        );
        let mut raw = vec![1.; N];
        raw.resize(2 * N, 0.);
        let g = j.import_f64(&raw, &NO).unwrap().0;
        drop(raw);
        let owner = g.owner_id();
        let before_initial = scale_snapshot(&ctx, &j);
        let (mut c, ir) = j
            .start_native_mna_driven_scheduled_trajectory_v1(
                &mut permit,
                &schedule,
                &st,
                &g,
                &p,
                gmres(true),
                policy(8),
                &NO,
            )
            .unwrap();
        sel(&ir.selection, 0, 0., 0);
        scale_check_paid(
            &ctx,
            &j,
            before_initial,
            ir.selection.work.prepaid + scale_paid(&ir.acceptance, None),
            "scheduled_initial",
        );
        drop(g);
        let base = ctx.snapshot().unwrap();
        for k in 1..=4 {
            let prev = c.current_descriptor();
            let older = c.older_descriptor();
            let t = k as f64 / 2.;
            let tag = if k % 2 == 0 { 2 } else { 1 };
            let before_step = scale_snapshot(&ctx, &j);
            let a = accepted(
                j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                    &mut permit,
                    &repair,
                    &mut c,
                    &st,
                    &p,
                    None,
                    gmres(true),
                    policy(8),
                    &NO,
                )
                .unwrap(),
                k,
                t,
                tag,
            );
            check(
                &a,
                c.current_descriptor(),
                prev,
                older,
                c.older_descriptor(),
                t,
                if tag == 2 { M::Bdf2 } else { M::BackwardEuler },
            );
            eq_state(c.current_values().as_slice());
            eq_receipt(&a, t, owner);
            let (receipt, repair) = common(&a.receipt);
            scale_check_paid(
                &ctx,
                &j,
                before_step,
                16 + scale_paid(receipt, repair),
                "scheduled_step",
            );
            drop(a);
            assert_eq!(ctx.snapshot().unwrap().live_owners, base.live_owners);
        }
        let before_done = scale_snapshot(&ctx, &j);
        let before = ctx.snapshot().unwrap();
        assert!(matches!(
            j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
                &mut permit,
                &repair,
                &mut c,
                &st,
                &p,
                None,
                gmres(true),
                policy(8),
                &NO
            )
            .unwrap(),
            P::Finished { last_step_index: 4 }
        ));
        assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
        assert_eq!(scale_snapshot(&ctx, &j), before_done);
        println!("N2D5B|scale100k_scheduled_eq|{:?}", ctx.snapshot().unwrap());
        let terminal = scale_snapshot(&ctx, &j);
        drop(c);
        terminal
    };
    scale_check_cleanup(&ctx, &j, before_drop, "scheduled_eq");
}
#[test]
#[ignore = "actual connected 100k attempt; execute explicitly"]
fn scale_100k_nearzero_repair_attempt() {
    let (ctx, mut permit, repair) =
        create_native_mna_driven_scheduled_physical_refinement_context_v1(
            ResourceRequestV1::ExplicitV1(caps(true)),
            slots(),
            &NO,
        )
        .unwrap();
    let j = ctx.open_job(caps(true), &NO).unwrap();
    let before_drop = {
        let d = f64::from_bits(0x3cb0000000000000);
        let initial = 1. - 2. * d;
        let v = 1. - d;
        let (rec, pp, ord, drive) = scale_model(initial, 1.);
        connect!(j, N as u64, &rec, &pp, &ord, &[0., 1.], &drive, st, p);
        connected_structure(&st);
        drop((rec, pp, ord, drive));
        plan!(j, permit, &[0., 1.], &[0, 1], schedule);
        let mut raw = vec![initial; N];
        raw.resize(2 * N, 0.);
        let g = j.import_f64(&raw, &NO).unwrap().0;
        let before_initial = scale_snapshot(&ctx, &j);
        let (mut c, ir) = j
            .start_native_mna_driven_scheduled_trajectory_v1(
                &mut permit,
                &schedule,
                &st,
                &g,
                &p,
                gmres(true),
                policy(8),
                &NO,
            )
            .unwrap();
        sel(&ir.selection, 0, 0., 0);
        scale_check_paid(
            &ctx,
            &j,
            before_initial,
            ir.selection.work.prepaid + scale_paid(&ir.acceptance, None),
            "nearzero_initial",
        );
        assert_eq!(c.current_values().as_slice(), raw);
        drop(g);
        raw[..N].fill(v);
        raw[N..].fill(2. * d);
        let bad = j.import_f64(&raw, &NO).unwrap().0;
        drop(raw);
        let prev = c.current_descriptor();
        let ptr = c.current_values().as_slice().as_ptr();
        let base = ctx.snapshot().unwrap();
        let before_attempt = scale_snapshot(&ctx, &j);
        match j.pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1(
            &mut permit,
            &repair,
            &mut c,
            &st,
            &p,
            Some(&bad),
            gmres(true),
            policy(8),
            &NO,
        ) {
            Ok(r) => {
                let a = accepted(r, 1, 1., 1);
                check(
                    &a,
                    c.current_descriptor(),
                    prev,
                    None,
                    c.older_descriptor(),
                    1.,
                    M::BackwardEuler,
                );
                repair_check(&a, true);
                let (receipt, evidence) = common(&a.receipt);
                scale_check_paid(
                    &ctx,
                    &j,
                    before_attempt,
                    16 + scale_paid(receipt, evidence),
                    "nearzero_accepted",
                );
                let x = c.current_values().as_slice();
                assert_eq!(x.len(), 2 * N);
                // Actual each node & actual branch are checked, including actual connected chain contribution.
                for k in 0..N {
                    let voltage = x[k];
                    let branch = x[N + k];
                    let delta = voltage - initial;
                    central(branch, delta, branch.abs() + delta.abs());
                    let mut r = voltage + branch - 1.;
                    let mut scale = voltage.abs() + branch.abs() + 1.;
                    if k > 0 {
                        let q = voltage - x[k - 1];
                        r += q;
                        scale += q.abs();
                    }
                    if k + 1 < N {
                        let q = voltage - x[k + 1];
                        r += q;
                        scale += q.abs();
                    }
                    assert!(r.abs() <= 128. * f64::EPSILON * scale);
                    central(voltage, v, 2.);
                }
                let (r, _) = common(&a.receipt);
                let p = r.acceptance.physical.physical;
                central(p.source_delivered_w, N as f64 * v, N as f64);
                central(p.resistor_absorbed_w, N as f64 * v * v, N as f64);
                central(p.capacitor_stored_j, N as f64 * v * v / 2., N as f64);
                println!(
                    "N2D5B|scale100k_repair_accepted|{:?}|{:?}",
                    p,
                    common(&a.receipt).1
                );
                drop(a);
            }
            Err(e) => {
                let SE::Advance { selection, error } = e else {
                    panic!("expected actual lower attempted step")
                };
                sel(&selection, 1, 1., 1);
                let e = lower(&error);
                assert_eq!(c.current_descriptor(), prev);
                assert!(c.older_descriptor().is_none());
                assert_eq!(c.current_values().as_slice().as_ptr(), ptr);
                assert!(
                    c.current_values().as_slice()[..N]
                        .iter()
                        .all(|&x| x == initial)
                        && c.current_values().as_slice()[N..].iter().all(|&x| x == 0.)
                );
                assert_eq!(ctx.snapshot().unwrap().live_owners, base.live_owners);
                let after_refusal = scale_snapshot(&ctx, &j);
                let paid = after_refusal.0.work_spent - before_attempt.0.work_spent;
                assert!(paid >= selection.work.prepaid);
                assert_eq!(
                    after_refusal.1.work_spent - before_attempt.1.work_spent,
                    paid
                );
                assert_eq!(
                    (after_refusal.0.payload_spent, after_refusal.1.payload_spent),
                    (
                        before_attempt.0.payload_spent,
                        before_attempt.1.payload_spent
                    )
                );
                assert_eq!(
                    (
                        after_refusal.0.pending_bytes,
                        after_refusal.0.live_reservations,
                        after_refusal.0.live_pin_slots,
                        after_refusal.0.committed_bytes
                    ),
                    (
                        before_attempt.0.pending_bytes,
                        before_attempt.0.live_reservations,
                        before_attempt.0.live_pin_slots,
                        before_attempt.0.committed_bytes
                    )
                );
                println!("N2D5B|scale_paid_refusal|{paid}|{e:?}");
                println!("N2D5B|scale100k_repair_genuine_refusal|{e:?}");
            }
        }
        println!(
            "N2D5B|scale100k_attempt_resource|{:?}",
            ctx.snapshot().unwrap()
        );
        scale_snapshot(&ctx, &j)
    };
    scale_check_cleanup(&ctx, &j, before_drop, "nearzero_attempt");
}
