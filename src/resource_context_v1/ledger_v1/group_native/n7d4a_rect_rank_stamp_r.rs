//! Genuine private wide rank stamp + reason mismatch prepay. Child context_dense_qr.rs.
use self::core::QrRankReasonV2;
use super::*;
static NO: AtomicBool = AtomicBool::new(false);
const A: [f64; 6] = [4., 0., 4., 0., 0., 2.];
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
fn n7d4a_r_actual_wide_rank_stamp_reason_and_bound_tamper() {
    let l = ResourceLimitsV1 {
        resident_bytes: 32768,
        work_credits: 100000,
        payload_bytes: 32768,
        disk_bytes: 0,
        workers: 1,
    };
    let c = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 10,
            pins: 10,
            reservations: 3,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 2, 3, &NO).unwrap();
    let fd = f.descriptor();
    let t = f.share();
    drop(f);
    for field in 0..6 {
        let mut bad = t.clone();
        match field {
            0 => bad.rank.rank_reason = QrRankReasonV2::FullColumnRank,
            1 => bad.rank.numerical_rank = 3,
            2 => bad.rank.rank_reason = QrRankReasonV2::Threshold,
            3 => bad.rank.stopping_pivot_norm_bits = Some(0),
            4 => bad.stamp.rank.rank_reason = QrRankReasonV2::Threshold,
            _ => bad.common.desc.factor_owner_ids.swap(0, 1),
        }
        assert!(!bad.same_owner(&t));
        let before = c.snapshot().unwrap();
        let e = j
            .pin_native_dense_qr_ranked_factor_v2(&bad, &NO)
            .err()
            .unwrap();
        assert_eq!(e.common.reserved_work, 0);
        assert!(matches!(
            e.common.cause,
            NativeDenseQrCauseV1::Source {
                code: Code::Invariant,
                ..
            }
        ));
        no_debit(before, c.snapshot().unwrap());
    }
    let mut f = j.pin_native_dense_qr_ranked_factor_v2(&t, &NO).unwrap();
    let rank = f.rank;
    f.rank.numerical_rank = 3;
    let base = c.snapshot().unwrap();
    let e = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).err().unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: Code::Invariant,
            ..
        }
    ));
    no_debit(base, c.snapshot().unwrap());
    f.rank = rank;
    let (cod, r) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    assert_eq!(r.descriptor.primary, fd);
    assert_eq!(r.reserved_work, 2794);
    assert_eq!(
        cod.descriptor().primary.rank.rank_reason,
        QrRankReasonV2::FullRowRank
    );
}
