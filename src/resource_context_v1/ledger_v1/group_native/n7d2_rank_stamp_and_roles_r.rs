//! Genuine committed ranked factor, private plausible metadata corruption
//! rejected before any numeric read/debit or pin publication.
use super::*;
use std::mem::size_of as z;
#[test]
fn n7d2_r_actual_rank_stamp_plausible_metadata_mutations() {
    let no = AtomicBool::new(false);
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
            owners: 8,
            pins: 7,
            reservations: 3,
            metadata_bytes: u64::MAX,
        },
        &no,
    )
    .unwrap();
    let j = c.open_job(l, &no).unwrap();
    let a = j.import_f64(&[4., 0., 0., 4., 0., 0.], &no).unwrap().0;
    let (mut f, rr) = j.factor_native_dense_qr_ranked_v2(&a, 3, 2, &no).unwrap();
    let genuine = f.descriptor();
    assert_eq!(genuine.rank.numerical_rank, 1);
    assert_eq!(genuine.rank.rank_reason, core::QrRankReasonV2::Threshold);
    assert_eq!(rr.rank_tail_words, 1);
    let t = f.share();
    assert_eq!(t.stamp.rank, t.rank);
    assert!(t.stamp.matches(&t.rank, &t.common.desc));
    drop(f);
    let b = j.import_f64(&[4., 0., 3., 8., 0., -4.], &no).unwrap().0;
    // Rank0 threshold is numerically plausible under only range checks.
    // The genuine committed stamp, not a new computation, rejects all changes.
    for field in 0..7 {
        let mut altered = t.clone();
        match field {
            0 => altered.rank.numerical_rank = 0,
            1 => altered.rank.stopping_pivot_norm_bits = Some(1),
            2 => altered.rank.original_scale_bits = 2.0f64.to_bits(),
            3 => altered.common.desc.factor_digest[0] ^= 1,
            4 => altered.common.desc.source_owner_id = altered.common.desc.factor_owner_ids[0],
            5 => altered.common.desc.factor_owner_ids.swap(0, 1),
            _ => altered.stamp.factor_digest[0] ^= 1,
        }
        assert!(!altered.stamp.matches(&altered.rank, &altered.common.desc));
        assert!(!t.same_owner(&altered));
        let base = c.snapshot().unwrap();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(|pt| {
                assert!(!matches!(
                    pt,
                    TestPoint::NativeDenseQrPoll { .. }
                        | TestPoint::NativeDenseQrBeforeNative { .. }
                ))
            }))
        });
        let e = j
            .pin_native_dense_qr_ranked_factor_v2(&altered, &no)
            .err()
            .unwrap();
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        assert!(matches!(
            e.common.cause,
            NativeDenseQrCauseV1::Source {
                code: NativeDenseQrSourceCodeV1::Invariant,
                ..
            }
        ));
        assert_eq!(e.common.reserved_work, 0);
        assert!(e.rank_progress.is_none());
        assert_eq!(e.common.actual_capacity_bytes, [None; 3]);
        let end = c.snapshot().unwrap();
        assert_eq!(
            (
                end.work_spent,
                end.allocator_attempts,
                end.pending_bytes,
                end.committed_bytes,
                end.live_owners,
                end.live_pin_slots,
                end.live_reservations,
                end.health
            ),
            (
                base.work_spent,
                base.allocator_attempts,
                base.pending_bytes,
                base.committed_bytes,
                base.live_owners,
                base.live_pin_slots,
                base.live_reservations,
                base.health
            )
        );
    }
    f = j.pin_native_dense_qr_ranked_factor_v2(&t, &no).unwrap();
    let genuine_rank = f.rank;
    f.rank.numerical_rank = 0;
    let base = c.snapshot().unwrap();
    TEST_PROBE.with(|p| {
        *p.borrow_mut() = Some(Box::new(|pt| {
            assert!(!matches!(
                pt,
                TestPoint::NativeDenseQrPoll { .. } | TestPoint::NativeDenseQrBeforeNative { .. }
            ))
        }))
    });
    let e = j
        .solve_native_dense_qr_ranked_v2(&a, &f, &b, 2, &no)
        .err()
        .unwrap();
    TEST_PROBE.with(|p| *p.borrow_mut() = None);
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::Invariant,
            ..
        }
    ));
    assert_eq!(e.common.reserved_work, 0);
    assert!(e.rank_progress.is_none());
    let end = c.snapshot().unwrap();
    assert_eq!(
        (
            end.work_spent,
            end.allocator_attempts,
            end.committed_bytes,
            end.pending_bytes,
            end.live_pin_slots,
            end.live_reservations,
            end.health
        ),
        (
            base.work_spent,
            base.allocator_attempts,
            base.committed_bytes,
            base.pending_bytes,
            base.live_pin_slots,
            base.live_reservations,
            base.health
        )
    );
    f.rank = genuine_rank;
    let (o, s) = j
        .solve_native_dense_qr_ranked_v2(&a, &f, &b, 2, &no)
        .unwrap();
    assert_eq!(s.rank, genuine.rank);
    assert_eq!(o.solution().as_slice(), &[1., 0., 2., 0.]);
    assert_eq!(o.residual().as_slice(), &[3., 4.]);
}
#[test]
fn n7d2_r_actual_ranked_lower_role_phases() {
    // Genuine shared activity retains the policy/borrow, not the constructed
    // outer receipt. Post-return contains either successful projection or
    // typed mapped failure, after all lower drafts/leases have dropped.
    let fr = z::<RankedPolicy>() + z::<&mut RankedPolicy>();
    let fp =
        (3 * z::<u64>() + z::<&Context>()).max(4 * z::<u64>() + z::<[u64; 5]>() + z::<&Context>());
    let ft = z::<&mut RankedPolicy>()
        + z::<&mut QrRankProgressV2>()
        + (z::<QrRankDecisionV2>() + z::<u64>())
            .max(z::<[u64; 5]>() + z::<QrRankDecisionV2>() + z::<u64>())
            .max(3 * z::<usize>() + z::<u64>());
    let fc = z::<&mut RankedPolicy>()
        + z::<&QrRankProgressV2>()
        + z::<Option<&QrRankDecisionV2>>()
        + z::<Option<core::PackedRef>>()
        + 2 * z::<&mut Vec<f64>>()
        + z::<&mut Vec<u64>>()
        + z::<u64>()
        + z::<bool>();
    type FResult<'j> = Result<(NativeDenseQrFactorV1<'j>, NativeDenseQrFactorReceiptV1), Error>;
    type FRanked<'j> = Result<
        (
            NativeDenseQrRankedFactorV2<'j>,
            NativeDenseQrRankedFactorReceiptV2,
        ),
        NativeDenseQrRankedErrorV2,
    >;
    let project_f = z::<RankedPolicy>()
        + (z::<FResult>()
            + z::<NativeDenseQrFactorV1>()
            + z::<NativeDenseQrFactorReceiptV1>()
            + z::<RankStamp>()
            + 2 * z::<QrRankDecisionV2>()
            + z::<&NativeDenseQrDescriptorV1>()
            + z::<FRanked>())
        .max(z::<FResult>() + z::<Error>() + z::<NativeDenseQrRankedErrorV2>());
    let sr = z::<&NativeDenseQrRankedFactorV2>() + z::<Option<&QrRankDecisionV2>>();
    let sp =
        (z::<[u64; 3]>() + z::<&Context>()).max(4 * z::<u64>() + z::<[u64; 3]>() + z::<&Context>());
    let st = z::<Option<u64>>() + z::<usize>();
    let sc = 2 * z::<Option<u64>>();
    type SResult<'j> = Result<(NativeDenseQrResultV1<'j>, NativeDenseQrSolveReceiptV1), Error>;
    type SRanked<'j> = Result<
        (NativeDenseQrResultV1<'j>, NativeDenseQrRankedSolveReceiptV2),
        NativeDenseQrRankedErrorV2,
    >;
    let project_s = z::<&NativeDenseQrRankedFactorV2>()
        + (z::<SResult>()
            + z::<NativeDenseQrResultV1>()
            + z::<NativeDenseQrSolveReceiptV1>()
            + z::<SRanked>())
        .max(z::<SResult>() + z::<Error>() + z::<NativeDenseQrRankedErrorV2>());
    let rr = z::<&TrackedNativeDenseQrRankedFactorV2>() + z::<Option<&QrRankDecisionV2>>();
    type RResult<'j> = Result<NativeDenseQrFactorV1<'j>, Error>;
    type RRanked<'j> = Result<NativeDenseQrRankedFactorV2<'j>, NativeDenseQrRankedErrorV2>;
    let project_r = z::<&TrackedNativeDenseQrRankedFactorV2>()
        + (z::<RResult>() + z::<NativeDenseQrFactorV1>() + z::<RRanked>())
            .max(z::<RResult>() + z::<Error>() + z::<NativeDenseQrRankedErrorV2>());
    assert_eq!(
        [
            RANKED_FACTOR_RETAIN,
            RANKED_FACTOR_PRICE_LOCAL,
            RANKED_FACTOR_TRAVERSE_LOCAL,
            RANKED_FACTOR_COMMIT_LOCAL,
            RANKED_FACTOR_PROJECT_LOCAL
        ],
        [fr, fp, ft, fc, project_f]
    );
    assert_eq!(
        [
            RANKED_SOLVE_RETAIN,
            RANKED_SOLVE_PRICE_LOCAL,
            RANKED_SOLVE_TRAVERSE_LOCAL,
            RANKED_SOLVE_COMMIT_LOCAL,
            RANKED_SOLVE_PROJECT_LOCAL
        ],
        [sr, sp, st, sc, project_s]
    );
    assert_eq!(
        [RANKED_REPIN_RETAIN, RANKED_REPIN_PROJECT_LOCAL],
        [rr, project_r]
    );
    let oldf = NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1;
    let olds = NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1;
    let f = [
        oldf[0] + fr + fp,
        oldf[1] + fr,
        oldf[2] + fr + ft,
        oldf[3] + fr + fc,
        project_f,
    ];
    let s = [
        olds[0] + sr + sp,
        olds[1] + sr,
        olds[2] + sr + st,
        olds[3] + sr + sc,
        project_s,
    ];
    let rep = (FACTOR_REPIN_ROLE + rr).max(project_r);
    assert_eq!(NATIVE_DENSE_QR_RANKED_FACTOR_METADATA_ROLES_V2, f);
    assert_eq!(NATIVE_DENSE_QR_RANKED_SOLVE_METADATA_ROLES_V2, s);
    assert_eq!(NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2, rep);
    assert!(
        f.into_iter()
            .chain(s)
            .chain([rep])
            .all(|x| x <= SHELL_BYTES as usize)
    );
}
