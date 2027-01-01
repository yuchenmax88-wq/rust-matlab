//! Independent N6a6 general automatic Event roster MNA acceptance numerical preregistration.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type GReceipt = NativeMnaDrivenGeneralAcceptanceReceiptV1;
type Cause = NativeMnaDrivenGeneralEventAcceptanceCauseV1;
type Pull<'j> = NativeMnaDrivenGeneralTimedEventPullV1<'j>;
type Error = NativeMnaDrivenGeneralTimedEventRosterErrorV1;
type Code = NativeMnaDrivenTimedEventRosterCodeV1;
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
fn context() -> (
    ResourceContextV1,
    NativeMnaDrivenGeneralTimedEventRosterPermitV1,
) {
    create_native_mna_driven_general_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        slots(),
        &NO,
    )
    .unwrap()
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
type Cur<'r, 'a, 'j> = NativeMnaDrivenGeneralTimedEventRosterCursorV1<'r, 'a, 'j>;
type Permit = NativeMnaDrivenGeneralTimedEventRosterPermitV1;
type Row<'a, 'j> = NativeMnaDrivenTimedEventRosterRowV1<'a, 'j>;
fn row<'a, 'j>(k: u64, p: &'a NativeMnaDriveProgramV1<'a, 'j>) -> Row<'a, 'j> {
    Row {
        schedule_ordinal: k,
        right_program: p,
    }
}
#[derive(Clone, Copy)]
struct Step {
    k: u64,
    t: f64,
    tag: u64,
    method: Method,
    h: Option<f64>,
    nnz: u64,
    fill: u64,
    corrected: bool,
    bracket: (u64, u64),
    row_info: Option<(u64, u128)>,
    program: NativeMnaDriveProgramDescriptorV1,
    physical: [f64; 6],
}
#[inline(never)]
fn check_step<'j>(
    j: &'j JobBudgetV1,
    p: &mut Permit,
    cur: &mut Cur<'_, '_, 'j>,
    guess: Option<&PinnedF64V1<'j>>,
    lp: NativeMnaGeneralLinearPolicyV1,
    w: Step,
) {
    let previous = cur.current_descriptor();
    let older = cur.older_descriptor();
    let owners = cur.schedule_descriptor().owner_ids;
    let r = j
        .pull_native_mna_driven_general_timed_event_roster_v1(p, cur, guess, lp, policy(), &NO)
        .unwrap();
    let now = cur.current_descriptor();
    assert_eq!(cur.active_program(), w.program);
    assert_eq!(now.program, w.program);
    match r.outcome {
        Pull::Event {
            selection: q,
            acceptance: a,
            previous: retired_current,
            retired,
        } => {
            sel(q, w.k, w.t, w.tag, owners);
            assert_eq!(w.tag, 3);
            let s = r.selection.unwrap();
            let (idx, work) = w.row_info.unwrap();
            assert_eq!(
                (
                    s.row_index,
                    s.schedule_ordinal,
                    s.right_program,
                    s.work.authorized,
                    s.work.actions
                ),
                (idx, w.k, w.program, work, work / 64)
            );
            assert_eq!(a.previous_program, previous.program);
            proof(
                &a.acceptance,
                now,
                w.t,
                w.method,
                w.h,
                w.k,
                Some(previous),
                None,
                w.nnz,
                w.fill,
                w.corrected,
                w.bracket,
            );
            physical(&a.acceptance, w.physical);
            assert_eq!(retired_current.descriptor(), previous);
            assert_eq!(
                retired_current.values().owner_id(),
                previous.state.x_owner_id
            );
            assert_eq!(
                retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
            assert!(cur.older_descriptor().is_none());
            assert_eq!(
                a.acceptance.acceptance.acceptance.physical.physical.energy,
                None
            );
        }
        Pull::Advanced {
            selection: q,
            acceptance: a,
            retired,
        } => {
            assert!(r.selection.is_none());
            assert!(w.row_info.is_none());
            sel(q, w.k, w.t, w.tag, owners);
            proof(
                &a,
                now,
                w.t,
                w.method,
                w.h,
                w.k,
                Some(previous),
                if w.tag == 2 { older } else { None },
                w.nnz,
                w.fill,
                w.corrected,
                w.bracket,
            );
            physical(&a, w.physical);
            assert_eq!(cur.older_descriptor(), Some(previous));
            assert_eq!(
                retired
                    .as_ref()
                    .map(NativeMnaDrivenRetiredStateV1::descriptor),
                older
            );
        }
        Pull::Finished { .. } => panic!("actual operation required"),
    }
}
#[inline(never)]
fn run_coupled(n: u64, two_events: bool) {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let (tags, pars, ord, mut l, mut r) = event_deck(n, [1., 1.], [2., 1.]);
    assert_eq!(pars.len() as u64, 9 * (n / 2) - 1);
    assert_eq!(ord.len() as u64, 2 * n);
    let mut c_table = Vec::new();
    if two_events {
        let ll = l[ord.len()..].to_vec();
        let rr = r[ord.len()..].to_vec();
        l.extend(ll);
        r.extend(rr.clone());
        let c_row = rr.iter().map(|v| v * 1.5).collect::<Vec<_>>();
        for _ in 0..3 {
            c_table.extend_from_slice(&c_row);
        }
    }
    let t = j.import_u64(&tags, &NO).unwrap().0;
    let p = j.import_f64(&pars, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(n, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let knots = if two_events {
        vec![0., 2., 4.]
    } else {
        vec![0., 2.]
    };
    let ts = j.import_f64(&knots, &NO).unwrap().0;
    let vl = j.import_f64(&l, &NO).unwrap().0;
    let vr = j.import_f64(&r, &NO).unwrap().0;
    let vc = if two_events {
        Some(j.import_f64(&c_table, &NO).unwrap().0)
    } else {
        None
    };
    let a = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vl, &NO)
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vr, &NO)
        .unwrap()
        .0;
    let cp = vc.as_ref().map(|v| {
        j.bind_native_mna_drive_program_v3(&s, &o, &ts, v, &NO)
            .unwrap()
            .0
    });
    let times = if two_events {
        vec![0., 1., 1., 2., 2., 3., 4.]
    } else {
        vec![0., 1., 1., 2.]
    };
    let methods = if two_events {
        vec![0, 1, 3, 1, 3, 1, 2]
    } else {
        vec![0, 1, 3, 1]
    };
    let t = j.import_f64(&times, &NO).unwrap().0;
    let m = j.import_u64(&methods, &NO).unwrap().0;
    let (schedule, rs) = j
        .bind_native_mna_driven_general_timed_event_roster_schedule_v1(&permit, &t, &m, &NO)
        .unwrap();
    assert_eq!(
        (rs.metadata_work.authorized, rs.scan_work.authorized),
        (64, 16 * times.len() as u128)
    );
    let rows = if two_events {
        vec![row(2, &b), row(4, cp.as_ref().unwrap())]
    } else {
        vec![row(2, &b)]
    };
    let (roster, rr) = j
        .bind_native_mna_driven_general_timed_event_roster_v1(
            &permit, &schedule, &s, &a, &rows, &NO,
        )
        .unwrap();
    assert_eq!(rr.metadata.authorized, 64);
    assert_eq!(
        rr.scan.authorized,
        16 * times.len() as u128 + 64 * rows.len() as u128
    );
    assert_eq!(rr.descriptor.row_count, rows.len() as u64);
    assert_eq!(
        rr.descriptor.borrowed_row_bytes,
        rows.len() as u128 * std::mem::size_of::<Row>() as u128
    );
    let zero = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let x2 = j.import_f64(&vec![2.; n as usize], &NO).unwrap().0;
    let z = 5 * (n / 2) - 1;
    let fill = n / 2 - 1;
    let lp = linear(z + fill);
    let (mut cur, ri) = j
        .start_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &roster,
            &zero,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let i = cur.current_descriptor();
    sel(ri.selection, 0, 0., 0, schedule.descriptor().owner_ids);
    proof(
        &ri.acceptance,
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
    assert_eq!(cur.active_program(), a.descriptor());
    let s1 = Step {
        k: 1,
        t: 1.,
        tag: 1,
        method: Method::BackwardEuler,
        h: Some(1.),
        nnz: z,
        fill,
        corrected: false,
        bracket: (0, 1),
        row_info: None,
        program: a.descriptor(),
        physical: [0.; 6],
    };
    check_step(&j, &mut permit, &mut cur, None, lp, s1);
    assert!(cur.current_as_slice().iter().all(|&v| v == 0.));
    let ev = Step {
        k: 2,
        t: 1.,
        tag: 3,
        method: Method::Event,
        h: None,
        nnz: z,
        fill,
        corrected: true,
        bracket: (0, 1),
        row_info: Some((0, if two_events { 128 } else { 64 })),
        program: b.descriptor(),
        physical: [n as f64, n as f64, 0., 0., 0., 0.],
    };
    check_step(&j, &mut permit, &mut cur, None, lp, ev);
    assert!(cur.current_as_slice().iter().all(|&v| v == 1.));
    assert_eq!(cur.current_as_slice().len(), n as usize);
    let restart = Step {
        k: 3,
        t: 2.,
        tag: 1,
        method: Method::BackwardEuler,
        h: Some(1.),
        nnz: z,
        fill,
        corrected: false,
        bracket: (1, 1),
        row_info: None,
        program: b.descriptor(),
        physical: [4. * n as f64, 4. * n as f64, 0., 0., 0., 0.],
    };
    check_step(&j, &mut permit, &mut cur, Some(&x2), lp, restart);
    assert!(cur.current_as_slice().iter().all(|&v| v == 2.));
    if two_events {
        let ev2 = Step {
            k: 4,
            t: 2.,
            tag: 3,
            method: Method::Event,
            h: None,
            nnz: z,
            fill,
            corrected: true,
            bracket: (1, 1),
            row_info: Some((1, 64)),
            program: cp.as_ref().unwrap().descriptor(),
            physical: [9. * n as f64, 9. * n as f64, 0., 0., 0., 0.],
        };
        check_step(&j, &mut permit, &mut cur, None, lp, ev2);
        assert!(cur.current_as_slice().iter().all(|&v| v == 3.));
        let b3 = Step {
            k: 5,
            t: 3.,
            tag: 1,
            method: Method::BackwardEuler,
            h: Some(1.),
            nnz: z,
            fill,
            corrected: false,
            bracket: (1, 2),
            row_info: None,
            program: cp.as_ref().unwrap().descriptor(),
            physical: ev2.physical,
        };
        check_step(&j, &mut permit, &mut cur, None, lp, b3);
        let z3 = Step {
            k: 6,
            t: 4.,
            tag: 2,
            method: Method::Bdf2,
            h: Some(1.),
            nnz: z,
            fill,
            corrected: false,
            bracket: (2, 2),
            row_info: None,
            program: cp.as_ref().unwrap().descriptor(),
            physical: ev2.physical,
        };
        check_step(&j, &mut permit, &mut cur, None, lp, z3);
        assert!(cur.current_as_slice().iter().all(|&v| v == 3.));
    }
    let last = cur.current_descriptor().state.step_index;
    let before = c.snapshot().unwrap();
    for _ in 0..2 {
        let r = j
            .pull_native_mna_driven_general_timed_event_roster_v1(
                &mut permit,
                &mut cur,
                None,
                lp,
                policy(),
                &NO,
            )
            .unwrap();
        assert!(r.selection.is_none());
        assert!(matches!(r.outcome,Pull::Finished{last_step_index}if last_step_index==last));
    }
    assert_eq!(before, c.snapshot().unwrap());
}
#[test]
fn automatic_actual_two_event_abc_nonsymmetric() {
    run_coupled(2, true);
}
#[test]
#[ignore = "actual 100k connected general automatic roster Event and right BE restart"]
fn automatic_actual_100k_event_and_restart() {
    run_coupled(100000, false);
}
#[test]
fn actual_rc_roster_continuity_restart_and_bdf2() {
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
    let t = j.import_f64(&[0., 0.5, 0.5, 2.5, 4.5], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3, 1, 2], &NO).unwrap().0;
    let (schedule, _) = j
        .bind_native_mna_driven_general_timed_event_roster_schedule_v1(&permit, &t, &m, &NO)
        .unwrap();
    let rows = [row(2, &right)];
    let (roster, _) = j
        .bind_native_mna_driven_general_timed_event_roster_v1(
            &permit, &schedule, &s, &left, &rows, &NO,
        )
        .unwrap();
    let x = j.import_f64(&[1., -2.], &NO).unwrap().0;
    let zero = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let z = j.import_f64(&[0.125, -0.1875], &NO).unwrap().0;
    let lp = linear(4);
    let (mut cur, r) = j
        .start_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &roster,
            &x,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    proof(
        &r.acceptance,
        cur.current_descriptor(),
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
    assert_eq!(cur.current_as_slice(), [1., -2.]);
    let s1 = Step {
        k: 1,
        t: 0.5,
        tag: 1,
        method: Method::BackwardEuler,
        h: Some(0.5),
        nnz: 4,
        fill: 0,
        corrected: true,
        bracket: (0, 1),
        row_info: None,
        program: left.descriptor(),
        physical: [0., 0.5, -0.5, 0., 0.125, 0.],
    };
    check_step(&j, &mut permit, &mut cur, Some(&zero), lp, s1);
    assert_eq!(cur.current_as_slice(), [0.5, -1.]);
    let ev = Step {
        k: 2,
        t: 0.5,
        tag: 3,
        method: Method::Event,
        h: None,
        nnz: 3,
        fill: 1,
        corrected: true,
        bracket: (0, 1),
        row_info: Some((0, 64)),
        program: right.descriptor(),
        physical: [0., 0.375, -0.375, 0., 0.125, 0.],
    };
    check_step(&j, &mut permit, &mut cur, Some(&zero), lp, ev);
    assert_eq!(cur.current_as_slice(), [0.5, -0.75]);
    let b = Step {
        k: 3,
        t: 2.5,
        tag: 1,
        method: Method::BackwardEuler,
        h: Some(2.),
        nnz: 4,
        fill: 0,
        corrected: false,
        bracket: (1, 2),
        row_info: None,
        program: right.descriptor(),
        physical: [0., 0.0234375, -0.0234375, 0., 0.0078125, 0.],
    };
    check_step(&j, &mut permit, &mut cur, Some(&z), lp, b);
    assert_eq!(cur.current_as_slice(), [0.125, -0.1875]);
    let done = Step {
        k: 4,
        t: 4.5,
        tag: 2,
        method: Method::Bdf2,
        h: Some(2.),
        nnz: 4,
        fill: 0,
        corrected: false,
        bracket: (1, 2),
        row_info: None,
        program: right.descriptor(),
        physical: [0.; 6],
    };
    check_step(&j, &mut permit, &mut cur, Some(&zero), lp, done);
    assert_eq!(cur.current_as_slice(), [0., 0.]);
}
#[test]
fn actual_invalid_roster_and_immutable_policy_retry() {
    let (c, mut permit) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 4.], &NO).unwrap().0;
    let va = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let vb = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let vc = j.import_f64(&[2., 2.], &NO).unwrap().0;
    let vf = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let a = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &va, &NO)
        .unwrap()
        .0;
    let b = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vb, &NO)
        .unwrap()
        .0;
    let cp = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vc, &NO)
        .unwrap()
        .0;
    let floating = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &vf, &NO)
        .unwrap()
        .0;
    let t = j.import_f64(&[0., 1., 1., 2., 2., 3.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1, 3, 1, 3, 1], &NO).unwrap().0;
    let (schedule, _) = j
        .bind_native_mna_driven_general_timed_event_roster_schedule_v1(&permit, &t, &m, &NO)
        .unwrap();
    for (rows, code) in [
        (vec![], Code::MissingRow),
        (vec![row(3, &b)], Code::MisalignedRow),
        (vec![row(2, &a)], Code::SameProgram),
        (vec![row(2, &b), row(2, &cp)], Code::MisalignedRow),
        (vec![row(2, &b), row(4, &cp), row(5, &a)], Code::ExtraRow),
    ] {
        let e = j
            .bind_native_mna_driven_general_timed_event_roster_v1(
                &permit, &schedule, &s, &a, &rows, &NO,
            )
            .err()
            .unwrap();
        assert_eq!(
            e.cause,
            NativeMnaDrivenTimedEventRosterCauseV1::Input { code }
        );
    }
    let rows = [row(2, &b), row(4, &a)];
    let (roster, _) = j
        .bind_native_mna_driven_general_timed_event_roster_v1(
            &permit, &schedule, &s, &a, &rows, &NO,
        )
        .unwrap();
    let g = j.import_f64(&[0.], &NO).unwrap().0;
    let lp = linear(1);
    let (mut cur, _) = j
        .start_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &roster,
            &g,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let _ = j
        .pull_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let old = cur.current_descriptor();
    let older = cur.older_descriptor();
    let before = c.snapshot().unwrap();
    let mut invalid = lp;
    invalid.terminal.profile = NativeCscLuProfileV1::OrdinaryF64;
    let e = j
        .pull_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            invalid,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    refused(before, c.snapshot().unwrap());
    let Error::Timed {
        selection: Some(q),
        error: NativeMnaDrivenGeneralTimedEventErrorV1::Event { error, .. },
    } = e
    else {
        panic!("actual selected Event policy failure")
    };
    assert_eq!(q.right_program, b.descriptor());
    assert!(
        matches!(error.cause,Cause::Policy{error,sample:NativeMnaDrivePwlReceiptV1::Interpolated(_),..}if error.code==NativeMnaGeneralPolicyCodeV1::TerminalMustCertified&&error.work.authorized==128)
    );
    assert_eq!(cur.current_descriptor(), old);
    assert_eq!(cur.older_descriptor(), older);
    assert_eq!(cur.active_program(), a.descriptor());
    let r = j
        .pull_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(r.selection.unwrap().right_program, b.descriptor());
    assert_eq!(cur.active_program(), b.descriptor());
    assert_eq!(cur.current_descriptor().state.lineage_id, 3);
    // No mutable program substitution: another immutable roster can be bound,
    // but each actual cursor retains its original roster and active program.
    let rows = [row(2, &floating), row(4, &cp)];
    let (froster, _) = j
        .bind_native_mna_driven_general_timed_event_roster_v1(
            &permit, &schedule, &s, &a, &rows, &NO,
        )
        .unwrap();
    let (mut fcur, _) = j
        .start_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &froster,
            &g,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let _ = j
        .pull_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &mut fcur,
            None,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    let old = fcur.current_descriptor();
    let older = fcur.older_descriptor();
    let before = c.snapshot().unwrap();
    let e = j
        .pull_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &mut fcur,
            None,
            lp,
            policy(),
            &NO,
        )
        .err()
        .unwrap();
    refused(before, c.snapshot().unwrap());
    let Error::Timed {
        selection: Some(q),
        error: NativeMnaDrivenGeneralTimedEventErrorV1::Event { error, .. },
    } = e
    else {
        panic!("actual selected floating failure")
    };
    assert_eq!(q.right_program, floating.descriptor());
    assert!(matches!(
        error.cause,
        Cause::Diagnostic {
            cause: D::Floating,
            ..
        }
    ));
    assert!(error.gauge.is_some());
    assert!(error.canonical.is_none());
    assert!(error.terminal_factor.is_none());
    assert_eq!(fcur.current_descriptor(), old);
    assert_eq!(fcur.older_descriptor(), older);
    assert_eq!(fcur.active_program(), a.descriptor());
}

#[test]
fn genuine_empty_roster_and_foreign_permit_authority() {
    let (c, mut permit) = context();
    let (_foreign_ctx, mut foreign) = context();
    let j = c.open_job(limits(), &NO).unwrap();
    let tags = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &tags, &p, &NO).unwrap();
    let s = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[0], &NO).unwrap().0;
    let ts = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&[1., 1.], &NO).unwrap().0;
    let a = j
        .bind_native_mna_drive_program_v3(&s, &o, &ts, &v, &NO)
        .unwrap()
        .0;
    let t = j.import_f64(&[0., 1.], &NO).unwrap().0;
    let m = j.import_u64(&[0, 1], &NO).unwrap().0;
    let before = c.snapshot().unwrap();
    assert!(
        j.bind_native_mna_driven_general_timed_event_roster_schedule_v1(&foreign, &t, &m, &NO)
            .is_err()
    );
    assert_eq!(before, c.snapshot().unwrap());
    let (sch, _) = j
        .bind_native_mna_driven_general_timed_event_roster_schedule_v1(&permit, &t, &m, &NO)
        .unwrap();
    let extra = [row(1, &a)];
    let e = j
        .bind_native_mna_driven_general_timed_event_roster_v1(&permit, &sch, &s, &a, &extra, &NO)
        .err()
        .unwrap();
    assert_eq!(
        e.cause,
        NativeMnaDrivenTimedEventRosterCauseV1::Input {
            code: Code::ExtraRow
        }
    );
    let rows = [];
    let (r, rr) = j
        .bind_native_mna_driven_general_timed_event_roster_v1(&permit, &sch, &s, &a, &rows, &NO)
        .unwrap();
    assert_eq!(
        (
            rr.descriptor.row_count,
            rr.descriptor.borrowed_row_bytes,
            rr.scan.authorized
        ),
        (0, 0, 32)
    );
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let lp = linear(1);
    let before = c.snapshot().unwrap();
    assert!(
        j.start_native_mna_driven_general_timed_event_roster_v1(
            &mut foreign,
            &r,
            &x,
            lp,
            policy(),
            &NO
        )
        .is_err()
    );
    assert_eq!(before, c.snapshot().unwrap());
    let (mut cur, ri) = j
        .start_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &r,
            &x,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(ri.acceptance.previous_lineage_id, None);
    assert_eq!(cur.current_descriptor().state.lineage_id, 1);
    let d = cur.current_descriptor();
    let before = c.snapshot().unwrap();
    assert!(
        j.pull_native_mna_driven_general_timed_event_roster_v1(
            &mut foreign,
            &mut cur,
            None,
            lp,
            policy(),
            &NO
        )
        .is_err()
    );
    assert_eq!(before, c.snapshot().unwrap());
    assert_eq!(cur.current_descriptor(), d);
    assert_eq!(cur.active_program(), a.descriptor());
    let step = Step {
        k: 1,
        t: 1.,
        tag: 1,
        method: Method::BackwardEuler,
        h: Some(1.),
        nnz: 1,
        fill: 0,
        corrected: false,
        bracket: (0, 1),
        row_info: None,
        program: a.descriptor(),
        physical: [0.; 6],
    };
    check_step(&j, &mut permit, &mut cur, None, lp, step);
    let before = c.snapshot().unwrap();
    let p = j
        .pull_native_mna_driven_general_timed_event_roster_v1(
            &mut permit,
            &mut cur,
            None,
            lp,
            policy(),
            &NO,
        )
        .unwrap();
    assert!(p.selection.is_none());
    assert!(matches!(p.outcome, Pull::Finished { last_step_index: 1 }));
    assert_eq!(before, c.snapshot().unwrap());
}
