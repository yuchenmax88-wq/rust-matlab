//! Genuine rank0 cap0 exact metadata-only admission and one-short. Child ledger_v1.rs.
use super::*;
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
#[test]
fn n7d3b_r_actual_rank_zero_cap_zero_paid_64_or_refuses_63() {
    for w in [3575u128, 3576] {
        let l = ResourceLimitsV1 {
            resident_bytes: 240,
            work_credits: w,
            payload_bytes: 96,
            disk_bytes: 0,
            workers: 1,
        };
        let c = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 4,
                pins: 4,
                reservations: 3,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap();
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&[-0.; 12], &NO).unwrap().0;
        let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
        assert_eq!(f.descriptor().rank.numerical_rank, 0);
        let base = c.snapshot().unwrap();
        assert_eq!(
            (
                base.committed_bytes,
                base.work_spent,
                base.live_owners,
                base.live_pin_slots
            ),
            (240, 3512, 4, 4)
        );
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
        let v = j.factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 0, &NO);
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        if w == 3575 {
            let e = v.err().unwrap();
            assert_eq!(e.common.reserved_work, 0);
            assert!(
                matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::WorkLimit&&error.dimension==Some(ResourceLedgerDimensionV1::WorkCredits))
            );
        } else {
            let (z, r) = v.unwrap();
            assert_eq!(r.reserved_work, 64);
            assert!(r.secondary.is_none());
            assert!(z.words().is_none() && z.tau().is_none() && z.permutation().is_none());
        }
        let end = c.snapshot().unwrap();
        assert_eq!(
            (
                end.work_spent - base.work_spent,
                end.allocator_attempts,
                end.committed_bytes,
                end.pending_bytes,
                end.live_owners,
                end.live_pin_slots,
                end.live_reservations,
                end.health
            ),
            (
                if w == 3575 { 0 } else { 64 },
                base.allocator_attempts,
                base.committed_bytes,
                base.pending_bytes,
                base.live_owners,
                base.live_pin_slots,
                base.live_reservations,
                base.health
            )
        );
    }
}
