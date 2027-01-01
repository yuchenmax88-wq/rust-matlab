//! Independent N5b2d pre-code open-authored cursor tests.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type IM = NativeMnaEvaluationMethodV1;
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
type Pull<'j> = NativeMnaDrivenOpenTimedEventPullV1<'j>;
type Error = NativeMnaDrivenOpenTimedEventErrorV1;
type Code = NativeMnaDrivenTimedEventInputCodeV1;
type Receipt = NativeMnaDrivenOpenAcceptanceReceiptV1;
type Gauge = NativeMnaVoltageGaugeOutcomeV1;
type Rank = NativeCscRankOutcomeV1;
type Proof = NativeCscRankProofV1;
fn context() -> (ResourceContextV1, NativeMnaDrivenOpenTimedEventPermitV1) {
    create_native_mna_driven_open_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        slots(),
        &NO,
    )
    .unwrap()
}
fn selection(
    r: NativeMnaDrivenScheduleSelectionReceiptV1,
    k: u64,
    time: f64,
    tag: u64,
    owners: [ResourceOwnerIdV1; 2],
) {
    assert_eq!(
        (
            r.ordinal,
            r.target_time_bits,
            r.method_tag,
            r.owner_ids,
            r.work.authorized
        ),
        (k, time.to_bits(), tag, owners, 16)
    );
}
fn proof(r: &Receipt, d: NativeMnaDrivenAcceptedStateDescriptorV1, open: u64) {
    let p = &r.acceptance.acceptance;
    assert_eq!(r.acceptance.program, d.program);
    assert_eq!(p.state, d.state);
    let e = p.nonlinear.final_eval_descriptor;
    assert_eq!(e.source, d.state.source);
    assert_eq!(e.x_owner_id, d.state.x_owner_id);
    assert_eq!(e.mode, d.state.method);
    assert_eq!(r.gauge.descriptor, e);
    assert_eq!(p.physical.descriptor, e);
    assert_eq!(r.gauge.open_devices, open);
    assert!(matches!(r.gauge.outcome, Gauge::Referenced { .. }));
    assert!(matches!(r.rank.outcome, Rank::Proven { .. }));
    assert_eq!(r.rank.matrix, r.canonical.matrix);
    assert_eq!(r.canonical.matrix.nnz, e.numeric_nnz);
    assert_eq!(r.canonical.matrix.value_owner, e.output_owner_ids[2]);
    assert_eq!(r.previous_lineage_id, d.state.predecessor_lineage_id);
    let n = u128::from(d.state.source.unknowns);
    assert_eq!(
        r.canonical.prepaid,
        2 * (n + 1) + n + 4 * u128::from(e.numeric_nnz)
    );
    assert_eq!(p.time_validation.authorized, 64);
    assert_eq!(p.publication.authorized, 64);
    match r.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(q) => {
            assert_eq!(q.descriptor.program, d.program);
            assert_eq!(q.descriptor.target_time_bits, d.state.time_bits);
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(q) => {
            assert_eq!(q.descriptor.program, d.program);
            assert_eq!(q.descriptor.target_time_bits, d.state.time_bits);
        }
    }
}
fn unchanged(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.pending_bytes,
            a.committed_bytes,
            a.payload_spent
        ),
        (
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.pending_bytes,
            b.committed_bytes,
            b.payload_spent
        )
    );
}
#[test]
fn rc_actual_event_retirement_restart_and_program_switch() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let raw = j
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1.5, 1., 1., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &raw, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[2], &NO).unwrap().0;
    let times = j.import_f64(&[0., 2., 6.], &NO).unwrap().0;
    let v = j.import_f64(&[1.5; 3], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v2(&s, &o, &times, &v, &NO)
        .unwrap()
        .0;
    let v = j.import_f64(&[-0.; 3], &NO).unwrap().0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &times, &v, &NO)
        .unwrap()
        .0;
    let ts = j.import_f64(&[0., 1., 1., 3., 5.], &NO).unwrap().0;
    let ms = j.import_u64(&[0, 1, 3, 1, 2], &NO).unwrap().0;
    let (schedule, sr) = j
        .bind_native_mna_driven_open_timed_schedule_v1(&permit, &ts, &ms, &NO)
        .unwrap();
    assert_eq!(sr.metadata_work.authorized, 64);
    assert_eq!(sr.scan_work.authorized, 80);
    let owners = [ts.owner_id(), ms.owner_id()];
    let x = j.import_f64(&[1., -3.], &NO).unwrap().0;
    let (mut cur, r) = j
        .start_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &schedule,
            &s,
            &x,
            &left,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    selection(r.selection, 0, 0., 0, owners);
    proof(&r.acceptance, cur.current_descriptor(), 0);
    let initial = cur.current_descriptor();
    assert_eq!(cur.current_as_slice(), [1., -3.]);
    assert!(cur.older_descriptor().is_none());
    let x1 = j.import_f64(&[0.25, -0.75], &NO).unwrap().0;
    let e = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&right),
            Some(&x1),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap_err();
    assert!(
        matches!(e,Error::Input{selection:Some(q),code:Code::UnexpectedRightProgram} if q.ordinal==1)
    );
    assert_eq!(cur.current_descriptor(), initial);
    let Pull::Advanced {
        selection: q,
        acceptance: r,
        retired: None,
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            Some(&x1),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual BE")
    };
    selection(q, 1, 1., 1, owners);
    proof(&r, cur.current_descriptor(), 0);
    let before_event = cur.current_descriptor();
    assert_eq!(cur.older_descriptor(), Some(initial));
    assert_eq!(cur.current_as_slice(), [0.25, -0.75]);
    let x2 = j.import_f64(&[0.25, -0.375], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let e = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            Some(&x2),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap_err();
    assert!(
        matches!(e,Error::Input{selection:Some(q),code:Code::MissingRightProgram} if q.ordinal==2)
    );
    unchanged(before, ctx.snapshot().unwrap());
    assert_eq!(cur.current_descriptor(), before_event);
    let e = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&left),
            Some(&x2),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap_err();
    assert!(
        matches!(e,Error::Event{selection:q,error:NativeMnaDrivenOpenEventAcceptanceErrorV1{cause:NativeMnaDrivenOpenEventAcceptanceCauseV1::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower{error:NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,sample:None}}),..}} if q.ordinal==2 && matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Input{code:NativeMnaInitialAcceptanceCodeV1::SameProgram,..}))
    );
    assert_eq!(cur.current_descriptor(), before_event);
    let Pull::Event {
        selection: q,
        acceptance: r,
        previous,
        retired: Some(retired),
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&right),
            Some(&x2),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("real Event")
    };
    selection(q, 2, 1., 3, owners);
    proof(&r.acceptance, cur.current_descriptor(), 1);
    let event = cur.current_descriptor();
    assert_eq!(event.state.lineage_id, 3);
    assert_eq!(event.state.method, IM::Event);
    assert_eq!(event.state.h_bits, None);
    assert_eq!(r.previous_program, before_event.program);
    assert_eq!(previous.descriptor(), before_event);
    assert_eq!(previous.as_slice(), [0.25, -0.75]);
    assert_eq!(retired.descriptor(), initial);
    assert_eq!(retired.as_slice(), [1., -3.]);
    assert!(cur.older_descriptor().is_none());
    assert_eq!(cur.current_as_slice(), [0.25, -0.375]);
    let pr = r.acceptance.acceptance.acceptance.physical.physical;
    ph(pr, [0., 0.09375, -0.09375, 0., 0.03125, 0.]);
    assert_eq!(pr.energy, None);
    assert!(
        matches!(r.acceptance.acceptance.sample,NativeMnaDrivePwlReceiptV1::Interpolated(q) if q.initialized_values==1 && q.interpolation_work.authorized==512)
    );
    drop(previous);
    drop(retired);
    let x3 = j.import_f64(&[0.0625, -0.09375], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let e = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            Some(&x3),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap_err();
    assert!(matches!(e, Error::Program { .. }));
    assert_eq!(before.work_spent, ctx.snapshot().unwrap().work_spent);
    unchanged(before, ctx.snapshot().unwrap());
    assert_eq!(cur.current_descriptor(), event);
    let Pull::Advanced {
        selection: q,
        acceptance: r,
        retired: None,
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            None,
            Some(&x3),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("restart BE")
    };
    selection(q, 3, 3., 1, owners);
    proof(&r, cur.current_descriptor(), 1);
    let be = cur.current_descriptor();
    assert_eq!(cur.older_descriptor(), Some(event));
    assert_eq!(cur.current_as_slice(), [0.0625, -0.09375]);
    let x4 = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let Pull::Advanced {
        selection: q,
        acceptance: r,
        retired: Some(retired),
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            None,
            Some(&x4),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual BDF2")
    };
    selection(q, 4, 5., 2, owners);
    proof(&r, cur.current_descriptor(), 1);
    assert_eq!(cur.current_as_slice(), [0., 0.]);
    assert_eq!(cur.older_descriptor(), Some(be));
    assert_eq!(retired.descriptor(), event);
    assert_eq!(r.older_lineage_id, Some(3));
    drop(retired);
    let before = ctx.snapshot().unwrap();
    let e = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            Some(&left),
            None,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap_err();
    assert!(matches!(
        e,
        Error::Input {
            selection: None,
            code: Code::UnexpectedRightProgram
        }
    ));
    assert!(matches!(
        j.pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            None,
            None,
            gm(2),
            policy(),
            &NO
        )
        .unwrap(),
        Pull::Finished { last_step_index: 4 }
    ));
    assert_eq!(before.work_spent, ctx.snapshot().unwrap().work_spent);
    unchanged(before, ctx.snapshot().unwrap());
}

#[test]
fn original_half_step_rc_is_genuinely_unproven() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let raw = j
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1.5, 1., 1., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &raw, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[2], &NO).unwrap().0;
    let times = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let v = j.import_f64(&[0.5; 2], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v2(&s, &o, &times, &v, &NO)
        .unwrap()
        .0;
    let ts = j.import_f64(&[0., 0.5], &NO).unwrap().0;
    let ms = j.import_u64(&[0, 1], &NO).unwrap().0;
    let (schedule, _) = j
        .bind_native_mna_driven_open_timed_schedule_v1(&permit, &ts, &ms, &NO)
        .unwrap();
    let x = j.import_f64(&[1., -2.], &NO).unwrap().0;
    let (mut cur, _) = j
        .start_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &schedule,
            &s,
            &x,
            &left,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    let y = j.import_f64(&[0.5, -1.], &NO).unwrap().0;
    let initial = cur.current_descriptor();
    let before = ctx.snapshot().unwrap();
    let Error::Advance {
        selection: q,
        error,
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            Some(&y),
            gm(2),
            policy(),
            &NO,
        )
        .unwrap_err()
    else {
        panic!("original genuine rank diagnostic")
    };
    assert_eq!(q.ordinal, 1);
    assert!(matches!(
        error.diagnostics.gauge.unwrap().outcome,
        Gauge::Referenced { .. }
    ));
    let rank = error.diagnostics.rank.unwrap();
    assert_eq!(error.diagnostics.canonical.unwrap().matrix, rank.matrix);
    assert!(
        matches!(rank.outcome, Rank::Unproven { code: NativeCscRankUnprovenCodeV1::NotWeaklyDominant, site } if site.row == Some(1))
    );
    assert!(matches!(
        error.cause,
        NativeMnaDrivenOpenAcceptanceCauseV1::Diagnostic {
            cause: NativeMnaOpenDiagnosticCauseV1::Unproven,
            ..
        }
    ));
    unchanged(before, ctx.snapshot().unwrap());
    assert_eq!(cur.current_descriptor(), initial);
    assert!(cur.older_descriptor().is_none());
}

#[test]
fn authored_invalid_phase_raw_time_and_floating_retry() {
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    use NativeMnaDrivenScheduleCodeV1 as C;
    for (ts, tags, k, code) in [
        (vec![0.], vec![3], 0, C::InvalidMethodPhase),
        (vec![0., 0.], vec![0, 3], 1, C::InvalidMethodPhase),
        (vec![-1., -0., 0.], vec![0, 1, 3], 2, C::EventTimeMismatch),
        (
            vec![0., 1., 1., 2.],
            vec![0, 1, 3, 2],
            3,
            C::InvalidMethodPhase,
        ),
        (vec![0., 1., 1.], vec![0, 1, 1], 2, C::NotIncreasing),
    ] {
        let t = j.import_f64(&ts, &NO).unwrap().0;
        let m = j.import_u64(&tags, &NO).unwrap().0;
        let e = j
            .bind_native_mna_driven_open_timed_schedule_v1(&permit, &t, &m, &NO)
            .unwrap_err();
        assert!(matches!(e.cause,NativeMnaDrivenScheduleCauseV1::Input{code:c,..} if c==code));
        assert_eq!(e.ordinal, Some(k));
        assert_eq!(e.target_time_bits, Some(ts[k as usize].to_bits()));
    }
    let raw = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &raw, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let t = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let l = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let r = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let recovery = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &t, &l, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &t, &r, &NO)
        .unwrap()
        .0;
    let recover = j
        .bind_native_mna_drive_program_v2(&s, &o, &t, &recovery, &NO)
        .unwrap()
        .0;
    let t = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let (schedule, _) = j
        .bind_native_mna_driven_open_timed_schedule_v1(&permit, &t, &m, &NO)
        .unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let (mut cur, _) = j
        .start_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &schedule,
            &s,
            &x,
            &left,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap();
    assert!(matches!(
        j.pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            None,
            gm(1),
            policy(),
            &NO
        )
        .unwrap(),
        Pull::Advanced { .. }
    ));
    let before = ctx.snapshot().unwrap();
    let active = cur.current_descriptor();
    let older = cur.older_descriptor();
    let Error::Event {
        selection: q,
        error: e,
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&right),
            None,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap_err()
    else {
        panic!("actual floating")
    };
    assert_eq!(q.ordinal, 2);
    assert!(matches!(
        e.cause,
        NativeMnaDrivenOpenEventAcceptanceCauseV1::Diagnostic {
            cause: NativeMnaOpenDiagnosticCauseV1::Floating,
            ..
        }
    ));
    assert!(matches!(
        e.diagnostics.gauge.unwrap().outcome,
        Gauge::Floating { .. }
    ));
    assert!(e.diagnostics.canonical.is_none() && e.diagnostics.rank.is_none());
    unchanged(before, ctx.snapshot().unwrap());
    assert_eq!(cur.current_descriptor(), active);
    assert_eq!(cur.older_descriptor(), older);
    let Pull::Event {
        selection: q,
        acceptance: r,
        previous,
        retired: Some(retired),
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&recover),
            None,
            gm(1),
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual retry")
    };
    assert_eq!(q.ordinal, 2);
    proof(&r.acceptance, cur.current_descriptor(), 0);
    assert_eq!(cur.current_descriptor().state.lineage_id, 3);
    assert_eq!(previous.descriptor(), active);
    assert_eq!(Some(retired.descriptor()), older);
    assert!(cur.older_descriptor().is_none());
}

#[test]
#[ignore = "actual connected 100k authored open Event"]
fn connected_100k_authored_open_event_restart() {
    const N: u64 = 100_000;
    let (ctx, mut permit) = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let mut t = Vec::new();
    let mut p = Vec::new();
    let mut ord = Vec::new();
    for k in 0..N {
        t.extend([10, k, k + 1, X, X, 10, k, N, X, X]);
        p.extend([1., 1.]);
        ord.push(2 * k + 1);
    }
    let t = j.import_u64(&t, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(N, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let t = j.import_f64(&[0., 3.], &NO).unwrap().0;
    let l = j.import_f64(&vec![1.; 2 * N as usize], &NO).unwrap().0;
    let r = j.import_f64(&vec![-0.; 2 * N as usize], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v2(&s, &o, &t, &l, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &t, &r, &NO)
        .unwrap()
        .0;
    let t = j.import_f64(&[0., 1., 1., 2.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3, 1], &NO).unwrap().0;
    let (schedule, _) = j
        .bind_native_mna_driven_open_timed_schedule_v1(&permit, &t, &m, &NO)
        .unwrap();
    let x = j.import_f64(&vec![0.; N as usize], &NO).unwrap().0;
    let (mut cur, r) = j
        .start_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &schedule,
            &s,
            &x,
            &left,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap();
    proof(&r.acceptance, cur.current_descriptor(), 0);
    let initial = cur.current_descriptor();
    let Pull::Advanced {
        acceptance: r,
        retired: None,
        ..
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            None,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual BE")
    };
    proof(&r, cur.current_descriptor(), 0);
    let be = cur.current_descriptor();
    let Pull::Event {
        acceptance: r,
        previous,
        retired: Some(retired),
        ..
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&right),
            None,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual Event")
    };
    assert_eq!(previous.descriptor(), be);
    assert_eq!(retired.descriptor(), initial);
    drop(previous);
    drop(retired);
    proof(&r.acceptance, cur.current_descriptor(), N);
    assert_eq!(r.acceptance.canonical.matrix.nnz, 3 * N - 2);
    assert_eq!(
        r.acceptance.rank.outcome,
        Rank::Proven {
            proof: Proof::WeaklyChainedDominant
        }
    );
    assert_eq!(r.acceptance.rank.reached_rows, N);
    assert_eq!(r.acceptance.rank.strict_rows, 1);
    assert!(
        matches!(r.acceptance.acceptance.sample,NativeMnaDrivePwlReceiptV1::Interpolated(q) if q.initialized_values==N && q.interpolation_work.authorized==512*u128::from(N))
    );
    assert!(cur.older_descriptor().is_none());
    let event = cur.current_descriptor();
    let Pull::Advanced {
        acceptance: r,
        retired: None,
        ..
    } = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            None,
            None,
            gm(N),
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("restart")
    };
    proof(&r, cur.current_descriptor(), N);
    assert_eq!(cur.older_descriptor(), Some(event));
    assert_eq!(cur.current_descriptor().state.lineage_id, 4);
    assert!(cur.current_as_slice().iter().all(|v| *v == 0.));
    assert!(matches!(
        j.pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            None,
            None,
            gm(N),
            policy(),
            &NO
        )
        .unwrap(),
        Pull::Finished { last_step_index: 3 }
    ));
}
