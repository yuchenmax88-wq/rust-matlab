//! Independent actual driven-general timed cursor, selector and genuine ownership.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
const X: u64 = u64::MAX;
static NO: AtomicBool = AtomicBool::new(false);
type R = NativeMnaDrivenGeneralAcceptanceReceiptV1;
type E = NativeMnaDrivenGeneralTimedEventRosterErrorV1;
type C = NativeMnaDrivenGeneralTimedEventErrorV1;
type DC = NativeMnaGeneralDirectionCauseV1;
type D = NativeMnaGeneralDiagnosticCauseV1;
type L = NativeMnaGeneralLinearPolicyV1;
type P = NativeMnaNonlinearPolicyV1;
type LP = NativeCscLuProfileV1;
type Lu = NativeCscLuPolicyV1;
type S = NativeMnaDrivePwlReceiptV1;
type DP = NativeMnaDriveProgramDescriptorV1;
type Owner = ResourceOwnerIdV1;
fn lim(resident: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: 1_000_000_000_000,
        payload_bytes: 128 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 128,
        pins: 192,
        reservations: 96,
        metadata_bytes: 4_000_000,
    }
}
fn lu(cap: u64, cert: bool) -> Lu {
    Lu {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: if cert {
            LP::CertifiedPivots
        } else {
            LP::OrdinaryF64
        },
        scaling: NativeCscLuScalingV1::None,
        fill_slots: cap,
    }
}
fn linear(cap: u64, cert: bool) -> L {
    L {
        correction: lu(cap, cert),
        terminal: lu(cap, true),
        solve: NativeCscLuSolvePolicyV1 {
            audit: NativeCscLuAuditV1::ExactComponentwise,
            relative_tolerance_bits: 0,
        },
    }
}
fn nl() -> P {
    P {
        direction_profile: NativeMnaDirectionProfileV1::Unprojected,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 0.,
            absolute_v: 0.,
        },
        scales: NativeMnaMeritScaleV1 {
            scale_a: 1.,
            scale_v: 1.,
        },
        initial_damping: 1.,
        minimum_damping: 0.5,
        max_accepted_iterations: 1,
        max_backtracks_per_direction: 0,
    }
}
fn fail<T>(r: Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("no failed state may publish"),
        Err(e) => e,
    }
}
fn clean(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.payload_spent,
            a.disk_reserved,
            a.active_jobs
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent,
            b.disk_reserved,
            b.active_jobs
        )
    );
    assert_eq!(a.health, ResourceLedgerHealthV1::Ready);
}
fn work(w: NativeMnaNonlinearWorkV1) -> u128 {
    w.validate
        + w.initial_check
        + w.direction_schedule
        + w.original_csc
        + w.negative_rhs
        + w.normalization
        + w.normalized_csc
        + w.solver
        + w.original_audit
        + w.trial_schedule
        + w.candidate_scale
        + w.candidate_add
        + w.reevaluation_coefficient
        + w.reevaluation
        + w.decision
}
fn paid_sample(s: S) -> u128 {
    match s {
        S::Exact(r) => r.time_validation.prepaid + r.lookup_work.prepaid,
        S::Interpolated(r) => {
            r.time_validation.prepaid + r.lookup_work.prepaid + r.interpolation_work.prepaid
        }
    }
}
fn total(q: &R) -> u128 {
    let a = &q.acceptance.acceptance;
    a.time_validation.prepaid
        + paid_sample(q.acceptance.sample)
        + a.initial_evaluation.work.prepaid
        + a.initial_evaluation
            .coefficient_work
            .map_or(0, |w| w.prepaid)
        + work(a.nonlinear.work)
        + q.gauge.work.prepaid
        + q.canonical.prepaid
        + q.terminal_factor.work.prepaid
        + a.physical.work.prepaid
        + a.publication.prepaid
}
fn canonical(c: NativeMnaOpenCanonicalReceiptV1, d: NativeMnaEvaluationDescriptorV1) {
    let a = c.matrix;
    assert_eq!(
        (a.shape.rows, a.shape.cols, a.nnz),
        (d.source.unknowns, d.source.unknowns, d.numeric_nnz)
    );
    assert_eq!([a.ptr_owner, a.row_owner], d.numeric_coordinate_owner_ids);
    assert_eq!(a.value_owner, d.output_owner_ids[2]);
    assert_eq!(
        c.prepaid,
        2 * (u128::from(a.shape.cols) + 1) + u128::from(a.shape.cols) + 4 * u128::from(a.nnz)
    );
}
fn factor(q: NativeCscLuFactorReceiptV1, c: NativeMnaOpenCanonicalReceiptV1, p: Lu) {
    let d = q.descriptor;
    let n = c.matrix.shape.rows;
    let z = c.matrix.nnz;
    let cap = p.fill_slots;
    assert_eq!(d.source, c.matrix);
    assert_eq!(d.policy, p);
    assert_eq!(d.pivots, n);
    assert_eq!(d.placements, z + d.fill_insertions);
    assert_eq!(
        d.rank,
        if p.profile == LP::CertifiedPivots {
            NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots: n }
        } else {
            NativeCscLuRankEvidenceV1::NumericalOnly { pivots: n }
        }
    );
    assert_ne!(d.factor_owner_ids[0], d.factor_owner_ids[1]);
    for id in d.factor_owner_ids {
        assert!(![c.matrix.ptr_owner, c.matrix.row_owner, c.matrix.value_owner].contains(&id));
    }
    let ls = [
        4 * n + 4 * cap,
        cap,
        4 * n,
        if p.profile == LP::CertifiedPivots {
            2 * cap
        } else {
            0
        },
    ];
    assert_eq!(q.lengths, ls);
    assert_eq!(q.requested_bytes, ls.map(|x| u128::from(x) * 8));
    assert_eq!(q.progress.initialized, ls);
    assert_eq!(q.progress.ingested, z);
    assert_eq!(q.progress.pivots, n);
    assert_eq!(q.progress.fill_insertions, d.fill_insertions);
    assert_eq!(
        q.actual_capacity_bytes[3].is_some(),
        p.profile == LP::CertifiedPivots
    );
}
fn two_knots_sample(s: S, d: DP, time: f64) -> Option<Owner> {
    let count = d.source_count;
    match s {
        S::Exact(r) => {
            assert!(time == 0. || time == 2.);
            assert_eq!(r.descriptor.program, d);
            assert_eq!(r.descriptor.target_time_bits, time.to_bits());
            let knot = u64::from(time == 2.);
            assert_eq!(r.descriptor.knot_index, knot);
            assert_eq!(r.descriptor.row_start, knot * count);
            assert_eq!(r.descriptor.row_len, count);
            assert_eq!(r.time_validation.authorized, 64);
            assert_eq!(r.lookup_work.authorized, if time == 0. { 32 } else { 24 });
            assert_eq!(r.lookup_work.actions, if time == 0. { 3 } else { 2 });
            None
        }
        S::Interpolated(r) => {
            assert_eq!(time, 1.);
            assert_eq!(r.descriptor.program, d);
            assert_eq!(r.descriptor.target_time_bits, time.to_bits());
            assert_eq!(
                (r.descriptor.lower_knot_index, r.descriptor.upper_knot_index),
                (0, 1)
            );
            assert_eq!(
                (r.descriptor.lower_row_start, r.descriptor.upper_row_start),
                (0, count)
            );
            assert_eq!(r.descriptor.value_count, count);
            assert_eq!(r.initialized_values, count);
            assert_eq!(r.requested_bytes, 8 * count);
            assert_eq!(r.actual_capacity_bytes, 8 * count);
            assert_eq!(r.time_validation.authorized, 64);
            assert_eq!(r.lookup_work.authorized, 32);
            assert_eq!(r.lookup_work.actions, 3);
            assert_eq!(r.interpolation_work.authorized, 512 * u128::from(count));
            assert_eq!(r.interpolation_work.actions, u128::from(count));
            assert!(!d.drive_owner_ids.contains(&r.descriptor.output_owner_id));
            Some(r.descriptor.output_owner_id)
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn proof(
    q: &R,
    t: &NativeMnaDrivenGeneralTimedEventRosterCursorV1<'_, '_, '_>,
    dp: DP,
    time: f64,
    l: L,
    prev: Option<u64>,
    older: Option<u64>,
    two_knots: bool,
) {
    let a = &q.acceptance.acceptance;
    assert_eq!(q.linear, l);
    assert_eq!(q.acceptance.program, dp);
    assert_eq!(t.current_descriptor().program, dp);
    assert_eq!(t.current_descriptor().state, a.state);
    assert_eq!((q.previous_lineage_id, q.older_lineage_id), (prev, older));
    assert_eq!(a.state.predecessor_lineage_id, prev);
    assert_eq!(a.state.time_bits, time.to_bits());
    let d = a.nonlinear.final_eval_descriptor;
    assert_eq!(q.gauge.descriptor, d);
    assert_eq!(a.physical.descriptor, d);
    canonical(q.canonical, d);
    factor(q.terminal_factor, q.canonical, l.terminal);
    assert!(matches!(
        q.gauge.outcome,
        NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
    ));
    assert_eq!(a.time_validation.authorized, 64);
    assert_eq!(a.publication.authorized, 64);
    assert_eq!(a.nonlinear.work.normalization, 0);
    assert_eq!(a.nonlinear.work.normalized_csc, 0);
    assert_eq!(a.nonlinear.last_completed_projection, None);
    assert_eq!(a.nonlinear.last_completed_defect_refinement, None);
    assert_eq!(a.nonlinear.final_x_owner_id, t.current_values().owner_id());
    let sample_owner = if two_knots {
        two_knots_sample(q.acceptance.sample, dp, time)
    } else {
        match q.acceptance.sample {
            S::Exact(r) => {
                assert_eq!(r.descriptor.program, dp);
                assert_eq!(r.descriptor.target_time_bits, time.to_bits());
                None
            }
            S::Interpolated(r) => {
                assert_eq!(r.descriptor.program, dp);
                assert_eq!(r.descriptor.target_time_bits, time.to_bits());
                assert_eq!(
                    r.interpolation_work.authorized,
                    512 * u128::from(dp.source_count)
                );
                Some(r.descriptor.output_owner_id)
            }
        }
    };
    if let Some(id) = sample_owner {
        assert_ne!(id, t.current_values().owner_id());
        assert!(!d.output_owner_ids.contains(&id));
        assert!(!q.terminal_factor.descriptor.factor_owner_ids.contains(&id));
        assert!(!d.numeric_coordinate_owner_ids.contains(&id));
    }
    if let Some(dr) = q.directions.last_completed {
        assert_eq!(dr.input, a.initial_evaluation.descriptor);
        canonical(dr.original_csc, dr.input);
        factor(dr.factor, dr.original_csc, l.correction);
        assert_eq!(dr.solve.factor, dr.factor.descriptor);
        assert_eq!(dr.solve.rhs_owner_id, dr.negative_rhs.owner);
        assert_eq!(dr.solve.policy, l.solve);
        assert_ne!(dr.solve.output_owner_id, t.current_values().owner_id());
        assert_ne!(dr.input.output_owner_ids[2], d.output_owner_ids[2]);
        for id in dr.factor.descriptor.factor_owner_ids {
            assert!(!q.terminal_factor.descriptor.factor_owner_ids.contains(&id));
            assert_ne!(id, t.current_values().owner_id());
        }
        assert_eq!(q.directions.factor_prepaid, dr.factor.work.prepaid);
        assert_eq!(q.directions.solve_prepaid, dr.solve.work.prepaid);
        let w = a.nonlinear.work;
        assert_eq!(w.solver, dr.factor.work.prepaid + dr.solve.work.prepaid);
        assert_eq!(w.original_csc, dr.original_csc.prepaid);
        assert_eq!(w.negative_rhs, dr.negative_rhs.work_credits);
        assert_eq!(w.original_audit, dr.original_audit.work.prepaid);
        assert_eq!(a.nonlinear.counts.directions_completed, 1);
        assert_eq!(a.nonlinear.counts.trials_completed, 1);
        assert_eq!(a.nonlinear.counts.accepted_iterations, 1);
        if let Some(id) = sample_owner {
            assert!(!dr.input.output_owner_ids.contains(&id));
            assert!(!dr.factor.descriptor.factor_owner_ids.contains(&id));
            assert_ne!(id, dr.negative_rhs.owner);
            assert_ne!(id, dr.solve.output_owner_id);
        }
    } else {
        assert_eq!(
            (q.directions.factor_prepaid, q.directions.solve_prepaid),
            (0, 0)
        );
        assert_eq!(a.nonlinear.counts, NativeMnaNonlinearCountsV1::default());
        assert_eq!(a.nonlinear.work.solver, 0);
    }
}
#[allow(clippy::too_many_arguments)]
fn check_success(
    c: &ResourceContextV1,
    j: &JobBudgetV1,
    b: ResourceContextSnapshotV1,
    jw: u128,
    t: &NativeMnaDrivenGeneralTimedEventRosterCursorV1<'_, '_, '_>,
    q: &R,
    moved: bool,
    lookup: u128,
) {
    let a = c.snapshot().unwrap();
    assert_eq!(a.work_spent - b.work_spent, total(q) + 16 + lookup);
    assert_eq!(
        j.snapshot().unwrap().work_spent - jw,
        total(q) + 16 + lookup
    );
    assert_eq!(a.pending_bytes, b.pending_bytes);
    assert_eq!(a.live_reservations, b.live_reservations);
    assert_eq!(a.payload_spent, b.payload_spent);
    assert_eq!(a.disk_reserved, b.disk_reserved);
    if moved {
        assert_eq!(
            a.committed_bytes,
            b.committed_bytes + t.current_values().capacity_bytes()
        );
        assert_eq!(a.live_owners, b.live_owners + 1);
        assert_eq!(a.live_pin_slots, b.live_pin_slots + 1);
    } else {
        assert_eq!(a.committed_bytes, b.committed_bytes);
        assert_eq!(a.live_owners, b.live_owners);
    }
}
fn expected_factor(cert: bool) -> Vec<u64> {
    let mut a = vec![64, 24, 4, 8];
    if cert {
        a.push(8);
    }
    for _ in 0..2 {
        a.extend([2, if cert { 24 } else { 16 }, if cert { 24 } else { 16 }]);
    }
    a.extend([
        8,
        8,
        8,
        8,
        8,
        if cert { 64 } else { 16 },
        4,
        4,
        4,
        if cert { 128 } else { 16 },
        4,
        8,
    ]);
    a.extend([8, 8, 8, 8, 8, 8, 64]);
    a
}
fn expected_solve() -> Vec<u64> {
    let mut a = vec![64, 8, 4, 4, 2, 8, 4, 4, 8, 2, 8, 4, 4, 8, 8, 4, 8, 4, 8, 13];
    for _ in 0..2 {
        a.extend([2, 3, 3]);
    }
    a.extend([4, 4]);
    for _ in 0..2 {
        a.extend([2, 6, 6]);
    }
    a.extend([2, 2]);
    for _ in 0..2 {
        a.extend([512, 256, 256, 2048, 64]);
    }
    a.push(64);
    a
}
fn authorize(w: WorkPrepayReceiptV1, a: &[u64]) {
    assert_eq!(w.authorized, a.iter().map(|&x| u128::from(x)).sum::<u128>());
    assert_eq!(w.actions, a.len() as u128);
    assert_eq!(w.prepaid, w.authorized + u128::from(w.unused));
    assert!(w.unused < 4096);
}
type Pull<'j> = NativeMnaDrivenGeneralTimedEventPullV1<'j>;

type Sel = NativeMnaDrivenScheduleSelectionReceiptV1;
type Cursor<'p, 'a, 'j> = NativeMnaDrivenGeneralTimedEventRosterCursorV1<'p, 'a, 'j>;
fn fixed(w: WorkPrepayReceiptV1, n: u128) {
    assert_eq!(
        (
            w.authorized,
            w.prepaid,
            w.actions,
            w.refills,
            w.unused,
            w.barriers
        ),
        (n, n, 1, 1, 0, 1)
    );
}
fn select(s: Sel, d: NativeMnaDrivenScheduleDescriptorV1, i: u64, time: f64, tag: u64) {
    assert_eq!(
        (s.owner_ids, s.ordinal, s.target_time_bits, s.method_tag),
        (d.owner_ids, i, time.to_bits(), tag)
    );
    fixed(s.work, 16);
}
fn unchanged(
    c: &ResourceContextV1,
    b: ResourceContextSnapshotV1,
    tr: &Cursor<'_, '_, '_>,
    d: NativeMnaDrivenAcceptedStateDescriptorV1,
    older: Option<NativeMnaDrivenAcceptedStateDescriptorV1>,
) {
    clean(b, c.snapshot().unwrap());
    assert_eq!(tr.current_descriptor(), d);
    assert_eq!(tr.older_descriptor(), older);
}
macro_rules! plan {
    ($j:ident,$p:ident,$c:ident,$ts:expr,$ms:expr,$schedule:ident) => {
        let times = $j.import_f64($ts, &NO).unwrap().0;
        let methods = $j.import_u64($ms, &NO).unwrap().0;
        let before = $c.snapshot().unwrap();
        let ($schedule, bind) = $j
            .bind_native_mna_driven_general_timed_event_roster_schedule_v1(
                &$p, &times, &methods, &NO,
            )
            .unwrap();
        let d = bind.descriptor;
        assert_eq!(d.schema_version, 2);
        assert_eq!(d.owner_ids, [times.owner_id(), methods.owner_id()]);
        assert_eq!($schedule.descriptor(), d);
        assert_eq!($schedule.times(), times.as_slice());
        assert_eq!($schedule.methods(), methods.as_slice());
        let n = u128::from(d.count);
        fixed(bind.metadata_work, 64);
        assert_eq!(
            (
                bind.scan_work.authorized,
                bind.scan_work.prepaid,
                bind.scan_work.actions
            ),
            (16 * n, 16 * n, n)
        );
        assert_eq!(
            $c.snapshot().unwrap().work_spent - before.work_spent,
            64 + 16 * n
        );
        clean(before, $c.snapshot().unwrap());
    };
}
type Deck = (Vec<u64>, Vec<f64>, Vec<u64>, Vec<f64>, Vec<f64>);
fn chain(blocks: u64) -> Deck {
    let n = 2 * blocks;
    let mut t = vec![];
    let mut p = vec![];
    let mut ord = vec![];
    let mut row_l = vec![];
    let mut row_r0 = vec![];
    let mut row_r2 = vec![];
    for r in 0..n {
        t.extend([10, r, n, X, X]);
        p.push(1.);
    }
    for b in 0..blocks {
        let r = 2 * b;
        t.extend([3, r, n, r + 1, n, 3, r + 1, n, r, n]);
        p.extend([2., 1.]);
        if b + 1 < blocks {
            t.extend([3, r, n, r + 2, n]);
            p.push(0.25);
        }
        ord.extend([p.len() as u64, p.len() as u64 + 1]);
        t.extend([2, n, r, X, X, 2, n, r + 1, X, X]);
        p.extend([0., 0.]);
        row_l.extend([0., 0.]);
        row_r0.extend([0., 0.]);
        row_r2.extend([if b + 1 < blocks { 6.5 } else { 6. }, 4.]);
    }
    for r in 0..n {
        ord.push(p.len() as u64);
        t.extend([10, r, n, X, X]);
        p.push(2.);
        row_l.push(2.);
        row_r0.push(-0.);
        row_r2.push(-0.);
    }
    let mut left = row_l.clone();
    left.extend(row_l);
    row_r0.extend(row_r2);
    (t, p, ord, left, row_r0)
}
macro_rules! setup {
    ($j:ident,$n:expr,$deck:expr,$st:ident,$left:ident,$right:ident,$g:ident) => {
        let (t, p, o, l, r) = $deck;
        let t = $j.import_u64(&t, &NO).unwrap().0;
        let p = $j.import_f64(&p, &NO).unwrap().0;
        let src = $j.bind_native_mna_source_v3($n, &t, &p, &NO).unwrap();
        let $st = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ol = $j.import_u64(&o, &NO).unwrap().0;
        let tl = $j.import_f64(&[0., 2.], &NO).unwrap().0;
        let vl = $j.import_f64(&l, &NO).unwrap().0;
        let $left = $j
            .bind_native_mna_drive_program_v3(&$st, &ol, &tl, &vl, &NO)
            .unwrap()
            .0;
        let or = $j.import_u64(&o, &NO).unwrap().0;
        let tr = $j.import_f64(&[0., 2.], &NO).unwrap().0;
        let vr = $j.import_f64(&r, &NO).unwrap().0;
        let $right = $j
            .bind_native_mna_drive_program_v3(&$st, &or, &tr, &vr, &NO)
            .unwrap()
            .0;
        let $g = $j.import_f64(&vec![0.; $n as usize], &NO).unwrap().0;
    };
}
#[inline(never)]
fn actual(blocks: u64, cert: bool, resident: u64, remaining: Option<u128>) -> (u128, u64) {
    let l = lim(resident);
    let (c, mut p) = create_native_mna_driven_general_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let n = 2 * blocks;
    setup!(j, n, chain(blocks), st, left, right, g);
    plan!(j, p, c, &[0., 1., 1., 2.], &[0, 1, 3, 1], schedule);
    let rows = [Row {
        schedule_ordinal: 2,
        right_program: &right,
    }];
    let roster = bind(&j, &c, &p, &schedule, &st, &left, &rows);
    let d = schedule.descriptor();
    let lp = linear(6 * blocks - 2, cert);
    let before = c.snapshot().unwrap();
    let jw = j.snapshot().unwrap().work_spent;
    let (mut tr, i) = j
        .start_native_mna_driven_general_timed_event_roster_v1(&mut p, &roster, &g, lp, nl(), &NO)
        .unwrap();
    select(i.selection, d, 0, 0., 0);
    proof(
        &i.acceptance,
        &tr,
        left.descriptor(),
        0.,
        lp,
        None,
        None,
        true,
    );
    check_success(&c, &j, before, jw, &tr, &i.acceptance, false, 0);
    let initial = tr.current_descriptor();
    assert_eq!(initial.state.lineage_id, 1);
    assert!(tr.older_descriptor().is_none());
    assert_eq!(tr.schedule_descriptor(), d);
    let b = c.snapshot().unwrap();
    let jw = j.snapshot().unwrap().work_spent;
    let Pull::Advanced {
        selection,
        acceptance,
        retired,
    } = pull(&j, &mut p, &mut tr, None, lp).outcome
    else {
        panic!("actual BE")
    };
    assert!(retired.is_none());
    select(selection, d, 1, 1., 1);
    proof(
        &acceptance,
        &tr,
        left.descriptor(),
        1.,
        lp,
        Some(1),
        None,
        true,
    );
    check_success(&c, &j, b, jw, &tr, &acceptance, false, 0);
    let prev = tr.current_descriptor();
    assert_eq!(tr.older_descriptor(), Some(initial));
    assert_eq!(tr.current_values().owner_id(), g.owner_id());
    assert_eq!(tr.older_values().unwrap().owner_id(), g.owner_id());
    if let Some(w) = remaining {
        j.debit_work(l.work_credits - j.snapshot().unwrap().work_spent - w, &NO)
            .unwrap();
    }
    let b = c.snapshot().unwrap();
    let jw = j.snapshot().unwrap().work_spent;
    let Pull::Event {
        selection,
        acceptance,
        previous,
        retired,
    } = pull_event(&j, &mut p, &mut tr, None, lp, right.descriptor(), 0, 2, 1).outcome
    else {
        panic!("actual Event")
    };
    select(selection, d, 2, 1., 3);
    assert_eq!(acceptance.previous_program, left.descriptor());
    let q = &acceptance.acceptance;
    proof(q, &tr, right.descriptor(), 1., lp, Some(2), None, true);
    check_success(&c, &j, b, jw, &tr, q, true, 64);
    assert_eq!(tr.current_descriptor().state.lineage_id, 3);
    assert_eq!(tr.current_descriptor().state.step_index, 2);
    assert_eq!(tr.current_descriptor().state.h_bits, None);
    assert!(tr.older_descriptor().is_none());
    assert_eq!(previous.descriptor(), prev);
    assert_eq!(retired.unwrap().descriptor(), initial);
    assert_eq!(previous.values().owner_id(), g.owner_id());
    drop(previous);
    assert_eq!(tr.current_as_slice(), vec![1.; n as usize]);
    assert_eq!(q.gauge.open_devices, n);
    assert_eq!(q.terminal_factor.descriptor.source.nnz, 5 * blocks - 1);
    assert_eq!(q.terminal_factor.descriptor.fill_insertions, blocks - 1);
    assert_eq!(q.terminal_factor.descriptor.placements, 6 * blocks - 2);
    assert_eq!(
        q.acceptance
            .acceptance
            .physical
            .physical
            .resistor_absorbed_w,
        n as f64
    );
    assert_eq!(
        q.acceptance.acceptance.physical.physical.source_delivered_w,
        n as f64
    );
    assert_eq!(
        q.acceptance.acceptance.physical.physical.power_balance_w,
        0.
    );
    if blocks == 1 {
        let qd = q.directions.last_completed.unwrap();
        authorize(qd.factor.work, &expected_factor(cert));
        authorize(qd.solve.work, &expected_solve());
        authorize(q.terminal_factor.work, &expected_factor(true));
    }
    let paid = total(q) + 80;
    let peak = c.snapshot().unwrap().peak_resident_bytes;
    if remaining.is_none() {
        let nextg = j.import_f64(&vec![2.; n as usize], &NO).unwrap().0;
        let before = c.snapshot().unwrap();
        let jw = j.snapshot().unwrap().work_spent;
        let event = tr.current_descriptor();
        let Pull::Advanced {
            selection,
            acceptance,
            retired,
        } = pull(&j, &mut p, &mut tr, Some(&nextg), lp).outcome
        else {
            panic!("actual restart BE")
        };
        assert!(retired.is_none());
        select(selection, d, 3, 2., 1);
        proof(
            &acceptance,
            &tr,
            right.descriptor(),
            2.,
            lp,
            Some(3),
            None,
            true,
        );
        check_success(&c, &j, before, jw, &tr, &acceptance, false, 0);
        assert_eq!(tr.older_descriptor(), Some(event));
        assert_eq!(tr.current_as_slice(), vec![2.; n as usize]);
        assert_eq!(tr.current_descriptor().state.lineage_id, 4);
        let before = c.snapshot().unwrap();
        assert!(matches!(
            pull(&j, &mut p, &mut tr, None, lp).outcome,
            Pull::Finished { last_step_index: 3 }
        ));
        assert_eq!(c.snapshot().unwrap(), before);
    }
    (paid, peak)
}
#[test]
fn n6a6_r_actual_shared_selection_and_lu_tariff() {
    for cert in [false, true] {
        actual(1, cert, 512 << 20, None);
    }
}
#[test]
fn n6a6_r_actual_dynamic_100k_event_and_restart() {
    actual(50_000, true, 512 << 20, None);
}

type Row<'a, 'j> = NativeMnaDrivenTimedEventRosterRowV1<'a, 'j>;
type Permit = NativeMnaDrivenGeneralTimedEventRosterPermitV1;
type Roster<'a, 'j> = NativeMnaDrivenGeneralTimedEventRosterV1<'a, 'j>;
type RPull<'j> = NativeMnaDrivenGeneralTimedEventRosterPullV1<'j>;
type RC = NativeMnaDrivenTimedEventRosterCauseV1;
type RCode = NativeMnaDrivenTimedEventRosterCodeV1;
type RSelection = NativeMnaDrivenTimedEventRosterSelectionV1;
fn bind<'a, 'j>(
    j: &'j JobBudgetV1,
    c: &ResourceContextV1,
    p: &Permit,
    s: &'a NativeMnaDrivenScheduleV1<'a, 'j>,
    st: &'a NativeMnaStructureV1<'j>,
    left: &'a NativeMnaDriveProgramV1<'a, 'j>,
    rows: &'a [Row<'a, 'j>],
) -> Roster<'a, 'j> {
    let b = c.snapshot().unwrap();
    let jw = j.snapshot().unwrap().work_spent;
    let (r, q) = j
        .bind_native_mna_driven_general_timed_event_roster_v1(p, s, st, left, rows, &NO)
        .unwrap();
    let d = r.descriptor();
    assert_eq!(d, q.descriptor);
    assert_eq!(d.schedule, s.descriptor());
    assert_eq!(d.initial_program, left.descriptor());
    assert_eq!(d.source, st.receipt().source);
    assert_eq!(d.row_count, rows.len() as u64);
    assert_eq!(d.borrowed_row_bytes, (std::mem::size_of_val(rows)) as u128);
    let n = u128::from(s.descriptor().count);
    let m = rows.len() as u128;
    fixed(q.metadata, 64);
    assert_eq!(
        (q.scan.authorized, q.scan.prepaid, q.scan.actions),
        (16 * n + 64 * m, 16 * n + 64 * m, n + m)
    );
    let paid = 64 + 16 * n + 64 * m;
    assert_eq!(c.snapshot().unwrap().work_spent - b.work_spent, paid);
    assert_eq!(j.snapshot().unwrap().work_spent - jw, paid);
    clean(b, c.snapshot().unwrap());
    r
}
fn lookup_count(count: u64, target: u64) -> u128 {
    let (mut lo, mut hi) = (0, count);
    let mut n = 0;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        n += 1;
        match mid.cmp(&target) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return n,
        }
    }
    panic!("actual authored row")
}
fn lookup(s: RSelection, dp: DP, row: u64, ordinal: u64, count: u64) {
    assert_eq!(
        (s.row_index, s.schedule_ordinal, s.right_program),
        (row, ordinal, dp)
    );
    let n = lookup_count(count, row);
    let ceiling = 64 * u128::from(u64::BITS - count.leading_zeros());
    assert_eq!(
        (
            s.work.authorized,
            s.work.prepaid,
            s.work.actions,
            s.work.refills,
            s.work.unused,
            s.work.barriers
        ),
        (64 * n, ceiling, n, 1, (ceiling - 64 * n) as u64, 1)
    );
}
fn pull<'j>(
    j: &'j JobBudgetV1,
    p: &mut Permit,
    t: &mut Cursor<'_, '_, 'j>,
    g: Option<&PinnedF64V1<'j>>,
    lp: L,
) -> RPull<'j> {
    let active = t.active_program();
    let r = j
        .pull_native_mna_driven_general_timed_event_roster_v1(p, t, g, lp, nl(), &NO)
        .unwrap();
    assert!(r.selection.is_none());
    assert_eq!(t.active_program(), active);
    r
}
#[allow(clippy::too_many_arguments)]
fn pull_event<'j>(
    j: &'j JobBudgetV1,
    p: &mut Permit,
    t: &mut Cursor<'_, '_, 'j>,
    g: Option<&PinnedF64V1<'j>>,
    lp: L,
    dp: DP,
    row: u64,
    ordinal: u64,
    count: u64,
) -> RPull<'j> {
    let r = j
        .pull_native_mna_driven_general_timed_event_roster_v1(p, t, g, lp, nl(), &NO)
        .unwrap();
    lookup(r.selection.unwrap(), dp, row, ordinal, count);
    assert_eq!(t.active_program(), dp);
    r
}
#[test]
fn n6a6_r_metadata() {
    let req = ResourceRequestV1::ExplicitV1(lim(512 << 20));
    let mut s = slots();
    let q = quote_native_mna_driven_general_timed_event_roster_context_v1(req, s).unwrap();
    let roles = NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_ROLES_V1;
    assert_eq!(roles.len(), 10);
    assert_eq!(
        &roles[..4],
        &NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1[..4]
    );
    let base = quote_resource_context_v1(req, s).unwrap();
    let old = quote_native_mna_driven_open_timed_event_roster_context_v1(req, s).unwrap();
    let strict = quote_native_mna_driven_timed_event_roster_context_v1(req, s).unwrap();
    let timed = quote_native_mna_driven_general_timed_event_context_v1(req, s).unwrap();
    assert_eq!(
        q.metadata.shell_bytes,
        (*roles.iter().max().unwrap() as u64)
            .max(base.metadata.shell_bytes)
            .max(old.metadata.shell_bytes)
            .max(strict.metadata.shell_bytes)
            .max(timed.metadata.shell_bytes)
    );
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1
    );
    assert_eq!(
        size_of::<Permit>(),
        size_of::<NativeMnaDrivenTimedEventRosterPermitV1>()
    );
    assert_eq!(
        align_of::<Permit>(),
        align_of::<NativeMnaDrivenTimedEventRosterPermitV1>()
    );
    assert_eq!(
        size_of::<Roster>(),
        size_of::<NativeMnaDrivenTimedEventRosterV1>()
    );
    assert_eq!(
        align_of::<Roster>(),
        align_of::<NativeMnaDrivenTimedEventRosterV1>()
    );
    assert_eq!(
        size_of::<Cursor>(),
        size_of::<NativeMnaDrivenTimedEventRosterCursorV1>()
    );
    assert_eq!(
        align_of::<Cursor>(),
        align_of::<NativeMnaDrivenTimedEventRosterCursorV1>()
    );
    s.metadata_bytes = q.metadata.metadata_bytes;
    let (c, _) =
        create_native_mna_driven_general_timed_event_roster_context_v1(req, s, &NO).unwrap();
    assert_eq!(c.metadata_quote(), q.metadata);
    s.metadata_bytes -= 1;
    let e = match create_native_mna_driven_general_timed_event_roster_context_v1(req, s, &NO) {
        Ok(_) => panic!("one short"),
        Err(e) => e,
    };
    assert_eq!(e.code, ResourceLedgerCodeV1::MetadataLimit);
}
#[test]
fn n6a6_r_real_borrowed_100k_rows() {
    let l = lim(512 << 20);
    let (c, mut p) = create_native_mna_driven_general_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, 2, chain(1), st, _left, _right, g);
    let ord = j.import_u64(&[4, 5, 6, 7], &NO).unwrap().0;
    let knots = j.import_f64(&[0., 2., 100000.], &NO).unwrap().0;
    let lv = j
        .import_f64(&[0., 0., 2., 2., 0., 0., 2., 2., 0., 0., 2., 2.], &NO)
        .unwrap()
        .0;
    let rv = j
        .import_f64(&[0., 0., -0., -0., 6., 4., -0., -0., 6., 4., -0., -0.], &NO)
        .unwrap()
        .0;
    let left = j
        .bind_native_mna_drive_program_v3(&st, &ord, &knots, &lv, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&st, &ord, &knots, &rv, &NO)
        .unwrap()
        .0;
    let mut ts = vec![0.];
    let mut ms = vec![0];
    let mut rows = Vec::with_capacity(100_000);
    for i in 1..=100_000 {
        let t = i as f64;
        ts.extend([t, t]);
        ms.extend([1, 3]);
        rows.push(Row {
            schedule_ordinal: 2 * i,
            right_program: if i % 2 == 1 { &right } else { &left },
        });
    }
    plan!(j, p, c, &ts, &ms, schedule);
    let roster = bind(&j, &c, &p, &schedule, &st, &left, &rows);
    assert_eq!(roster.descriptor().row_count, 100_000);
    let lp = linear(4, true);
    let b = c.snapshot().unwrap();
    let (mut tr, i) = j
        .start_native_mna_driven_general_timed_event_roster_v1(&mut p, &roster, &g, lp, nl(), &NO)
        .unwrap();
    assert_eq!(
        c.snapshot().unwrap().work_spent - b.work_spent,
        total(&i.acceptance) + 16
    );
    assert_eq!(tr.roster_descriptor(), roster.descriptor());
    let b = c.snapshot().unwrap();
    let Pull::Advanced { acceptance, .. } = pull(&j, &mut p, &mut tr, None, lp).outcome else {
        panic!("BE")
    };
    assert_eq!(
        c.snapshot().unwrap().work_spent - b.work_spent,
        total(&acceptance) + 16
    );
    let b = c.snapshot().unwrap();
    let r = pull_event(
        &j,
        &mut p,
        &mut tr,
        None,
        lp,
        right.descriptor(),
        0,
        2,
        100_000,
    );
    let s = r.selection.unwrap();
    assert_eq!(s.work.actions, 17);
    let Pull::Event { acceptance, .. } = r.outcome else {
        panic!("actual first event")
    };
    assert_eq!(
        c.snapshot().unwrap().work_spent - b.work_spent,
        total(&acceptance.acceptance) + 16 + 1088
    );
    assert_eq!(tr.current_as_slice(), &[1.; 2]);
}
#[test]
fn n6a6_r_actual_fill_retry_no_replay() {
    let l = lim(512 << 20);
    let (c, mut p) = create_native_mna_driven_general_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, 4, chain(2), st, left, right, g);
    plan!(j, p, c, &[0., 1., 1., 2.], &[0, 1, 3, 1], schedule);
    let rows = [Row {
        schedule_ordinal: 2,
        right_program: &right,
    }];
    let roster = bind(&j, &c, &p, &schedule, &st, &left, &rows);
    let lp = linear(10, true);
    let (mut tr, _) = j
        .start_native_mna_driven_general_timed_event_roster_v1(&mut p, &roster, &g, lp, nl(), &NO)
        .unwrap();
    assert!(matches!(
        pull(&j, &mut p, &mut tr, None, lp).outcome,
        Pull::Advanced { .. }
    ));
    let cur = tr.current_descriptor();
    let older = tr.older_descriptor();
    for terminal in [false, true] {
        let mut bad = lp;
        if terminal {
            bad.terminal.fill_slots = 9
        } else {
            bad.correction.fill_slots = 9
        };
        let b = c.snapshot().unwrap();
        let e = fail(j.pull_native_mna_driven_general_timed_event_roster_v1(
            &mut p,
            &mut tr,
            None,
            bad,
            nl(),
            &NO,
        ));
        let E::Timed {
            selection: Some(s),
            error: C::Event { selection, error },
        } = e
        else {
            panic!("real opted event")
        };
        lookup(s, right.descriptor(), 0, 2, 1);
        select(selection, schedule.descriptor(), 2, 1., 3);
        let err = if terminal {
            assert!(
                error.gauge.is_some()
                    && error.canonical.is_some()
                    && error.terminal_factor.is_none()
                    && error.directions.last_completed.is_some()
            );
            let NativeMnaDrivenGeneralEventAcceptanceCauseV1::Diagnostic {
                completed,
                sample,
                cause: D::Factor(err),
            } = error.cause
            else {
                panic!("terminal fill")
            };
            assert!(completed.physical.is_none());
            two_knots_sample(sample, right.descriptor(), 1.);
            err
        } else {
            let NativeMnaDrivenGeneralEventAcceptanceCauseV1::Direction {
                sample, progress, ..
            } = error.cause
            else {
                panic!("correction fill")
            };
            two_knots_sample(sample, right.descriptor(), 1.);
            let DC::Factor(err) = progress.cause else {
                panic!("direction fill")
            };
            err
        };
        assert!(matches!(
            err.cause,
            NativeCscLuCauseV1::Input {
                code: NativeCscLuFailureCodeV1::FillLimit,
                need: Some(10),
                cap: Some(9),
                ..
            }
        ));
        unchanged(&c, b, &tr, cur, older);
        assert_eq!(tr.active_program(), left.descriptor());
    }
    let Pull::Event {
        previous, retired, ..
    } = pull_event(&j, &mut p, &mut tr, None, lp, right.descriptor(), 0, 2, 1).outcome
    else {
        panic!("event")
    };
    assert_eq!(previous.descriptor(), cur);
    assert_eq!(retired.unwrap().descriptor(), older.unwrap());
    drop(previous);
    let event = tr.current_descriptor();
    assert_eq!(event.state.lineage_id, 3);
    assert_eq!(tr.active_program(), right.descriptor());
    let flag = AtomicBool::new(true);
    let b = c.snapshot().unwrap();
    let e = fail(j.pull_native_mna_driven_general_timed_event_roster_v1(
        &mut p,
        &mut tr,
        None,
        lp,
        nl(),
        &flag,
    ));
    assert!(matches!(
        e,
        E::Timed {
            selection: None,
            error: C::Schedule { .. }
        }
    ));
    assert_eq!(c.snapshot().unwrap(), b);
    assert_eq!(tr.current_descriptor(), event);
    assert_eq!(tr.active_program(), right.descriptor());
    let next = j.import_f64(&[2.; 4], &NO).unwrap().0;
    let Pull::Advanced {
        selection, retired, ..
    } = pull(&j, &mut p, &mut tr, Some(&next), lp).outcome
    else {
        panic!("restart BE")
    };
    select(selection, schedule.descriptor(), 3, 2., 1);
    assert!(retired.is_none());
    assert_eq!(tr.older_descriptor(), Some(event));
    assert_eq!(tr.current_descriptor().state.lineage_id, 4);
}
#[test]
fn n6a6_r_exact_lookup_and_publish_one_short() {
    let (paid, peak) = actual(1, true, 512 << 20, None);
    assert_eq!(actual(1, true, peak, Some(paid)), (paid, peak));
    for remaining in [15, 79, paid - 1] {
        let l = lim(peak);
        let (c, mut p) = create_native_mna_driven_general_timed_event_roster_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            slots(),
            &NO,
        )
        .unwrap();
        let j = c.open_job(l, &NO).unwrap();
        setup!(j, 2, chain(1), st, left, right, g);
        plan!(j, p, c, &[0., 1., 1., 2.], &[0, 1, 3, 1], schedule);
        let rows = [Row {
            schedule_ordinal: 2,
            right_program: &right,
        }];
        let roster = bind(&j, &c, &p, &schedule, &st, &left, &rows);
        let lp = linear(4, true);
        let (mut tr, _) = j
            .start_native_mna_driven_general_timed_event_roster_v1(
                &mut p,
                &roster,
                &g,
                lp,
                nl(),
                &NO,
            )
            .unwrap();
        assert!(matches!(
            pull(&j, &mut p, &mut tr, None, lp).outcome,
            Pull::Advanced { .. }
        ));
        let cur = tr.current_descriptor();
        let older = tr.older_descriptor();
        j.debit_work(
            l.work_credits - j.snapshot().unwrap().work_spent - remaining,
            &NO,
        )
        .unwrap();
        let b = c.snapshot().unwrap();
        let e = fail(j.pull_native_mna_driven_general_timed_event_roster_v1(
            &mut p,
            &mut tr,
            None,
            lp,
            nl(),
            &NO,
        ));
        unchanged(&c, b, &tr, cur, older);
        assert_eq!(tr.active_program(), left.descriptor());
        if remaining == 15 {
            let E::Timed {
                selection: None,
                error: C::Schedule { error },
            } = e
            else {
                panic!("selector")
            };
            assert_eq!(error.stage, NativeMnaDrivenScheduleStageV1::Select);
            assert_eq!(c.snapshot().unwrap().work_spent, b.work_spent);
        } else if remaining == 79 {
            let E::Select {
                schedule_selection: s,
                active_work: Some(w),
                cause: RC::Ledger { error },
            } = e
            else {
                panic!("lookup")
            };
            select(s, schedule.descriptor(), 2, 1., 3);
            assert_eq!(error.code, ResourceLedgerCodeV1::WorkLimit);
            assert_eq!((w.authorized, w.prepaid, w.actions), (0, 0, 0));
            assert_eq!(c.snapshot().unwrap().work_spent - b.work_spent, 16);
        } else {
            let E::Timed {
                selection: Some(s),
                error: C::Event { error, .. },
            } = e
            else {
                panic!("publish")
            };
            lookup(s, right.descriptor(), 0, 2, 1);
            assert!(error.terminal_factor.is_some());
            let NativeMnaDrivenGeneralEventAcceptanceCauseV1::Lower(
                NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                    error: NativeMnaDrivenAcceptanceErrorV1::Acceptance { error, .. },
                },
            ) = error.cause
            else {
                panic!("actual publication refusal")
            };
            assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Publish);
        }
    }
}
#[test]
fn n6a6_r_two_actual_events_and_empty_roster() {
    let l = lim(512 << 20);
    let (c, mut p) = create_native_mna_driven_general_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, 2, chain(1), st, left, right, g);
    plan!(
        j,
        p,
        c,
        &[0., 0.5, 0.5, 1., 1., 2.],
        &[0, 1, 3, 1, 3, 1],
        schedule
    );
    let rows = [
        Row {
            schedule_ordinal: 2,
            right_program: &right,
        },
        Row {
            schedule_ordinal: 4,
            right_program: &left,
        },
    ];
    let roster = bind(&j, &c, &p, &schedule, &st, &left, &rows);
    let lp = linear(4, true);
    let (mut tr, _) = j
        .start_native_mna_driven_general_timed_event_roster_v1(&mut p, &roster, &g, lp, nl(), &NO)
        .unwrap();
    let d = schedule.descriptor();
    for (idx, time, tag, dp) in [
        (1, 0.5, 1, left.descriptor()),
        (2, 0.5, 3, right.descriptor()),
        (3, 1., 1, right.descriptor()),
        (4, 1., 3, left.descriptor()),
        (5, 2., 1, left.descriptor()),
    ] {
        let b = c.snapshot().unwrap();
        let before = tr.current_descriptor();
        let old = tr.older_descriptor();
        let r = if tag == 3 {
            pull_event(&j, &mut p, &mut tr, None, lp, dp, idx / 2 - 1, idx, 2)
        } else {
            pull(&j, &mut p, &mut tr, None, lp)
        };
        let paid = match r.outcome {
            Pull::Advanced {
                selection,
                acceptance,
                ..
            } => {
                assert_eq!(tag, 1);
                select(selection, d, idx, time, tag);
                assert_eq!(tr.older_descriptor(), Some(before));
                total(&acceptance) + 16
            }
            Pull::Event {
                selection,
                acceptance,
                previous,
                retired,
            } => {
                assert_eq!(tag, 3);
                select(selection, d, idx, time, tag);
                assert_eq!(previous.descriptor(), before);
                assert_eq!(retired.map(|r| r.descriptor()), old);
                assert!(tr.older_descriptor().is_none());
                total(&acceptance.acceptance) + 144
            }
            _ => panic!("one actual operation"),
        };
        assert_eq!(c.snapshot().unwrap().work_spent - b.work_spent, paid);
        assert_eq!(tr.current_descriptor().state.lineage_id, idx + 1);
        assert_eq!(tr.active_program(), dp);
    }
    assert_eq!(tr.current_as_slice(), &[0.; 2]);
    let b = c.snapshot().unwrap();
    for _ in 0..2 {
        assert!(matches!(
            pull(&j, &mut p, &mut tr, None, lp).outcome,
            Pull::Finished { last_step_index: 5 }
        ));
    }
    assert_eq!(c.snapshot().unwrap(), b);
    plan!(j, p, c, &[0., 1.], &[0, 1], empty);
    let _ = bind(&j, &c, &p, &empty, &st, &left, &[]);
    let b = c.snapshot().unwrap();
    let e = match j.bind_native_mna_driven_general_timed_event_roster_v1(
        &p,
        &empty,
        &st,
        &left,
        &rows[..1],
        &NO,
    ) {
        Ok(_) => panic!("extra row"),
        Err(e) => e,
    };
    assert!(matches!(
        e.cause,
        RC::Input {
            code: RCode::ExtraRow
        }
    ));
    clean(b, c.snapshot().unwrap());
    let badt = j.import_f64(&[0., 1., 2.], &NO).unwrap().0;
    let badm = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let b = c.snapshot().unwrap();
    let e = match j
        .bind_native_mna_driven_general_timed_event_roster_schedule_v1(&p, &badt, &badm, &NO)
    {
        Ok(_) => panic!("wrong event time"),
        Err(e) => e,
    };
    assert!(matches!(
        e.cause,
        NativeMnaDrivenScheduleCauseV1::Input {
            code: NativeMnaDrivenScheduleCodeV1::EventTimeMismatch,
            ..
        }
    ));
    clean(b, c.snapshot().unwrap());
    let wrong = [Row {
        schedule_ordinal: 1,
        right_program: &right,
    }];
    let same = [Row {
        schedule_ordinal: 2,
        right_program: &left,
    }];
    for (rows, code) in [
        (&[][..], RCode::MissingRow),
        (&wrong[..], RCode::MisalignedRow),
        (&same[..], RCode::SameProgram),
    ] {
        let b = c.snapshot().unwrap();
        let e = match j.bind_native_mna_driven_general_timed_event_roster_v1(
            &p, &schedule, &st, &left, rows, &NO,
        ) {
            Ok(_) => panic!("invalid roster"),
            Err(e) => e,
        };
        assert!(matches!(e.cause,RC::Input{code:c}if c==code));
        clean(b, c.snapshot().unwrap());
    }
}
#[test]
fn n6a6_r_actual_rc_retired_owner_release_and_history() {
    let l = lim(512 << 20);
    let (c, mut p) = create_native_mna_driven_general_timed_event_roster_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let par = j.import_f64(&[1.5, 1., 1., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(1, &t, &par, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&[2], &NO).unwrap().0;
    let tl = j.import_f64(&[0., 5.], &NO).unwrap().0;
    let vl = j.import_f64(&[0.5, 0.5], &NO).unwrap().0;
    let trr = j.import_f64(&[-1., 1., 5.], &NO).unwrap().0;
    let vr = j.import_f64(&[-0., -0., -0.], &NO).unwrap().0;
    let left = j
        .bind_native_mna_drive_program_v3(&st, &o, &tl, &vl, &NO)
        .unwrap()
        .0;
    let right = j
        .bind_native_mna_drive_program_v3(&st, &o, &trr, &vr, &NO)
        .unwrap()
        .0;
    plan!(
        j,
        p,
        c,
        &[0., 0.5, 0.5, 2.5, 4.5],
        &[0, 1, 3, 1, 2],
        schedule
    );
    let rows = [Row {
        schedule_ordinal: 2,
        right_program: &right,
    }];
    let roster = bind(&j, &c, &p, &schedule, &st, &left, &rows);
    let d = schedule.descriptor();
    let lp = linear(4, true);
    let gi = j.import_f64(&[1., -2.], &NO).unwrap().0;
    let (mut tr, r) = j
        .start_native_mna_driven_general_timed_event_roster_v1(&mut p, &roster, &gi, lp, nl(), &NO)
        .unwrap();
    select(r.selection, d, 0, 0., 0);
    let i = tr.current_descriptor();
    drop(gi);
    let gb = j.import_f64(&[0.5, -1.], &NO).unwrap().0;
    let Pull::Advanced {
        selection,
        acceptance,
        retired,
    } = pull(&j, &mut p, &mut tr, Some(&gb), lp).outcome
    else {
        panic!("BE")
    };
    assert!(retired.is_none());
    select(selection, d, 1, 0.5, 1);
    proof(
        &acceptance,
        &tr,
        left.descriptor(),
        0.5,
        lp,
        Some(1),
        None,
        false,
    );
    let prev = tr.current_descriptor();
    drop(gb);
    assert_eq!(tr.older_descriptor(), Some(i));
    let ge = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let b = c.snapshot().unwrap();
    let jw = j.snapshot().unwrap().work_spent;
    let Pull::Event {
        selection,
        acceptance,
        previous,
        retired,
    } = pull_event(
        &j,
        &mut p,
        &mut tr,
        Some(&ge),
        lp,
        right.descriptor(),
        0,
        2,
        1,
    )
    .outcome
    else {
        panic!("Event")
    };
    select(selection, d, 2, 0.5, 3);
    proof(
        &acceptance.acceptance,
        &tr,
        right.descriptor(),
        0.5,
        lp,
        Some(2),
        None,
        false,
    );
    check_success(&c, &j, b, jw, &tr, &acceptance.acceptance, true, 64);
    assert_eq!(previous.descriptor(), prev);
    let retired = retired.unwrap();
    assert_eq!(retired.descriptor(), i);
    assert_ne!(previous.values().owner_id(), retired.values().owner_id());
    assert_eq!(tr.current_as_slice(), &[0.5, -0.75]);
    assert!(tr.older_descriptor().is_none());
    let a = c.snapshot().unwrap();
    let released = previous.values().capacity_bytes() + retired.values().capacity_bytes();
    drop(previous);
    drop(retired);
    let z = c.snapshot().unwrap();
    assert_eq!(z.committed_bytes, a.committed_bytes - released);
    assert_eq!(z.live_owners, a.live_owners - 2);
    assert_eq!(z.live_pin_slots, a.live_pin_slots - 2);
    let event = tr.current_descriptor();
    let gb = j.import_f64(&[0.125, -0.1875], &NO).unwrap().0;
    let Pull::Advanced {
        selection,
        acceptance,
        retired,
    } = pull(&j, &mut p, &mut tr, Some(&gb), lp).outcome
    else {
        panic!("restart BE")
    };
    select(selection, d, 3, 2.5, 1);
    proof(
        &acceptance,
        &tr,
        right.descriptor(),
        2.5,
        lp,
        Some(3),
        None,
        false,
    );
    assert!(retired.is_none());
    assert_eq!(tr.older_descriptor(), Some(event));
    drop(gb);
    let newer = tr.current_descriptor();
    let g3 = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let Pull::Advanced {
        selection,
        acceptance,
        retired,
    } = pull(&j, &mut p, &mut tr, Some(&g3), lp).outcome
    else {
        panic!("BDF2")
    };
    select(selection, d, 4, 4.5, 2);
    proof(
        &acceptance,
        &tr,
        right.descriptor(),
        4.5,
        lp,
        Some(4),
        Some(3),
        false,
    );
    assert_eq!(tr.older_descriptor(), Some(newer));
    let old = retired.unwrap();
    assert_eq!(old.descriptor(), event);
    let a = c.snapshot().unwrap();
    let bytes = old.values().capacity_bytes();
    drop(old);
    assert_eq!(
        c.snapshot().unwrap().committed_bytes,
        a.committed_bytes - bytes
    );
    assert_eq!(tr.current_as_slice(), &[0., 0.]);
    let b = c.snapshot().unwrap();
    for _ in 0..2 {
        assert!(matches!(
            pull(&j, &mut p, &mut tr, None, lp).outcome,
            Pull::Finished { last_step_index: 4 }
        ));
    }
    assert_eq!(c.snapshot().unwrap(), b);
}
