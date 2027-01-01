//! N5b2a independent V3 typed authored table resource proof.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
const W: u128 = 1_000_000;
fn limits(w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 2 << 20,
        work_credits: w,
        payload_bytes: 2 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        pins: 128,
        reservations: 48,
        metadata_bytes: 1_000_000,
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
fn unchanged(c: &ResourceContextV1, b: ResourceContextSnapshotV1, paid: u128) {
    let a = c.snapshot().unwrap();
    assert_eq!(a.work_spent - b.work_spent, paid);
    assert_eq!(
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.payload_spent,
            a.accepted_allocations,
            a.allocator_attempts
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent,
            b.accepted_allocations,
            b.allocator_attempts
        )
    );
}
fn fail<T, E>(r: Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("unexpected program"),
        Err(e) => e,
    }
}
fn metadata(w: WorkPrepayReceiptV1) {
    assert_eq!(
        (
            w.prepaid,
            w.authorized,
            w.actions,
            w.refills,
            w.unused,
            w.barriers
        ),
        (64, 64, 1, 1, 0, 1)
    );
}
fn expected_scan(
    d: u64,
    k: u64,
    n: u64,
    per: u64,
    chunk_limit: u64,
) -> (u128, u128, u128, u128, u64) {
    // Independent exact grant simulation. WorkPrepay's real grants are bounded
    // by operation ceiling and each request's *currently unused* credit.
    let ceiling = 16 * d as u128 + 8 * k as u128 + per as u128 * n as u128;
    let (mut paid, mut auth, mut actions, mut refills, mut unused) =
        (0u128, 0u128, 0u128, 0u128, 0u64);
    let mut charge = |cost: u64| {
        if unused < cost {
            let grant = (4096 - unused).min((ceiling - paid) as u64);
            paid += grant as u128;
            unused += grant;
            refills += 1;
        }
        assert!(unused >= cost);
        unused -= cost;
        auth += cost as u128;
        actions += 1;
    };
    for _ in 0..d {
        charge(16);
    }
    for _ in 0..k {
        charge(8);
    }
    for start in (0..n).step_by(256).take(chunk_limit as usize) {
        charge(per * (n - start).min(256));
    }
    (paid, auth, actions, refills, unused)
}
fn work_eq(w: WorkPrepayReceiptV1, e: (u128, u128, u128, u128, u64)) {
    assert_eq!((w.prepaid, w.authorized, w.actions, w.refills, w.unused), e);
}
fn scan(cap: Option<u128>, bad: Option<u64>) -> u128 {
    let c =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(W)), slots(), &NO).unwrap();
    let j = c.open_job(limits(cap.unwrap_or(W)), &NO).unwrap();
    let raw = j
        .import_u64(&[1, 0, 2, X, X, 2, 2, 1, X, X, 10, 1, 2, X, X], &NO)
        .unwrap()
        .0;
    let params = j.import_f64(&[9., -7., 1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(2, &raw, &params, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = j.import_u64(&[0, 1, 2], &NO).unwrap().0;
    let times = j
        .import_f64(&(0..200).map(f64::from).collect::<Vec<_>>(), &NO)
        .unwrap()
        .0;
    let mut table = Vec::new();
    for _ in 0..200 {
        table.extend([-0., -2., -0.]);
    }
    if let Some(i) = bad {
        table[i as usize] = -f64::from_bits(1);
    }
    let values = j.import_f64(&table, &NO).unwrap().0;
    let spent = j.snapshot().unwrap().work_spent;
    let before = c.snapshot().unwrap();
    let result = j.bind_native_mna_drive_program_v3(&a, &ord, &times, &values, &NO);
    if cap.is_some() {
        let e = fail(result);
        assert_eq!(e.stage, NativeMnaDriveStageV1::Ordinals);
        assert!(
            matches!(e.cause,NativeMnaDriveCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::WorkLimit)
        );
        metadata(e.completed.metadata_work.unwrap());
        assert_eq!(e.active_work, Some(WorkPrepayReceiptV1::default()));
        unchanged(&c, before, 64);
        return spent;
    }
    if let Some(i) = bad {
        let e = fail(result);
        assert_eq!(e.stage, NativeMnaDriveStageV1::Values);
        assert_eq!(
            e.cause,
            NativeMnaDriveCauseV1::Input {
                operand: NativeMnaDriveOperandV1::Values,
                code: NativeMnaDriveCodeV1::NegativeConductance,
                index: Some(i),
                raw_word: Some((-f64::from_bits(1)).to_bits())
            }
        );
        metadata(e.completed.metadata_work.unwrap());
        let w = e.active_work.unwrap();
        work_eq(w, expected_scan(3, 200, 600, 9, i / 256 + 1));
        assert_eq!(w.barriers, 1);
        unchanged(&c, before, 64 + w.prepaid);
        return spent;
    }
    let (pr, r) = result.unwrap();
    assert_eq!(pr.descriptor(), r.descriptor);
    assert_eq!(r.descriptor.schema_version, 3);
    assert_eq!(
        r.descriptor.drive_owner_ids,
        [ord.owner_id(), times.owner_id(), values.owner_id()]
    );
    assert_eq!(r.descriptor.source, a.receipt().source);
    assert_eq!(r.descriptor.structure_owner_ids, a.receipt().owner_ids);
    assert!(std::ptr::eq(pr.values(), values.as_slice()));
    assert!(std::ptr::eq(pr.record_ordinals(), ord.as_slice()));
    metadata(r.metadata_work);
    work_eq(r.scan_work, expected_scan(3, 200, 600, 9, 3));
    assert_eq!(r.scan_work.barriers, 2);
    unchanged(&c, before, 64 + r.scan_work.prepaid);
    let b = c.snapshot().unwrap();
    let e = fail(j.bind_native_mna_drive_program_v1(&a, &ord, &times, &values, &NO));
    assert_eq!(e.stage, NativeMnaDriveStageV1::Ordinals);
    assert_eq!(
        e.cause,
        NativeMnaDriveCauseV1::Input {
            operand: NativeMnaDriveOperandV1::Ordinals,
            code: NativeMnaDriveCodeV1::UnsupportedDevice,
            index: Some(2),
            raw_word: Some(10)
        }
    );
    assert_eq!(e.active_work.unwrap().authorized, 48);
    unchanged(&c, b, 64 + 2248);
    drop(a);
    drop(raw);
    drop(params);
    drop(ord);
    drop(times);
    drop(values);
    assert_eq!(live(&c).0, 0);
    assert_eq!(live(&c).2, 0);
    spent
}
#[test]
fn n5b2a_r_v3_chunk_paid_prefix_and_full_barrier_one_short() {
    let spent = scan(None, None);
    scan(None, Some(299));
    scan(Some(spent + 64 + 7048 - 1), None);
}

#[test]
fn n5b2a_r_signed_zero_and_actual_pwl_owner() {
    let (c, permit) = create_native_mna_drive_pwl_context_v1(
        ResourceRequestV1::ExplicitV1(limits(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(limits(W), &NO).unwrap();
    let raw = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let params = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &raw, &params, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = j.import_u64(&[0], &NO).unwrap().0;
    let times = j.import_f64(&[0., 2., 4., 6.], &NO).unwrap().0;
    let vals = j.import_f64(&[-0., -0., 0., 2.], &NO).unwrap().0;
    let b = c.snapshot().unwrap();
    let (pr, r) = j
        .bind_native_mna_drive_program_v3(&a, &ord, &times, &vals, &NO)
        .unwrap();
    metadata(r.metadata_work);
    work_eq(r.scan_work, expected_scan(1, 4, 4, 9, 1));
    unchanged(&c, b, 64 + r.scan_work.prepaid);
    for (time, index) in [(0., 0), (2., 1), (4., 2), (6., 3)] {
        let b = c.snapshot().unwrap();
        let (exact, er) = j
            .sample_native_mna_drive_program_v1(&pr, time, &NO)
            .unwrap();
        assert_eq!(er.descriptor.program, pr.descriptor());
        assert!(std::ptr::eq(
            exact.values(),
            &vals.as_slice()[index..index + 1]
        ));
        assert_eq!(
            exact.values()[0].to_bits(),
            vals.as_slice()[index].to_bits()
        );
        unchanged(&c, b, er.time_validation.prepaid + er.lookup_work.prepaid);
    }
    for (time, expected) in [(1., -0f64), (3., 0.), (5., 1.)] {
        let b = live(&c);
        let (sample, receipt) = j
            .sample_native_mna_drive_pwl_v1(&permit, &pr, time, &NO)
            .unwrap();
        let (
            NativeMnaDrivePwlSampleV1::Interpolated(row),
            NativeMnaDrivePwlReceiptV1::Interpolated(r),
        ) = (sample, receipt)
        else {
            panic!("actual allocated row")
        };
        assert_eq!(r.descriptor.program, pr.descriptor());
        assert_eq!(row.descriptor(), r.descriptor);
        assert_eq!(row.values()[0].to_bits(), expected.to_bits());
        assert_eq!(
            (
                r.interpolation_work.authorized,
                r.initialized_values,
                r.actual_capacity_bytes
            ),
            (512, 1, 8)
        );
        assert_eq!(live(&c).0, b.0 + 8);
        assert_eq!(live(&c).2, b.2 + 1);
        assert_eq!(live(&c).3, b.3 + 1);
        drop(row);
        assert_eq!(live(&c), b);
    }
    let t = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let tiny = j.import_f64(&[f64::from_bits(1), 0.], &NO).unwrap().0;
    let (p, _) = j
        .bind_native_mna_drive_program_v3(&a, &ord, &t, &tiny, &NO)
        .unwrap();
    let b = live(&c);
    let e = fail(j.sample_native_mna_drive_pwl_v1(&permit, &p, 1., &NO));
    let NativeMnaDrivePwlErrorV1::Interpolation(e) = e else {
        panic!("genuine interpolation erasure")
    };
    assert_eq!(e.stage, NativeMnaDrivePwlStageV1::Initialize);
    assert_eq!(
        e.cause,
        NativeMnaDrivePwlCauseV1::Erasure {
            index: 0,
            left_bits: 1,
            right_bits: 0
        }
    );
    assert_eq!(e.interpolation_work.authorized, 512);
    assert_eq!(e.initialized_values, 0);
    assert_eq!(live(&c), b);
    assert_eq!(src.parameters().as_slice()[0].to_bits(), 1f64.to_bits());
}

fn policy() -> (GmresPolicyV1, NativeMnaNonlinearPolicyV1) {
    (
        GmresPolicyV1 {
            restart: 1,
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
#[test]
fn n5b2a_r_old_acceptance_rejects_every_schema3_before_paid_work() {
    let (c, mut permit) =
        create_native_mna_driven_context_v1(ResourceRequestV1::ExplicitV1(limits(W)), slots(), &NO)
            .unwrap();
    let j = c.open_job(limits(W), &NO).unwrap();
    let raw = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let params = j.import_f64(&[1.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(1, &raw, &params, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = j.import_u64(&[0], &NO).unwrap().0;
    let times = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let (gm, nl) = policy();
    for values in [[-0., 0.], [1., 2.]] {
        let values = j.import_f64(&values, &NO).unwrap().0;
        let (pr, _) = j
            .bind_native_mna_drive_program_v3(&a, &ord, &times, &values, &NO)
            .unwrap();
        let b = c.snapshot().unwrap();
        let err =
            fail(j.accept_native_mna_driven_initial_v1(&mut permit, &a, &x, &pr, 0., gm, nl, &NO));
        let NativeMnaDrivenAcceptanceErrorV1::Program { error: e } = err else {
            panic!("exact old program refusal")
        };
        assert_eq!(e.stage, NativeMnaDriveStageV1::Bind);
        assert_eq!(
            e.cause,
            NativeMnaDriveCauseV1::Input {
                operand: NativeMnaDriveOperandV1::Program,
                code: NativeMnaDriveCodeV1::OpenAdmissionRequired,
                index: None,
                raw_word: Some(3)
            }
        );
        assert_eq!(e.completed, NativeMnaDriveCompletedV1::default());
        assert_eq!(e.active_work, None);
        unchanged(&c, b, 0);
    }
    let v = j.import_f64(&[1., 2.], &NO).unwrap().0;
    let (p, _) = j
        .bind_native_mna_drive_program_v2(&a, &ord, &times, &v, &NO)
        .unwrap();
    let (accepted, _) = j
        .accept_native_mna_driven_initial_v1(&mut permit, &a, &x, &p, 0., gm, nl, &NO)
        .unwrap();
    assert_eq!(accepted.descriptor().state.lineage_id, 1);
}

#[test]
fn n5b2a_r_actual_100k_zero_drive_table_and_allocated_row() {
    let n = 100_000u64;
    let l = ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let (c, permit) =
        create_native_mna_drive_pwl_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let mut records = Vec::new();
    let mut ord = Vec::new();
    let mut table = Vec::new();
    for i in 0..n {
        records.extend([10, i, n, X, X]);
        ord.push(i);
    }
    table.extend(std::iter::repeat_n(-0., n as usize));
    table.extend(std::iter::repeat_n(-0., n as usize));
    for i in 0..n {
        table.push(if i % 2 == 0 { 2. } else { 0. });
    }
    let t = j.import_u64(&records, &NO).unwrap().0;
    let p = j.import_f64(&vec![1.; n as usize], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(n, &t, &p, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let o = j.import_u64(&ord, &NO).unwrap().0;
    let k = j.import_f64(&[0., 2., 4.], &NO).unwrap().0;
    let v = j.import_f64(&table, &NO).unwrap().0;
    let b = c.snapshot().unwrap();
    let (pr, r) = j
        .bind_native_mna_drive_program_v3(&a, &o, &k, &v, &NO)
        .unwrap();
    assert_eq!(pr.descriptor().schema_version, 3);
    work_eq(
        r.scan_work,
        expected_scan(n, 3, 3 * n, 9, (3 * n).div_ceil(256)),
    );
    unchanged(&c, b, 64 + r.scan_work.prepaid);
    let b = c.snapshot().unwrap();
    let (s, r) = j.sample_native_mna_drive_program_v1(&pr, 2., &NO).unwrap();
    assert!(std::ptr::eq(
        s.values(),
        &v.as_slice()[n as usize..2 * n as usize]
    ));
    assert!(s.values().iter().all(|x| x.to_bits() == (-0f64).to_bits()));
    unchanged(&c, b, r.time_validation.prepaid + r.lookup_work.prepaid);
    for time in [1., 3.] {
        let b = live(&c);
        let (s, r) = j
            .sample_native_mna_drive_pwl_v1(&permit, &pr, time, &NO)
            .unwrap();
        let (
            NativeMnaDrivePwlSampleV1::Interpolated(s),
            NativeMnaDrivePwlReceiptV1::Interpolated(r),
        ) = (s, r)
        else {
            panic!("actual row")
        };
        assert_eq!(
            (
                r.initialized_values,
                r.actual_capacity_bytes,
                r.interpolation_work.authorized
            ),
            (n, 8 * n, 512 * u128::from(n))
        );
        assert_eq!(live(&c).0, b.0 + 8 * n);
        assert_eq!(live(&c).2, b.2 + 1);
        assert_eq!(live(&c).3, b.3 + 1);
        for (i, x) in s.values().iter().enumerate() {
            let expected = if time == 1. {
                -0f64
            } else if i % 2 == 0 {
                1.
            } else {
                0.
            };
            assert_eq!(x.to_bits(), expected.to_bits());
        }
        drop(s);
        assert_eq!(live(&c), b);
    }
}
