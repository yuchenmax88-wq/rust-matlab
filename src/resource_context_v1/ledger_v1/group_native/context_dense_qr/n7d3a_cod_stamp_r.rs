//! Actual private COD descriptor/stamp independent authority. Child cod.rs.
use super::*;
static NO: AtomicBool = AtomicBool::new(false);
const A: [f64; 12] = [0., 4., 0., 0., 0., 0., 2., 0., 0., 4., 0., 0.];
fn clean(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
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
fn n7d3a_r_actual_cod_stamp_private_mutation_refuses_before_prepay_or_repin() {
    let limits = ResourceLimitsV1 {
        resident_bytes: 32768,
        work_credits: 100000,
        payload_bytes: 32768,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 11,
            pins: 10,
            reservations: 3,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let (cod, _) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let authentic = cod.descriptor();
    let t = cod.share();
    assert_eq!(t.stamp.descriptor, authentic);
    drop(cod);
    for field in 0..8 {
        let mut bad = t.clone();
        match field {
            0 => bad.primary.rank.numerical_rank = 1,
            1 => bad.primary.rank.original_scale_bits = 2.0f64.to_bits(),
            2 => bad.stamp.descriptor.primary.rank.numerical_rank = 1,
            3 => bad.primary.common.factor_digest[0] ^= 1,
            4 => bad.secondary.as_mut().unwrap().desc.factor_digest[0] ^= 1,
            5 => bad.secondary.as_mut().unwrap().desc.source_digest[0] ^= 1,
            6 => bad
                .secondary
                .as_mut()
                .unwrap()
                .desc
                .factor_owner_ids
                .swap(0, 1),
            _ => {
                bad.stamp
                    .descriptor
                    .secondary
                    .as_mut()
                    .unwrap()
                    .factor_digest[0] ^= 1
            }
        }
        assert!(!t.same_owner(&bad));
        let before = ctx.snapshot().unwrap();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(|p| {
                assert!(!matches!(
                    p,
                    TestPoint::NativeDenseQrBeforeNative { .. }
                        | TestPoint::NativeDenseQrPoll { .. }
                ))
            }))
        });
        let e = j
            .pin_native_dense_qr_cod_factor_v1(&bad, &a, &f, &NO)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(e.stage, NativeDenseQrCodStageV1::Repin);
        assert_eq!(e.common.reserved_work, 0);
        assert!(e.view_counts.is_none() && e.cod_counts.is_none());
        assert!(matches!(
            e.common.cause,
            NativeDenseQrCauseV1::Source {
                code: Code::Invariant,
                ..
            }
        ));
        clean(before, ctx.snapshot().unwrap());
    }
    let b = j
        .import_f64(&[3., 4., 2., 0., -4., 8., -2., 0.], &NO)
        .unwrap()
        .0;
    let mut c = j
        .pin_native_dense_qr_cod_factor_v1(&t, &a, &f, &NO)
        .unwrap();
    let genuine_rank = c.primary.rank;
    c.primary.rank.numerical_rank = 1;
    let before = ctx.snapshot().unwrap();
    let e = j
        .solve_native_dense_qr_cod_v1(&a, &f, &c, &b, 2, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert_eq!(e.stage, NativeDenseQrCodStageV1::Solve);
    assert_eq!(e.cod_counts.unwrap(), Default::default());
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: Code::Invariant,
            ..
        }
    ));
    clean(before, ctx.snapshot().unwrap());
    c.primary.rank = genuine_rank;
    let (o, r) = j
        .solve_native_dense_qr_cod_v1(&a, &f, &c, &b, 2, &NO)
        .unwrap();
    assert_eq!(r.factor, authentic);
    assert_eq!(r.common.reserved_work, 2325);
    for (x, y) in o
        .solution()
        .as_slice()
        .iter()
        .zip([0.5, 1., 0.5, 1., -1., 1.])
    {
        assert!((x - y).abs() < 2e-14);
    }
}
