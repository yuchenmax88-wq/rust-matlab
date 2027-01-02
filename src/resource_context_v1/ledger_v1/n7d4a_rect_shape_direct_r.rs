//! Genuine wide source/cross-job/cap and one-short factor admission. Child ledger_v1.rs.
use super::*;
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const A: [f64; 6] = [4., 0., 4., 0., 0., 2.];
fn ctx(
    res: u64,
    pins: u32,
    owners: u32,
    slots: u32,
    work: u128,
) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: res,
        work_credits: work,
        payload_bytes: res,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(ResourceLimitsV1 { workers: 2, ..l }),
            LedgerSlotsV1 {
                jobs: 2,
                owners,
                pins,
                reservations: slots,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn no_debit(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.work_spent,
            a.allocator_attempts,
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.health
        ),
        (
            b.work_spent,
            b.allocator_attempts,
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.health
        )
    );
}
#[test]
fn n7d4a_r_actual_wide_ranked_one_short_preflight() {
    use ResourceLedgerCodeV1 as C;
    use ResourceLedgerDimensionV1 as D;
    for (res, pins, owners, slots, work, code, dim) in [
        (143, 4, 4, 3, 100000, C::ResidentLimit, D::ResidentBytes),
        (144, 3, 4, 3, 100000, C::MetadataLimit, D::PinSlots),
        (144, 4, 3, 3, 100000, C::MetadataLimit, D::OwnerSlots),
        (144, 4, 4, 2, 100000, C::MetadataLimit, D::ReservationSlots),
        (144, 4, 4, 3, 2893, C::WorkLimit, D::WorkCredits),
    ] {
        let (c, l) = ctx(res, pins, owners, slots, work);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&A, &NO).unwrap().0;
        let b = c.snapshot().unwrap();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(|p| {
                assert!(!matches!(
                    p,
                    TestPoint::NativeDenseQrBeforeNative { .. }
                        | TestPoint::NativeDenseQrPoll {
                            phase: crate::matrix::qr_v1::QrPhaseV1::ScanChunk,
                            ..
                        }
                ))
            }))
        });
        let e = j
            .factor_native_dense_qr_ranked_v2(&a, 2, 3, &NO)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(e.common.reserved_work, 0);
        assert!(
            matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if(error.code,error.dimension)==(code,Some(dim)))
        );
        assert_eq!(e.common.actual_capacity_bytes, [None; 3]);
        no_debit(b, c.snapshot().unwrap());
    }
}
#[test]
fn n7d4a_r_actual_wide_cod_secondary_one_short_and_wrong_job() {
    use ResourceLedgerCodeV1 as C;
    use ResourceLedgerDimensionV1 as D;
    for (res, pins, owners, work, code, dim) in [
        (223, 7, 7, 100000, C::ResidentLimit, D::ResidentBytes),
        (224, 6, 7, 100000, C::MetadataLimit, D::PinSlots),
        (224, 7, 6, 100000, C::MetadataLimit, D::OwnerSlots),
        (224, 7, 7, 5687, C::WorkLimit, D::WorkCredits),
    ] {
        let (c, l) = ctx(res, pins, owners, 3, work);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&A, &NO).unwrap().0;
        let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 2, 3, &NO).unwrap();
        let b = c.snapshot().unwrap();
        assert_eq!(b.work_spent, 2894);
        let e = j
            .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 2, &NO)
            .err()
            .unwrap();
        assert_eq!(e.common.reserved_work, 0);
        assert!(
            matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if(error.code,error.dimension)==(code,Some(dim)))
        );
        assert_eq!(e.common.actual_capacity_bytes, [None; 3]);
        no_debit(b, c.snapshot().unwrap());
    }
    let (c, l) = ctx(32768, 16, 16, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let other = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 2, 3, &NO).unwrap();
    let (cod, _) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let t = cod.share();
    let oa = other.import_f64(&A, &NO).unwrap().0;
    let (of, _) = other
        .factor_native_dense_qr_ranked_v2(&oa, 2, 3, &NO)
        .unwrap();
    let base = c.snapshot().unwrap();
    let e = other
        .pin_native_dense_qr_cod_factor_v1(&t, &oa, &of, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::WrongJob,
            ..
        }
    ));
    no_debit(base, c.snapshot().unwrap());
    let (cx, ll) = ctx(32768, 4, 4, 3, 100000);
    let alien = cx.open_job(ll, &NO).unwrap();
    let aa = alien.import_f64(&A, &NO).unwrap().0;
    let (af, _) = alien
        .factor_native_dense_qr_ranked_v2(&aa, 2, 3, &NO)
        .unwrap();
    let base = cx.snapshot().unwrap();
    let e = alien
        .pin_native_dense_qr_cod_factor_v1(&t, &aa, &af, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::ForeignContext,
            ..
        }
    ));
    no_debit(base, cx.snapshot().unwrap());
}
