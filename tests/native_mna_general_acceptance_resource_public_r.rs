//! Independent R general MNA direction/terminal evidence and actual ledger boundary.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type L = NativeMnaGeneralLinearPolicyV1;
type R = NativeMnaGeneralAcceptanceReceiptV1;
type E = NativeMnaGeneralAcceptanceErrorV1;
type C = NativeMnaGeneralAcceptanceCauseV1;
type D = NativeMnaGeneralDiagnosticCauseV1;
type DC = NativeMnaGeneralDirectionCauseV1;
type PC = NativeMnaGeneralPolicyCodeV1;
type NP = NativeMnaNonlinearPolicyV1;
type Lu = NativeCscLuPolicyV1;
type LP = NativeCscLuProfileV1;
type LC = NativeCscLuCauseV1;
type LE = NativeCscLuFailureCodeV1;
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
fn nl() -> NP {
    NP {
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
fn gm() -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: 2,
        max_iterations: 5,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn failed<T>(r: Result<T, E>) -> E {
    r.err().expect("no failed state may publish")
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
            a.active_jobs
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent,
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
fn total(q: &R) -> u128 {
    let a = &q.acceptance;
    a.time_validation.prepaid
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
fn canon(c: NativeMnaOpenCanonicalReceiptV1, d: NativeMnaEvaluationDescriptorV1) {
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
fn factor(q: &NativeCscLuFactorReceiptV1, c: NativeMnaOpenCanonicalReceiptV1, p: Lu) {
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
    assert_eq!(
        d.factor_capacity_bytes,
        [
            q.actual_capacity_bytes[0].unwrap(),
            q.actual_capacity_bytes[1].unwrap()
        ]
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
    assert_eq!(q.requested_bytes, ls.map(|x| 8 * u128::from(x)));
    assert_eq!(q.progress.initialized, ls);
    assert_eq!(q.progress.ingested, z);
    assert_eq!(q.progress.pivots, n);
    assert_eq!(q.progress.fill_insertions, d.fill_insertions);
    assert_eq!(
        q.actual_capacity_bytes[3].is_some(),
        p.profile == LP::CertifiedPivots
    );
}
fn proof(q: &R, token: &NativeMnaAcceptedStateV1<'_>, l: L) {
    let a = &q.acceptance;
    assert_eq!(q.linear, l);
    assert_eq!(a.state, token.descriptor());
    let d = a.nonlinear.final_eval_descriptor;
    assert_eq!(q.gauge.descriptor, d);
    assert_eq!(a.physical.descriptor, d);
    canon(q.canonical, d);
    assert!(matches!(
        q.gauge.outcome,
        NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
    ));
    factor(&q.terminal_factor, q.canonical, l.terminal);
    assert_eq!(a.time_validation.authorized, 64);
    assert_eq!(a.publication.authorized, 64);
    assert_eq!(a.nonlinear.last_completed_projection, None);
    assert_eq!(a.nonlinear.last_completed_defect_refinement, None);
    assert_eq!(a.nonlinear.work.normalization, 0);
    assert_eq!(a.nonlinear.work.normalized_csc, 0);
    assert_eq!(a.nonlinear.final_x_owner_id, token.values().owner_id());
    for id in q.terminal_factor.descriptor.factor_owner_ids {
        assert_ne!(id, token.values().owner_id());
    }
}
fn direction(q: &R, l: L) {
    let d = q
        .directions
        .last_completed
        .expect("real completed general direction");
    let a = &q.acceptance;
    let w = a.nonlinear.work;
    assert_eq!(d.input, a.initial_evaluation.descriptor);
    canon(d.original_csc, d.input);
    factor(&d.factor, d.original_csc, l.correction);
    assert_eq!(d.solve.factor, d.factor.descriptor);
    assert_eq!(d.solve.rhs_owner_id, d.negative_rhs.owner);
    assert_eq!(d.solve.policy, l.solve);
    assert_eq!(d.original_audit.checked_rows, d.input.source.unknowns);
    assert_ne!(d.solve.output_owner_id, a.nonlinear.final_x_owner_id);
    assert_ne!(
        d.input.output_owner_ids[2],
        a.nonlinear.final_eval_descriptor.output_owner_ids[2]
    );
    assert_eq!(q.directions.factor_prepaid, d.factor.work.prepaid);
    assert_eq!(q.directions.solve_prepaid, d.solve.work.prepaid);
    assert_eq!(w.original_csc, d.original_csc.prepaid);
    assert_eq!(w.negative_rhs, d.negative_rhs.work_credits);
    assert_eq!(w.solver, d.factor.work.prepaid + d.solve.work.prepaid);
    assert_eq!(w.original_audit, d.original_audit.work.prepaid);
    assert_eq!(
        (
            a.nonlinear.counts.directions_issued,
            a.nonlinear.counts.directions_completed,
            a.nonlinear.counts.trials_issued,
            a.nonlinear.counts.trials_completed,
            a.nonlinear.counts.accepted_iterations,
            a.nonlinear.counts.rejected_trials
        ),
        (1, 1, 1, 1, 1, 0)
    );
    for id in d.factor.descriptor.factor_owner_ids {
        assert!(!q.terminal_factor.descriptor.factor_owner_ids.contains(&id));
        assert_ne!(id, token_id(a));
        assert_ne!(id, d.solve.output_owner_id);
    }
}
fn token_id(a: &NativeMnaTransientAcceptanceReceiptV1) -> ResourceOwnerIdV1 {
    a.nonlinear.final_x_owner_id
}
// Independent tariff sequence on [[1,2],[1,1]]: head-prepend column lists,
// each pivot sees two slots, one multiplier, 2 map visits, 2 update visits, 1 update.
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
fn chain(blocks: u64) -> (Vec<u64>, Vec<f64>) {
    let n = 2 * blocks;
    let mut t = vec![];
    let mut p = vec![];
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
        t.extend([2, n, r, X, X, 2, n, r + 1, X, X]);
        p.extend([if b + 1 < blocks { 3.25 } else { 3. }, 2.]);
    }
    t.extend([10, 0, n, X, X]);
    p.push(-0.);
    (t, p)
}
#[derive(Clone, Copy)]
struct Baseline {
    paid: u128,
    resident: u64,
}
#[inline(never)]
fn actual(blocks: u64, corrected: bool, cert: bool, res: u64, remaining: Option<u128>) -> Baseline {
    let l = lim(res);
    let (c, mut permit) =
        create_native_mna_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let (t, p) = chain(blocks);
    let n = 2 * blocks;
    let tt = j.import_u64(&t, &NO).unwrap().0;
    let pp = j.import_f64(&p, &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(n, &tt, &pp, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let g = j
        .import_f64(&vec![if corrected { 0. } else { 1. }; n as usize], &NO)
        .unwrap()
        .0;
    let cap = 6 * blocks - 2;
    let lp = linear(cap, cert);
    if let Some(w) = remaining {
        j.debit_work(l.work_credits - j.snapshot().unwrap().work_spent - w, &NO)
            .unwrap();
    }
    let b = c.snapshot().unwrap();
    let jb = j.snapshot().unwrap();
    let (tok, q) = j
        .accept_native_mna_general_initial_v1(&mut permit, &st, &g, 0., lp, nl(), &NO)
        .unwrap();
    let a = c.snapshot().unwrap();
    proof(&q, &tok, lp);
    assert_eq!(q.previous_lineage_id, None);
    assert_eq!(q.older_lineage_id, None);
    assert_eq!(tok.descriptor().lineage_id, 1);
    assert_eq!(tok.as_slice(), vec![1.; n as usize]);
    assert_eq!(q.terminal_factor.descriptor.source.nnz, 5 * blocks - 1);
    assert_eq!(q.terminal_factor.descriptor.fill_insertions, blocks - 1);
    assert_eq!(q.terminal_factor.descriptor.placements, cap);
    assert_eq!(q.gauge.open_devices, 1);
    assert_eq!(q.acceptance.physical.physical.resistor_absorbed_w, n as f64);
    assert_eq!(q.acceptance.physical.physical.source_delivered_w, n as f64);
    assert_eq!(q.acceptance.physical.physical.power_balance_w, 0.);
    assert_eq!(q.acceptance.physical.physical.max_kcl_a, 0.);
    if corrected {
        direction(&q, lp);
        assert_eq!(
            q.acceptance.disposition,
            NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
        );
        assert_ne!(tok.values().owner_id(), g.owner_id());
        assert_eq!(
            a.committed_bytes,
            b.committed_bytes + tok.values().capacity_bytes()
        );
        assert_eq!(a.live_owners, b.live_owners + 1);
        assert_eq!(a.live_pin_slots, b.live_pin_slots + 1);
        if blocks == 1 {
            let d = q.directions.last_completed.unwrap();
            authorize(d.factor.work, &expected_factor(cert));
            authorize(d.solve.work, &expected_solve());
        }
    } else {
        assert_eq!(q.directions.last_completed, None);
        assert_eq!(
            (q.directions.factor_prepaid, q.directions.solve_prepaid),
            (0, 0)
        );
        assert_eq!(
            q.acceptance.nonlinear.counts,
            NativeMnaNonlinearCountsV1::default()
        );
        assert_eq!(tok.values().owner_id(), g.owner_id());
        assert_eq!(
            q.acceptance.disposition,
            NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
        );
    }
    if blocks == 1 {
        authorize(q.terminal_factor.work, &expected_factor(true));
    }
    let paid = total(&q);
    assert_eq!(a.work_spent - b.work_spent, paid);
    assert_eq!(j.snapshot().unwrap().work_spent - jb.work_spent, paid);
    assert_eq!(a.pending_bytes, b.pending_bytes);
    assert_eq!(a.live_reservations, b.live_reservations);
    assert_eq!(a.payload_spent, b.payload_spent);
    assert_eq!(tt.as_slice(), t);
    assert_eq!(pp.as_slice(), p);
    assert!(
        g.as_slice()
            .iter()
            .all(|v| *v == if corrected { 0. } else { 1. })
    );
    drop(tok);
    clean(b, c.snapshot().unwrap());
    Baseline {
        paid,
        resident: a.peak_resident_bytes,
    }
}
#[test]
fn n6a2_r_actual_adequate_corrected_shared_resources() {
    for cert in [false, true] {
        actual(1, true, cert, 512 << 20, None);
        actual(1, false, cert, 512 << 20, None);
    }
}
#[test]
fn n6a2_r_actual_100k_connected_nonsymmetric() {
    actual(50_000, true, true, 512 << 20, None);
}
#[test]
fn n6a2_r_actual_exact_shell_and_metadata_one_short() {
    let req = ResourceRequestV1::ExplicitV1(lim(512 << 20));
    let mut s = slots();
    let base = quote_resource_context_v1(req, s).unwrap();
    let old = quote_native_mna_transient_context_v1(req, s).unwrap();
    let old_open = quote_native_mna_open_context_v1(req, s).unwrap();
    assert_eq!(
        old_open.metadata.shell_bytes,
        NATIVE_MNA_OPEN_METADATA_SHELL_BYTES_V1
    );
    let q = quote_native_mna_general_context_v1(req, s).unwrap();
    let roles = NATIVE_MNA_GENERAL_METADATA_ROLES_V1;
    assert_eq!(roles.len(), 17);
    let max = (*roles.iter().max().unwrap() as u64)
        .max(old.metadata.shell_bytes)
        .max(base.metadata.shell_bytes);
    assert_eq!(q.metadata.shell_bytes, max);
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_MNA_GENERAL_METADATA_SHELL_BYTES_V1
    );
    s.metadata_bytes = q.metadata.metadata_bytes;
    let (c, _) = create_native_mna_general_context_v1(req, s, &NO).unwrap();
    assert_eq!(c.metadata_quote(), q.metadata);
    s.metadata_bytes -= 1;
    let e = create_native_mna_general_context_v1(req, s, &NO)
        .err()
        .expect("actual metadata one short");
    assert_eq!(e.code, ResourceLedgerCodeV1::MetadataLimit);
}
#[test]
fn n6a2_r_actual_failed_fill_then_same_history_and_lineage() {
    let l = lim(512 << 20);
    let (c, mut permit) =
        create_native_mna_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let (t, p) = chain(2);
    let tt = j.import_u64(&t, &NO).unwrap().0;
    let pp = j.import_f64(&p, &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(4, &tt, &pp, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[1.; 4], &NO).unwrap().0;
    let g = j.import_f64(&[0.; 4], &NO).unwrap().0;
    let lp = linear(10, true);
    let (i, iq) = j
        .accept_native_mna_general_initial_v1(&mut permit, &st, &x, 0., lp, nl(), &NO)
        .unwrap();
    proof(&iq, &i, lp);
    assert_eq!(i.descriptor().lineage_id, 1);
    let b = c.snapshot().unwrap();
    let mut lp0 = lp;
    lp0.correction.fill_slots = 9;
    let e = failed(j.accept_native_mna_general_be_v1(&mut permit, &st, &g, &i, 1., lp0, nl(), &NO));
    assert_eq!(e.directions.last_completed, None);
    assert_eq!(
        (e.directions.factor_prepaid, e.directions.solve_prepaid),
        (0, 0)
    );
    assert!(e.gauge.is_none() && e.canonical.is_none() && e.terminal_factor.is_none());
    let C::Direction {
        completed,
        progress,
    } = e.cause
    else {
        panic!("real direction failure")
    };
    assert!(
        completed.initial_evaluation.is_some()
            && completed.nonlinear.is_none()
            && completed.physical.is_none()
    );
    assert!(
        progress.original_csc.is_some()
            && progress.negative_rhs.is_some()
            && progress.factor.is_none()
            && progress.solve.is_none()
            && progress.original_audit.is_none()
    );
    canon(progress.original_csc.unwrap(), progress.input);
    let DC::Factor(le) = progress.cause else {
        panic!("real factor refusal")
    };
    assert_eq!(le.stage, NativeCscLuStageV1::InsertFill);
    assert_eq!(le.site.row, Some(1));
    assert_eq!(le.site.column, Some(2));
    assert!(matches!(
        le.cause,
        LC::Input {
            code: LE::FillLimit,
            need: Some(10),
            cap: Some(9),
            ..
        }
    ));
    clean(b, c.snapshot().unwrap());
    assert_eq!(i.as_slice(), &[1.; 4]);
    let b = c.snapshot().unwrap();
    let (next, q) = j
        .accept_native_mna_general_be_v1(&mut permit, &st, &g, &i, 1., lp, nl(), &NO)
        .unwrap();
    proof(&q, &next, lp);
    direction(&q, lp);
    assert_eq!((q.previous_lineage_id, q.older_lineage_id), (Some(1), None));
    assert_eq!(next.descriptor().lineage_id, 2);
    assert_eq!(total(&q), c.snapshot().unwrap().work_spent - b.work_spent);
    assert_eq!(next.as_slice(), &[1.; 4]);
    let (last, q) = j
        .accept_native_mna_general_bdf2_v1(&mut permit, &st, &g, &next, &i, 2., lp, nl(), &NO)
        .unwrap();
    proof(&q, &last, lp);
    assert_eq!(
        (q.previous_lineage_id, q.older_lineage_id),
        (Some(2), Some(1))
    );
    assert_eq!(last.descriptor().lineage_id, 3);
    assert_eq!(last.as_slice(), &[1.; 4]);
}
#[test]
fn n6a2_r_actual_policy_authority_and_old_strict() {
    let l = lim(512 << 20);
    let (c, mut permit) =
        create_native_mna_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let (_, mut foreign) =
        create_native_mna_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let (t, p) = chain(1);
    let tt = j.import_u64(&t, &NO).unwrap().0;
    let pp = j.import_f64(&p, &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(2, &tt, &pp, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[1.; 2], &NO).unwrap().0;
    let lp = linear(4, true);
    let b = c.snapshot().unwrap();
    let e =
        failed(j.accept_native_mna_general_initial_v1(&mut foreign, &st, &x, 0., lp, nl(), &NO));
    assert!(matches!(
        e.cause,
        C::Lower(NativeMnaInitialAcceptanceErrorV1 {
            cause: NativeMnaInitialAcceptanceCauseV1::WrongPermitContext,
            ..
        })
    ));
    assert_eq!(c.snapshot().unwrap(), b);
    let flag = AtomicBool::new(true);
    let b = c.snapshot().unwrap();
    let e =
        failed(j.accept_native_mna_general_initial_v1(&mut permit, &st, &x, 0., lp, nl(), &flag));
    assert!(matches!(e.cause, C::Lower(_)));
    clean(b, c.snapshot().unwrap());
    assert_eq!(c.snapshot().unwrap().work_spent, b.work_spent);
    let mut term = lp;
    term.terminal.profile = LP::OrdinaryF64;
    let mut solve = lp;
    solve.solve.relative_tolerance_bits = 2f64.to_bits();
    let mut pn = nl();
    pn.direction_profile = NativeMnaDirectionProfileV1::ExactOriginalSingleton;
    for (line, non, code, raw) in [
        (term, nl(), PC::TerminalMustCertified, None),
        (lp, pn, PC::UnsupportedDirectionProfile, None),
        (solve, nl(), PC::InvalidSolveTolerance, Some(2f64.to_bits())),
    ] {
        let b = c.snapshot().unwrap();
        let e = failed(j.accept_native_mna_general_initial_v1(
            &mut permit,
            &st,
            &x,
            0.,
            line,
            non,
            &NO,
        ));
        let C::Policy(p) = e.cause else {
            panic!("typed policy refusal")
        };
        assert_eq!(p.code, code);
        assert_eq!(p.raw_word, raw);
        assert_eq!(p.work.authorized, 128);
        assert_eq!(e.directions.last_completed, None);
        assert!(e.terminal_factor.is_none() && e.canonical.is_none() && e.gauge.is_none());
        clean(b, c.snapshot().unwrap());
    }
    let (i, _) = j
        .accept_native_mna_general_initial_v1(&mut permit, &st, &x, 0., lp, nl(), &NO)
        .unwrap();
    assert_eq!(i.descriptor().lineage_id, 1);
    let st2 = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let b = c.snapshot().unwrap();
    let e = failed(j.accept_native_mna_general_be_v1(&mut permit, &st2, &x, &i, 1., lp, nl(), &NO));
    assert!(matches!(e.cause, C::Lower(_)));
    assert_eq!(c.snapshot().unwrap(), b);
    let (c, mut permit) =
        create_native_mna_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let tt = j.import_u64(&t, &NO).unwrap().0;
    let pp = j.import_f64(&p, &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(2, &tt, &pp, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[1.; 2], &NO).unwrap().0;
    let b = c.snapshot().unwrap();
    let e = match j.accept_native_mna_open_initial_v1(&mut permit, &st, &x, 0., gm(), nl(), &NO) {
        Err(error) => error,
        Ok(_) => panic!("old rank remains insufficient"),
    };
    assert!(matches!(
        e.cause,
        NativeMnaOpenAcceptanceCauseV1::Diagnostic {
            cause: NativeMnaOpenDiagnosticCauseV1::Unproven,
            ..
        }
    ));
    clean(b, c.snapshot().unwrap());
}
#[test]
fn n6a2_r_actual_exact_resident_and_work_one_short() {
    let b = actual(1, true, true, 512 << 20, None);
    let same = actual(1, true, true, b.resident, Some(b.paid));
    assert_eq!(same.paid, b.paid);
    assert_eq!(same.resident, b.resident);
    for (res, remaining) in [(b.resident - 1, b.paid), (b.resident, b.paid - 1)] {
        let l = lim(res);
        let (c, mut permit) =
            create_native_mna_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
                .unwrap();
        let j = c.open_job(l, &NO).unwrap();
        let (t, p) = chain(1);
        let tt = j.import_u64(&t, &NO).unwrap().0;
        let pp = j.import_f64(&p, &NO).unwrap().0;
        let s = j.bind_native_mna_source_v3(2, &tt, &pp, &NO).unwrap();
        let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
        let x = j.import_f64(&[0.; 2], &NO).unwrap().0;
        j.debit_work(
            l.work_credits - j.snapshot().unwrap().work_spent - remaining,
            &NO,
        )
        .unwrap();
        let before = c.snapshot().unwrap();
        let e = failed(j.accept_native_mna_general_initial_v1(
            &mut permit,
            &st,
            &x,
            0.,
            linear(4, true),
            nl(),
            &NO,
        ));
        let after = c.snapshot().unwrap();
        clean(before, after);
        assert!(after.work_spent - before.work_spent <= remaining);
        assert_eq!(x.as_slice(), &[0.; 2]);
        if remaining == b.paid - 1 {
            let C::Lower(e0) = e.cause else {
                panic!("final actual publication short")
            };
            assert_eq!(e0.stage, NativeMnaInitialAcceptanceStageV1::Publish);
            assert!(
                matches!(e0.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            assert!(e.terminal_factor.is_some() && e.canonical.is_some() && e.gauge.is_some());
            assert!(e0.completed.nonlinear.is_some() && e0.completed.physical.is_some());
        }
    }
}
#[test]
fn n6a2_r_actual_diagnostic_rank_and_physical_refusal() {
    let l = lim(512 << 20);
    let (c, mut permit) =
        create_native_mna_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    for (case, n, t, p, x) in [
        (0, 1, vec![10, 0, 1, X, X], vec![-0.], vec![0.]),
        (
            1,
            2,
            vec![10, 0, 2, X, X, 10, 1, 2, X, X, 3, 0, 2, 1, 2, 3, 1, 2, 0, 2],
            vec![1., 2., 2., 1.],
            vec![0., 0.],
        ),
        (
            2,
            2,
            vec![10, 0, 2, X, X, 10, 1, 2, X, X, 3, 0, 2, 1, 2, 3, 1, 2, 0, 2],
            vec![3., 1. / 3., 1., 1.],
            vec![0., 0.],
        ),
        (
            3,
            1,
            vec![10, 0, 1, X, X, 10, 0, 1, X, X],
            vec![1., 0.],
            vec![1.],
        ),
    ] {
        let tt = j.import_u64(&t, &NO).unwrap().0;
        let pp = j.import_f64(&p, &NO).unwrap().0;
        let s = j.bind_native_mna_source_v3(n, &tt, &pp, &NO).unwrap();
        let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
        let g = j.import_f64(&x, &NO).unwrap().0;
        let mut non = nl();
        if case == 3 {
            non.tolerance.absolute_a = 2.;
        }
        let before = c.snapshot().unwrap();
        let e = failed(j.accept_native_mna_general_initial_v1(
            &mut permit,
            &st,
            &g,
            0.,
            linear(n * n, true),
            non,
            &NO,
        ));
        clean(before, c.snapshot().unwrap());
        assert_eq!(e.directions.last_completed, None);
        assert_eq!(g.as_slice(), x);
        match case {
            0 => {
                assert!(matches!(
                    e.cause,
                    C::Diagnostic {
                        cause: D::Floating,
                        ..
                    }
                ));
                assert!(e.gauge.is_some() && e.canonical.is_none() && e.terminal_factor.is_none());
            }
            1 | 2 => {
                let C::Diagnostic {
                    completed,
                    cause: D::Factor(error),
                } = e.cause
                else {
                    panic!("actual terminal factor failure")
                };
                assert!(completed.nonlinear.is_some() && completed.physical.is_none());
                assert!(
                    matches!(error.cause,LC::Numeric{code,..}if code==if case==1{LE::SingularZeroColumn}else{LE::UnprovenPivot})
                );
                assert_eq!(error.site.column, Some(1));
                assert!(e.gauge.is_some() && e.canonical.is_some() && e.terminal_factor.is_none());
            }
            _ => {
                assert!(matches!(
                    e.cause,
                    C::Lower(NativeMnaInitialAcceptanceErrorV1 {
                        stage: NativeMnaInitialAcceptanceStageV1::Physical,
                        ..
                    })
                ));
                assert!(e.gauge.is_some() && e.canonical.is_some() && e.terminal_factor.is_some());
            }
        }
    }
    let tt = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let pp = j.import_f64(&[1.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(1, &tt, &pp, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let g = j.import_f64(&[0.], &NO).unwrap().0;
    let (a, _) = j
        .accept_native_mna_general_initial_v1(&mut permit, &st, &g, 0., linear(1, true), nl(), &NO)
        .unwrap();
    assert_eq!(a.descriptor().lineage_id, 1);
}
