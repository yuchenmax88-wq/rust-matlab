//! Independent actual driven general Event: right-only sample, proof and resource authority.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
const X: u64 = u64::MAX;
static NO: AtomicBool = AtomicBool::new(false);
type R = NativeMnaDrivenGeneralAcceptanceReceiptV1;
type E = NativeMnaDrivenGeneralEventAcceptanceErrorV1;
type C = NativeMnaDrivenGeneralEventAcceptanceCauseV1;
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
    t: &NativeMnaDrivenAcceptedStateV1<'_>,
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
    assert_eq!(t.descriptor().program, dp);
    assert_eq!(t.descriptor().state, a.state);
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
    assert_eq!(a.nonlinear.final_x_owner_id, t.values().owner_id());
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
        assert_ne!(id, t.values().owner_id());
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
        assert_ne!(dr.solve.output_owner_id, t.values().owner_id());
        assert_ne!(dr.input.output_owner_ids[2], d.output_owner_ids[2]);
        for id in dr.factor.descriptor.factor_owner_ids {
            assert!(!q.terminal_factor.descriptor.factor_owner_ids.contains(&id));
            assert_ne!(id, t.values().owner_id());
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
fn check_success(
    c: &ResourceContextV1,
    j: &JobBudgetV1,
    b: ResourceContextSnapshotV1,
    jw: u128,
    t: &NativeMnaDrivenAcceptedStateV1<'_>,
    q: &R,
    moved: bool,
) {
    let a = c.snapshot().unwrap();
    assert_eq!(a.work_spent - b.work_spent, total(q));
    assert_eq!(j.snapshot().unwrap().work_spent - jw, total(q));
    assert_eq!(a.pending_bytes, b.pending_bytes);
    assert_eq!(a.live_reservations, b.live_reservations);
    assert_eq!(a.payload_spent, b.payload_spent);
    assert_eq!(a.disk_reserved, b.disk_reserved);
    if moved {
        assert_eq!(
            a.committed_bytes,
            b.committed_bytes + t.values().capacity_bytes()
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
fn event_proof(
    r: &NativeMnaDrivenGeneralEventAcceptanceReceiptV1,
    t: &NativeMnaDrivenAcceptedStateV1<'_>,
    left: DP,
    right: DP,
    previous: &NativeMnaDrivenAcceptedStateV1<'_>,
    linear: L,
    two_knots: bool,
) {
    assert_eq!(r.previous_program, left);
    assert_eq!(previous.descriptor().program, left);
    assert_ne!(left.drive_owner_ids, right.drive_owner_ids);
    let d = previous.descriptor().state;
    let q = &r.acceptance;
    proof(
        q,
        t,
        right,
        f64::from_bits(d.time_bits),
        linear,
        Some(d.lineage_id),
        None,
        two_knots,
    );
    let e = t.descriptor().state;
    assert_eq!(e.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(e.time_bits, d.time_bits);
    assert_eq!(e.step_index, d.step_index + 1);
    assert!(e.h_bits.is_none());
    assert_eq!(q.acceptance.acceptance.physical.physical.energy, None);
    if let S::Interpolated(s) = q.acceptance.sample {
        assert!(!left.drive_owner_ids.contains(&s.descriptor.output_owner_id));
        assert_ne!(s.descriptor.output_owner_id, previous.values().owner_id());
    }
}
#[inline(never)]
fn actual(blocks: u64, cert: bool, resident: u64, remaining: Option<u128>) -> (u128, u64) {
    let l = lim(resident);
    let (c, mut permit) = create_native_mna_driven_general_event_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let n = 2 * blocks;
    setup!(j, n, chain(blocks), st, left, right, g);
    let lp = linear(6 * blocks - 2, cert);
    let (i, il) = j
        .accept_native_mna_driven_general_initial_v1(&mut permit, &st, &g, &left, 1., lp, nl(), &NO)
        .unwrap();
    proof(&il, &i, left.descriptor(), 1., lp, None, None, true);
    assert!(il.directions.last_completed.is_none());
    assert_eq!(i.descriptor().state.lineage_id, 1);
    if let Some(w) = remaining {
        j.debit_work(l.work_credits - j.snapshot().unwrap().work_spent - w, &NO)
            .unwrap();
    }
    let before = c.snapshot().unwrap();
    let jw = j.snapshot().unwrap().work_spent;
    let (t, r) = j
        .accept_native_mna_driven_general_event_v1(
            &mut permit,
            &st,
            &g,
            &left,
            &right,
            &i,
            lp,
            nl(),
            &NO,
        )
        .unwrap();
    event_proof(&r, &t, left.descriptor(), right.descriptor(), &i, lp, true);
    let q = &r.acceptance;
    check_success(&c, &j, before, jw, &t, q, true);
    assert_eq!(t.descriptor().state.lineage_id, 2);
    assert_eq!(t.as_slice(), vec![1.; n as usize]);
    assert_eq!(i.as_slice(), vec![0.; n as usize]);
    assert_eq!(q.gauge.open_devices, n);
    assert_eq!(q.terminal_factor.descriptor.source.nnz, 5 * blocks - 1);
    assert_eq!(q.terminal_factor.descriptor.fill_insertions, blocks - 1);
    assert_eq!(q.terminal_factor.descriptor.placements, 6 * blocks - 2);
    let d = q.directions.last_completed.unwrap();
    assert_eq!(d.factor.descriptor.fill_insertions, blocks - 1);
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
    assert_eq!(q.acceptance.acceptance.physical.physical.max_kcl_a, 0.);
    if blocks == 1 {
        authorize(d.factor.work, &expected_factor(cert));
        authorize(d.solve.work, &expected_solve());
        authorize(q.terminal_factor.work, &expected_factor(true));
    }
    let paid = total(q);
    let peak = c.snapshot().unwrap().peak_resident_bytes;
    drop(t);
    clean(before, c.snapshot().unwrap());
    (paid, peak)
}
#[test]
fn n6a4_r_actual_general_event_and_exact_tariff() {
    for cert in [false, true] {
        actual(1, cert, 512 << 20, None);
    }
}
#[test]
fn n6a4_r_actual_100k_event_right_interpolation_and_true_fill() {
    actual(50_000, true, 512 << 20, None);
}
#[test]
fn n6a4_r_actual_exact_event_metadata_ordinary_guard() {
    let l = lim(512 << 20);
    let req = ResourceRequestV1::ExplicitV1(l);
    let mut s = slots();
    let base = quote_resource_context_v1(req, s).unwrap();
    let ordinary = quote_native_mna_driven_general_context_v1(req, s).unwrap();
    let open = quote_native_mna_driven_open_context_v1(req, s).unwrap();
    let old = quote_native_mna_driven_event_context_v1(req, s).unwrap();
    let q = quote_native_mna_driven_general_event_context_v1(req, s).unwrap();
    let roles = NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_ROLES_V1;
    let dg = NATIVE_MNA_DRIVEN_GENERAL_METADATA_ROLES_V1;
    assert_eq!(roles.len(), 19);
    assert_eq!(
        q.metadata.shell_bytes,
        (*roles.iter().max().unwrap() as u64)
            .max(base.metadata.shell_bytes)
            .max(ordinary.metadata.shell_bytes)
            .max(open.metadata.shell_bytes)
            .max(old.metadata.shell_bytes)
    );
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_SHELL_BYTES_V1
    );
    let lref = size_of::<&NativeMnaDriveProgramV1>();
    for i in 1..14 {
        assert_eq!(roles[i], dg[i] + lref);
    }
    for i in [15, 16] {
        assert_eq!(roles[i], dg[i] + lref);
    }
    assert_eq!(roles[18], dg[18]);
    assert!(roles[0] >= dg[0]);
    assert!(roles[14] >= dg[14] + lref && roles[17] >= dg[17] + lref);
    s.metadata_bytes = q.metadata.metadata_bytes;
    let (c, _p) = create_native_mna_driven_general_event_context_v1(req, s, &NO).unwrap();
    assert_eq!(c.metadata_quote(), q.metadata);
    s.metadata_bytes -= 1;
    let e = match create_native_mna_driven_general_event_context_v1(req, s, &NO) {
        Ok(_) => panic!("metadata one-short"),
        Err(e) => e,
    };
    assert_eq!(e.code, ResourceLedgerCodeV1::MetadataLimit);
    let (c, mut p) = create_native_mna_driven_general_context_v1(req, slots(), &NO).unwrap();
    assert_eq!(c.metadata_quote(), ordinary.metadata);
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, 2, chain(1), st, left, right, g);
    let lp = linear(4, true);
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(&mut p, &st, &g, &left, 1., lp, nl(), &NO)
        .unwrap();
    let b = c.snapshot().unwrap();
    let result = j.accept_native_mna_driven_general_event_v1(
        &mut p,
        &st,
        &g,
        &left,
        &right,
        &i,
        lp,
        nl(),
        &NO,
    );
    if ordinary.metadata.shell_bytes < q.metadata.shell_bytes {
        let e = fail(result);
        assert!(
            e.directions.last_completed.is_none()
                && e.gauge.is_none()
                && e.canonical.is_none()
                && e.terminal_factor.is_none()
        );
        let C::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
            error:
                NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                    error,
                    sample: None,
                },
        }) = e.cause
        else {
            panic!("actual shell guard before sample")
        };
        assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Bind);
        assert!(
            matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error:e}if e.code==ResourceLedgerCodeV1::MetadataLimit&&e.dimension==Some(ResourceLedgerDimensionV1::MetadataBytes)&&e.need==Some(u128::from(q.metadata.shell_bytes))&&e.cap==Some(u128::from(ordinary.metadata.shell_bytes)))
        );
        assert_eq!(c.snapshot().unwrap(), b);
        assert_eq!(i.descriptor().state.lineage_id, 1);
    } else {
        let (t, r) = result.unwrap();
        event_proof(&r, &t, left.descriptor(), right.descriptor(), &i, lp, true);
    }
}
#[test]
fn n6a4_r_actual_fill_direction_terminal_same_history_retry() {
    let l = lim(512 << 20);
    let (c, mut permit) = create_native_mna_driven_general_event_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, 4, chain(2), st, left, right, g);
    let lp = linear(10, true);
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(&mut permit, &st, &g, &left, 1., lp, nl(), &NO)
        .unwrap();
    for terminal in [false, true] {
        let mut bad = lp;
        if terminal {
            bad.terminal.fill_slots = 9;
        } else {
            bad.correction.fill_slots = 9;
        }
        let before = c.snapshot().unwrap();
        let e = fail(j.accept_native_mna_driven_general_event_v1(
            &mut permit,
            &st,
            &g,
            &left,
            &right,
            &i,
            bad,
            nl(),
            &NO,
        ));
        clean(before, c.snapshot().unwrap());
        let err = if terminal {
            assert!(
                e.gauge.is_some()
                    && e.canonical.is_some()
                    && e.terminal_factor.is_none()
                    && e.directions.last_completed.is_some()
            );
            let C::Diagnostic {
                completed,
                sample,
                cause: D::Factor(err),
            } = e.cause
            else {
                panic!("actual terminal refusal")
            };
            assert!(completed.nonlinear.is_some() && completed.physical.is_none());
            let _ = two_knots_sample(sample, right.descriptor(), 1.);
            err
        } else {
            assert!(
                e.gauge.is_none()
                    && e.canonical.is_none()
                    && e.terminal_factor.is_none()
                    && e.directions.last_completed.is_none()
            );
            let C::Direction {
                completed,
                sample,
                progress,
            } = e.cause
            else {
                panic!("actual direction refusal")
            };
            assert!(completed.initial_evaluation.is_some() && completed.nonlinear.is_none());
            assert!(
                progress.original_csc.is_some()
                    && progress.negative_rhs.is_some()
                    && progress.factor.is_none()
            );
            let _ = two_knots_sample(sample, right.descriptor(), 1.);
            let DC::Factor(err) = progress.cause else {
                panic!("actual factor refusal")
            };
            err
        };
        assert_eq!(err.stage, NativeCscLuStageV1::InsertFill);
        assert_eq!(err.site.row, Some(1));
        assert_eq!(err.site.column, Some(2));
        assert!(matches!(
            err.cause,
            NativeCscLuCauseV1::Input {
                code: NativeCscLuFailureCodeV1::FillLimit,
                need: Some(10),
                cap: Some(9),
                ..
            }
        ));
        assert_eq!(i.as_slice(), &[0.; 4]);
    }
    let (event, r) = j
        .accept_native_mna_driven_general_event_v1(
            &mut permit,
            &st,
            &g,
            &left,
            &right,
            &i,
            lp,
            nl(),
            &NO,
        )
        .unwrap();
    event_proof(
        &r,
        &event,
        left.descriptor(),
        right.descriptor(),
        &i,
        lp,
        true,
    );
    assert_eq!(event.descriptor().state.lineage_id, 2);
    let (b, q) = j
        .accept_native_mna_driven_general_be_v1(
            &mut permit,
            &st,
            &g,
            &right,
            &event,
            2.,
            lp,
            nl(),
            &NO,
        )
        .unwrap();
    proof(&q, &b, right.descriptor(), 2., lp, Some(2), None, true);
    assert_eq!(b.descriptor().state.lineage_id, 3);
    assert_eq!(b.as_slice(), &[2.; 4]);
}
#[test]
fn n6a4_r_actual_event_exact_budget_and_one_short() {
    let (paid, res) = actual(1, true, 512 << 20, None);
    assert_eq!(actual(1, true, res, Some(paid)), (paid, res));
    for (resident, remaining) in [(res - 1, paid), (res, paid - 1)] {
        let l = lim(resident);
        let (c, mut permit) = create_native_mna_driven_general_event_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            slots(),
            &NO,
        )
        .unwrap();
        let j = c.open_job(l, &NO).unwrap();
        setup!(j, 2, chain(1), st, left, right, g);
        let lp = linear(4, true);
        let (i, _) = j
            .accept_native_mna_driven_general_initial_v1(
                &mut permit,
                &st,
                &g,
                &left,
                1.,
                lp,
                nl(),
                &NO,
            )
            .unwrap();
        j.debit_work(
            l.work_credits - j.snapshot().unwrap().work_spent - remaining,
            &NO,
        )
        .unwrap();
        let b = c.snapshot().unwrap();
        let e = fail(j.accept_native_mna_driven_general_event_v1(
            &mut permit,
            &st,
            &g,
            &left,
            &right,
            &i,
            lp,
            nl(),
            &NO,
        ));
        let a = c.snapshot().unwrap();
        clean(b, a);
        assert!(a.work_spent - b.work_spent <= remaining);
        assert_eq!(i.as_slice(), &[0.; 2]);
        if remaining == paid - 1 {
            assert!(e.gauge.is_some() && e.canonical.is_some() && e.terminal_factor.is_some());
            let C::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                error:
                    NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                        error,
                        sample: Some(s),
                    },
            }) = e.cause
            else {
                panic!("actual publication short")
            };
            let _ = two_knots_sample(s, right.descriptor(), 1.);
            assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Publish);
            assert!(
                matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            assert!(error.completed.physical.is_some());
        }
    }
}
#[test]
fn n6a4_r_actual_rc_signed_zero_continuity_restart_and_bdf2() {
    for corrected in [false, true] {
        let l = lim(512 << 20);
        let (c, mut permit) = create_native_mna_driven_general_event_context_v1(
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
        let p = j.import_f64(&[1.5, 1., 1., 1.], &NO).unwrap().0;
        let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
        let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = j.import_u64(&[2], &NO).unwrap().0;
        let tl = j.import_f64(&[-0., 4.], &NO).unwrap().0;
        let vl = j.import_f64(&[0.5, 0.5], &NO).unwrap().0;
        let tr = j.import_f64(&[-1., 1., 4.], &NO).unwrap().0;
        let vr = j.import_f64(&[-0., -0., -0.], &NO).unwrap().0;
        let left = j
            .bind_native_mna_drive_program_v3(&st, &o, &tl, &vl, &NO)
            .unwrap()
            .0;
        let right = j
            .bind_native_mna_drive_program_v3(&st, &o, &tr, &vr, &NO)
            .unwrap()
            .0;
        let x = j.import_f64(&[1., -2.], &NO).unwrap().0;
        let y = j.import_f64(&[1., -1.5], &NO).unwrap().0;
        let z = j.import_f64(&[0.25, -0.375], &NO).unwrap().0;
        let zz = j.import_f64(&[0., 0.], &NO).unwrap().0;
        let lp = linear(4, true);
        let (i, q) = j
            .accept_native_mna_driven_general_initial_v1(
                &mut permit,
                &st,
                &x,
                &left,
                -0.,
                lp,
                nl(),
                &NO,
            )
            .unwrap();
        proof(&q, &i, left.descriptor(), -0., lp, None, None, false);
        assert_eq!(i.as_slice(), &[1., -2.]);
        let b = c.snapshot().unwrap();
        let e = fail(j.accept_native_mna_driven_general_event_v1(
            &mut permit,
            &st,
            &y,
            &left,
            &left,
            &i,
            lp,
            nl(),
            &NO,
        ));
        assert!(matches!(e.cause, C::Lower(_)));
        assert_eq!(c.snapshot().unwrap(), b);
        let before = c.snapshot().unwrap();
        let jw = j.snapshot().unwrap().work_spent;
        let guess = if corrected { &zz } else { &y };
        let (event, r) = j
            .accept_native_mna_driven_general_event_v1(
                &mut permit,
                &st,
                guess,
                &left,
                &right,
                &i,
                lp,
                nl(),
                &NO,
            )
            .unwrap();
        event_proof(
            &r,
            &event,
            left.descriptor(),
            right.descriptor(),
            &i,
            lp,
            false,
        );
        check_success(&c, &j, before, jw, &event, &r.acceptance, corrected);
        assert_eq!(event.as_slice(), &[1., -1.5]);
        assert_eq!(i.as_slice(), &[1., -2.]);
        assert_eq!(event.descriptor().state.lineage_id, 2);
        assert_eq!(event.descriptor().state.time_bits, (-0f64).to_bits());
        assert_eq!(r.acceptance.directions.last_completed.is_some(), corrected);
        let ph = r.acceptance.acceptance.acceptance.physical.physical;
        assert_eq!(
            (
                ph.source_delivered_w,
                ph.resistor_absorbed_w,
                ph.capacitor_absorbed_w,
                ph.inductor_absorbed_w,
                ph.capacitor_stored_j,
                ph.inductor_stored_j
            ),
            (0., 1.5, -1.5, 0., 0.5, 0.)
        );
        let b = c.snapshot().unwrap();
        let bad = j.accept_native_mna_driven_general_bdf2_v1(
            &mut permit,
            &st,
            &zz,
            &right,
            &event,
            &i,
            2.,
            lp,
            nl(),
            &NO,
        );
        let error = match bad {
            Ok(_) => panic!("Immediate Event BDF2 must refuse"),
            Err(e) => e,
        };
        assert!(
            matches!(error.cause,NativeMnaDrivenGeneralAcceptanceCauseV1::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,sample:None})if matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Input{code:NativeMnaInitialAcceptanceCodeV1::InvalidHistoryPhase,..}))
        );
        assert_eq!(c.snapshot().unwrap(), b);
        let (b, q) = j
            .accept_native_mna_driven_general_be_v1(
                &mut permit,
                &st,
                &z,
                &right,
                &event,
                2.,
                lp,
                nl(),
                &NO,
            )
            .unwrap();
        proof(&q, &b, right.descriptor(), 2., lp, Some(2), None, false);
        assert_eq!(b.as_slice(), &[0.25, -0.375]);
        assert_eq!(b.descriptor().state.lineage_id, 3);
        let (last, q) = j
            .accept_native_mna_driven_general_bdf2_v1(
                &mut permit,
                &st,
                &zz,
                &right,
                &b,
                &event,
                4.,
                lp,
                nl(),
                &NO,
            )
            .unwrap();
        proof(
            &q,
            &last,
            right.descriptor(),
            4.,
            lp,
            Some(3),
            Some(2),
            false,
        );
        assert_eq!(last.as_slice(), &[0., 0.]);
        assert_eq!(last.descriptor().state.lineage_id, 4);
    }
}
#[test]
fn n6a4_r_actual_event_auth_cancel_policy_before_direction() {
    let l = lim(512 << 20);
    let (c, mut permit) = create_native_mna_driven_general_event_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, 2, chain(1), st, left, right, g);
    let lp = linear(4, true);
    let (i, _) = j
        .accept_native_mna_driven_general_initial_v1(&mut permit, &st, &g, &left, 1., lp, nl(), &NO)
        .unwrap();
    let flag = AtomicBool::new(true);
    let b = c.snapshot().unwrap();
    let e = fail(j.accept_native_mna_driven_general_event_v1(
        &mut permit,
        &st,
        &g,
        &left,
        &right,
        &i,
        lp,
        nl(),
        &flag,
    ));
    assert!(matches!(e.cause, C::Lower(_)));
    assert_eq!(c.snapshot().unwrap(), b);
    for (lprog, rprog) in [(&left, &left), (&right, &left)] {
        let b = c.snapshot().unwrap();
        let e = fail(j.accept_native_mna_driven_general_event_v1(
            &mut permit,
            &st,
            &g,
            lprog,
            rprog,
            &i,
            lp,
            nl(),
            &NO,
        ));
        assert!(matches!(e.cause, C::Lower(_)));
        assert!(e.directions.last_completed.is_none() && e.gauge.is_none());
        assert_eq!(c.snapshot().unwrap(), b);
    }
    let mut bad = lp;
    bad.terminal.profile = LP::OrdinaryF64;
    let before = c.snapshot().unwrap();
    let e = fail(j.accept_native_mna_driven_general_event_v1(
        &mut permit,
        &st,
        &g,
        &left,
        &right,
        &i,
        bad,
        nl(),
        &NO,
    ));
    let C::Policy {
        completed,
        sample,
        error,
    } = e.cause
    else {
        panic!("actual paid policy")
    };
    let _ = two_knots_sample(sample, right.descriptor(), 1.);
    assert_eq!(
        error.code,
        NativeMnaGeneralPolicyCodeV1::TerminalMustCertified
    );
    assert_eq!(error.work.authorized, 128);
    assert!(completed.initial_evaluation.is_some() && completed.nonlinear.is_none());
    assert!(
        e.directions.last_completed.is_none() && e.gauge.is_none() && e.terminal_factor.is_none()
    );
    clean(before, c.snapshot().unwrap());
    let (event, _) = j
        .accept_native_mna_driven_general_event_v1(
            &mut permit,
            &st,
            &g,
            &left,
            &right,
            &i,
            lp,
            nl(),
            &NO,
        )
        .unwrap();
    assert_eq!(event.descriptor().state.lineage_id, 2);
}
#[test]
fn n6a4_r_actual_event_floating_physical_error_prefix() {
    let l = lim(512 << 20);
    let (c, mut permit) = create_native_mna_driven_general_event_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let lp = linear(1, true);
    for fixed in [false, true] {
        let (mut t, mut p) = (vec![], vec![]);
        if fixed {
            t.extend([10, 0, 1, X, X]);
            p.push(1.);
        }
        let ordinal = p.len() as u64;
        t.extend([10, 0, 1, X, X]);
        p.push(2.);
        let t = j.import_u64(&t, &NO).unwrap().0;
        let p = j.import_f64(&p, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
        let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = j.import_u64(&[ordinal], &NO).unwrap().0;
        let time = j.import_f64(&[0., 2.], &NO).unwrap().0;
        let vl = j.import_f64(&[2., 2.], &NO).unwrap().0;
        let vr = j.import_f64(&[-0., -0.], &NO).unwrap().0;
        let left = j
            .bind_native_mna_drive_program_v3(&st, &o, &time, &vl, &NO)
            .unwrap()
            .0;
        let right = j
            .bind_native_mna_drive_program_v3(&st, &o, &time, &vr, &NO)
            .unwrap()
            .0;
        let x = j.import_f64(&[0.], &NO).unwrap().0;
        let g = j.import_f64(&[if fixed { 1. } else { 0. }], &NO).unwrap().0;
        let (i, _) = j
            .accept_native_mna_driven_general_initial_v1(
                &mut permit,
                &st,
                &x,
                &left,
                1.,
                lp,
                nl(),
                &NO,
            )
            .unwrap();
        let mut pol = nl();
        if fixed {
            pol.tolerance.absolute_a = 2.;
        }
        let b = c.snapshot().unwrap();
        let e = fail(j.accept_native_mna_driven_general_event_v1(
            &mut permit,
            &st,
            &g,
            &left,
            &right,
            &i,
            lp,
            pol,
            &NO,
        ));
        clean(b, c.snapshot().unwrap());
        assert!(e.directions.last_completed.is_none());
        assert!(e.gauge.is_some());
        if fixed {
            assert!(e.canonical.is_some() && e.terminal_factor.is_some());
            let C::Lower(NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                error:
                    NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                        error,
                        sample: Some(s),
                    },
            }) = e.cause
            else {
                panic!("actual physical refusal")
            };
            let _ = two_knots_sample(s, right.descriptor(), 1.);
            assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Physical);
            assert!(error.completed.nonlinear.is_some() && error.completed.physical.is_none());
        } else {
            assert!(e.canonical.is_none() && e.terminal_factor.is_none());
            let C::Diagnostic {
                completed,
                sample,
                cause: D::Floating,
            } = e.cause
            else {
                panic!("actual floating refusal")
            };
            assert!(completed.nonlinear.is_some() && completed.physical.is_none());
            let _ = two_knots_sample(sample, right.descriptor(), 1.);
        }
        assert_eq!(i.as_slice(), &[0.]);
    }
}
