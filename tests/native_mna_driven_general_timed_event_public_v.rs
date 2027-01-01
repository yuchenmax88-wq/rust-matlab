//! Independent N6a5 general timed Event MNA acceptance numerical preregistration.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type GReceipt = NativeMnaDrivenGeneralAcceptanceReceiptV1;
type Cause = NativeMnaDrivenGeneralEventAcceptanceCauseV1;
type Pull<'j> = NativeMnaDrivenGeneralTimedEventPullV1<'j>;
type Error = NativeMnaDrivenGeneralTimedEventErrorV1;
type Code = NativeMnaDrivenTimedEventInputCodeV1;
type D = NativeMnaGeneralDiagnosticCauseV1;
type Method = NativeMnaEvaluationMethodV1;
type Disp = NativeMnaInitialAcceptanceDispositionV1;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 768 << 20,
        work_credits: 8_000_000_000,
        payload_bytes: 128 << 20,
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
fn context() -> (ResourceContextV1, NativeMnaDrivenGeneralTimedEventPermitV1) {
    create_native_mna_driven_general_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        slots(),
        &NO,
    )
    .unwrap()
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
        direction_profile: NativeMnaDirectionProfileV1::Unprojected,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 1e-12,
            absolute_v: 1e-12,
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
fn linear(cap: u64) -> NativeMnaGeneralLinearPolicyV1 {
    let correction = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::OrdinaryF64,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: cap,
    };
    NativeMnaGeneralLinearPolicyV1 {
        correction,
        solve: NativeCscLuSolvePolicyV1 {
            audit: NativeCscLuAuditV1::ExactComponentwise,
            relative_tolerance_bits: 0,
        },
        terminal: NativeCscLuPolicyV1 {
            profile: NativeCscLuProfileV1::CertifiedPivots,
            ..correction
        },
    }
}
fn refused(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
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
fn physical(r: &GReceipt, expected: [f64; 6]) {
    let p = r.acceptance.acceptance.physical.physical;
    assert_eq!(
        [
            p.source_delivered_w,
            p.resistor_absorbed_w,
            p.capacitor_absorbed_w,
            p.inductor_absorbed_w,
            p.capacitor_stored_j,
            p.inductor_stored_j
        ],
        expected
    );
    assert_eq!(p.max_kcl_a, 0.);
    assert_eq!(p.power_balance_w, 0.);
    assert!(
        p.max_kcl_relative <= 64. * f64::EPSILON
            && p.max_storage_relative <= 64. * f64::EPSILON
            && p.max_voltage_source_relative <= 64. * f64::EPSILON
    );
}
fn csc_actual(c: NativeMnaOpenCanonicalReceiptV1, e: NativeMnaEvaluationDescriptorV1) {
    assert_eq!(
        c.matrix.shape,
        CscShapeV1 {
            rows: e.source.unknowns,
            cols: e.source.unknowns
        }
    );
    assert_eq!(c.matrix.nnz, e.numeric_nnz);
    assert_eq!(
        [c.matrix.ptr_owner, c.matrix.row_owner],
        e.numeric_coordinate_owner_ids
    );
    assert_eq!(c.matrix.value_owner, e.output_owner_ids[2]);
}
fn controls(tags: &mut Vec<u64>, par: &mut Vec<f64>, tag: [u64; 5], value: f64) {
    tags.extend(tag);
    par.push(value);
}
type EventDeck = (Vec<u64>, Vec<f64>, Vec<u64>, Vec<f64>, Vec<f64>);
fn event_deck(n: u64, diag: [f64; 2], off: [f64; 2]) -> EventDeck {
    let mut tags = Vec::new();
    let mut p = Vec::new();
    let mut ord = Vec::new();
    let mut l = Vec::new();
    let mut r0 = Vec::new();
    let mut r2 = Vec::new();
    for r in (0..n).step_by(2) {
        for (i, g) in [(r, diag[0]), (r + 1, diag[1])] {
            controls(&mut tags, &mut p, [10, i, n, X, X], g);
        }
        controls(&mut tags, &mut p, [3, r, n, r + 1, n], off[0]);
        controls(&mut tags, &mut p, [3, r + 1, n, r, n], off[1]);
        if r + 2 < n {
            controls(&mut tags, &mut p, [3, r, n, r + 2, n], 0.25);
        }
        for i in [r, r + 1] {
            ord.push(p.len() as u64);
            controls(&mut tags, &mut p, [10, i, n, X, X], 2.);
            l.push(2.);
            r0.push(0.);
            r2.push(0.);
        }
        for (i, b) in [
            (r, diag[0] + off[0] + if r + 2 < n { 0.25 } else { 0. }),
            (r + 1, diag[1] + off[1]),
        ] {
            ord.push(p.len() as u64);
            controls(&mut tags, &mut p, [2, n, i, X, X], 0.);
            l.push(0.);
            r0.push(0.);
            r2.push(2. * b);
        }
    }
    let ll = l.clone();
    l.extend(ll);
    r0.extend(r2);
    (tags, p, ord, l, r0)
}
fn sel(
    q: NativeMnaDrivenScheduleSelectionReceiptV1,
    k: u64,
    t: f64,
    tag: u64,
    owners: [ResourceOwnerIdV1; 2],
) {
    assert_eq!(
        (
            q.ordinal,
            q.target_time_bits,
            q.method_tag,
            q.owner_ids,
            q.work.authorized
        ),
        (k, t.to_bits(), tag, owners, 16)
    );
}
#[allow(clippy::too_many_arguments)]
fn proof(
    r: &GReceipt,
    d: NativeMnaDrivenAcceptedStateDescriptorV1,
    time: f64,
    method: Method,
    h: Option<f64>,
    k: u64,
    prior: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
    older: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
    nnz: u64,
    fill: u64,
    corrected: bool,
    bracket: (u64, u64),
) {
    let p = &r.acceptance.acceptance;
    let e = p.nonlinear.final_eval_descriptor;
    let n = d.state.source.unknowns;
    assert_eq!(p.state, d.state);
    assert_eq!(r.acceptance.program, d.program);
    assert_eq!(d.state.time_bits, time.to_bits());
    assert_eq!(d.state.method, method);
    assert_eq!(d.state.h_bits, h.map(f64::to_bits));
    assert_eq!(d.state.step_index, k);
    assert_eq!(d.state.lineage_id, k + 1);
    assert_eq!(r.previous_lineage_id, prior.map(|d| d.state.lineage_id));
    assert_eq!(r.older_lineage_id, older.map(|d| d.state.lineage_id));
    assert_eq!(d.state.predecessor_lineage_id, r.previous_lineage_id);
    let hist = [
        prior.map(|d| d.state.x_owner_id),
        older.map(|d| d.state.x_owner_id),
    ];
    assert_eq!(e.history_owner_ids, hist);
    assert_eq!(p.physical.history_owner_ids, hist);
    assert_eq!(e.x_owner_id, d.state.x_owner_id);
    assert_eq!(e.source, d.state.source);
    assert_eq!(e.mode, method);
    assert_eq!(r.gauge.descriptor, e);
    assert_eq!(p.physical.descriptor, e);
    assert!(matches!(
        r.gauge.outcome,
        NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
    ));
    csc_actual(r.canonical, e);
    assert_eq!(e.numeric_nnz, nnz);
    let f = r.terminal_factor;
    assert_eq!(f.descriptor.source, r.canonical.matrix);
    assert_eq!(
        f.descriptor.rank,
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: n }
    );
    assert_eq!(f.descriptor.fill_insertions, fill);
    assert_eq!(f.descriptor.placements, nnz + fill);
    assert_eq!(p.nonlinear.last_completed_projection, None);
    assert_eq!(p.nonlinear.last_completed_defect_refinement, None);
    assert_eq!(
        (
            p.nonlinear.work.normalization,
            p.nonlinear.work.normalized_csc
        ),
        (0, 0)
    );
    assert_eq!(
        p.nonlinear.work.solver,
        r.directions.factor_prepaid + r.directions.solve_prepaid
    );
    assert_eq!(p.time_validation.authorized, 64);
    assert_eq!(p.publication.authorized, 64);
    if corrected {
        assert_eq!(p.disposition, Disp::MovedCorrected);
        assert_eq!(p.nonlinear.counts.directions_completed, 1);
        assert_eq!(p.nonlinear.counts.accepted_iterations, 1);
        let q = r.directions.last_completed.unwrap();
        csc_actual(q.original_csc, q.input);
        assert_eq!(q.factor.descriptor.source, q.original_csc.matrix);
        assert_eq!(q.solve.factor, q.factor.descriptor);
        assert_eq!(q.solve.rhs_owner_id, q.negative_rhs.owner);
        assert_eq!(q.original_audit.checked_rows, n);
        assert_ne!(
            q.original_csc.matrix.value_owner,
            r.canonical.matrix.value_owner
        );
        assert_ne!(q.solve.output_owner_id, d.state.x_owner_id);
        assert_eq!(r.directions.factor_prepaid, q.factor.work.prepaid);
        assert_eq!(r.directions.solve_prepaid, q.solve.work.prepaid);
    } else {
        assert_eq!(p.disposition, Disp::RepinnedAdequate);
        assert_eq!(p.nonlinear.counts.directions_completed, 0);
        assert_eq!(r.directions.last_completed, None);
    }
    match r.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(q) => {
            assert_eq!(bracket.0, bracket.1);
            assert_eq!(q.descriptor.program, d.program);
            assert_eq!(q.descriptor.target_time_bits, time.to_bits());
            assert_eq!(q.descriptor.knot_index, bracket.0);
            assert_eq!(q.descriptor.row_len, d.program.source_count);
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(q) => {
            assert_ne!(bracket.0, bracket.1);
            assert_eq!(q.descriptor.program, d.program);
            assert_eq!(q.descriptor.target_time_bits, time.to_bits());
            assert_eq!(
                (q.descriptor.lower_knot_index, q.descriptor.upper_knot_index),
                bracket
            );
            assert_eq!(q.initialized_values, d.program.source_count);
            assert_ne!(q.descriptor.output_owner_id, d.state.x_owner_id);
            assert!(
                !f.descriptor
                    .factor_owner_ids
                    .contains(&q.descriptor.output_owner_id)
            );
            assert!(
                !d.program
                    .drive_owner_ids
                    .contains(&q.descriptor.output_owner_id)
            );
        }
    }
}
#[test]
fn true_rc_timed_event_retirement_restart_and_history() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1.5, 1., 1., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[2], &NO).unwrap().0;
    let tl = j.import_f64(&[0., 5.], &NO).unwrap().0;
    let vl = j.import_f64(&[0.5, 0.5], &NO).unwrap().0;
    let tr = j.import_f64(&[-1., 1., 5.], &NO).unwrap().0;
    let vr = j.import_f64(&[-0.; 3], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &tl, &vl, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &tr, &vr, &NO)
        .unwrap()
        .0;
    let ts = j.import_f64(&[0., 0.5, 0.5, 2.5, 4.5], &NO).unwrap().0;
    let ms = j.import_u64(&[0, 1, 3, 1, 2], &NO).unwrap().0;
    let owners = [ts.owner_id(), ms.owner_id()];
    let (sch, sr) = j
        .bind_native_mna_driven_general_timed_schedule_v1(&permit, &ts, &ms, &NO)
        .unwrap();
    assert_eq!(
        (sr.metadata_work.authorized, sr.scan_work.authorized),
        (64, 80)
    );
    let x = j.import_f64(&[1., -2.], &NO).unwrap().0;
    let zero = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let lp = linear(4);
    let (mut cur, r) = j
        .start_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &sch,
            &s,
            &x,
            &left,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let initial = cur.current_descriptor();
    sel(r.selection, 0, 0., 0, owners);
    proof(
        &r.acceptance,
        initial,
        0.,
        Method::Initial,
        None,
        0,
        None,
        None,
        3,
        1,
        false,
        (0, 0),
    );
    physical(&r.acceptance, [0., 2., -2., 0., 0.5, 0.]);
    assert_eq!(cur.current_as_slice(), [1., -2.]);
    assert!(cur.older_descriptor().is_none());
    let before = c.snapshot().unwrap();
    let e = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&right),
            Some(&zero),
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert!(
        matches!(e,Error::Input{selection:Some(q),code:Code::UnexpectedRightProgram}if q.ordinal==1)
    );
    refused(before, c.snapshot().unwrap());
    assert_eq!(cur.current_descriptor(), initial);
    let Pull::Advanced {
        selection: q,
        acceptance: r,
        retired: None,
    } = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            Some(&zero),
            lp,
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual BE")
    };
    sel(q, 1, 0.5, 1, owners);
    let b = cur.current_descriptor();
    proof(
        &r,
        b,
        0.5,
        Method::BackwardEuler,
        Some(0.5),
        1,
        Some(initial),
        None,
        4,
        0,
        true,
        (0, 1),
    );
    assert_eq!(cur.current_as_slice(), [0.5, -1.]);
    assert_eq!(cur.older_descriptor(), Some(initial));
    physical(&r, [0., 0.5, -0.5, 0., 0.125, 0.]);
    let before = c.snapshot().unwrap();
    let e = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            Some(&zero),
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert!(
        matches!(e,Error::Input{selection:Some(q),code:Code::MissingRightProgram}if q.ordinal==2)
    );
    refused(before, c.snapshot().unwrap());
    assert_eq!(cur.current_descriptor(), b);
    assert_eq!(cur.older_descriptor(), Some(initial));
    let e = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&left),
            Some(&zero),
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert!(
        matches!(e,Error::Event{selection:q,error:NativeMnaDrivenGeneralEventAcceptanceErrorV1{cause:Cause::Lower(_),..}}if q.ordinal==2)
    );
    assert_eq!(cur.current_descriptor(), b);
    let Pull::Event {
        selection: q,
        acceptance: r,
        previous,
        retired: Some(retired),
    } = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&right),
            Some(&zero),
            lp,
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual Event")
    };
    sel(q, 2, 0.5, 3, owners);
    let ev = cur.current_descriptor();
    proof(
        &r.acceptance,
        ev,
        0.5,
        Method::Event,
        None,
        2,
        Some(b),
        None,
        3,
        1,
        true,
        (0, 1),
    );
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(previous.descriptor(), b);
    assert_eq!(previous.as_slice(), [0.5, -1.]);
    assert_eq!(retired.descriptor(), initial);
    assert_eq!(retired.as_slice(), [1., -2.]);
    assert!(cur.older_descriptor().is_none());
    assert_eq!(cur.current_as_slice(), [0.5, -0.75]);
    physical(&r.acceptance, [0., 0.375, -0.375, 0., 0.125, 0.]);
    assert_eq!(
        r.acceptance.acceptance.acceptance.physical.physical.energy,
        None
    );
    drop(previous);
    drop(retired);
    let before = c.snapshot().unwrap();
    let e = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            None,
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert!(matches!(e, Error::Program { .. }));
    assert_eq!(before.work_spent, c.snapshot().unwrap().work_spent);
    refused(before, c.snapshot().unwrap());
    assert_eq!(cur.current_descriptor(), ev);
    let z = j.import_f64(&[0.125, -0.1875], &NO).unwrap().0;
    let Pull::Advanced {
        selection: q,
        acceptance: r,
        retired: None,
    } = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            None,
            Some(&z),
            lp,
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("BE restart")
    };
    sel(q, 3, 2.5, 1, owners);
    let restart = cur.current_descriptor();
    proof(
        &r,
        restart,
        2.5,
        Method::BackwardEuler,
        Some(2.),
        3,
        Some(ev),
        None,
        4,
        0,
        false,
        (1, 2),
    );
    assert_eq!(cur.current_as_slice(), [0.125, -0.1875]);
    assert_eq!(cur.older_descriptor(), Some(ev));
    physical(&r, [0., 0.0234375, -0.0234375, 0., 0.0078125, 0.]);
    let Pull::Advanced {
        selection: q,
        acceptance: r,
        retired: Some(retired),
    } = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            None,
            Some(&zero),
            lp,
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual BDF2")
    };
    sel(q, 4, 4.5, 2, owners);
    proof(
        &r,
        cur.current_descriptor(),
        4.5,
        Method::Bdf2,
        Some(2.),
        4,
        Some(restart),
        Some(ev),
        4,
        0,
        false,
        (1, 2),
    );
    assert_eq!(cur.current_as_slice(), [0., 0.]);
    assert_eq!(cur.older_descriptor(), Some(restart));
    assert_eq!(retired.descriptor(), ev);
    assert_eq!(retired.as_slice(), [0.5, -0.75]);
    physical(&r, [0.; 6]);
    drop(retired);
    let before = c.snapshot().unwrap();
    assert!(matches!(
        j.pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            Some(&left),
            None,
            lp,
            policy(),
            &NO
        )
        .err()
        .unwrap(),
        Error::Input {
            selection: None,
            code: Code::UnexpectedRightProgram
        }
    ));
    for _ in 0..2 {
        assert!(matches!(
            j.pull_native_mna_driven_general_timed_event_trajectory_v1(
                &mut permit,
                &mut cur,
                &s,
                &right,
                None,
                None,
                lp,
                policy(),
                &NO
            )
            .unwrap(),
            Pull::Finished { last_step_index: 4 }
        ));
    }
    assert_eq!(before, c.snapshot().unwrap());
}
fn run_coupled(n: u64, plateau: bool) {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let (tags, pars, ord, mut l, mut r) = event_deck(n, [1., 1.], [2., 1.]);
    assert_eq!(pars.len() as u64, 9 * (n / 2) - 1);
    assert_eq!(ord.len() as u64, 2 * n);
    if plateau {
        let ll = l[ord.len()..].to_vec();
        let rr = r[ord.len()..].to_vec();
        l.extend(ll);
        r.extend(rr);
    }
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(n, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let knots = if plateau {
        vec![0., 2., 4.]
    } else {
        vec![0., 2.]
    };
    let ts = j.import_f64(&knots, &NO).unwrap().0;
    let vl = j.import_f64(&l, &NO).unwrap().0;
    let vr = j.import_f64(&r, &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vl, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vr, &NO)
        .unwrap()
        .0;
    let times = if plateau {
        vec![0., 1., 1., 2., 3.]
    } else {
        vec![0., 1., 1., 2.]
    };
    let methods = if plateau {
        vec![0, 1, 3, 1, 2]
    } else {
        vec![0, 1, 3, 1]
    };
    let st = j.import_f64(&times, &NO).unwrap().0;
    let sm = j.import_u64(&methods, &NO).unwrap().0;
    let owners = [st.owner_id(), sm.owner_id()];
    let (sch, sr) = j
        .bind_native_mna_driven_general_timed_schedule_v1(&permit, &st, &sm, &NO)
        .unwrap();
    assert_eq!(sr.scan_work.authorized, 16 * times.len() as u128);
    let g = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let g2 = j.import_f64(&vec![2.; n as usize], &NO).unwrap().0;
    let z = 5 * (n / 2) - 1;
    let fill = n / 2 - 1;
    let lp = linear(z + fill);
    let (mut cur, r) = j
        .start_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &sch,
            &s,
            &g,
            &left,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let i = cur.current_descriptor();
    sel(r.selection, 0, 0., 0, owners);
    proof(
        &r.acceptance,
        i,
        0.,
        Method::Initial,
        None,
        0,
        None,
        None,
        z,
        fill,
        false,
        (0, 0),
    );
    physical(&r.acceptance, [0.; 6]);
    let Pull::Advanced {
        selection: q,
        acceptance: r,
        retired: None,
    } = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            None,
            lp,
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual left BE")
    };
    let b = cur.current_descriptor();
    sel(q, 1, 1., 1, owners);
    proof(
        &r,
        b,
        1.,
        Method::BackwardEuler,
        Some(1.),
        1,
        Some(i),
        None,
        z,
        fill,
        false,
        (0, 1),
    );
    assert_eq!(cur.older_descriptor(), Some(i));
    assert!(cur.current_as_slice().iter().all(|&x| x == 0.));
    let Pull::Event {
        selection: q,
        acceptance: r,
        previous,
        retired: Some(retired),
    } = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&right),
            None,
            lp,
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("real right Event")
    };
    let ev = cur.current_descriptor();
    sel(q, 2, 1., 3, owners);
    proof(
        &r.acceptance,
        ev,
        1.,
        Method::Event,
        None,
        2,
        Some(b),
        None,
        z,
        fill,
        true,
        (0, 1),
    );
    assert_eq!(r.previous_program, left.descriptor());
    assert_eq!(ev.program, right.descriptor());
    assert_eq!(r.acceptance.gauge.open_devices, n);
    assert!(cur.current_as_slice().iter().all(|&x| x == 1.));
    assert!(cur.older_descriptor().is_none());
    assert_eq!(previous.descriptor(), b);
    assert_eq!(retired.descriptor(), i);
    assert!(previous.as_slice().iter().all(|&x| x == 0.));
    physical(&r.acceptance, [n as f64, n as f64, 0., 0., 0., 0.]);
    drop(previous);
    drop(retired);
    let Pull::Advanced {
        selection: q,
        acceptance: r,
        retired: None,
    } = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            None,
            Some(&g2),
            lp,
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("actual restart BE")
    };
    let b2 = cur.current_descriptor();
    sel(q, 3, 2., 1, owners);
    proof(
        &r,
        b2,
        2.,
        Method::BackwardEuler,
        Some(1.),
        3,
        Some(ev),
        None,
        z,
        fill,
        false,
        (1, 1),
    );
    assert_eq!(cur.older_descriptor(), Some(ev));
    assert!(cur.current_as_slice().iter().all(|&x| x == 2.));
    physical(&r, [4. * n as f64, 4. * n as f64, 0., 0., 0., 0.]);
    if plateau {
        let Pull::Advanced {
            selection: q,
            acceptance: r,
            retired: Some(retired),
        } = j
            .pull_native_mna_driven_general_timed_event_trajectory_v1(
                &mut permit,
                &mut cur,
                &s,
                &right,
                None,
                None,
                lp,
                policy(),
                &NO,
            )
            .unwrap()
        else {
            panic!("actual BDF2 plateau")
        };
        sel(q, 4, 3., 2, owners);
        proof(
            &r,
            cur.current_descriptor(),
            3.,
            Method::Bdf2,
            Some(1.),
            4,
            Some(b2),
            Some(ev),
            z,
            fill,
            false,
            (1, 2),
        );
        assert_eq!(retired.descriptor(), ev);
        assert_eq!(cur.older_descriptor(), Some(b2));
        assert!(cur.current_as_slice().iter().all(|&x| x == 2.));
        physical(&r, [4. * n as f64, 4. * n as f64, 0., 0., 0., 0.]);
    }
}
#[test]
fn actual_two_node_non_wcdd_and_legacy_refusal() {
    let (tags, pars, ord, l, r) = event_deck(2, [1., 1.], [2., 1.]);
    let (c, mut permit) = create_native_mna_driven_open_timed_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vl = j.import_f64(&l, &NO).unwrap().0;
    let vr = j.import_f64(&r, &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vl, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vr, &NO)
        .unwrap()
        .0;
    let st = j.import_f64(&[0., 1., 1.], &NO).unwrap().0;
    let sm = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let (sch, _) = j
        .bind_native_mna_driven_open_timed_schedule_v1(&permit, &st, &sm, &NO)
        .unwrap();
    let g = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let g1 = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let (mut cur, _) = j
        .start_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &sch,
            &s,
            &g,
            &left,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    let _ = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            None,
            gm(2),
            policy(),
            &NO,
        )
        .unwrap();
    let b = cur.current_descriptor();
    let before = c.snapshot().unwrap();
    let e = j
        .pull_native_mna_driven_open_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&right),
            Some(&g1),
            gm(2),
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    assert!(matches!(
        e,
        NativeMnaDrivenOpenTimedEventErrorV1::Event {
            error: NativeMnaDrivenOpenEventAcceptanceErrorV1 {
                cause: NativeMnaDrivenOpenEventAcceptanceCauseV1::Diagnostic {
                    cause: NativeMnaOpenDiagnosticCauseV1::Unproven,
                    ..
                },
                ..
            },
            ..
        }
    ));
    refused(before, c.snapshot().unwrap());
    assert_eq!(cur.current_descriptor(), b);
    run_coupled(2, true);
}
#[test]
#[ignore = "actual 100k timed general dynamic right Event and genuine BE restart"]
fn actual_100k_timed_general_event_and_restart() {
    run_coupled(100000, false);
}
#[test]
fn genuine_floating_retry_and_invalid_schedule() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    for (times, methods) in [
        (vec![0., 1., 1.5], vec![0, 1, 3]),
        (vec![0., 1., 1., 2.], vec![0, 1, 3, 2]),
        (vec![0., 1.], vec![0, 99]),
    ] {
        let t = j.import_f64(&times, &NO).unwrap().0;
        let m = j.import_u64(&methods, &NO).unwrap().0;
        assert!(
            j.bind_native_mna_driven_general_timed_schedule_v1(&permit, &t, &m, &NO)
                .is_err()
        );
    }
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vl = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let vr = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let vv = j.import_f64(&[2., 2.], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vl, &NO)
        .unwrap()
        .0;
    let floating = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vr, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vv, &NO)
        .unwrap()
        .0;
    let st = j.import_f64(&[0., 1., 1., 2.], &NO).unwrap().0;
    let sm = j.import_u64(&[0, 1, 3, 1], &NO).unwrap().0;
    let owners = [st.owner_id(), sm.owner_id()];
    let (sch, _) = j
        .bind_native_mna_driven_general_timed_schedule_v1(&permit, &st, &sm, &NO)
        .unwrap();
    let g = j.import_f64(&[0.], &NO).unwrap().0;
    let lp = linear(1);
    let (mut cur, _) = j
        .start_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &sch,
            &s,
            &g,
            &left,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let i = cur.current_descriptor();
    let _ = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            None,
            None,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let b = cur.current_descriptor();
    let before = c.snapshot().unwrap();
    let e = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&floating),
            None,
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    refused(before, c.snapshot().unwrap());
    let Error::Event {
        selection: q,
        error,
    } = e
    else {
        panic!("actual Event refusal")
    };
    sel(q, 2, 1., 3, owners);
    assert!(matches!(
        error.cause,
        Cause::Diagnostic {
            cause: D::Floating,
            sample: NativeMnaDrivePwlReceiptV1::Interpolated(_),
            ..
        }
    ));
    assert!(error.gauge.is_some());
    assert!(error.canonical.is_none());
    assert!(error.terminal_factor.is_none());
    assert_eq!(cur.current_descriptor(), b);
    assert_eq!(cur.older_descriptor(), Some(i));
    let Pull::Event {
        selection: q,
        acceptance: r,
        previous,
        retired: Some(retired),
    } = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &left,
            Some(&right),
            None,
            lp,
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("retry actual right")
    };
    sel(q, 2, 1., 3, owners);
    let ev = cur.current_descriptor();
    proof(
        &r.acceptance,
        ev,
        1.,
        Method::Event,
        None,
        2,
        Some(b),
        None,
        1,
        0,
        false,
        (0, 1),
    );
    assert_eq!(previous.descriptor(), b);
    assert_eq!(retired.descriptor(), i);
    assert_eq!(ev.state.lineage_id, 3);
    assert!(cur.older_descriptor().is_none());
    drop(previous);
    drop(retired);
    let Pull::Advanced {
        selection: q,
        acceptance: r,
        retired: None,
    } = j
        .pull_native_mna_driven_general_timed_event_trajectory_v1(
            &mut permit,
            &mut cur,
            &s,
            &right,
            None,
            None,
            lp,
            policy(),
            &NO,
        )
        .unwrap()
    else {
        panic!("next BE, not replay")
    };
    sel(q, 3, 2., 1, owners);
    proof(
        &r,
        cur.current_descriptor(),
        2.,
        Method::BackwardEuler,
        Some(1.),
        3,
        Some(ev),
        None,
        1,
        0,
        false,
        (1, 1),
    );
}
