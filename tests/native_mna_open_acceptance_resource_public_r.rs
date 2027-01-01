//! Independent exact OpenPermit proof and resource isolation (precode).
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type O = NativeMnaOpenAcceptanceReceiptV1;
type E = NativeMnaOpenAcceptanceErrorV1;
type C = NativeMnaOpenAcceptanceCauseV1;
type D = NativeMnaOpenDiagnosticCauseV1;
fn lim() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        pins: 128,
        reservations: 64,
        metadata_bytes: 4_000_000,
    }
}
fn pol(n: u64) -> (GmresPolicyV1, NativeMnaNonlinearPolicyV1) {
    (
        GmresPolicyV1 {
            restart: n.min(5),
            max_iterations: 5,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        },
        NativeMnaNonlinearPolicyV1 {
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
        },
    )
}
fn failed<T>(r: Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("no failed state may publish"),
        Err(e) => e,
    }
}
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32, u64) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
        s.payload_spent,
    )
}
fn proof(q: &O) {
    let d = q.acceptance.nonlinear.final_eval_descriptor;
    let a = q.canonical.matrix;
    assert_eq!(q.gauge.descriptor, d);
    assert_eq!(q.rank.matrix, a);
    assert_eq!(
        (a.shape.rows, a.shape.cols, a.nnz),
        (d.source.unknowns, d.source.unknowns, d.numeric_nnz)
    );
    assert_eq!([a.ptr_owner, a.row_owner], d.numeric_coordinate_owner_ids);
    assert_eq!(a.value_owner, d.output_owner_ids[2]);
    assert_eq!(
        q.canonical.prepaid,
        2 * (u128::from(a.shape.cols) + 1) + u128::from(a.shape.cols) + 4 * u128::from(a.nnz)
    );
    assert!(matches!(
        q.rank.outcome,
        NativeCscRankOutcomeV1::Proven { .. }
    ));
    assert!(matches!(
        q.gauge.outcome,
        NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
    ));
    assert_eq!(q.gauge.work.barriers, 2);
    assert_eq!(q.acceptance.time_validation.authorized, 64);
    assert_eq!(q.acceptance.publication.authorized, 64);
}
fn diag_stop(e: &E) {
    let C::Diagnostic { completed, .. } = &e.cause else {
        panic!("actual diagnostic stop")
    };
    assert!(completed.nonlinear.is_some());
    assert!(completed.physical.is_none());
}
fn chain(n: u64, open: bool) -> (Vec<u64>, Vec<f64>) {
    let mut t = Vec::new();
    let mut p = Vec::new();
    for i in 0..n {
        t.extend([10, i, i + 1, X, X]);
        p.push(1.);
    }
    if open {
        t.extend([10, n / 2, n, X, X]);
        p.push(-0.);
    }
    (t, p)
}
#[inline(never)]
fn old_work(n: u64) -> u128 {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let (t, p) = chain(n, false);
    let t = j.import_u64(&t, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(n, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let (gm, nl) = pol(n);
    let before = j.snapshot().unwrap();
    let (tok, q) = j
        .accept_native_mna_initial_v1(&mut permit, &st, &x, 0., gm, nl, &NO)
        .unwrap();
    assert_eq!(tok.descriptor().lineage_id, 1);
    assert_eq!(tok.values().owner_id(), x.owner_id());
    assert_eq!(
        q.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    j.snapshot().unwrap().work_spent - before.work_spent
}
#[inline(never)]
fn actual_chain(n: u64, open: bool, old: Option<u128>, remaining: Option<u128>) -> u128 {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let (t, p) = chain(n, open);
    let t = j.import_u64(&t, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(n, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let (gm, nl) = pol(n);
    if let Some(w) = remaining {
        j.debit_work(l.work_credits - j.snapshot().unwrap().work_spent - w, &NO)
            .unwrap();
    }
    let before = j.snapshot().unwrap();
    let b = live(&c);
    let (tok, q) = j
        .accept_native_mna_open_initial_v1(&mut permit, &st, &x, 0., gm, nl, &NO)
        .unwrap();
    let after = j.snapshot().unwrap();
    proof(&q);
    assert_eq!(tok.descriptor(), q.acceptance.state);
    assert_eq!(tok.descriptor().lineage_id, 1);
    assert_eq!(tok.values().owner_id(), x.owner_id());
    assert_eq!(
        q.acceptance.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert_eq!((q.previous_lineage_id, q.older_lineage_id), (None, None));
    assert_eq!(live(&c), b);
    assert_eq!(q.gauge.records_scanned, n + u64::from(open));
    assert_eq!(
        (
            q.gauge.open_devices,
            q.gauge.constraint_edges,
            q.gauge.merged_edges,
            q.gauge.checked_nodes
        ),
        (u64::from(open), n, n, n)
    );
    assert_eq!(
        q.gauge.work.authorized,
        25 * u128::from(n) + 66 + 16 * u128::from(open)
    );
    assert_eq!(
        q.gauge.requested_bytes,
        [8 * u128::from(n + 1), u128::from(n + 1)]
    );
    assert_eq!(q.rank.peeled, 0);
    assert_eq!(q.rank.strict_rows, 1);
    assert_eq!(q.rank.reached_rows, n);
    assert_eq!(
        q.rank.work.authorized,
        64 + 38 * u128::from(n) + 16 * u128::from(3 * n - 2)
    );
    assert_eq!(q.rank.work.barriers, 3);
    assert_eq!(
        q.rank.outcome,
        NativeCscRankOutcomeV1::Proven {
            proof: NativeCscRankProofV1::WeaklyChainedDominant
        }
    );
    assert_eq!(q.rank.actual_capacity_bytes.iter().flatten().count(), 7);
    assert_eq!(q.canonical.matrix.nnz, 3 * n - 2);
    let total = after.work_spent - before.work_spent;
    if let Some(old) = old {
        assert_eq!(
            total - old,
            q.gauge.work.prepaid + q.canonical.prepaid + q.rank.work.prepaid
        );
    }
    drop(tok);
    assert_eq!(live(&c), b);
    total
}
#[test]
fn n5b1b2_r_actual_same_lower_work_and_100k() {
    let old = old_work(8);
    let total = actual_chain(8, false, Some(old), None);
    actual_chain(8, false, Some(old), Some(total));
    actual_chain(100_000, true, None, None);
}
#[test]
fn n5b1b2_r_actual_floating_singular_and_physical_prefix() {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    for lane in 0..3 {
        let (t, p, n, x) = match lane {
            0 => (vec![10, 0, 1, X, X], vec![-0.], 1, vec![0.]),
            1 => (
                vec![1, 0, 1, X, X, 1, 0, 1, X, X, 10, 0, 1, X, X],
                vec![0., 0., -0.],
                1,
                vec![0., 0., 0.],
            ),
            _ => (
                vec![10, 0, 1, X, X, 10, 0, 1, X, X],
                vec![1., 0.],
                1,
                vec![1.],
            ),
        };
        let t = j.import_u64(&t, &NO).unwrap().0;
        let p = j.import_f64(&p, &NO).unwrap().0;
        let s = j.bind_native_mna_source_v3(n, &t, &p, &NO).unwrap();
        let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
        let x = j.import_f64(&x, &NO).unwrap().0;
        let (gm, mut nl) = pol(x.as_slice().len() as u64);
        if lane == 2 {
            nl.tolerance.absolute_a = 2.;
        }
        let b = live(&c);
        let e = failed(j.accept_native_mna_open_initial_v1(&mut permit, &st, &x, 0., gm, nl, &NO));
        assert_eq!(live(&c), b);
        match lane {
            0 => {
                diag_stop(&e);
                assert!(matches!(
                    e.cause,
                    C::Diagnostic {
                        cause: D::Floating,
                        ..
                    }
                ));
                assert!(matches!(
                    e.diagnostics.gauge.unwrap().outcome,
                    NativeMnaVoltageGaugeOutcomeV1::Floating { node: 0, .. }
                ));
                assert!(e.diagnostics.canonical.is_none() && e.diagnostics.rank.is_none());
            }
            1 => {
                diag_stop(&e);
                assert!(matches!(
                    e.cause,
                    C::Diagnostic {
                        cause: D::SingularWitness,
                        ..
                    }
                ));
                assert!(matches!(
                    e.diagnostics.gauge.unwrap().outcome,
                    NativeMnaVoltageGaugeOutcomeV1::Referenced { .. }
                ));
                assert_eq!(
                    e.diagnostics.rank.unwrap().matrix,
                    e.diagnostics.canonical.unwrap().matrix
                );
                assert!(matches!(
                    e.diagnostics.rank.unwrap().outcome,
                    NativeCscRankOutcomeV1::SingularWitness { .. }
                ));
            }
            _ => {
                assert!(matches!(
                    e.cause,
                    C::Lower(NativeMnaInitialAcceptanceErrorV1 {
                        stage: NativeMnaInitialAcceptanceStageV1::Physical,
                        ..
                    })
                ));
                assert!(
                    e.diagnostics.gauge.is_some()
                        && e.diagnostics.canonical.is_some()
                        && e.diagnostics.rank.is_some()
                );
            }
        }
    }
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let (gm, nl) = pol(1);
    let (tok, q) = j
        .accept_native_mna_open_initial_v1(&mut permit, &st, &x, 0., gm, nl, &NO)
        .unwrap();
    proof(&q);
    assert_eq!(tok.descriptor().lineage_id, 1);
}
#[test]
fn n5b1b2_r_actual_unproven_be_preserves_history_and_bdf2() {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(&[10, 0, 1, X, X, 4, 0, 1, X, X, 10, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 1., 0., -0.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[0., 0.], &NO).unwrap().0;
    let (gm, nl) = pol(2);
    let (a, qa) = j
        .accept_native_mna_open_initial_v1(&mut permit, &st, &x, 0., gm, nl, &NO)
        .unwrap();
    proof(&qa);
    let d = a.descriptor();
    let b = live(&c);
    let e = failed(j.accept_native_mna_open_be_v1(&mut permit, &st, &x, &a, 1., gm, nl, &NO));
    diag_stop(&e);
    assert!(matches!(
        e.cause,
        C::Diagnostic {
            cause: D::Unproven,
            ..
        }
    ));
    assert_eq!(
        e.diagnostics.rank.unwrap().outcome,
        NativeCscRankOutcomeV1::Unproven {
            code: NativeCscRankUnprovenCodeV1::UnreachableStrictRow,
            site: NativeCscRankSiteV1 {
                row: Some(0),
                ..Default::default()
            }
        }
    );
    assert_eq!(a.descriptor(), d);
    assert_eq!(live(&c), b);
    let (next, q) = j
        .accept_native_mna_open_be_v1(&mut permit, &st, &x, &a, 2., gm, nl, &NO)
        .unwrap();
    proof(&q);
    assert_eq!(next.descriptor().lineage_id, 2);
    assert_eq!((q.previous_lineage_id, q.older_lineage_id), (Some(1), None));
    let (last, q) = j
        .accept_native_mna_open_bdf2_v1(&mut permit, &st, &x, &next, &a, 4., gm, nl, &NO)
        .unwrap();
    proof(&q);
    assert_eq!(last.descriptor().lineage_id, 3);
    assert_eq!(
        (q.previous_lineage_id, q.older_lineage_id),
        (Some(2), Some(1))
    );
    assert_eq!(a.descriptor(), d);
    assert_eq!(a.as_slice(), &[0., 0.]);
}
#[test]
fn n5b1b2_r_actual_quote_exact_and_one_short() {
    let l = lim();
    let req = ResourceRequestV1::ExplicitV1(l);
    let mut slots = slots();
    let old = quote_native_mna_transient_context_v1(req, slots).unwrap();
    assert_eq!(
        old.metadata.shell_bytes,
        NATIVE_MNA_TRANSIENT_METADATA_SHELL_BYTES_V1
    );
    let q = quote_native_mna_open_context_v1(req, slots).unwrap();
    let roles = NATIVE_MNA_OPEN_METADATA_ROLES_V1;
    assert_eq!(roles.len(), 13);
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_MNA_OPEN_METADATA_SHELL_BYTES_V1
    );
    assert!(q.metadata.shell_bytes >= old.metadata.shell_bytes);
    assert!(
        roles
            .into_iter()
            .all(|x| x as u64 <= q.metadata.shell_bytes)
    );
    slots.metadata_bytes = q.metadata.metadata_bytes;
    assert!(create_native_mna_open_context_v1(req, slots, &NO).is_ok());
    slots.metadata_bytes -= 1;
    let e = create_native_mna_open_context_v1(req, slots, &NO)
        .err()
        .expect("actual metadata one-short refusal");
    assert_eq!(e.code, ResourceLedgerCodeV1::MetadataLimit);
}

#[inline(never)]
fn corrected_old_work() -> (u128, NativeMnaNonlinearWorkV1) {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[1.], &NO).unwrap().0;
    let (gm, nl) = pol(1);
    let before = j.snapshot().unwrap().work_spent;
    let (tok, q) = j
        .accept_native_mna_initial_v1(&mut permit, &st, &x, 0., gm, nl, &NO)
        .unwrap();
    assert_eq!(tok.as_slice(), &[0.]);
    assert_ne!(tok.values().owner_id(), x.owner_id());
    assert_eq!(
        q.disposition,
        NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
    );
    assert_eq!(q.nonlinear.counts.accepted_iterations, 1);
    assert_eq!(q.nonlinear.counts.trials_completed, 1);
    assert_eq!(q.nonlinear.initial_check.work.authorized, 20);
    assert_eq!(q.nonlinear.final_decision.unwrap().work.authorized, 172);
    (j.snapshot().unwrap().work_spent - before, q.nonlinear.work)
}
#[test]
fn n5b1b2_r_actual_corrected_no_repair_tracking_surcharge() {
    let (old, old_nonlinear) = corrected_old_work();
    let l = lim();
    let (c, mut permit) =
        create_native_mna_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[1.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[1.], &NO).unwrap().0;
    let (gm, nl) = pol(1);
    let before = j.snapshot().unwrap().work_spent;
    let (tok, q) = j
        .accept_native_mna_open_initial_v1(&mut permit, &st, &x, 0., gm, nl, &NO)
        .unwrap();
    proof(&q);
    assert_eq!(tok.as_slice(), &[0.]);
    assert_ne!(tok.values().owner_id(), x.owner_id());
    assert_eq!(
        q.acceptance.disposition,
        NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
    );
    let n = &q.acceptance.nonlinear;
    assert_eq!(n.counts.accepted_iterations, 1);
    assert_eq!(n.counts.trials_completed, 1);
    assert_eq!(n.initial_check.work.authorized, 20);
    assert_eq!(n.final_decision.unwrap().work.authorized, 172);
    assert_eq!(n.work, old_nonlinear);
    assert_eq!(
        j.snapshot().unwrap().work_spent - before - old,
        q.gauge.work.prepaid + q.canonical.prepaid + q.rank.work.prepaid
    );
}
