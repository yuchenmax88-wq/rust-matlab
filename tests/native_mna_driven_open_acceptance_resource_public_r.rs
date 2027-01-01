//! Independent exact DrivenOpenPermit proof and resource isolation (precode).
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type O = NativeMnaDrivenOpenAcceptanceReceiptV1;
type E = NativeMnaDrivenOpenAcceptanceErrorV1;
type C = NativeMnaDrivenOpenAcceptanceCauseV1;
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
    let d = q.acceptance.acceptance.nonlinear.final_eval_descriptor;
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
    assert_eq!(q.acceptance.acceptance.time_validation.authorized, 64);
    assert_eq!(q.acceptance.acceptance.publication.authorized, 64);
}
fn sample_identity(
    q: &O,
    program: NativeMnaDriveProgramDescriptorV1,
    time: f64,
    interior: bool,
    n: u64,
) {
    assert_eq!(q.acceptance.program, program);
    assert_eq!(q.acceptance.acceptance.state.time_bits, time.to_bits());
    assert_eq!(
        q.acceptance.acceptance.physical.descriptor,
        q.gauge.descriptor
    );
    match q.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(r) => {
            assert!(!interior);
            assert_eq!(r.descriptor.program, program);
            assert_eq!(r.descriptor.target_time_bits, time.to_bits());
            assert_eq!(r.descriptor.row_len, n);
        }
        NativeMnaDrivePwlReceiptV1::Interpolated(r) => {
            assert!(interior);
            assert_eq!(r.descriptor.program, program);
            assert_eq!(r.descriptor.target_time_bits, time.to_bits());
            assert_eq!(r.initialized_values, n);
            assert_eq!(r.actual_capacity_bytes, 8 * n);
            assert_eq!(r.interpolation_work.authorized, 512 * u128::from(n));
        }
    }
}
macro_rules! scalar {
    ($j:ident,$st:ident,$pr:ident,$x:ident,$corrected:expr) => {
        let tags = $j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
        let params = $j.import_f64(&[1.], &NO).unwrap().0;
        let src = $j
            .bind_native_mna_source_v2(1, &tags, &params, &NO)
            .unwrap();
        let $st = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = $j.import_u64(&[0], &NO).unwrap().0;
        let knots = $j.import_f64(&[0., 2.], &NO).unwrap().0;
        let values = $j.import_f64(&[1., 1.], &NO).unwrap().0;
        let ($pr, _) = $j
            .bind_native_mna_drive_program_v2(&$st, &ord, &knots, &values, &NO)
            .unwrap();
        let $x = $j
            .import_f64(&[if $corrected { 1. } else { 0. }], &NO)
            .unwrap()
            .0;
    };
}
#[inline(never)]
fn old(time: f64, corrected: bool) -> (u128, NativeMnaNonlinearWorkV1) {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_driven_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    scalar!(j, st, pr, x, corrected);
    let (gm, nl) = pol(1);
    let before = j.snapshot().unwrap().work_spent;
    let (tok, q) = j
        .accept_native_mna_driven_initial_v1(&mut permit, &st, &x, &pr, time, gm, nl, &NO)
        .unwrap();
    assert_eq!(tok.as_slice(), &[0.]);
    assert_eq!(
        q.acceptance.nonlinear.counts.accepted_iterations,
        u64::from(corrected)
    );
    assert_eq!(q.acceptance.nonlinear.initial_check.work.authorized, 20);
    if corrected {
        assert_eq!(
            q.acceptance
                .nonlinear
                .final_decision
                .unwrap()
                .work
                .authorized,
            172
        );
    }
    (
        j.snapshot().unwrap().work_spent - before,
        q.acceptance.nonlinear.work,
    )
}
#[inline(never)]
fn actual(
    time: f64,
    corrected: bool,
    baseline: (u128, NativeMnaNonlinearWorkV1),
    cap: Option<u128>,
) -> u128 {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_driven_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    scalar!(j, st, pr, x, corrected);
    let (gm, nl) = pol(1);
    if let Some(w) = cap {
        j.debit_work(l.work_credits - j.snapshot().unwrap().work_spent - w, &NO)
            .unwrap();
    }
    let before = j.snapshot().unwrap().work_spent;
    let b = live(&c);
    let (tok, q) = j
        .accept_native_mna_driven_open_initial_v1(&mut permit, &st, &x, &pr, time, gm, nl, &NO)
        .unwrap();
    let total = j.snapshot().unwrap().work_spent - before;
    proof(&q);
    sample_identity(&q, pr.descriptor(), time, time == 1., 1);
    assert_eq!(tok.as_slice(), &[0.]);
    assert_eq!(tok.descriptor().state, q.acceptance.acceptance.state);
    assert_eq!(tok.descriptor().program, pr.descriptor());
    assert_eq!(tok.descriptor().state.lineage_id, 1);
    assert_eq!((q.previous_lineage_id, q.older_lineage_id), (None, None));
    assert_eq!(tok.values().owner_id() != x.owner_id(), corrected);
    assert_eq!(
        q.acceptance.acceptance.nonlinear.counts.accepted_iterations,
        u64::from(corrected)
    );
    assert_eq!(q.acceptance.acceptance.nonlinear.work, baseline.1);
    assert_eq!(
        q.acceptance
            .acceptance
            .nonlinear
            .initial_check
            .work
            .authorized,
        20
    );
    if corrected {
        assert_eq!(
            q.acceptance
                .acceptance
                .nonlinear
                .final_decision
                .unwrap()
                .work
                .authorized,
            172
        );
    }
    assert_eq!(
        total - baseline.0,
        q.gauge.work.prepaid + q.canonical.prepaid + q.rank.work.prepaid
    );
    assert_eq!(live(&c).0, b.0 + 8 * u64::from(corrected));
    assert_eq!(live(&c).2, b.2 + u32::from(corrected));
    assert_eq!(live(&c).3, b.3 + u32::from(corrected));
    drop(tok);
    assert_eq!(live(&c), b);
    total
}
#[test]
fn n5b2b_r_actual_old_new_lower_fees_and_sample_owner() {
    for time in [-0., 1.] {
        for corrected in [false, true] {
            let b = old(time, corrected);
            let total = actual(time, corrected, b, None);
            actual(time, corrected, b, Some(total));
        }
    }
}
#[test]
fn n5b2b_r_actual_refusal_retains_history_and_same_program() {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_driven_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let tags = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let params = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &tags, &params, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = j.import_u64(&[0], &NO).unwrap().0;
    let knots = j.import_f64(&[0., 1., 3., 4., 6.], &NO).unwrap().0;
    let values = j.import_f64(&[1., -0., -0., 2., 2.], &NO).unwrap().0;
    let (pr, _) = j
        .bind_native_mna_drive_program_v3(&st, &ord, &knots, &values, &NO)
        .unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let (gm, nl) = pol(1);
    let (i, q) = j
        .accept_native_mna_driven_open_initial_v1(&mut permit, &st, &x, &pr, 0., gm, nl, &NO)
        .unwrap();
    proof(&q);
    assert_eq!(i.descriptor().state.lineage_id, 1);
    let prior = i.descriptor();
    let ptr = i.as_slice().as_ptr();
    let b = live(&c);
    let e = failed(j.accept_native_mna_driven_open_be_v1(
        &mut permit,
        &st,
        &x,
        &pr,
        &i,
        2.,
        gm,
        nl,
        &NO,
    ));
    assert!(matches!(
        e.diagnostics.gauge.unwrap().outcome,
        NativeMnaVoltageGaugeOutcomeV1::Floating { .. }
    ));
    assert!(e.diagnostics.canonical.is_none() && e.diagnostics.rank.is_none());
    let C::Diagnostic {
        completed,
        sample,
        cause: D::Floating,
    } = e.cause
    else {
        panic!("actual floating diagnostic")
    };
    assert!(completed.nonlinear.is_some() && completed.physical.is_none());
    assert!(
        matches!(sample,NativeMnaDrivePwlReceiptV1::Interpolated(r)if r.descriptor.program==pr.descriptor()&&r.descriptor.target_time_bits==2f64.to_bits()&&r.initialized_values==1)
    );
    assert_eq!(live(&c), b);
    assert_eq!(i.descriptor(), prior);
    assert_eq!(i.as_slice().as_ptr(), ptr);
    let copy = j.import_f64(values.as_slice(), &NO).unwrap().0;
    let (other, _) = j
        .bind_native_mna_drive_program_v3(&st, &ord, &knots, &copy, &NO)
        .unwrap();
    let b = live(&c);
    let before = j.snapshot().unwrap().work_spent;
    let e = failed(j.accept_native_mna_driven_open_be_v1(
        &mut permit,
        &st,
        &x,
        &other,
        &i,
        4.,
        gm,
        nl,
        &NO,
    ));
    assert_eq!(e.diagnostics, NativeMnaOpenDiagnosticProgressV1::default());
    assert!(
        matches!(e.cause,C::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance{error,sample:None})if error.stage==NativeMnaInitialAcceptanceStageV1::Bind&&matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Input{operand:NativeMnaInitialAcceptanceOperandV1::PreviousState,code:NativeMnaInitialAcceptanceCodeV1::WrongSource,..}))
    );
    assert_eq!(j.snapshot().unwrap().work_spent, before);
    assert_eq!(live(&c), b);
    let (b, q) = j
        .accept_native_mna_driven_open_be_v1(&mut permit, &st, &x, &pr, &i, 4., gm, nl, &NO)
        .unwrap();
    proof(&q);
    assert_eq!(q.previous_lineage_id, Some(1));
    assert_eq!(b.descriptor().state.lineage_id, 2);
    let (z, q) = j
        .accept_native_mna_driven_open_bdf2_v1(&mut permit, &st, &x, &pr, &b, &i, 6., gm, nl, &NO)
        .unwrap();
    proof(&q);
    assert_eq!(
        (q.previous_lineage_id, q.older_lineage_id),
        (Some(2), Some(1))
    );
    assert_eq!(z.descriptor().state.lineage_id, 3);
    assert_eq!(i.descriptor(), prior);
}
#[test]
fn n5b2b_r_actual_100k_chain_effective_open_proven() {
    let n = 100_000u64;
    let l = lim();
    let (c, mut permit) =
        create_native_mna_driven_open_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let mut records = Vec::new();
    let mut ord = Vec::new();
    for i in 0..n {
        records.extend([10, i, i + 1, X, X]);
    }
    for i in 0..n {
        records.extend([10, i, n, X, X]);
        ord.push(n + i);
    }
    let tags = j.import_u64(&records, &NO).unwrap().0;
    let params = j.import_f64(&vec![1.; 2 * n as usize], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(n, &tags, &params, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let t = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let v = j.import_f64(&vec![-0.; 2 * n as usize], &NO).unwrap().0;
    let (pr, _) = j
        .bind_native_mna_drive_program_v3(&st, &o, &t, &v, &NO)
        .unwrap();
    let x = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let (gm, nl) = pol(n);
    let b = live(&c);
    let (tok, q) = j
        .accept_native_mna_driven_open_initial_v1(&mut permit, &st, &x, &pr, 1., gm, nl, &NO)
        .unwrap();
    proof(&q);
    sample_identity(&q, pr.descriptor(), 1., true, n);
    assert_eq!(tok.as_slice(), x.as_slice());
    assert_eq!(tok.values().owner_id(), x.owner_id());
    assert_eq!(
        (
            q.gauge.records_scanned,
            q.gauge.open_devices,
            q.gauge.constraint_edges,
            q.gauge.merged_edges,
            q.gauge.checked_nodes
        ),
        (2 * n, n, n, n, n)
    );
    assert_eq!(q.gauge.work.authorized, 57 * u128::from(n) + 66);
    assert_eq!(
        q.gauge.requested_bytes,
        [8 * u128::from(n + 1), u128::from(n + 1)]
    );
    assert_eq!(q.rank.strict_rows, 1);
    assert_eq!(q.rank.reached_rows, n);
    assert_eq!(q.rank.peeled, 0);
    assert_eq!(
        q.rank.work.authorized,
        64 + 38 * u128::from(n) + 16 * u128::from(3 * n - 2)
    );
    assert_eq!(q.canonical.matrix.nnz, 3 * n - 2);
    assert_eq!(q.rank.actual_capacity_bytes.iter().flatten().count(), 7);
    assert_eq!(live(&c), b);
    drop(tok);
    assert_eq!(live(&c), b);
}
#[test]
fn n5b2b_r_actual_metadata_exact_and_one_short() {
    let req = ResourceRequestV1::ExplicitV1(lim());
    let mut slots = slots();
    let old = quote_native_mna_driven_context_v1(req, slots).unwrap();
    assert_eq!(
        old.metadata.shell_bytes,
        NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1
    );
    let q = quote_native_mna_driven_open_context_v1(req, slots).unwrap();
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_MNA_DRIVEN_OPEN_METADATA_SHELL_BYTES_V1
    );
    assert_eq!(NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1.len(), 15);
    assert!(q.metadata.shell_bytes >= old.metadata.shell_bytes);
    assert!(
        NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1
            .into_iter()
            .all(|x| x as u64 <= q.metadata.shell_bytes)
    );
    slots.metadata_bytes = q.metadata.metadata_bytes;
    assert!(create_native_mna_driven_open_context_v1(req, slots, &NO).is_ok());
    slots.metadata_bytes -= 1;
    assert_eq!(
        create_native_mna_driven_open_context_v1(req, slots, &NO)
            .err()
            .unwrap()
            .code,
        ResourceLedgerCodeV1::MetadataLimit
    );
}
