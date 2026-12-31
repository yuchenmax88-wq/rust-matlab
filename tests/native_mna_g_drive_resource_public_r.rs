//! N5a2 independent V2 typed authored table resource proof.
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
        table.extend([-0., -2., 1.]);
    }
    if let Some(i) = bad {
        table[i as usize] = -0.;
    }
    let values = j.import_f64(&table, &NO).unwrap().0;
    let spent = j.snapshot().unwrap().work_spent;
    let before = c.snapshot().unwrap();
    let result = j.bind_native_mna_drive_program_v2(&a, &ord, &times, &values, &NO);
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
                code: NativeMnaDriveCodeV1::NonPositiveConductance,
                index: Some(i),
                raw_word: Some((-0f64).to_bits())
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
    assert_eq!(r.descriptor.schema_version, 2);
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
fn n5a2_r_v2_chunk_paid_prefix_and_full_barrier_one_short() {
    let spent = scan(None, None);
    scan(None, Some(299));
    scan(Some(spent + 64 + 7048 - 1), None);
}
#[test]
fn n5a2_r_v2_actual_exact_pwl_owner_and_v1_signed_compatibility() {
    let (c, permit) = create_native_mna_drive_pwl_context_v1(
        ResourceRequestV1::ExplicitV1(limits(W)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = c.open_job(limits(W), &NO).unwrap();
    let raw = j
        .import_u64(&[1, 0, 2, X, X, 10, 1, 2, X, X, 2, 2, 1, X, X], &NO)
        .unwrap()
        .0;
    let params = j.import_f64(&[9., 1., -7.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v2(2, &raw, &params, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = j.import_u64(&[0, 1, 2], &NO).unwrap().0;
    let times = j.import_f64(&[0., 2.], &NO).unwrap().0;
    let vals = j.import_f64(&[-2., 1., -1., 4., 3., 1.], &NO).unwrap().0;
    let b = c.snapshot().unwrap();
    let (pr, r) = j
        .bind_native_mna_drive_program_v2(&a, &ord, &times, &vals, &NO)
        .unwrap();
    assert_eq!(r.descriptor.schema_version, 2);
    metadata(r.metadata_work);
    work_eq(r.scan_work, expected_scan(3, 2, 6, 9, 1));
    unchanged(&c, b, 64 + r.scan_work.prepaid);
    let b = c.snapshot().unwrap();
    let (exact, er) = j.sample_native_mna_drive_program_v1(&pr, 2., &NO).unwrap();
    assert_eq!(er.descriptor.program, pr.descriptor());
    assert!(std::ptr::eq(exact.values(), &vals.as_slice()[3..]));
    assert_eq!(exact.values(), &[4., 3., 1.]);
    unchanged(&c, b, er.time_validation.prepaid + er.lookup_work.prepaid);
    let b = live(&c);
    let (s, r) = j
        .sample_native_mna_drive_pwl_v1(&permit, &pr, 1., &NO)
        .unwrap();
    let (NativeMnaDrivePwlSampleV1::Interpolated(s), NativeMnaDrivePwlReceiptV1::Interpolated(r)) =
        (s, r)
    else {
        panic!("real interpolated row required")
    };
    assert_eq!(r.descriptor.program, pr.descriptor());
    assert_eq!(s.descriptor(), r.descriptor);
    assert_eq!(s.values(), &[1., 2., 0.]);
    assert_eq!(r.interpolation_work.authorized, 1536);
    assert_eq!(r.initialized_values, 3);
    assert_eq!(r.actual_capacity_bytes, 24);
    assert_eq!(live(&c).0, b.0 + 24);
    assert_eq!(live(&c).2, b.2 + 1);
    assert_eq!(live(&c).3, b.3 + 1);
    drop(s);
    assert_eq!(live(&c), b);
    let vi = j.import_u64(&[0, 2], &NO).unwrap().0;
    let vv = j.import_f64(&[-0., -2., -3., 0.], &NO).unwrap().0;
    let b = c.snapshot().unwrap();
    let (p1, r1) = j
        .bind_native_mna_drive_program_v1(&a, &vi, &times, &vv, &NO)
        .unwrap();
    assert_eq!(p1.descriptor().schema_version, 1);
    work_eq(r1.scan_work, expected_scan(2, 2, 4, 1, 1));
    unchanged(&c, b, 64 + r1.scan_work.prepaid);
    let b = c.snapshot().unwrap();
    let (p2, r2) = j
        .bind_native_mna_drive_program_v2(&a, &vi, &times, &vv, &NO)
        .unwrap();
    assert_eq!(p2.descriptor().schema_version, 2);
    assert_eq!(
        p1.descriptor().drive_owner_ids,
        p2.descriptor().drive_owner_ids
    );
    assert_ne!(p1.descriptor(), p2.descriptor());
    work_eq(r2.scan_work, expected_scan(2, 2, 4, 9, 1));
    unchanged(&c, b, 64 + r2.scan_work.prepaid);
    let (s, _) = j.sample_native_mna_drive_program_v1(&p2, 0., &NO).unwrap();
    assert_eq!(s.values()[0].to_bits(), (-0f64).to_bits());
    assert_eq!(s.values()[1], -2.);
    for bad in [0., -0., -1., -f64::from_bits(1)] {
        let table = j.import_f64(&[1., 1., -2., 1., bad, 0.], &NO).unwrap().0;
        let b = c.snapshot().unwrap();
        let e = fail(j.bind_native_mna_drive_program_v2(&a, &ord, &times, &table, &NO));
        assert_eq!(
            e.cause,
            NativeMnaDriveCauseV1::Input {
                operand: NativeMnaDriveOperandV1::Values,
                code: NativeMnaDriveCodeV1::NonPositiveConductance,
                index: Some(4),
                raw_word: Some(bad.to_bits())
            }
        );
        assert_eq!(e.active_work.unwrap().authorized, 118);
        unchanged(&c, b, 64 + 118);
    }
    let go = j.import_u64(&[1], &NO).unwrap().0;
    let gv = j
        .import_f64(&[f64::from_bits(1), f64::from_bits(2)], &NO)
        .unwrap()
        .0;
    let (gp, _) = j
        .bind_native_mna_drive_program_v2(&a, &go, &times, &gv, &NO)
        .unwrap();
    let (mid, r) = j
        .sample_native_mna_drive_pwl_v1(&permit, &gp, 1., &NO)
        .unwrap();
    assert_eq!(mid.values()[0].to_bits(), 2);
    assert!(
        matches!(r,NativeMnaDrivePwlReceiptV1::Interpolated(e) if e.interpolation_work.authorized==512&&e.initialized_values==1)
    );
}
