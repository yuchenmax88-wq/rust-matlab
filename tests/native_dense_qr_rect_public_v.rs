//! Independent exact rectangular ranked/COD direct API verification.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
fn raw(a: &[f64]) -> Vec<u64> {
    a.iter().map(|v| v.to_bits()).collect()
}
fn hex(a: &[u8]) -> String {
    a.iter()
        .map(|x| format!("{x:02x}"))
        .collect::<Vec<_>>()
        .join("")
}
fn from_raw(a: &[u64]) -> Vec<f64> {
    a.iter().copied().map(f64::from_bits).collect()
}
fn pattern(p: &[u64], n: usize) -> Vec<f64> {
    (0..n).map(|i| f64::from_bits(p[i % p.len()])).collect()
}
fn assert_pattern(a: &[f64], prefix: &[u64], period: &[u64]) {
    assert!(!period.is_empty() && prefix.len() <= a.len());
    for (i, x) in a.iter().enumerate() {
        let want = if i < prefix.len() {
            prefix[i]
        } else {
            period[(i - prefix.len()) % period.len()]
        };
        assert_eq!(x.to_bits(), want, "exact raw word {i}");
    }
}
fn context(payload_bytes: u64) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: 64_000_000,
        work_credits: 2_000_000_000,
        payload_bytes,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 24,
                pins: 16,
                reservations: 4,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn source_error(
    e: NativeDenseQrErrorV1,
    code: NativeDenseQrSourceCodeV1,
    need: Option<u128>,
    cap: Option<u128>,
) {
    assert_eq!(e.cause, NativeDenseQrCauseV1::Source { code, need, cap });
    assert_eq!(e.reserved_work, 0);
    assert_eq!(e.requested_bytes, [0; 3]);
    assert_eq!(e.actual_capacity_bytes, [None; 3]);
}
fn no_numeric_delta(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.work_spent,
            a.allocator_attempts,
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations
        ),
        (
            b.work_spent,
            b.allocator_attempts,
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations
        )
    );
}
#[test]
fn n7d4a_v_row_1x4() {
    let (ctx, limits) = context(64);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x4000000000000000,
                0xbff0000000000000,
                0x4000000000000000,
                0x4010000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job.factor_native_dense_qr_ranked_v2(&a, 1, 4, &NO).unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 1);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::FullRowRank);
    assert_eq!(fd.rank.original_scale_bits, 0x4010000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, None);
    assert_eq!(fd.common.m, 1);
    assert_eq!(fd.common.n, 4);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "920523e137691126afbb8cd27db78f8171dc4258a3a999c1c9875e0317b68078"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "2cebc30eaccb0df1f60f092d91e7e9b04044a3d865e7db581b6fbf92a46a19e9"
    );
    assert_eq!(fd.common.scale_bits, 0x4010000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x3d10000000000000);
    assert_eq!(fd.common.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 3);
    assert_eq!(fr.common.reserved_work, 2778);
    assert_eq!(fr.common.requested_bytes, [32, 32, 32]);
    assert_eq!(fr.common.actual_capacity_bytes, [32, 32, 32]);
    assert_eq!(fd.common.factor_capacity_bytes, [32, 32, 32]);
    assert_eq!(after.work_spent - before.work_spent, 2778);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 96);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 67);
    assert_eq!(fr.common.counts.factor_hash_bytes, 221);
    assert_eq!(fr.common.counts.affine_reads, 8);
    assert_eq!(fr.common.counts.tail_zero_words, 0);
    assert_eq!(fr.common.counts.polls, 36);
    assert_eq!(
        raw(f.words()).as_slice(),
        &[
            0x3ff0000000000000,
            0xbfd0000000000000,
            0x3fe0000000000000,
            0x3fe0000000000000
        ]
    );
    assert_eq!(
        raw(f.tau()).as_slice(),
        &[
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(f.permutation(), &[3, 1, 2, 0]);
    assert_eq!(
        fr.common.counts.arithmetic.norm_add, 4,
        "arithmetic.norm_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_divide, 4,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_rescale, 4,
        "arithmetic.norm_rescale"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_sqrt, 4,
        "arithmetic.norm_sqrt"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_square, 4,
        "arithmetic.norm_square"
    );
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 4,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(fr.common.counts.candidate_norms, 4, "candidate_norms");
    assert_eq!(
        fr.common.counts.full_column_swap_pairs, 1,
        "full_column_swap_pairs"
    );
    assert_eq!(
        fr.common.counts.identity_applications_skipped, 3,
        "identity_applications_skipped"
    );
    assert_eq!(
        fr.common.counts.identity_reflectors, 1,
        "identity_reflectors"
    );
    assert_eq!(fr.common.counts.norm_calls, 4, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 4, "norm_max_words");
    assert_eq!(fr.common.counts.norm_scaled_words, 4, "norm_scaled_words");
    assert_eq!(
        fr.common.counts.normalization_attempts, 4,
        "normalization_attempts"
    );
    assert_eq!(fr.common.counts.normalized_words, 4, "normalized_words");
    assert_eq!(fr.common.counts.owner_scan_words, 4, "owner_scan_words");
    assert_eq!(fr.common.counts.permutation_swaps, 1, "permutation_swaps");
    assert_eq!(fr.common.counts.pivot_comparisons, 3, "pivot_comparisons");
    assert_eq!(fr.common.counts.pivots_completed, 1, "pivots_completed");
    assert_eq!(
        fr.common.counts.visible_scale_words, 4,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 1, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 2517);
    assert_eq!(cr.view_counts.stored_reads, 8);
    assert_eq!(cr.view_counts.implicit_zero_reads, 0);
    assert_eq!(after.work_spent - before.work_spent, 2517);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 48);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes, 32);
    assert_eq!((sd.m, sd.n), (4, 1));
    assert_eq!(
        hex(&sd.source_digest),
        "5053f2f2177e504451e0948b10eda6113a916c09eb0d84e948cea18afee7bbe2"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "1748d8f7e44dc011df341085f9fb9dfca838d8dc9fc942b8135ec25b02768206"
    );
    assert_eq!(sd.scale_bits, 0x3ff0000000000000);
    assert_eq!(sd.rank_threshold_bits, 0x3d14000000000000);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff4000000000000);
    assert_eq!(sc.reserved_work, 2517);
    assert_eq!(sc.requested_bytes, [32, 8, 8]);
    assert_eq!(sc.actual_capacity_bytes, [32, 8, 8]);
    assert_eq!(sd.factor_capacity_bytes, [32, 8, 8]);
    assert_eq!(sc.counts.source_hash_bytes, 139);
    assert_eq!(sc.counts.factor_hash_bytes, 132);
    assert_eq!(sc.counts.affine_reads, 8);
    assert_eq!(sc.counts.owner_scan_words, 4);
    assert_eq!(sc.counts.tail_zero_words, 3);
    assert_eq!(sc.counts.polls, 21);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0xbff4000000000000,
            0xbfbc71c71c71c71c,
            0x3fcc71c71c71c71c,
            0x3fcc71c71c71c71c
        ]
    );
    assert_eq!(raw(cod.tau().unwrap()).as_slice(), &[0x3ffccccccccccccd]);
    assert_eq!(cod.permutation().unwrap(), &[0]);
    assert_eq!(sc.counts.arithmetic.norm_add, 4, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 4,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 1,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 1, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 4,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 4,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_divide, 3,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_ratio, 1,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_subtract, 1,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_v0, 1,
        "arithmetic.reflector_v0"
    );
    assert_eq!(sc.counts.candidate_norms, 1, "candidate_norms");
    assert_eq!(sc.counts.nontrivial_reflectors, 1, "nontrivial_reflectors");
    assert_eq!(sc.counts.norm_calls, 1, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 4, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 4, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 4,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 4, "normalized_words");
    assert_eq!(sc.counts.pivots_completed, 1, "pivots_completed");
    assert_eq!(sc.counts.visible_scale_words, 4, "visible_scale_words");
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(&from_raw(&[0x4008000000000000, 0xc000000000000000]), &NO)
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [1, 2]);
        assert_eq!(sr.common.output_shape, [4, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [32, 64, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [32, 64, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 32);
        assert_eq!(sr.common.reserved_work, 2119);
        assert_eq!(after.work_spent - before.work_spent, 2119);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 80);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 192);
        assert_eq!(sr.common.counts.polls, 31);
        assert_eq!(sr.common.counts.affine_reads, 2);
        assert_eq!(sr.common.counts.output_init_words, 8);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 8);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 8);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000, 0x0000000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3fceb851eb851eb8,
                0xbfbeb851eb851eb8,
                0x3fceb851eb851eb8,
                0x3fdeb851eb851eba,
                0xbfc47ae147ae147b,
                0x3fb47ae147ae147b,
                0xbfc47ae147ae147b,
                0xbfd47ae147ae147c
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 4,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 6,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 6,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 2,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 2,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 6,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 6,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 2,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_zero_returns, 2, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 2,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 2, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 2, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 2,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 8, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 8, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 0,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 2,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 2,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 0,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 2,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 2,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 2, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 2,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 2, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 2);
        println!(
            "rect COD actual 1x4, rank 1, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }

    {
        let b = job
            .import_f64(&from_raw(&[0x3ff0000000000000, 0x0000000000000000]), &NO)
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [1, 2]);
        assert_eq!(sr.common.output_shape, [4, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [32, 64, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [32, 64, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 32);
        assert_eq!(sr.common.reserved_work, 2119);
        assert_eq!(after.work_spent - before.work_spent, 2119);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 80);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 192);
        assert_eq!(sr.common.counts.polls, 31);
        assert_eq!(sr.common.counts.affine_reads, 2);
        assert_eq!(sr.common.counts.output_init_words, 8);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 8);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 8);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000, 0x0000000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3fb47ae147ae147b,
                0xbfa47ae147ae147b,
                0x3fb47ae147ae147b,
                0x3fc47ae147ae147c,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x8000000000000000
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 4,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 6,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 6,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 2,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 2,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 6,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 6,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 2,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_zero_returns, 2, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 2,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 2, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 2, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 2,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 8, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 8, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 0,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 2,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 2,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 0,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 2,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 2,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 2, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 2,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 2, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 2);
        println!(
            "rect COD actual 1x4, rank 1, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_fullrow_2x4_swap() {
    let (ctx, limits) = context(128);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0xc014000000000000,
                0x3ff0000000000000,
                0x4014000000000000,
                0xbff0000000000000,
                0x4000000000000000,
                0x4014000000000000,
                0x4010000000000000,
                0x0000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job.factor_native_dense_qr_ranked_v2(&a, 2, 4, &NO).unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 2);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::FullRowRank);
    assert_eq!(fd.rank.original_scale_bits, 0x4014000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, None);
    assert_eq!(fd.common.m, 2);
    assert_eq!(fd.common.n, 4);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "c7f388fad462ae66a02d306cd8efc880227c603f2fb3682db2995a727c5c0656"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "a1646cd418ef4863f69a37c0fc5f95b3de69b1ac611283cc5f81d701e17db70b"
    );
    assert_eq!(fd.common.scale_bits, 0x4014000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x3d113b86ea20ae5d);
    assert_eq!(fd.common.initial_max_norm_bits, 0x3ff13b86ea20ae5d);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 2);
    assert_eq!(fr.common.reserved_work, 3172);
    assert_eq!(fr.common.requested_bytes, [64, 32, 32]);
    assert_eq!(fr.common.actual_capacity_bytes, [64, 32, 32]);
    assert_eq!(fd.common.factor_capacity_bytes, [64, 32, 32]);
    assert_eq!(after.work_spent - before.work_spent, 3172);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 128);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 99);
    assert_eq!(fr.common.counts.factor_hash_bytes, 253);
    assert_eq!(fr.common.counts.affine_reads, 16);
    assert_eq!(fr.common.counts.tail_zero_words, 1);
    assert_eq!(fr.common.counts.polls, 52);
    assert_eq!(
        raw(f.words()).as_slice(),
        &[
            0xbff13b86ea20ae5d,
            0x3fe5aa4107748fea,
            0xbfc7c4dd663ebb88,
            0xbff00b48a503f1c8,
            0x3fc7c4dd663ebb88,
            0x3ff00b48a503f1c8,
            0xbfd303e451cbc938,
            0xbfe7c4dd663ebb86
        ]
    );
    assert_eq!(
        raw(f.tau()).as_slice(),
        &[
            0x3ff5f137598faee2,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(f.permutation(), &[2, 1, 0, 3]);
    assert_eq!(
        fr.common.counts.arithmetic.norm_add, 11,
        "arithmetic.norm_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_divide, 11,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_rescale, 7,
        "arithmetic.norm_rescale"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_sqrt, 7,
        "arithmetic.norm_sqrt"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_square, 11,
        "arithmetic.norm_square"
    );
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 8,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_dot_add, 3,
        "arithmetic.reflector_dot_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_dot_product, 3,
        "arithmetic.reflector_dot_product"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_gamma, 3,
        "arithmetic.reflector_gamma"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_head_subtract, 3,
        "arithmetic.reflector_head_subtract"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tail_divide, 1,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tail_product, 3,
        "arithmetic.reflector_tail_product"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tail_subtract, 3,
        "arithmetic.reflector_tail_subtract"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tau_ratio, 1,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tau_subtract, 1,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_v0, 1,
        "arithmetic.reflector_v0"
    );
    assert_eq!(fr.common.counts.candidate_norms, 7, "candidate_norms");
    assert_eq!(
        fr.common.counts.full_column_swap_pairs, 2,
        "full_column_swap_pairs"
    );
    assert_eq!(
        fr.common.counts.identity_applications_skipped, 2,
        "identity_applications_skipped"
    );
    assert_eq!(
        fr.common.counts.identity_reflectors, 1,
        "identity_reflectors"
    );
    assert_eq!(
        fr.common.counts.nontrivial_reflectors, 1,
        "nontrivial_reflectors"
    );
    assert_eq!(fr.common.counts.norm_calls, 7, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 11, "norm_max_words");
    assert_eq!(fr.common.counts.norm_scaled_words, 11, "norm_scaled_words");
    assert_eq!(
        fr.common.counts.normalization_attempts, 8,
        "normalization_attempts"
    );
    assert_eq!(fr.common.counts.normalized_words, 8, "normalized_words");
    assert_eq!(fr.common.counts.owner_scan_words, 8, "owner_scan_words");
    assert_eq!(fr.common.counts.permutation_swaps, 1, "permutation_swaps");
    assert_eq!(fr.common.counts.pivot_comparisons, 5, "pivot_comparisons");
    assert_eq!(fr.common.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(
        fr.common.counts.reflector_applications, 3,
        "reflector_applications"
    );
    assert_eq!(
        fr.common.counts.visible_scale_words, 8,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 2, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 2924);
    assert_eq!(cr.view_counts.stored_reads, 14);
    assert_eq!(cr.view_counts.implicit_zero_reads, 2);
    assert_eq!(after.work_spent - before.work_spent, 2924);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 96);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes, 64);
    assert_eq!((sd.m, sd.n), (4, 2));
    assert_eq!(
        hex(&sd.source_digest),
        "e55b2b79c12421668d61f69ce773f2ae2b4daf4bfef5f38a468f8b8374f7548e"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "4a95c4a3de13e081b93c82f3c73a221bcb6a5caa456440fc7edf0f9e418ad89c"
    );
    assert_eq!(sd.scale_bits, 0x3ff13b86ea20ae5d);
    assert_eq!(sd.rank_threshold_bits, 0x3d17c8247711ded9);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff7c8247711ded9);
    assert_eq!(sc.reserved_work, 2924);
    assert_eq!(sc.requested_bytes, [64, 16, 16]);
    assert_eq!(sc.actual_capacity_bytes, [64, 16, 16]);
    assert_eq!(sd.factor_capacity_bytes, [64, 16, 16]);
    assert_eq!(sc.counts.source_hash_bytes, 171);
    assert_eq!(sc.counts.factor_hash_bytes, 180);
    assert_eq!(sc.counts.affine_reads, 16);
    assert_eq!(sc.counts.owner_scan_words, 8);
    assert_eq!(sc.counts.tail_zero_words, 5);
    assert_eq!(sc.counts.polls, 35);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0xbff7c8247711ded9,
            0xbfe40b5739a4f82f,
            0x3fe40b5739a4f82f,
            0xbfddb1fc7b5336c8,
            0xbfd603f490656ad0,
            0x3ff0231f2b7fc7c1,
            0xbfd773a8696e475a,
            0x3fd753e8801282bf
        ]
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[0x3ff0000000000000, 0x3ff940fed14fd8bb]
    );
    assert_eq!(cod.permutation().unwrap(), &[1, 0]);
    assert_eq!(sc.counts.arithmetic.norm_add, 11, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 11,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 3,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 3, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 11,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 8,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_add, 3,
        "arithmetic.reflector_dot_add"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_product, 3,
        "arithmetic.reflector_dot_product"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_gamma, 1,
        "arithmetic.reflector_gamma"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_head_subtract, 1,
        "arithmetic.reflector_head_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_divide, 5,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_product, 3,
        "arithmetic.reflector_tail_product"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_subtract, 3,
        "arithmetic.reflector_tail_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_ratio, 2,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_subtract, 2,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_v0, 2,
        "arithmetic.reflector_v0"
    );
    assert_eq!(sc.counts.candidate_norms, 3, "candidate_norms");
    assert_eq!(
        sc.counts.full_column_swap_pairs, 4,
        "full_column_swap_pairs"
    );
    assert_eq!(sc.counts.nontrivial_reflectors, 2, "nontrivial_reflectors");
    assert_eq!(sc.counts.norm_calls, 3, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 11, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 11, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 8,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 8, "normalized_words");
    assert_eq!(sc.counts.permutation_swaps, 1, "permutation_swaps");
    assert_eq!(sc.counts.pivot_comparisons, 1, "pivot_comparisons");
    assert_eq!(sc.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(
        sc.counts.reflector_applications, 1,
        "reflector_applications"
    );
    assert_eq!(sc.counts.visible_scale_words, 8, "visible_scale_words");
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x4000000000000000,
                    0x4008000000000000,
                    0xbff0000000000000,
                    0x4010000000000000,
                ]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [2, 2]);
        assert_eq!(sr.common.output_shape, [4, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [32, 64, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [32, 64, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 32);
        assert_eq!(sr.common.reserved_work, 2279);
        assert_eq!(after.work_spent - before.work_spent, 2279);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 80);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 320);
        assert_eq!(sr.common.counts.polls, 47);
        assert_eq!(sr.common.counts.affine_reads, 4);
        assert_eq!(sr.common.counts.output_init_words, 8);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 8);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 8);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000, 0x0000000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0xbfa0410410410400,
                0x3fa04104104103f8,
                0x3fe39b39b39b39b0,
                0x3fbd41d41d41d40e,
                0x3fcc1b1706c5c1ba,
                0xbfcc1b1706c5c1bc,
                0x3fe6ca174c1f6c9e,
                0xbfad41d41d41d448
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 8,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 12,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 12,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 6,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 6,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 12,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 12,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 2,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_zero_returns, 2, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 4,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 4, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 4, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 6,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 8, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 8, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 2,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 4,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 2,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 4,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 4,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 4, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 4,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 4, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 4);
        println!(
            "rect COD actual 2x4, rank 2, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x0000000000000000,
                    0x3ff0000000000000,
                    0x4010000000000000,
                    0xc008000000000000,
                ]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [2, 2]);
        assert_eq!(sr.common.output_shape, [4, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [32, 64, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [32, 64, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 32);
        assert_eq!(sr.common.reserved_work, 2279);
        assert_eq!(after.work_spent - before.work_spent, 2279);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 80);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 320);
        assert_eq!(sr.common.counts.polls, 47);
        assert_eq!(sr.common.counts.affine_reads, 4);
        assert_eq!(sr.common.counts.output_init_words, 8);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 8);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 8);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000, 0x0000000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3fa2f684bda12f6c,
                0xbfa2f684bda12f70,
                0x3fc7b425ed097b3e,
                0xbc90000000000000,
                0xbfd965965965965b,
                0x3fd965965965965b,
                0xbfdc3dc3dc3dc3d6,
                0x3fcd41d41d41d41e
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 8,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 12,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 12,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 6,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 6,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 12,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 12,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 2,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_zero_returns, 2, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 4,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 4, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 4, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 6,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 8, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 8, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 2,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 4,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 2,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 4,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 4,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 4, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 4,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 4, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 4);
        println!(
            "rect COD actual 2x4, rank 2, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_wide_3x5_exact_dependent() {
    let (ctx, limits) = context(168);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x3ff0000000000000,
                0x0000000000000000,
                0x4000000000000000,
                0x0000000000000000,
                0x3ff0000000000000,
                0x0000000000000000,
                0x4000000000000000,
                0x4000000000000000,
                0x4010000000000000,
                0xbff0000000000000,
                0x4000000000000000,
                0xc000000000000000,
                0x4008000000000000,
                0xbff0000000000000,
                0x4018000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job.factor_native_dense_qr_ranked_v2(&a, 3, 5, &NO).unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 2);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::Threshold);
    assert_eq!(fd.rank.original_scale_bits, 0x4018000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, Some(0x3c80000000000000));
    assert_eq!(fd.common.m, 3);
    assert_eq!(fd.common.n, 5);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "4397978df10a3ff72c148f3722cf4525ade27113db72fadca8a13decf19e1ec7"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "fb249827eb9077d9d488235ff692dad0035039d54ad0207c23c2a77ab5c4255e"
    );
    assert_eq!(fd.common.scale_bits, 0x4018000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x3d169b9697b3581d);
    assert_eq!(fd.common.initial_max_norm_bits, 0x3ff2161212f5e017);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 3);
    assert_eq!(fr.common.reserved_work, 3991);
    assert_eq!(fr.common.requested_bytes, [120, 40, 40]);
    assert_eq!(fr.common.actual_capacity_bytes, [120, 40, 40]);
    assert_eq!(fd.common.factor_capacity_bytes, [120, 40, 40]);
    assert_eq!(after.work_spent - before.work_spent, 3991);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 200);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 155);
    assert_eq!(fr.common.counts.factor_hash_bytes, 325);
    assert_eq!(fr.common.counts.affine_reads, 30);
    assert_eq!(fr.common.counts.tail_zero_words, 3);
    assert_eq!(fr.common.counts.polls, 77);
    assert_eq!(
        raw(f.words()).as_slice(),
        &[
            0xbff2161212f5e017,
            0xbfba2b6d2a469874,
            0x3fe3a091dfb4f257,
            0xbfe6049b91845eb8,
            0xbfdc2231702484bf,
            0x3fa774b9b077451c,
            0x3f9929d65d2990d2,
            0xbfc519a5141b638f,
            0xbc6c000000000000,
            0x3fdabc73c2fc29e0,
            0xbfd1955ee616d2f7,
            0xbc80000000000000,
            0xbfd79738f756f7c4,
            0xbfac2231702484bf,
            0x3c80000000000000
        ]
    );
    assert_eq!(
        raw(f.tau()).as_slice(),
        &[
            0x3ff713c44a33b0bb,
            0x3fffeed7c3305d84,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(f.permutation(), &[4, 2, 1, 3, 0]);
    assert_eq!(
        fr.common.counts.arithmetic.norm_add, 26,
        "arithmetic.norm_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_divide, 26,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_rescale, 12,
        "arithmetic.norm_rescale"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_sqrt, 12,
        "arithmetic.norm_sqrt"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_square, 26,
        "arithmetic.norm_square"
    );
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 15,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_dot_add, 11,
        "arithmetic.reflector_dot_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_dot_product, 11,
        "arithmetic.reflector_dot_product"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_gamma, 7,
        "arithmetic.reflector_gamma"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_head_subtract, 7,
        "arithmetic.reflector_head_subtract"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tail_divide, 3,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tail_product, 11,
        "arithmetic.reflector_tail_product"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tail_subtract, 11,
        "arithmetic.reflector_tail_subtract"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tau_ratio, 2,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tau_subtract, 2,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_v0, 2,
        "arithmetic.reflector_v0"
    );
    assert_eq!(fr.common.counts.candidate_norms, 12, "candidate_norms");
    assert_eq!(
        fr.common.counts.full_column_swap_pairs, 6,
        "full_column_swap_pairs"
    );
    assert_eq!(
        fr.common.counts.nontrivial_reflectors, 2,
        "nontrivial_reflectors"
    );
    assert_eq!(fr.common.counts.norm_calls, 12, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 26, "norm_max_words");
    assert_eq!(fr.common.counts.norm_scaled_words, 26, "norm_scaled_words");
    assert_eq!(
        fr.common.counts.normalization_attempts, 15,
        "normalization_attempts"
    );
    assert_eq!(fr.common.counts.normalized_words, 15, "normalized_words");
    assert_eq!(fr.common.counts.owner_scan_words, 15, "owner_scan_words");
    assert_eq!(fr.common.counts.permutation_swaps, 2, "permutation_swaps");
    assert_eq!(fr.common.counts.pivot_comparisons, 9, "pivot_comparisons");
    assert_eq!(fr.common.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(
        fr.common.counts.reflector_applications, 7,
        "reflector_applications"
    );
    assert_eq!(
        fr.common.counts.visible_scale_words, 15,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 2, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 3187);
    assert_eq!(cr.view_counts.stored_reads, 18);
    assert_eq!(cr.view_counts.implicit_zero_reads, 2);
    assert_eq!(after.work_spent - before.work_spent, 3187);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 112);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes, 120);
    assert_eq!((sd.m, sd.n), (5, 2));
    assert_eq!(
        hex(&sd.source_digest),
        "beb7e33377873c0b807076cce696063183458b7ff8de28ee56e9ad0bb8e6252c"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "a18dbd7480dc3a00dfc439f23a61c584b86850c363add2aff0731f9887c8532d"
    );
    assert_eq!(sd.scale_bits, 0x3ff2161212f5e017);
    assert_eq!(sd.rank_threshold_bits, 0x3d1968675416695e);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff45385dcdebab2);
    assert_eq!(sc.reserved_work, 3187);
    assert_eq!(sc.requested_bytes, [80, 16, 16]);
    assert_eq!(sc.actual_capacity_bytes, [80, 16, 16]);
    assert_eq!(sd.factor_capacity_bytes, [80, 16, 16]);
    assert_eq!(sc.counts.source_hash_bytes, 187);
    assert_eq!(sc.counts.factor_hash_bytes, 196);
    assert_eq!(sc.counts.affine_reads, 20);
    assert_eq!(sc.counts.owner_scan_words, 15);
    assert_eq!(sc.counts.tail_zero_words, 7);
    assert_eq!(sc.counts.polls, 34);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0x3ff45385dcdebab2,
            0x3fd12893cdbf7190,
            0xbf839c16a1ff5d37,
            0xbfc4d5d80c1f530b,
            0x3fc2625537df6763,
            0x3fc013d78fe0443e,
            0x3fdde47d37f43fd2,
            0x3fc6e3517e2613ce,
            0x3fd48234fe3f79e1,
            0x3fa308e3ff34cf65
        ]
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[0x3ffc98340f1d62aa, 0x3ffc2affabc3c3db]
    );
    assert_eq!(cod.permutation().unwrap(), &[0, 1]);
    assert_eq!(sc.counts.arithmetic.norm_add, 14, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 14,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 3,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 3, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 14,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 10,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_add, 4,
        "arithmetic.reflector_dot_add"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_product, 4,
        "arithmetic.reflector_dot_product"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_gamma, 1,
        "arithmetic.reflector_gamma"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_head_subtract, 1,
        "arithmetic.reflector_head_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_divide, 7,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_product, 4,
        "arithmetic.reflector_tail_product"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_subtract, 4,
        "arithmetic.reflector_tail_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_ratio, 2,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_subtract, 2,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_v0, 2,
        "arithmetic.reflector_v0"
    );
    assert_eq!(sc.counts.candidate_norms, 3, "candidate_norms");
    assert_eq!(sc.counts.nontrivial_reflectors, 2, "nontrivial_reflectors");
    assert_eq!(sc.counts.norm_calls, 3, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 14, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 14, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 10,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 10, "normalized_words");
    assert_eq!(sc.counts.pivot_comparisons, 1, "pivot_comparisons");
    assert_eq!(sc.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(
        sc.counts.reflector_applications, 1,
        "reflector_applications"
    );
    assert_eq!(sc.counts.visible_scale_words, 10, "visible_scale_words");
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x3ff0000000000000,
                    0x4000000000000000,
                    0x4008000000000000,
                    0x0000000000000000,
                    0xbff0000000000000,
                    0x0000000000000000,
                ]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [3, 2]);
        assert_eq!(sr.common.output_shape, [5, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [40, 80, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [40, 80, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 40);
        assert_eq!(sr.common.reserved_work, 2481);
        assert_eq!(after.work_spent - before.work_spent, 2481);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 96);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 480);
        assert_eq!(sr.common.counts.polls, 55);
        assert_eq!(sr.common.counts.affine_reads, 6);
        assert_eq!(sr.common.counts.output_init_words, 10);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 10);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 10);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x3fdc9f25c5bfedd8, 0x3c95000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3fbb7d6c3dda338a,
                0x3fcaf9789cb14f5e,
                0x3fe45c175dcf3492,
                0x3fd41a1d8d3ac27b,
                0x3fbc8553802bfbe0,
                0xbf7b7d6c3dda3390,
                0xbfb9c59579fc9051,
                0xbfcb7d6c3dda338a,
                0xbfc8e9aa180dbeb4,
                0x3fb49e112e63a6a9
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 2,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 2,
            "arithmetic.norm_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_rescale, 2,
            "arithmetic.norm_rescale"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_sqrt, 2,
            "arithmetic.norm_sqrt"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_square, 2,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 10,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 20,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 20,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 8,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 8,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 20,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 20,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_max_words, 2, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 2, "norm_scaled_words");
        assert_eq!(
            sr.common.counts.normalization_attempts, 6,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 6, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 6, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 8,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 10, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 10, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 2,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 4,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 2,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 4,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 4,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 4, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 4,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 4, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 4);
        println!(
            "rect COD actual 3x5, rank 2, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_wide_threshold_equal() {
    let (ctx, limits) = context(144);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x3ff0000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x3ff0000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x3d14000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job.factor_native_dense_qr_ranked_v2(&a, 3, 5, &NO).unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 2);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::Threshold);
    assert_eq!(fd.rank.original_scale_bits, 0x3ff0000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, Some(0x3d14000000000000));
    assert_eq!(fd.common.m, 3);
    assert_eq!(fd.common.n, 5);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "8d413041708e9211f52be46c45fe4c8348c9f1f74b972d23f09507985fcdf357"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "2123ff22ce45b62fbf78cb50648c3b12d17863b31824816a7665a325dc2dba09"
    );
    assert_eq!(fd.common.scale_bits, 0x3ff0000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x3d14000000000000);
    assert_eq!(fd.common.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 3);
    assert_eq!(fr.common.reserved_work, 3991);
    assert_eq!(fr.common.requested_bytes, [120, 40, 40]);
    assert_eq!(fr.common.actual_capacity_bytes, [120, 40, 40]);
    assert_eq!(fd.common.factor_capacity_bytes, [120, 40, 40]);
    assert_eq!(after.work_spent - before.work_spent, 3991);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 200);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 155);
    assert_eq!(fr.common.counts.factor_hash_bytes, 325);
    assert_eq!(fr.common.counts.affine_reads, 30);
    assert_eq!(fr.common.counts.tail_zero_words, 3);
    assert_eq!(fr.common.counts.polls, 53);
    assert_eq!(
        raw(f.words()).as_slice(),
        &[
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3d14000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(
        raw(f.tau()).as_slice(),
        &[
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(f.permutation(), &[0, 1, 2, 3, 4]);
    assert_eq!(
        fr.common.counts.arithmetic.norm_add, 14,
        "arithmetic.norm_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_divide, 14,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_rescale, 6,
        "arithmetic.norm_rescale"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_sqrt, 6,
        "arithmetic.norm_sqrt"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_square, 14,
        "arithmetic.norm_square"
    );
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 15,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(fr.common.counts.candidate_norms, 12, "candidate_norms");
    assert_eq!(
        fr.common.counts.identity_applications_skipped, 7,
        "identity_applications_skipped"
    );
    assert_eq!(
        fr.common.counts.identity_reflectors, 2,
        "identity_reflectors"
    );
    assert_eq!(fr.common.counts.norm_calls, 12, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 26, "norm_max_words");
    assert_eq!(fr.common.counts.norm_scaled_words, 14, "norm_scaled_words");
    assert_eq!(fr.common.counts.norm_zero_returns, 6, "norm_zero_returns");
    assert_eq!(
        fr.common.counts.normalization_attempts, 15,
        "normalization_attempts"
    );
    assert_eq!(fr.common.counts.normalized_words, 15, "normalized_words");
    assert_eq!(fr.common.counts.owner_scan_words, 15, "owner_scan_words");
    assert_eq!(fr.common.counts.pivot_comparisons, 9, "pivot_comparisons");
    assert_eq!(fr.common.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(
        fr.common.counts.visible_scale_words, 15,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 2, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 3187);
    assert_eq!(cr.view_counts.stored_reads, 18);
    assert_eq!(cr.view_counts.implicit_zero_reads, 2);
    assert_eq!(after.work_spent - before.work_spent, 3187);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 112);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes, 120);
    assert_eq!((sd.m, sd.n), (5, 2));
    assert_eq!(
        hex(&sd.source_digest),
        "bb0db21e72d9dffb9ab8b6d659a71c9c4e0d575a6265f762547553365b324167"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "390c5ac4892c79d4917338ba92d7f652d6a64efa4a6e43e6be6a19fb1ded284a"
    );
    assert_eq!(sd.scale_bits, 0x3ff0000000000000);
    assert_eq!(sd.rank_threshold_bits, 0x3d14000000000000);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(sc.reserved_work, 3187);
    assert_eq!(sc.requested_bytes, [80, 16, 16]);
    assert_eq!(sc.actual_capacity_bytes, [80, 16, 16]);
    assert_eq!(sd.factor_capacity_bytes, [80, 16, 16]);
    assert_eq!(sc.counts.source_hash_bytes, 187);
    assert_eq!(sc.counts.factor_hash_bytes, 196);
    assert_eq!(sc.counts.affine_reads, 20);
    assert_eq!(sc.counts.owner_scan_words, 15);
    assert_eq!(sc.counts.tail_zero_words, 7);
    assert_eq!(sc.counts.polls, 30);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[0x0000000000000000, 0x0000000000000000]
    );
    assert_eq!(cod.permutation().unwrap(), &[0, 1]);
    assert_eq!(sc.counts.arithmetic.norm_add, 14, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 14,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 3,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 3, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 14,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 10,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(sc.counts.candidate_norms, 3, "candidate_norms");
    assert_eq!(
        sc.counts.identity_applications_skipped, 1,
        "identity_applications_skipped"
    );
    assert_eq!(sc.counts.identity_reflectors, 2, "identity_reflectors");
    assert_eq!(sc.counts.norm_calls, 3, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 14, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 14, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 10,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 10, "normalized_words");
    assert_eq!(sc.counts.pivot_comparisons, 1, "pivot_comparisons");
    assert_eq!(sc.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(sc.counts.visible_scale_words, 10, "visible_scale_words");
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(
                &from_raw(&[0x3ff0000000000000, 0x3ff0000000000000, 0x3ff0000000000000]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 1, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [3, 1]);
        assert_eq!(sr.common.output_shape, [5, 1]);
        assert_eq!(sr.common.residual_shape, [1, 1]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [40, 40, 8]);
        assert_eq!(sr.common.actual_capacity_bytes, [40, 40, 8]);
        assert_eq!(sr.common.scratch_capacity_bytes, 40);
        assert_eq!(sr.common.reserved_work, 2205);
        assert_eq!(after.work_spent - before.work_spent, 2205);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 48);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 456);
        assert_eq!(sr.common.counts.polls, 24);
        assert_eq!(sr.common.counts.affine_reads, 3);
        assert_eq!(sr.common.counts.output_init_words, 5);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 5);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 1);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 5);
        assert_eq!(sr.common.counts.staged_columns, 1);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x3ff0000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3ff0000000000000,
                0x3ff0000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 1,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 1,
            "arithmetic.norm_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_rescale, 1,
            "arithmetic.norm_rescale"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_sqrt, 1,
            "arithmetic.norm_sqrt"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_square, 1,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 5,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 1,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 4,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 1, "norm_calls");
        assert_eq!(sr.common.counts.norm_max_words, 1, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 1, "norm_scaled_words");
        assert_eq!(
            sr.common.counts.normalization_attempts, 3,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 3, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 3, "owner_scan_words");
        assert_eq!(sr.cod_counts.cod_scatter_words, 5, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 5, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 1,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 2,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 2,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 1,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 2,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 2,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 2, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 0,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 2, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 2,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 2);
        println!(
            "rect COD actual 3x5, rank 2, RHS 1, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_wide_threshold_nextup() {
    let (ctx, limits) = context(144);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x3ff0000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x3ff0000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x3d14000000000001,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job.factor_native_dense_qr_ranked_v2(&a, 3, 5, &NO).unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 3);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::FullRowRank);
    assert_eq!(fd.rank.original_scale_bits, 0x3ff0000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, None);
    assert_eq!(fd.common.m, 3);
    assert_eq!(fd.common.n, 5);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "7e998382c0961efabaf9f013cf9aebfc4db88997bc23a7331d830e26544d064b"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "3e536c659c8e362ef311e3aa3c57a644059ee7d0ccc1eb7563c7ed310598342e"
    );
    assert_eq!(fd.common.scale_bits, 0x3ff0000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x3d14000000000000);
    assert_eq!(fd.common.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 2);
    assert_eq!(fr.common.reserved_work, 3991);
    assert_eq!(fr.common.requested_bytes, [120, 40, 40]);
    assert_eq!(fr.common.actual_capacity_bytes, [120, 40, 40]);
    assert_eq!(fd.common.factor_capacity_bytes, [120, 40, 40]);
    assert_eq!(after.work_spent - before.work_spent, 3991);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 200);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 155);
    assert_eq!(fr.common.counts.factor_hash_bytes, 325);
    assert_eq!(fr.common.counts.affine_reads, 30);
    assert_eq!(fr.common.counts.tail_zero_words, 3);
    assert_eq!(fr.common.counts.polls, 54);
    assert_eq!(
        raw(f.words()).as_slice(),
        &[
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3d14000000000001,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(
        raw(f.tau()).as_slice(),
        &[
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(f.permutation(), &[0, 1, 2, 3, 4]);
    assert_eq!(
        fr.common.counts.arithmetic.norm_add, 14,
        "arithmetic.norm_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_divide, 14,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_rescale, 6,
        "arithmetic.norm_rescale"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_sqrt, 6,
        "arithmetic.norm_sqrt"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_square, 14,
        "arithmetic.norm_square"
    );
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 15,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(fr.common.counts.candidate_norms, 12, "candidate_norms");
    assert_eq!(
        fr.common.counts.identity_applications_skipped, 9,
        "identity_applications_skipped"
    );
    assert_eq!(
        fr.common.counts.identity_reflectors, 3,
        "identity_reflectors"
    );
    assert_eq!(fr.common.counts.norm_calls, 12, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 26, "norm_max_words");
    assert_eq!(fr.common.counts.norm_scaled_words, 14, "norm_scaled_words");
    assert_eq!(fr.common.counts.norm_zero_returns, 6, "norm_zero_returns");
    assert_eq!(
        fr.common.counts.normalization_attempts, 15,
        "normalization_attempts"
    );
    assert_eq!(fr.common.counts.normalized_words, 15, "normalized_words");
    assert_eq!(fr.common.counts.owner_scan_words, 15, "owner_scan_words");
    assert_eq!(fr.common.counts.pivot_comparisons, 9, "pivot_comparisons");
    assert_eq!(fr.common.counts.pivots_completed, 3, "pivots_completed");
    assert_eq!(
        fr.common.counts.visible_scale_words, 15,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 3, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 3789);
    assert_eq!(cr.view_counts.stored_reads, 24);
    assert_eq!(cr.view_counts.implicit_zero_reads, 6);
    assert_eq!(after.work_spent - before.work_spent, 3789);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 168);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes, 120);
    assert_eq!((sd.m, sd.n), (5, 3));
    assert_eq!(
        hex(&sd.source_digest),
        "e9cde3d88b42ae10d62a1c8bc4a2c9e42fb1f0cb4982a22aa1731f80b5d00c30"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "be5e8b90d974c13d6602eb73a8b8ec6bf397f7f9267f93b875471177a2384605"
    );
    assert_eq!(sd.scale_bits, 0x3ff0000000000000);
    assert_eq!(sd.rank_threshold_bits, 0x3d14000000000000);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(sc.reserved_work, 3789);
    assert_eq!(sc.requested_bytes, [120, 24, 24]);
    assert_eq!(sc.actual_capacity_bytes, [120, 24, 24]);
    assert_eq!(sd.factor_capacity_bytes, [120, 24, 24]);
    assert_eq!(sc.counts.source_hash_bytes, 227);
    assert_eq!(sc.counts.factor_hash_bytes, 252);
    assert_eq!(sc.counts.affine_reads, 30);
    assert_eq!(sc.counts.owner_scan_words, 15);
    assert_eq!(sc.counts.tail_zero_words, 9);
    assert_eq!(sc.counts.polls, 42);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3d14000000000001,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[0x0000000000000000, 0x0000000000000000, 0x0000000000000000]
    );
    assert_eq!(cod.permutation().unwrap(), &[0, 1, 2]);
    assert_eq!(sc.counts.arithmetic.norm_add, 26, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 26,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 6,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 6, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 26,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 15,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(sc.counts.candidate_norms, 6, "candidate_norms");
    assert_eq!(
        sc.counts.identity_applications_skipped, 3,
        "identity_applications_skipped"
    );
    assert_eq!(sc.counts.identity_reflectors, 3, "identity_reflectors");
    assert_eq!(sc.counts.norm_calls, 6, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 26, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 26, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 15,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 15, "normalized_words");
    assert_eq!(sc.counts.pivot_comparisons, 3, "pivot_comparisons");
    assert_eq!(sc.counts.pivots_completed, 3, "pivots_completed");
    assert_eq!(sc.counts.visible_scale_words, 15, "visible_scale_words");
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(
                &from_raw(&[0x3ff0000000000000, 0x3ff0000000000000, 0x3d14000000000001]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 1, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [3, 1]);
        assert_eq!(sr.common.output_shape, [5, 1]);
        assert_eq!(sr.common.residual_shape, [1, 1]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [40, 40, 8]);
        assert_eq!(sr.common.actual_capacity_bytes, [40, 40, 8]);
        assert_eq!(sr.common.scratch_capacity_bytes, 40);
        assert_eq!(sr.common.reserved_work, 2256);
        assert_eq!(after.work_spent - before.work_spent, 2256);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 48);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 512);
        assert_eq!(sr.common.counts.polls, 26);
        assert_eq!(sr.common.counts.affine_reads, 3);
        assert_eq!(sr.common.counts.output_init_words, 5);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 5);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 1);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 5);
        assert_eq!(sr.common.counts.staged_columns, 1);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3ff0000000000000,
                0x3ff0000000000000,
                0x3ff0000000000000,
                0x0000000000000000,
                0x0000000000000000
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 6,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 1,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 6,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 1, "norm_calls");
        assert_eq!(sr.common.counts.norm_zero_returns, 1, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 3,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 3, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 3, "owner_scan_words");
        assert_eq!(sr.cod_counts.cod_scatter_words, 5, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 5, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 3,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 3,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 3,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 3,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 3,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 3,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 3, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 0,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 3, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 3,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 3);
        println!(
            "rect COD actual 3x5, rank 3, RHS 1, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_wide_rank0_signed_zero() {
    let (ctx, limits) = context(112);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x0000000000000000,
                0x8000000000000000,
                0x0000000000000000,
                0x8000000000000000,
                0x0000000000000000,
                0x8000000000000000,
                0x0000000000000000,
                0x8000000000000000,
                0x0000000000000000,
                0x8000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job.factor_native_dense_qr_ranked_v2(&a, 2, 5, &NO).unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 0);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::ZeroScale);
    assert_eq!(fd.rank.original_scale_bits, 0x0000000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, Some(0x0000000000000000));
    assert_eq!(fd.common.m, 2);
    assert_eq!(fd.common.n, 5);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "fb6444c92eb101b2f6c15c6d29f0c891786898a3ec4f41b001521747bc5f0bc0"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "97958d833bbf759a04e70f13dfc020105d373ae3b57574293d2ba901291d06c2"
    );
    assert_eq!(fd.common.scale_bits, 0x3ff0000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x0000000000000000);
    assert_eq!(fd.common.initial_max_norm_bits, 0x0000000000000000);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 5);
    assert_eq!(fr.common.reserved_work, 3404);
    assert_eq!(fr.common.requested_bytes, [80, 40, 40]);
    assert_eq!(fr.common.actual_capacity_bytes, [80, 40, 40]);
    assert_eq!(fd.common.factor_capacity_bytes, [80, 40, 40]);
    assert_eq!(after.work_spent - before.work_spent, 3404);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 160);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 115);
    assert_eq!(fr.common.counts.factor_hash_bytes, 285);
    assert_eq!(fr.common.counts.affine_reads, 20);
    assert_eq!(fr.common.counts.tail_zero_words, 0);
    assert_eq!(fr.common.counts.polls, 34);
    assert_eq!(
        raw(f.words()).as_slice(),
        &[
            0x0000000000000000,
            0x8000000000000000,
            0x0000000000000000,
            0x8000000000000000,
            0x0000000000000000,
            0x8000000000000000,
            0x0000000000000000,
            0x8000000000000000,
            0x0000000000000000,
            0x8000000000000000
        ]
    );
    assert_eq!(
        raw(f.tau()).as_slice(),
        &[
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(f.permutation(), &[0, 1, 2, 3, 4]);
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 10,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(fr.common.counts.candidate_norms, 5, "candidate_norms");
    assert_eq!(fr.common.counts.norm_calls, 5, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 10, "norm_max_words");
    assert_eq!(fr.common.counts.norm_zero_returns, 5, "norm_zero_returns");
    assert_eq!(
        fr.common.counts.normalization_attempts, 10,
        "normalization_attempts"
    );
    assert_eq!(fr.common.counts.normalized_words, 10, "normalized_words");
    assert_eq!(fr.common.counts.owner_scan_words, 10, "owner_scan_words");
    assert_eq!(fr.common.counts.pivot_comparisons, 4, "pivot_comparisons");
    assert_eq!(
        fr.common.counts.visible_scale_words, 10,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 0, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 64);
    assert_eq!(cr.view_counts.stored_reads, 0);
    assert_eq!(cr.view_counts.implicit_zero_reads, 0);
    assert_eq!(after.work_spent - before.work_spent, 64);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 0);
    assert_eq!(after.live_owners - before.live_owners, 0);
    assert_eq!(after.committed_bytes - before.committed_bytes, 0);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert!(cd.secondary.is_none() && cr.secondary.is_none());
    assert!(cod.words().is_none() && cod.tau().is_none() && cod.permutation().is_none());
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x4008000000000000,
                    0x4010000000000000,
                    0x0000000000000000,
                    0xc000000000000000,
                ]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [2, 2]);
        assert_eq!(sr.common.output_shape, [5, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [16, 80, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [16, 80, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 16);
        assert_eq!(sr.common.reserved_work, 2067);
        assert_eq!(after.work_spent - before.work_spent, 2067);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 96);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 272);
        assert_eq!(sr.common.counts.polls, 19);
        assert_eq!(sr.common.counts.affine_reads, 4);
        assert_eq!(sr.common.counts.output_init_words, 10);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 10);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 0);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x4014000000000000, 0x4000000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 4,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 4,
            "arithmetic.norm_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_rescale, 2,
            "arithmetic.norm_rescale"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_sqrt, 2,
            "arithmetic.norm_sqrt"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_square, 4,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 4,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_max_words, 4, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 4, "norm_scaled_words");
        assert_eq!(
            sr.common.counts.normalization_attempts, 4,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 4, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 4, "owner_scan_words");
        assert_eq!(sr.cod_counts.cod_scatter_words, 0, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 0, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 0,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 0,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 0,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 0,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 0,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 0,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 0, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 0,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 0, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 0);
        println!(
            "rect COD actual 2x5, rank 0, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_wide_1x257_pad() {
    let (ctx, limits) = context(2072);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x3ff0000000000000,
                0xbff0000000000000,
                0x4008000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job
        .factor_native_dense_qr_ranked_v2(&a, 1, 257, &NO)
        .unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 1);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::FullRowRank);
    assert_eq!(fd.rank.original_scale_bits, 0x4008000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, None);
    assert_eq!(fd.common.m, 1);
    assert_eq!(fd.common.n, 257);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "6658e9b5102a9beb614c446db96fe31e31c82c2230efc9d00f2f9dc2a83d232d"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "58d3d4ca4b992d64ec941dbbb1e562ffe7fc3774d3fb27b95ff1feb44e84533a"
    );
    assert_eq!(fd.common.scale_bits, 0x4008000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x3d70100000000000);
    assert_eq!(fd.common.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 256);
    assert_eq!(fr.common.reserved_work, 48797);
    assert_eq!(fr.common.requested_bytes, [2056, 2056, 2056]);
    assert_eq!(fr.common.actual_capacity_bytes, [2056, 2056, 2056]);
    assert_eq!(fd.common.factor_capacity_bytes, [2056, 2056, 2056]);
    assert_eq!(after.work_spent - before.work_spent, 48797);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 6168);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 2091);
    assert_eq!(fr.common.counts.factor_hash_bytes, 6293);
    assert_eq!(fr.common.counts.affine_reads, 514);
    assert_eq!(fr.common.counts.tail_zero_words, 0);
    assert_eq!(fr.common.counts.polls, 1305);
    assert_eq!(
        raw(f.words()).as_slice(),
        &[
            0x3ff0000000000000,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555,
            0xbfd5555555555555,
            0x3fd5555555555555
        ]
    );
    assert_eq!(
        raw(f.tau()).as_slice(),
        &[
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(
        f.permutation(),
        &[
            256, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
            24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45,
            46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67,
            68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89,
            90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108,
            109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125,
            126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142,
            143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
            160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176,
            177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193,
            194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210,
            211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227,
            228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244,
            245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0
        ]
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_add, 257,
        "arithmetic.norm_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_divide, 257,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_rescale, 257,
        "arithmetic.norm_rescale"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_sqrt, 257,
        "arithmetic.norm_sqrt"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_square, 257,
        "arithmetic.norm_square"
    );
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 257,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(fr.common.counts.candidate_norms, 257, "candidate_norms");
    assert_eq!(
        fr.common.counts.full_column_swap_pairs, 1,
        "full_column_swap_pairs"
    );
    assert_eq!(
        fr.common.counts.identity_applications_skipped, 256,
        "identity_applications_skipped"
    );
    assert_eq!(
        fr.common.counts.identity_reflectors, 1,
        "identity_reflectors"
    );
    assert_eq!(fr.common.counts.norm_calls, 257, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 257, "norm_max_words");
    assert_eq!(fr.common.counts.norm_scaled_words, 257, "norm_scaled_words");
    assert_eq!(
        fr.common.counts.normalization_attempts, 257,
        "normalization_attempts"
    );
    assert_eq!(fr.common.counts.normalized_words, 257, "normalized_words");
    assert_eq!(fr.common.counts.owner_scan_words, 257, "owner_scan_words");
    assert_eq!(fr.common.counts.permutation_swaps, 1, "permutation_swaps");
    assert_eq!(fr.common.counts.pivot_comparisons, 256, "pivot_comparisons");
    assert_eq!(fr.common.counts.pivots_completed, 1, "pivots_completed");
    assert_eq!(
        fr.common.counts.visible_scale_words, 257,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 1, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 20406);
    assert_eq!(cr.view_counts.stored_reads, 514);
    assert_eq!(cr.view_counts.implicit_zero_reads, 0);
    assert_eq!(after.work_spent - before.work_spent, 20406);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 2072);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes, 2056);
    assert_eq!((sd.m, sd.n), (257, 1));
    assert_eq!(
        hex(&sd.source_digest),
        "a33716642c7654e9e51a00f6df5b910c956f6dd2fcff27497b113074eade8d1c"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "8671254d9eb753506eec21a25a45830bf32c8419791ecad97c5f0f3f053ece1a"
    );
    assert_eq!(sd.scale_bits, 0x3ff0000000000000);
    assert_eq!(sd.rank_threshold_bits, 0x3d95ca358d896ba6);
    assert_eq!(sd.initial_max_norm_bits, 0x4015b4810c7ceeb7);
    assert_eq!(sc.reserved_work, 20406);
    assert_eq!(sc.requested_bytes, [2056, 8, 8]);
    assert_eq!(sc.actual_capacity_bytes, [2056, 8, 8]);
    assert_eq!(sd.factor_capacity_bytes, [2056, 8, 8]);
    assert_eq!(sc.counts.source_hash_bytes, 2163);
    assert_eq!(sc.counts.factor_hash_bytes, 2156);
    assert_eq!(sc.counts.affine_reads, 514);
    assert_eq!(sc.counts.owner_scan_words, 257);
    assert_eq!(sc.counts.tail_zero_words, 256);
    assert_eq!(sc.counts.polls, 27);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0xc015b4810c7ceeb7,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629,
            0xbfaa8ec192bb6629,
            0x3faa8ec192bb6629
        ]
    );
    assert_eq!(raw(cod.tau().unwrap()).as_slice(), &[0x3ff2f2d888f117bf]);
    assert_eq!(cod.permutation().unwrap(), &[0]);
    assert_eq!(sc.counts.arithmetic.norm_add, 257, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 257,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 1,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 1, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 257,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 257,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_divide, 256,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_ratio, 1,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_subtract, 1,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_v0, 1,
        "arithmetic.reflector_v0"
    );
    assert_eq!(sc.counts.candidate_norms, 1, "candidate_norms");
    assert_eq!(sc.counts.nontrivial_reflectors, 1, "nontrivial_reflectors");
    assert_eq!(sc.counts.norm_calls, 1, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 257, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 257, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 257,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 257, "normalized_words");
    assert_eq!(sc.counts.pivots_completed, 1, "pivots_completed");
    assert_eq!(sc.counts.visible_scale_words, 257, "visible_scale_words");
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(&from_raw(&[0x3ff0000000000000, 0xc008000000000000]), &NO)
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [1, 2]);
        assert_eq!(sr.common.output_shape, [257, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [2056, 4112, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [2056, 4112, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 2056);
        assert_eq!(sr.common.reserved_work, 27429);
        assert_eq!(after.work_spent - before.work_spent, 27429);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 4128);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 10312);
        assert_eq!(sr.common.counts.polls, 41);
        assert_eq!(sr.common.counts.affine_reads, 2);
        assert_eq!(sr.common.counts.output_init_words, 514);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 514);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 514);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000, 0x0000000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f6ee9c7f8458e1c,
                0xbf6ee9c7f8458e1c,
                0x3f872f55fa342a98,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbf872f55fa342a96,
                0x3f872f55fa342a96,
                0xbfa163807ba71ff4
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 4,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 512,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 512,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 2,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 2,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 512,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 512,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 2,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_zero_returns, 2, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 2,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 2, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 2, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 2,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 514, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 514, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 0,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 2,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 2,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 0,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 2,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 2,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 2, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 2,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 2, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 2);
        println!(
            "rect COD actual 1x257, rank 1, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_old_tall_duplicate() {
    let (ctx, limits) = context(64);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x3ff0000000000000,
                0x0000000000000000,
                0x3ff0000000000000,
                0x0000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job.factor_native_dense_qr_ranked_v2(&a, 2, 2, &NO).unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 1);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::Threshold);
    assert_eq!(fd.rank.original_scale_bits, 0x3ff0000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, Some(0x0000000000000000));
    assert_eq!(fd.common.m, 2);
    assert_eq!(fd.common.n, 2);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "c887ff02892d9f2425186b6a9492a5e768d3dda74f01e87015772a56c4827324"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "6af696c5d35cef0c1411ce513298c45a74da32cc084a583e0ceaf838d73a2523"
    );
    assert_eq!(fd.common.scale_bits, 0x3ff0000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x3d00000000000000);
    assert_eq!(fd.common.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 1);
    assert_eq!(fr.common.reserved_work, 2634);
    assert_eq!(fr.common.requested_bytes, [32, 16, 16]);
    assert_eq!(fr.common.actual_capacity_bytes, [32, 16, 16]);
    assert_eq!(fd.common.factor_capacity_bytes, [32, 16, 16]);
    assert_eq!(after.work_spent - before.work_spent, 2634);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 64);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 67);
    assert_eq!(fr.common.counts.factor_hash_bytes, 189);
    assert_eq!(fr.common.counts.affine_reads, 8);
    assert_eq!(fr.common.counts.tail_zero_words, 1);
    assert_eq!(fr.common.counts.polls, 28);
    assert_eq!(
        raw(f.words()).as_slice(),
        &[
            0x3ff0000000000000,
            0x0000000000000000,
            0x3ff0000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(
        raw(f.tau()).as_slice(),
        &[0x0000000000000000, 0x0000000000000000]
    );
    assert_eq!(f.permutation(), &[0, 1]);
    assert_eq!(
        fr.common.counts.arithmetic.norm_add, 4,
        "arithmetic.norm_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_divide, 4,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_rescale, 2,
        "arithmetic.norm_rescale"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_sqrt, 2,
        "arithmetic.norm_sqrt"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_square, 4,
        "arithmetic.norm_square"
    );
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 4,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(fr.common.counts.candidate_norms, 3, "candidate_norms");
    assert_eq!(
        fr.common.counts.identity_applications_skipped, 1,
        "identity_applications_skipped"
    );
    assert_eq!(
        fr.common.counts.identity_reflectors, 1,
        "identity_reflectors"
    );
    assert_eq!(fr.common.counts.norm_calls, 3, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 5, "norm_max_words");
    assert_eq!(fr.common.counts.norm_scaled_words, 4, "norm_scaled_words");
    assert_eq!(fr.common.counts.norm_zero_returns, 1, "norm_zero_returns");
    assert_eq!(
        fr.common.counts.normalization_attempts, 4,
        "normalization_attempts"
    );
    assert_eq!(fr.common.counts.normalized_words, 4, "normalized_words");
    assert_eq!(fr.common.counts.owner_scan_words, 4, "owner_scan_words");
    assert_eq!(fr.common.counts.pivot_comparisons, 1, "pivot_comparisons");
    assert_eq!(fr.common.counts.pivots_completed, 1, "pivots_completed");
    assert_eq!(
        fr.common.counts.visible_scale_words, 4,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 1, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 2345);
    assert_eq!(cr.view_counts.stored_reads, 4);
    assert_eq!(cr.view_counts.implicit_zero_reads, 0);
    assert_eq!(after.work_spent - before.work_spent, 2345);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 32);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes, 32);
    assert_eq!((sd.m, sd.n), (2, 1));
    assert_eq!(
        hex(&sd.source_digest),
        "d2237bcca1882b56973def811498bc11aca380b6b454f84f227363b871f10aaa"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "ef8b38abea4819f1151a1be91e600630668ba8a1e6972b3ed6e9f9d5e98e2ff8"
    );
    assert_eq!(sd.scale_bits, 0x3ff0000000000000);
    assert_eq!(sd.rank_threshold_bits, 0x3d06a09e667f3bcd);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff6a09e667f3bcd);
    assert_eq!(sc.reserved_work, 2345);
    assert_eq!(sc.requested_bytes, [16, 8, 8]);
    assert_eq!(sc.actual_capacity_bytes, [16, 8, 8]);
    assert_eq!(sd.factor_capacity_bytes, [16, 8, 8]);
    assert_eq!(sc.counts.source_hash_bytes, 123);
    assert_eq!(sc.counts.factor_hash_bytes, 116);
    assert_eq!(sc.counts.affine_reads, 4);
    assert_eq!(sc.counts.owner_scan_words, 4);
    assert_eq!(sc.counts.tail_zero_words, 1);
    assert_eq!(sc.counts.polls, 21);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[0xbff6a09e667f3bcd, 0x3fda827999fcef33]
    );
    assert_eq!(raw(cod.tau().unwrap()).as_slice(), &[0x3ffb504f333f9de6]);
    assert_eq!(cod.permutation().unwrap(), &[0]);
    assert_eq!(sc.counts.arithmetic.norm_add, 2, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 2,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 1,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 1, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 2,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 2,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_divide, 1,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_ratio, 1,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_subtract, 1,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_v0, 1,
        "arithmetic.reflector_v0"
    );
    assert_eq!(sc.counts.candidate_norms, 1, "candidate_norms");
    assert_eq!(sc.counts.nontrivial_reflectors, 1, "nontrivial_reflectors");
    assert_eq!(sc.counts.norm_calls, 1, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 2, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 2, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 2,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 2, "normalized_words");
    assert_eq!(sc.counts.pivots_completed, 1, "pivots_completed");
    assert_eq!(sc.counts.visible_scale_words, 2, "visible_scale_words");
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x3ff0000000000000,
                    0x0000000000000000,
                    0x4000000000000000,
                    0x3ff0000000000000,
                ]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [2, 2]);
        assert_eq!(sr.common.output_shape, [2, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [16, 32, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [16, 32, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 16);
        assert_eq!(sr.common.reserved_work, 1985);
        assert_eq!(after.work_spent - before.work_spent, 1985);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 48);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 160);
        assert_eq!(sr.common.counts.polls, 34);
        assert_eq!(sr.common.counts.affine_reads, 4);
        assert_eq!(sr.common.counts.output_init_words, 4);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 4);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 4);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000, 0x3ff0000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3fe0000000000000,
                0x3fe0000000000000,
                0x3ff0000000000000,
                0x3ff0000000000000
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 1,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 1,
            "arithmetic.norm_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_rescale, 1,
            "arithmetic.norm_rescale"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_sqrt, 1,
            "arithmetic.norm_sqrt"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_square, 1,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 6,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 2,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 2,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 2,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 2,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 2,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 2,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 2,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_max_words, 2, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 1, "norm_scaled_words");
        assert_eq!(sr.common.counts.norm_zero_returns, 1, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 4,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 4, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 4, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 2,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 4, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 4, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 0,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 2,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 2,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 0,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 2,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 2,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 2, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 2,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 2, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 2);
        println!(
            "rect COD actual 2x2, rank 1, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_old_tall_fullcolumn() {
    let (ctx, limits) = context(96);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x4010000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x4000000000000000,
                0x0000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job.factor_native_dense_qr_ranked_v2(&a, 3, 2, &NO).unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 2);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::FullColumnRank);
    assert_eq!(fd.rank.original_scale_bits, 0x4010000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, None);
    assert_eq!(fd.common.m, 3);
    assert_eq!(fd.common.n, 2);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "036f36c6b37d84f34170f592788b71813a909aac6c89297b45a9bd383fced07e"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "2d30b5848f2f74457370e29901c21b35552dafc8c2baec59d5c7f73ae526fa0d"
    );
    assert_eq!(fd.common.scale_bits, 0x4010000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x3d08000000000000);
    assert_eq!(fd.common.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 0);
    assert_eq!(fr.common.reserved_work, 2766);
    assert_eq!(fr.common.requested_bytes, [48, 16, 16]);
    assert_eq!(fr.common.actual_capacity_bytes, [48, 16, 16]);
    assert_eq!(fd.common.factor_capacity_bytes, [48, 16, 16]);
    assert_eq!(after.work_spent - before.work_spent, 2766);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 80);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 83);
    assert_eq!(fr.common.counts.factor_hash_bytes, 205);
    assert_eq!(fr.common.counts.affine_reads, 12);
    assert_eq!(fr.common.counts.tail_zero_words, 3);
    assert_eq!(fr.common.counts.polls, 30);
    assert_eq!(
        raw(f.words()).as_slice(),
        &[
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3fe0000000000000,
            0x0000000000000000
        ]
    );
    assert_eq!(
        raw(f.tau()).as_slice(),
        &[0x0000000000000000, 0x0000000000000000]
    );
    assert_eq!(f.permutation(), &[0, 1]);
    assert_eq!(
        fr.common.counts.arithmetic.norm_add, 8,
        "arithmetic.norm_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_divide, 8,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_rescale, 3,
        "arithmetic.norm_rescale"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_sqrt, 3,
        "arithmetic.norm_sqrt"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_square, 8,
        "arithmetic.norm_square"
    );
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 6,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(fr.common.counts.candidate_norms, 3, "candidate_norms");
    assert_eq!(
        fr.common.counts.identity_applications_skipped, 1,
        "identity_applications_skipped"
    );
    assert_eq!(
        fr.common.counts.identity_reflectors, 2,
        "identity_reflectors"
    );
    assert_eq!(fr.common.counts.norm_calls, 3, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 8, "norm_max_words");
    assert_eq!(fr.common.counts.norm_scaled_words, 8, "norm_scaled_words");
    assert_eq!(
        fr.common.counts.normalization_attempts, 6,
        "normalization_attempts"
    );
    assert_eq!(fr.common.counts.normalized_words, 6, "normalized_words");
    assert_eq!(fr.common.counts.owner_scan_words, 6, "owner_scan_words");
    assert_eq!(fr.common.counts.pivot_comparisons, 1, "pivot_comparisons");
    assert_eq!(fr.common.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(
        fr.common.counts.visible_scale_words, 6,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 2, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 2664);
    assert_eq!(cr.view_counts.stored_reads, 6);
    assert_eq!(cr.view_counts.implicit_zero_reads, 2);
    assert_eq!(after.work_spent - before.work_spent, 2664);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 64);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes, 48);
    assert_eq!((sd.m, sd.n), (2, 2));
    assert_eq!(
        hex(&sd.source_digest),
        "57fe6239807090ef511724417a5450b7fc4beb2a366e88db0230333fcb7a07af"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "aea42dedd5bc3aceaa2778f7f0c79c1f5952fb9d7c904c1930498d825e1965a4"
    );
    assert_eq!(sd.scale_bits, 0x3ff0000000000000);
    assert_eq!(sd.rank_threshold_bits, 0x3d00000000000000);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(sc.reserved_work, 2664);
    assert_eq!(sc.requested_bytes, [32, 16, 16]);
    assert_eq!(sc.actual_capacity_bytes, [32, 16, 16]);
    assert_eq!(sd.factor_capacity_bytes, [32, 16, 16]);
    assert_eq!(sc.counts.source_hash_bytes, 139);
    assert_eq!(sc.counts.factor_hash_bytes, 148);
    assert_eq!(sc.counts.affine_reads, 8);
    assert_eq!(sc.counts.owner_scan_words, 6);
    assert_eq!(sc.counts.tail_zero_words, 1);
    assert_eq!(sc.counts.polls, 29);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3fe0000000000000
        ]
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[0x0000000000000000, 0x0000000000000000]
    );
    assert_eq!(cod.permutation().unwrap(), &[0, 1]);
    assert_eq!(sc.counts.arithmetic.norm_add, 5, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 5,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 3,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 3, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 5,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 4,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(sc.counts.candidate_norms, 3, "candidate_norms");
    assert_eq!(
        sc.counts.identity_applications_skipped, 1,
        "identity_applications_skipped"
    );
    assert_eq!(sc.counts.identity_reflectors, 2, "identity_reflectors");
    assert_eq!(sc.counts.norm_calls, 3, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 5, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 5, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 4,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 4, "normalized_words");
    assert_eq!(sc.counts.pivot_comparisons, 1, "pivot_comparisons");
    assert_eq!(sc.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(sc.counts.visible_scale_words, 4, "visible_scale_words");
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x4010000000000000,
                    0x4000000000000000,
                    0x4008000000000000,
                    0x4020000000000000,
                    0xc000000000000000,
                    0xc010000000000000,
                ]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [3, 2]);
        assert_eq!(sr.common.output_shape, [2, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [24, 32, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [24, 32, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 24);
        assert_eq!(sr.common.reserved_work, 2127);
        assert_eq!(after.work_spent - before.work_spent, 2127);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 48);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 240);
        assert_eq!(sr.common.counts.polls, 39);
        assert_eq!(sr.common.counts.affine_reads, 6);
        assert_eq!(sr.common.counts.output_init_words, 4);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 4);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 4);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x4008000000000000, 0x4010000000000000]
        );
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3ff0000000000000,
                0x3ff0000000000000,
                0x4000000000000000,
                0xbff0000000000000
            ]
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 2,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 2,
            "arithmetic.norm_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_rescale, 2,
            "arithmetic.norm_rescale"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_sqrt, 2,
            "arithmetic.norm_sqrt"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_square, 2,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 10,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 8,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_max_words, 2, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 2, "norm_scaled_words");
        assert_eq!(
            sr.common.counts.normalization_attempts, 6,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 6, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 6, "owner_scan_words");
        assert_eq!(sr.cod_counts.cod_scatter_words, 4, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 4, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 2,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 4,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 2,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 4,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 4,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 4, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 0,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 4, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 4,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 4);
        println!(
            "rect COD actual 3x2, rank 2, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_wide_true_3x100000() {
    let (ctx, limits) = context(2400096);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &pattern(
                &[
                    0x3ff0000000000000,
                    0x4000000000000000,
                    0x4010000000000000,
                    0x3ff0000000000000,
                    0xc000000000000000,
                    0x4010000000000000,
                    0xbff0000000000000,
                    0x4000000000000000,
                    0xc010000000000000,
                    0xbff0000000000000,
                    0xc000000000000000,
                    0xc010000000000000,
                ],
                300000,
            ),
            &NO,
        )
        .unwrap()
        .0;
    let before = ctx.snapshot().unwrap();
    let (f, fr) = job
        .factor_native_dense_qr_ranked_v2(&a, 3, 100000, &NO)
        .unwrap();
    let fd = f.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 2);
    assert_eq!(fd.rank.rank_reason, QrRankReasonV2::Threshold);
    assert_eq!(fd.rank.original_scale_bits, 0x4010000000000000);
    assert_eq!(fd.rank.stopping_pivot_norm_bits, Some(0x3cb1c87310e2deb0));
    assert_eq!(fd.common.m, 3);
    assert_eq!(fd.common.n, 100000);
    assert_eq!(fd.common.source_owner_id, a.owner_id());
    assert_eq!(
        hex(&fd.common.source_digest),
        "585ec23050a80bf5904253a2504ee7056b6038bbcc8eb44582420e0bd7f86c49"
    );
    assert_eq!(
        hex(&fd.common.factor_digest),
        "637dbcd61b27ec9e42cc2b296853fd656aaf16fb9111e1485ab0a49df2636920"
    );
    assert_eq!(fd.common.scale_bits, 0x4010000000000000);
    assert_eq!(fd.common.rank_threshold_bits, 0x3dfbf8464729d9b2);
    assert_eq!(fd.common.initial_max_norm_bits, 0x3ff2548eb9151e85);
    assert_eq!(fr.common.descriptor, fd.common);
    assert_eq!(fr.rank, fd.rank);
    assert_eq!(fr.rank_tail_words, 99998);
    assert_eq!(fr.common.reserved_work, 39504747);
    assert_eq!(fr.common.requested_bytes, [2400000, 800000, 800000]);
    assert_eq!(fr.common.actual_capacity_bytes, [2400000, 800000, 800000]);
    assert_eq!(fd.common.factor_capacity_bytes, [2400000, 800000, 800000]);
    assert_eq!(after.work_spent - before.work_spent, 39504747);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 4000000);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes, 2400035);
    assert_eq!(fr.common.counts.factor_hash_bytes, 4000125);
    assert_eq!(fr.common.counts.affine_reads, 600000);
    assert_eq!(fr.common.counts.tail_zero_words, 3);
    assert_eq!(fr.common.counts.polls, 1252742);
    assert_pattern(
        &f.words()[0..300000],
        &[
            0xbff2548eb9151e85,
            0x3fd6edb12821ca6f,
            0x3fe6edb12821ca6f,
            0xbfe6b1d546ac6eee,
            0x3feccaa1ea93e272,
            0xbfc6f5a6d57c03b3,
        ],
        &[
            0x3fe6b1d546ac6eee,
            0xbfeccaa1ea93e274,
            0x0000000000000000,
            0x3ff2548eb9151e86,
            0xbc7f0b6848d2af20,
            0x3cb1c87310e2deb0,
            0xbff2548eb9151e86,
            0x3c7f0b6848d2af20,
            0xbcb1c87310e2deb0,
            0xbfe6b1d546ac6eee,
            0x3feccaa1ea93e274,
            0x0000000000000000,
        ],
    );
    assert_pattern(
        &f.tau()[0..100000],
        &[0x3ff37dd20adf7387, 0x3fff00a50f545cee],
        &[0x0000000000000000],
    );
    assert_eq!(f.permutation().len(), 100000);
    for (k, &v) in f.permutation().iter().enumerate() {
        assert_eq!(v, k as u64);
    }
    assert_eq!(
        fr.common.counts.arithmetic.norm_add, 549997,
        "arithmetic.norm_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_divide, 549997,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_rescale, 249998,
        "arithmetic.norm_rescale"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_sqrt, 249998,
        "arithmetic.norm_sqrt"
    );
    assert_eq!(
        fr.common.counts.arithmetic.norm_square, 549997,
        "arithmetic.norm_square"
    );
    assert_eq!(
        fr.common.counts.arithmetic.normalize_divide, 300000,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_dot_add, 299996,
        "arithmetic.reflector_dot_add"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_dot_product, 299996,
        "arithmetic.reflector_dot_product"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_gamma, 199997,
        "arithmetic.reflector_gamma"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_head_subtract, 199997,
        "arithmetic.reflector_head_subtract"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tail_divide, 3,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tail_product, 299996,
        "arithmetic.reflector_tail_product"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tail_subtract, 299996,
        "arithmetic.reflector_tail_subtract"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tau_ratio, 2,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_tau_subtract, 2,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        fr.common.counts.arithmetic.reflector_v0, 2,
        "arithmetic.reflector_v0"
    );
    assert_eq!(fr.common.counts.candidate_norms, 299997, "candidate_norms");
    assert_eq!(
        fr.common.counts.nontrivial_reflectors, 2,
        "nontrivial_reflectors"
    );
    assert_eq!(fr.common.counts.norm_calls, 299997, "norm_calls");
    assert_eq!(fr.common.counts.norm_max_words, 599996, "norm_max_words");
    assert_eq!(
        fr.common.counts.norm_scaled_words, 549997,
        "norm_scaled_words"
    );
    assert_eq!(
        fr.common.counts.norm_zero_returns, 49999,
        "norm_zero_returns"
    );
    assert_eq!(
        fr.common.counts.normalization_attempts, 300000,
        "normalization_attempts"
    );
    assert_eq!(
        fr.common.counts.normalized_words, 300000,
        "normalized_words"
    );
    assert_eq!(
        fr.common.counts.owner_scan_words, 300000,
        "owner_scan_words"
    );
    assert_eq!(
        fr.common.counts.pivot_comparisons, 299994,
        "pivot_comparisons"
    );
    assert_eq!(fr.common.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(
        fr.common.counts.reflector_applications, 199997,
        "reflector_applications"
    );
    assert_eq!(
        fr.common.counts.visible_scale_words, 300000,
        "visible_scale_words"
    );
    let keep = f.share();
    drop(f);
    let f = job
        .pin_native_dense_qr_ranked_factor_v2(&keep, &NO)
        .unwrap();
    assert_eq!(f.descriptor(), fd);
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 2, &NO)
        .unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();

    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.reserved_work, 16310857);
    assert_eq!(cr.view_counts.stored_reads, 399998);
    assert_eq!(cr.view_counts.implicit_zero_reads, 2);
    assert_eq!(after.work_spent - before.work_spent, 16310857);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 1600032);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes, 2400000);
    assert_eq!((sd.m, sd.n), (100000, 2));
    assert_eq!(
        hex(&sd.source_digest),
        "07a6620821e7e8f8fb0ae07387ae1ee76c9ac546f1a4dfaa9c44dd38c46087bc"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "b0563f67e2410a50b16c4f21c4b0c290aea967ccb6d626d14fb809d95ace0ddb"
    );
    assert_eq!(sd.scale_bits, 0x3ff2548eb9151e86);
    assert_eq!(sd.rank_threshold_bits, 0x3e791486e9cc1e6e);
    assert_eq!(sd.initial_max_norm_bits, 0x40706fc1af181499);
    assert_eq!(sc.reserved_work, 16310857);
    assert_eq!(sc.requested_bytes, [1600000, 16, 16]);
    assert_eq!(sc.actual_capacity_bytes, [1600000, 16, 16]);
    assert_eq!(sd.factor_capacity_bytes, [1600000, 16, 16]);
    assert_eq!(sc.counts.source_hash_bytes, 1600107);
    assert_eq!(sc.counts.factor_hash_bytes, 1600116);
    assert_eq!(sc.counts.affine_reads, 400000);
    assert_eq!(sc.counts.owner_scan_words, 300000);
    assert_eq!(sc.counts.tail_zero_words, 199997);
    assert_eq!(sc.counts.polls, 8225);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_pattern(
        &cod.words().unwrap()[0..100000],
        &[0x40706fc1af181499],
        &[
            0x3f6335d8fdae5267,
            0xbf6335d8fdae5267,
            0xbf6f083723a3716d,
            0x3f6f083723a3716d,
        ],
    );
    assert_pattern(
        &cod.words().unwrap()[100000..200000],
        &[0xc0571bbba956bfd4, 0xc062aa17929eaa05],
        &[
            0xbf6f13b43cc95193,
            0x3f632330ff4c5d3e,
            0xbf632330ff4c5d3e,
            0x3f6f13b43cc95193,
        ],
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[0x3ff00f93362df224, 0x3ff00f98fff10861]
    );
    assert_eq!(cod.permutation().unwrap(), &[0, 1]);
    assert_eq!(sc.counts.arithmetic.norm_add, 299999, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 299999,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 3,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 3, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 299999,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 200000,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_add, 99999,
        "arithmetic.reflector_dot_add"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_product, 99999,
        "arithmetic.reflector_dot_product"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_gamma, 1,
        "arithmetic.reflector_gamma"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_head_subtract, 1,
        "arithmetic.reflector_head_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_divide, 199997,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_product, 99999,
        "arithmetic.reflector_tail_product"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_subtract, 99999,
        "arithmetic.reflector_tail_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_ratio, 2,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_subtract, 2,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_v0, 2,
        "arithmetic.reflector_v0"
    );
    assert_eq!(sc.counts.candidate_norms, 3, "candidate_norms");
    assert_eq!(sc.counts.nontrivial_reflectors, 2, "nontrivial_reflectors");
    assert_eq!(sc.counts.norm_calls, 3, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 299999, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 299999, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 200000,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 200000, "normalized_words");
    assert_eq!(sc.counts.pivot_comparisons, 1, "pivot_comparisons");
    assert_eq!(sc.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(
        sc.counts.reflector_applications, 1,
        "reflector_applications"
    );
    assert_eq!(sc.counts.visible_scale_words, 200000, "visible_scale_words");
    let tracked = cod.share();
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(), cd);

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x3ff0000000000000,
                    0x4000000000000000,
                    0x4010000000000000,
                    0x0000000000000000,
                    0x3ff0000000000000,
                    0x3ff0000000000000,
                ]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [3, 2]);
        assert_eq!(sr.common.output_shape, [100000, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [800000, 1600000, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [800000, 1600000, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 800000);
        assert_eq!(sr.common.reserved_work, 11807351);
        assert_eq!(after.work_spent - before.work_spent, 11807351);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 1600016);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 8000080);
        assert_eq!(sr.common.counts.polls, 5515);
        assert_eq!(sr.common.counts.affine_reads, 6);
        assert_eq!(sr.common.counts.output_init_words, 200000);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 200000);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 200000);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x3cd1c87310e2deb0, 0x3fcf0b6848d2af20]
        );
        assert_pattern(
            &o.solution().as_slice()[0..100000],
            &[0x3ef4f8b5892f9180, 0x3c8a174000000000],
            &[
                0xbc8a19c000000000,
                0xbef4f8b588e3d334,
                0x3ef4f8b588e3d334,
                0x3c8a19c000000000,
            ],
        );
        assert_pattern(
            &o.solution().as_slice()[100000..200000],
            &[0x3eded72914ed9c00, 0xbec63483fa59bd18],
            &[
                0x3ec63483fa59bc1c,
                0xbeded729149a35fc,
                0x3eded729149a35fc,
                0xbec63483fa59bc1c,
            ],
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 2,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 2,
            "arithmetic.norm_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_rescale, 2,
            "arithmetic.norm_rescale"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_sqrt, 2,
            "arithmetic.norm_sqrt"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_square, 2,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 10,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 400000,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 400000,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 8,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 8,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 400000,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 400000,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_max_words, 2, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 2, "norm_scaled_words");
        assert_eq!(
            sr.common.counts.normalization_attempts, 6,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 6, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 6, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 8,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 200000, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 200000, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 2,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 4,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 2,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 4,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 4,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 4, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 4,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 4, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 4);
        println!(
            "rect COD actual 3x100000, rank 2, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x4008000000000000,
                    0xc010000000000000,
                    0x0000000000000000,
                    0xc000000000000000,
                    0x3ff0000000000000,
                    0xc020000000000000,
                ]),
                &NO,
            )
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let (o, sr) = job
            .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
            .unwrap();
        let after = ctx.snapshot().unwrap();
        assert_eq!(sr.factor, cd);
        assert_eq!(sr.common.factor, fd.common);
        assert_eq!(sr.common.rhs_owner_id, b.owner_id());
        assert_eq!(sr.common.rhs_shape, [3, 2]);
        assert_eq!(sr.common.output_shape, [100000, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(sr.common.requested_bytes, [800000, 1600000, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [800000, 1600000, 16]);
        assert_eq!(sr.common.scratch_capacity_bytes, 800000);
        assert_eq!(sr.common.reserved_work, 11807351);
        assert_eq!(after.work_spent - before.work_spent, 11807351);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 1600016);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 8000080);
        assert_eq!(sr.common.counts.polls, 5514);
        assert_eq!(sr.common.counts.affine_reads, 6);
        assert_eq!(sr.common.counts.output_init_words, 200000);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 200000);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 200000);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x4007488e369e0355, 0x0000000000000000]
        );
        assert_pattern(
            &o.solution().as_slice()[0..100000],
            &[0xbef31effdeac8a80, 0x3ef6d26b331595d0],
            &[
                0xbef6d26b331595c8,
                0x3ef31effdeb14bec,
                0xbef31effdeb14bec,
                0x3ef6d26b331595c8,
            ],
        );
        assert_pattern(
            &o.solution().as_slice()[100000..200000],
            &[0xbeef75104d676200, 0xbefa36e2eb1c4f26],
            &[
                0x3efa36e2eb1c4eb9,
                0x3eef75104d55700e,
                0xbeef75104d55700e,
                0xbefa36e2eb1c4eb9,
            ],
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 1,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 1,
            "arithmetic.norm_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_rescale, 1,
            "arithmetic.norm_rescale"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_sqrt, 1,
            "arithmetic.norm_sqrt"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_square, 1,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 10,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 400000,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 400000,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 8,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 8,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 400000,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 400000,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_max_words, 2, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 1, "norm_scaled_words");
        assert_eq!(sr.common.counts.norm_zero_returns, 1, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 6,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 6, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 6, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 8,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 200000, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 200000, "copy_words");
        assert_eq!(
            sr.cod_counts.forward_add_attempts, 2,
            "forward_add_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_divide_attempts, 4,
            "forward_divide_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator_attempts"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 2,
            "forward_product_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 4,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 4,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 4, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 4,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 4, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 0,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 4);
        println!(
            "rect COD actual 3x100000, rank 2, RHS 2, scratch {} work {} polls {} residual raw {:x?}",
            sr.common.scratch_capacity_bytes,
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.residual().as_slice())
        );

        drop(o);
        let clear = ctx.snapshot().unwrap();
        assert_eq!(clear.live_owners, before.live_owners);
        assert_eq!(clear.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d4a_v_auth_and_wide_basic_refusals() {
    use NativeDenseQrSourceCodeV1::*;
    let (ctx, limits) = context(4096);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(&[1., 0., 0., 1., 1., 1., 2., -1.], &NO)
        .unwrap()
        .0;
    let a2 = job.import_f64(a.as_slice(), &NO).unwrap().0;
    let b = job.import_f64(&[1., 2.], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let e = job.factor_native_dense_qr_v1(&a, 2, 4, &NO).err().unwrap();
    source_error(e, Shape, None, None);
    no_numeric_delta(before, ctx.snapshot().unwrap());
    let (f, _) = job.factor_native_dense_qr_ranked_v2(&a, 2, 4, &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    let e = job
        .solve_native_dense_qr_ranked_v2(&a, &f, &b, 1, &NO)
        .err()
        .unwrap();
    source_error(e.common, Shape, None, None);
    no_numeric_delta(before, ctx.snapshot().unwrap());
    let e = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 3, &NO)
        .err()
        .unwrap();
    source_error(e.common, RankCapacity, Some(3), Some(2));
    no_numeric_delta(before, ctx.snapshot().unwrap());
    let e = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 1, &NO)
        .err()
        .unwrap();
    source_error(e.common, RankCapacity, Some(2), Some(1));
    no_numeric_delta(before, ctx.snapshot().unwrap());
    let e = job
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a2, &f, 1, &NO)
        .err()
        .unwrap();
    source_error(e.common, WrongSource, None, None);
    no_numeric_delta(before, ctx.snapshot().unwrap());
    let (c, _) = job.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let tracked = c.share();
    drop(c);
    let (g, _) = job.factor_native_dense_qr_ranked_v2(&a, 2, 4, &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    let e = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &g, &NO)
        .err()
        .unwrap();
    source_error(e.common, WrongSource, None, None);
    no_numeric_delta(before, ctx.snapshot().unwrap());
}
