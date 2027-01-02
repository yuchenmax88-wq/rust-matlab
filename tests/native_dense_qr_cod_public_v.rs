//! Independently generated exact IEEE/Fraction COD direct API verification.
//! The reference was frozen before implementation; actual Rust engine only.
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
fn repeat_columns(a: &[u64], m: usize) -> Vec<f64> {
    a.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|col| (0..m).map(move |i| f64::from_bits(col[i % 4])))
        .collect()
}
fn context() -> (ResourceContextV1, ResourceLimitsV1) {
    context_with_payload(32768)
}
fn context_with_payload(payload_bytes: u64) -> (ResourceContextV1, ResourceLimitsV1) {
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
#[test]
fn n7d3a_v_duplicate() {
    let (ctx, limits) = context();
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
    let (f, _) = job.factor_native_dense_qr_ranked_v2(&a, 2, 2, &NO).unwrap();
    let fd = f.descriptor();
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 1);
    assert_eq!(
        hex(&fd.common.factor_digest),
        "6af696c5d35cef0c1411ce513298c45a74da32cc084a583e0ceaf838d73a2523"
    );
    assert_eq!(
        hex(&fd.common.source_digest),
        "c887ff02892d9f2425186b6a9492a5e768d3dda74f01e87015772a56c4827324"
    );
    assert_eq!(cr.reserved_work, 2345);
    assert_eq!(after.work_spent - before.work_spent, 2345);
    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.view_counts.stored_reads, 4);
    assert_eq!(cr.view_counts.implicit_zero_reads, 0);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 32);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!((sd.m, sd.n), (2, 1));
    assert_eq!(sd.source_capacity_bytes, 32);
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
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[0xbff6a09e667f3bcd, 0x3fda827999fcef33]
    );
    assert_eq!(raw(cod.tau().unwrap()).as_slice(), &[0x3ffb504f333f9de6]);
    assert_eq!(cod.permutation().unwrap(), &[0]);
    assert_eq!(sc.reserved_work, 2345);
    assert_eq!(sc.requested_bytes, [16, 8, 8]);
    assert_eq!(sc.actual_capacity_bytes, [16, 8, 8]);
    assert_eq!(sd.factor_capacity_bytes, [16, 8, 8]);
    assert_eq!(sc.counts.source_hash_bytes, 123);
    assert_eq!(sc.counts.factor_hash_bytes, 116);
    assert_eq!(sc.counts.affine_reads, 4);
    assert_eq!(sc.counts.owner_scan_words, 4);
    assert_eq!(sc.counts.polls, 21);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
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
    assert!(tracked.same_owner(&tracked.clone()));
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert_eq!(cod.descriptor(), cd);
    assert!(tracked.same_owner(&cod.share()));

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
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000, 0x3ff0000000000000]
        );
        assert_eq!(sr.common.requested_bytes, [16, 32, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [16, 32, 16]);
        assert_eq!(sr.common.reserved_work, 1985);
        assert_eq!(after.work_spent - before.work_spent, 1985);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 48);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 160);
        assert_eq!(sr.common.counts.polls, 34);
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
        assert_eq!(sr.cod_counts.forward_add_attempts, 0, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 2, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 2,
            "forward_numerator"
        );
        assert_eq!(sr.cod_counts.forward_product_attempts, 0, "forward_product");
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
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0xbff0000000000000,
                    0x4000000000000000,
                    0xc000000000000000,
                    0xbff0000000000000,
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
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0xbfe0000000000000,
                0xbfe0000000000000,
                0xbff0000000000000,
                0xbff0000000000000
            ]
        );
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x4000000000000000, 0x3ff0000000000000]
        );
        assert_eq!(sr.common.requested_bytes, [16, 32, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [16, 32, 16]);
        assert_eq!(sr.common.reserved_work, 1985);
        assert_eq!(after.work_spent - before.work_spent, 1985);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 48);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 160);
        assert_eq!(sr.common.counts.polls, 35);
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
        assert_eq!(sr.common.counts.norm_scaled_words, 2, "norm_scaled_words");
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
        assert_eq!(sr.cod_counts.forward_add_attempts, 0, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 2, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 2,
            "forward_numerator"
        );
        assert_eq!(sr.cod_counts.forward_product_attempts, 0, "forward_product");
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
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d3a_v_rank2_secondary_swap() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x4008000000000000,
                0x4008000000000000,
                0xc020000000000000,
                0xc000000000000000,
                0xc008000000000000,
                0xc008000000000000,
                0x4020000000000000,
                0x4000000000000000,
                0x3ff0000000000000,
                0x4008000000000000,
                0xc008000000000000,
                0xbff0000000000000,
                0xc000000000000000,
                0x4028000000000000,
                0x4008000000000000,
                0xbff0000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let (f, _) = job.factor_native_dense_qr_ranked_v2(&a, 4, 4, &NO).unwrap();
    let fd = f.descriptor();
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 2);
    assert_eq!(
        hex(&fd.common.factor_digest),
        "f97a30ecfbfe89863e59629d81ed3a64a3bad77485e792bae47507a0cb1c0b68"
    );
    assert_eq!(
        hex(&fd.common.source_digest),
        "30b24774979e3153cf1256b843730426c09b8281b80e5f803ef16246fc9360d6"
    );
    assert_eq!(cr.reserved_work, 2932);
    assert_eq!(after.work_spent - before.work_spent, 2932);
    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.view_counts.stored_reads, 14);
    assert_eq!(cr.view_counts.implicit_zero_reads, 2);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 96);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!((sd.m, sd.n), (4, 2));
    assert_eq!(sd.source_capacity_bytes, 128);
    assert_eq!(
        hex(&sd.source_digest),
        "19ed2be6bae976ac5dd4e806096e36f471dcde0605af262a090dfcfb9218bbf5"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "d1021fbe87956e9f0ba25612efbb16972d2887fd688e53e28abde54a55ad9332"
    );
    assert_eq!(sd.scale_bits, 0x3ff0c27e5418b988);
    assert_eq!(sd.rank_threshold_bits, 0x3d11670427e0f66f);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff1670427e0f66f);
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0xbff1670427e0f66f,
            0x3fe5a7a75a605795,
            0xbfd28fb404529436,
            0xbfe5a7a75a605795,
            0x3fbdc2c3bd7aaf00,
            0x3ff0261a67c81103,
            0xbfd03eeac33b4006,
            0xbfd90a2c47445624
        ]
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[0x3ff0000000000000, 0x3ffa487f32d86cc8]
    );
    assert_eq!(cod.permutation().unwrap(), &[1, 0]);
    assert_eq!(sc.reserved_work, 2932);
    assert_eq!(sc.requested_bytes, [64, 16, 16]);
    assert_eq!(sc.actual_capacity_bytes, [64, 16, 16]);
    assert_eq!(sd.factor_capacity_bytes, [64, 16, 16]);
    assert_eq!(sc.counts.source_hash_bytes, 171);
    assert_eq!(sc.counts.factor_hash_bytes, 180);
    assert_eq!(sc.counts.affine_reads, 16);
    assert_eq!(sc.counts.owner_scan_words, 16);
    assert_eq!(sc.counts.polls, 35);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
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
    assert!(tracked.same_owner(&tracked.clone()));
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert_eq!(cod.descriptor(), cd);
    assert!(tracked.same_owner(&cod.share()));

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x402a000000000000,
                    0xc055c00000000000,
                    0xc032000000000000,
                    0x4020000000000000,
                    0x4047800000000000,
                    0xc04f800000000000,
                    0xc05ac00000000000,
                    0xc02a000000000000,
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
        assert_eq!(sr.common.rhs_shape, [4, 2]);
        assert_eq!(sr.common.output_shape, [4, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x0000000000000000,
                0x3cd0000000000000,
                0xbff0000000000004,
                0xc01c000000000000,
                0x4013ffffffffffff,
                0xc013fffffffffffe,
                0x3feffffffffffff4,
                0xc020000000000003
            ]
        );
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x3d13a6d94d3f1bae, 0x0000000000000000]
        );
        assert_eq!(sr.common.requested_bytes, [32, 64, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [32, 64, 16]);
        assert_eq!(sr.common.reserved_work, 2443);
        assert_eq!(after.work_spent - before.work_spent, 2443);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 80);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 480);
        assert_eq!(sr.common.counts.polls, 54);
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
            sr.common.counts.arithmetic.norm_add, 2,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 2,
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
            sr.common.counts.arithmetic.norm_square, 2,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 12,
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
        assert_eq!(sr.common.counts.norm_max_words, 4, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 2, "norm_scaled_words");
        assert_eq!(sr.common.counts.norm_zero_returns, 1, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 8,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 8, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 8, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 8,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 8, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 8, "copy_words");
        assert_eq!(sr.cod_counts.forward_add_attempts, 2, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 4, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator"
        );
        assert_eq!(sr.cod_counts.forward_product_attempts, 2, "forward_product");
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
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0xc041000000000000,
                    0xc038000000000000,
                    0x4056400000000000,
                    0x4035000000000000,
                    0xc02c000000000000,
                    0x4062000000000000,
                    0x4026000000000000,
                    0xc031000000000000,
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
        assert_eq!(sr.common.rhs_shape, [4, 2]);
        assert_eq!(sr.common.output_shape, [4, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0xc014000000000002,
                0x4014000000000002,
                0xc000000000000001,
                0x3ff0000000000004,
                0x3ff0000000000000,
                0xbff0000000000004,
                0x4000000000000002,
                0x4026000000000000
            ]
        );
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x3ce8000000000000, 0x3cfad5336963eefc]
        );
        assert_eq!(sr.common.requested_bytes, [32, 64, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [32, 64, 16]);
        assert_eq!(sr.common.reserved_work, 2443);
        assert_eq!(after.work_spent - before.work_spent, 2443);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 80);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 480);
        assert_eq!(sr.common.counts.polls, 55);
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
            sr.common.counts.arithmetic.normalize_divide, 12,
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
        assert_eq!(sr.common.counts.norm_max_words, 4, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 4, "norm_scaled_words");
        assert_eq!(
            sr.common.counts.normalization_attempts, 8,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 8, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 8, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 8,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 8, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 8, "copy_words");
        assert_eq!(sr.cod_counts.forward_add_attempts, 2, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 4, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator"
        );
        assert_eq!(sr.cod_counts.forward_product_attempts, 2, "forward_product");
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
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d3a_v_full_rank_secondary_swap() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x4000000000000000,
                0xc014000000000000,
                0x0000000000000000,
                0x3ff0000000000000,
                0xc008000000000000,
                0xbff0000000000000,
                0xc000000000000000,
                0x4010000000000000,
                0x4010000000000000,
                0x4000000000000000,
                0xc014000000000000,
                0xbff0000000000000,
                0x4000000000000000,
                0x4000000000000000,
                0xc010000000000000,
                0x4000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let (f, _) = job.factor_native_dense_qr_ranked_v2(&a, 4, 4, &NO).unwrap();
    let fd = f.descriptor();
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 4);
    assert_eq!(
        hex(&fd.common.factor_digest),
        "eee23cac7a5b9e3bada40db05be57dd8a79301e057460037c6aca43db998b032"
    );
    assert_eq!(
        hex(&fd.common.source_digest),
        "5f33acaa72a2c88d499ddd885e6ac2d5402360fb4c66f76441b6ae5768198907"
    );
    assert_eq!(cr.reserved_work, 4043);
    assert_eq!(after.work_spent - before.work_spent, 4043);
    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.view_counts.stored_reads, 20);
    assert_eq!(cr.view_counts.implicit_zero_reads, 12);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 192);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!((sd.m, sd.n), (4, 4));
    assert_eq!(sd.source_capacity_bytes, 128);
    assert_eq!(
        hex(&sd.source_digest),
        "103b6435fb5430ee829345c53b9f29aabfcb6a9e94267a18249306d29faea295"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "787fc7e2f38e0d5f8a7380cec48f0380fa03cd05394d19af20925edc70a2624e"
    );
    assert_eq!(sd.scale_bits, 0x3ff5b415b05a401d);
    assert_eq!(sd.rank_threshold_bits, 0x3d1354ed60d5bff4);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff354ed60d5bff4);
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0x3ff354ed60d5bff4,
            0xbf9e3e1708e4ff58,
            0xbfb42964b098aa37,
            0x3fd2e6ce658f1f97,
            0xbfb6393fb93d5d32,
            0xbfeba8aee661d231,
            0x3fed41fcebdde50e,
            0x3fd973365bdf384f,
            0x3fb5371835ec278f,
            0xbfa74ebb85a7e5b0,
            0x3fe9bad3c158c126,
            0x3fcf011472be828e,
            0xbfbcb3d8f999515b,
            0xbfb3e7169319dd3e,
            0xbf7d17f7dae4fa58,
            0x3fc406eb184171dc
        ]
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[
            0x3ffd3e123d31df3d,
            0x3ff00c265744dff3,
            0x3ffe3a0163a1d3fe,
            0x0000000000000000
        ]
    );
    assert_eq!(cod.permutation().unwrap(), &[0, 2, 1, 3]);
    assert_eq!(sc.reserved_work, 4043);
    assert_eq!(sc.requested_bytes, [128, 32, 32]);
    assert_eq!(sc.actual_capacity_bytes, [128, 32, 32]);
    assert_eq!(sd.factor_capacity_bytes, [128, 32, 32]);
    assert_eq!(sc.counts.source_hash_bytes, 235);
    assert_eq!(sc.counts.factor_hash_bytes, 276);
    assert_eq!(sc.counts.affine_reads, 32);
    assert_eq!(sc.counts.owner_scan_words, 16);
    assert_eq!(sc.counts.polls, 71);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(sc.counts.arithmetic.norm_add, 30, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 30,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 10,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 10, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 30,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 16,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_add, 14,
        "arithmetic.reflector_dot_add"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_product, 14,
        "arithmetic.reflector_dot_product"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_gamma, 6,
        "arithmetic.reflector_gamma"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_head_subtract, 6,
        "arithmetic.reflector_head_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_divide, 6,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_product, 14,
        "arithmetic.reflector_tail_product"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_subtract, 14,
        "arithmetic.reflector_tail_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_ratio, 3,
        "arithmetic.reflector_tau_ratio"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tau_subtract, 3,
        "arithmetic.reflector_tau_subtract"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_v0, 3,
        "arithmetic.reflector_v0"
    );
    assert_eq!(sc.counts.candidate_norms, 10, "candidate_norms");
    assert_eq!(
        sc.counts.full_column_swap_pairs, 4,
        "full_column_swap_pairs"
    );
    assert_eq!(sc.counts.identity_reflectors, 1, "identity_reflectors");
    assert_eq!(sc.counts.nontrivial_reflectors, 3, "nontrivial_reflectors");
    assert_eq!(sc.counts.norm_calls, 10, "norm_calls");
    assert_eq!(sc.counts.norm_max_words, 30, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 30, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 16,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 16, "normalized_words");
    assert_eq!(sc.counts.permutation_swaps, 1, "permutation_swaps");
    assert_eq!(sc.counts.pivot_comparisons, 6, "pivot_comparisons");
    assert_eq!(sc.counts.pivots_completed, 4, "pivots_completed");
    assert_eq!(
        sc.counts.reflector_applications, 6,
        "reflector_applications"
    );
    assert_eq!(sc.counts.visible_scale_words, 16, "visible_scale_words");
    let tracked = cod.share();
    assert!(tracked.same_owner(&tracked.clone()));
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert_eq!(cod.descriptor(), cd);
    assert!(tracked.same_owner(&cod.share()));

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x403c000000000000,
                    0x4026000000000000,
                    0xc03b000000000000,
                    0xc000000000000000,
                    0xbff8000000000000,
                    0x4004000000000000,
                    0x3ff0000000000000,
                    0xc01c000000000000,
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
        assert_eq!(sr.common.rhs_shape, [4, 2]);
        assert_eq!(sr.common.output_shape, [4, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3ff0000000000005,
                0xc000000000000002,
                0x4008000000000000,
                0x4010000000000002,
                0xbff0000000000004,
                0x3fe0000000000012,
                0x4000000000000002,
                0xc008000000000004
            ]
        );
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000, 0x0000000000000000]
        );
        assert_eq!(sr.common.requested_bytes, [32, 64, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [32, 64, 16]);
        assert_eq!(sr.common.reserved_work, 2623);
        assert_eq!(after.work_spent - before.work_spent, 2623);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 80);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 576);
        assert_eq!(sr.common.counts.polls, 75);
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
            sr.common.counts.arithmetic.normalize_divide, 16,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_add, 24,
            "arithmetic.reflector_dot_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_dot_product, 24,
            "arithmetic.reflector_dot_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_gamma, 12,
            "arithmetic.reflector_gamma"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_head_subtract, 12,
            "arithmetic.reflector_head_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_product, 24,
            "arithmetic.reflector_tail_product"
        );
        assert_eq!(
            sr.common.counts.arithmetic.reflector_tail_subtract, 24,
            "arithmetic.reflector_tail_subtract"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 4,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_zero_returns, 2, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 8,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 8, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 8, "owner_scan_words");
        assert_eq!(
            sr.common.counts.reflector_applications, 12,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 8, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 8, "copy_words");
        assert_eq!(sr.cod_counts.forward_add_attempts, 12, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 8, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 8,
            "forward_numerator"
        );
        assert_eq!(
            sr.cod_counts.forward_product_attempts, 12,
            "forward_product"
        );
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 8,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 8,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 8, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 6,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 8, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 2,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 8);
        println!(
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d3a_v_zero_scale() {
    let (ctx, limits) = context();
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
                0x0000000000000000,
                0x8000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let (f, _) = job.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let fd = f.descriptor();
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 0);
    assert_eq!(
        hex(&fd.common.factor_digest),
        "3a3b6777177a63e6acb5a237bdb30aad1e025ce047971880f7602e6878816a40"
    );
    assert_eq!(
        hex(&fd.common.source_digest),
        "da65070446defa80b254d7cdf11c77d252c88e564c6b32f3b53cd52a80351bc1"
    );
    assert_eq!(cr.reserved_work, 64);
    assert_eq!(after.work_spent - before.work_spent, 64);
    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.view_counts.stored_reads, 0);
    assert_eq!(cr.view_counts.implicit_zero_reads, 0);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 0);
    assert_eq!(after.live_owners - before.live_owners, 0);
    assert_eq!(after.committed_bytes - before.committed_bytes, 0);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert!(cd.secondary.is_none() && cr.secondary.is_none());
    assert!(cod.words().is_none() && cod.tau().is_none() && cod.permutation().is_none());
    let tracked = cod.share();
    assert!(tracked.same_owner(&tracked.clone()));
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert_eq!(cod.descriptor(), cd);
    assert!(tracked.same_owner(&cod.share()));

    {
        let b = job
            .import_f64(
                &from_raw(&[
                    0x4008000000000000,
                    0x4010000000000000,
                    0x0000000000000000,
                    0x0000000000000000,
                    0xc008000000000000,
                    0x0000000000000000,
                    0x4010000000000000,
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
        assert_eq!(sr.common.rhs_shape, [4, 2]);
        assert_eq!(sr.common.output_shape, [3, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000
            ]
        );
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x4014000000000000, 0x4014000000000000]
        );
        assert_eq!(sr.common.requested_bytes, [32, 48, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [32, 48, 16]);
        assert_eq!(sr.common.reserved_work, 2019);
        assert_eq!(after.work_spent - before.work_spent, 2019);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 64);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 304);
        assert_eq!(sr.common.counts.polls, 19);
        assert_eq!(sr.common.counts.output_init_words, 6);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 6);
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
            sr.common.counts.arithmetic.norm_add, 8,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 8,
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
            sr.common.counts.arithmetic.norm_square, 8,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 8,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 2,
            "arithmetic.residual_rescale"
        );
        assert_eq!(sr.common.counts.norm_calls, 2, "norm_calls");
        assert_eq!(sr.common.counts.norm_max_words, 8, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 8, "norm_scaled_words");
        assert_eq!(
            sr.common.counts.normalization_attempts, 8,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 8, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 8, "owner_scan_words");
        assert_eq!(sr.cod_counts.cod_scatter_words, 0, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 0, "copy_words");
        assert_eq!(sr.cod_counts.forward_add_attempts, 0, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 0, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 0,
            "forward_numerator"
        );
        assert_eq!(sr.cod_counts.forward_product_attempts, 0, "forward_product");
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
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d3a_v_equal_threshold_model() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x3ff0000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x3d08000000000000,
                0x0000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let (f, _) = job.factor_native_dense_qr_ranked_v2(&a, 3, 2, &NO).unwrap();
    let fd = f.descriptor();
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 1);
    assert_eq!(
        hex(&fd.common.factor_digest),
        "9a163952b8c4765b4fc4ead3a9b12745a78d28520f7e361aea95eec512adb7bf"
    );
    assert_eq!(
        hex(&fd.common.source_digest),
        "2db44bc91a3a8ba6a0a76c85c13fd79e26d8a3eee1342a8b16c94e25076dbe64"
    );
    assert_eq!(cr.reserved_work, 2347);
    assert_eq!(after.work_spent - before.work_spent, 2347);
    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.view_counts.stored_reads, 4);
    assert_eq!(cr.view_counts.implicit_zero_reads, 0);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 32);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!((sd.m, sd.n), (2, 1));
    assert_eq!(sd.source_capacity_bytes, 48);
    assert_eq!(
        hex(&sd.source_digest),
        "fe0a60c12b973ccc459fd762a075d34062c31959740800871efe96242df716f8"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "81812b8694d71774fe6143ddc8efe1807de27690630d5e2a10b40c3e8eb825e0"
    );
    assert_eq!(sd.scale_bits, 0x3ff0000000000000);
    assert_eq!(sd.rank_threshold_bits, 0x3d00000000000000);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[0x3ff0000000000000, 0x0000000000000000]
    );
    assert_eq!(raw(cod.tau().unwrap()).as_slice(), &[0x0000000000000000]);
    assert_eq!(cod.permutation().unwrap(), &[0]);
    assert_eq!(sc.reserved_work, 2347);
    assert_eq!(sc.requested_bytes, [16, 8, 8]);
    assert_eq!(sc.actual_capacity_bytes, [16, 8, 8]);
    assert_eq!(sd.factor_capacity_bytes, [16, 8, 8]);
    assert_eq!(sc.counts.source_hash_bytes, 123);
    assert_eq!(sc.counts.factor_hash_bytes, 116);
    assert_eq!(sc.counts.affine_reads, 4);
    assert_eq!(sc.counts.owner_scan_words, 6);
    assert_eq!(sc.counts.polls, 20);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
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
    assert_eq!(sc.counts.candidate_norms, 1, "candidate_norms");
    assert_eq!(sc.counts.identity_reflectors, 1, "identity_reflectors");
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
    assert!(tracked.same_owner(&tracked.clone()));
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert_eq!(cod.descriptor(), cd);
    assert!(tracked.same_owner(&cod.share()));

    {
        let b = job
            .import_f64(
                &from_raw(&[0x3ff0000000000000, 0x3ff0000000000000, 0x0000000000000000]),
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
        assert_eq!(sr.common.output_shape, [2, 1]);
        assert_eq!(sr.common.residual_shape, [1, 1]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[0x3ff0000000000000, 0x0000000000000000]
        );
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x3ff0000000000000]
        );
        assert_eq!(sr.common.requested_bytes, [24, 16, 8]);
        assert_eq!(sr.common.actual_capacity_bytes, [24, 16, 8]);
        assert_eq!(sr.common.reserved_work, 1892);
        assert_eq!(after.work_spent - before.work_spent, 1892);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 24);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 184);
        assert_eq!(sr.common.counts.polls, 20);
        assert_eq!(sr.common.counts.output_init_words, 2);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 1);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 2);
        assert_eq!(sr.common.counts.staged_columns, 1);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 2,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 2,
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
            sr.common.counts.arithmetic.norm_square, 2,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 4,
            "arithmetic.normalize_divide"
        );
        assert_eq!(
            sr.common.counts.arithmetic.residual_rescale, 1,
            "arithmetic.residual_rescale"
        );
        assert_eq!(
            sr.common.counts.identity_applications_skipped, 2,
            "identity_applications_skipped"
        );
        assert_eq!(sr.common.counts.norm_calls, 1, "norm_calls");
        assert_eq!(sr.common.counts.norm_max_words, 2, "norm_max_words");
        assert_eq!(sr.common.counts.norm_scaled_words, 2, "norm_scaled_words");
        assert_eq!(
            sr.common.counts.normalization_attempts, 3,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 3, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 3, "owner_scan_words");
        assert_eq!(sr.cod_counts.cod_scatter_words, 2, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 2, "copy_words");
        assert_eq!(sr.cod_counts.forward_add_attempts, 0, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 1, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 1,
            "forward_numerator"
        );
        assert_eq!(sr.cod_counts.forward_product_attempts, 0, "forward_product");
        assert_eq!(
            sr.cod_counts.gather_normalize_attempts, 1,
            "gather_normalize_attempts"
        );
        assert_eq!(
            sr.cod_counts.gather_normalized_words, 1,
            "gather_normalized_words"
        );
        assert_eq!(sr.cod_counts.gather_words, 1, "gather_words");
        assert_eq!(
            sr.cod_counts.secondary_applications, 0,
            "secondary_applications"
        );
        assert_eq!(sr.cod_counts.secondary_decisions, 1, "secondary_decisions");
        assert_eq!(
            sr.cod_counts.secondary_identity_skips, 1,
            "secondary_identity_skips"
        );
        assert_eq!(sr.cod_counts.forward_rows_completed, 1);
        println!(
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d3a_v_above_threshold_full() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x3ff0000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x0000000000000000,
                0x3d08000000000001,
                0x0000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let (f, _) = job.factor_native_dense_qr_ranked_v2(&a, 3, 2, &NO).unwrap();
    let fd = f.descriptor();
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 2);
    assert_eq!(
        hex(&fd.common.factor_digest),
        "1ef4e3796c336ae246691eea4e8fedbd3b532a7104fcc80f093b1b182f78d921"
    );
    assert_eq!(
        hex(&fd.common.source_digest),
        "b1608210ce69f3fbc2b916b00a3543eabb01671c5cab7cb2cbc2ff3a941c4d8b"
    );
    assert_eq!(cr.reserved_work, 2664);
    assert_eq!(after.work_spent - before.work_spent, 2664);
    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.view_counts.stored_reads, 6);
    assert_eq!(cr.view_counts.implicit_zero_reads, 2);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 64);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!((sd.m, sd.n), (2, 2));
    assert_eq!(sd.source_capacity_bytes, 48);
    assert_eq!(
        hex(&sd.source_digest),
        "0468b8a92f5c6fa3c67dab937bb5b8b81c4d78db934d5c51d6fdac60b69dd333"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "b872e118970ece8ba3fd070b13eb0730f331ab76f1cab8efafe42a143123b8d4"
    );
    assert_eq!(sd.scale_bits, 0x3ff0000000000000);
    assert_eq!(sd.rank_threshold_bits, 0x3d00000000000000);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff0000000000000);
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0x3ff0000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x3d08000000000001
        ]
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[0x0000000000000000, 0x0000000000000000]
    );
    assert_eq!(cod.permutation().unwrap(), &[0, 1]);
    assert_eq!(sc.reserved_work, 2664);
    assert_eq!(sc.requested_bytes, [32, 16, 16]);
    assert_eq!(sc.actual_capacity_bytes, [32, 16, 16]);
    assert_eq!(sd.factor_capacity_bytes, [32, 16, 16]);
    assert_eq!(sc.counts.source_hash_bytes, 139);
    assert_eq!(sc.counts.factor_hash_bytes, 148);
    assert_eq!(sc.counts.affine_reads, 8);
    assert_eq!(sc.counts.owner_scan_words, 6);
    assert_eq!(sc.counts.polls, 29);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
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
    assert!(tracked.same_owner(&tracked.clone()));
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert_eq!(cod.descriptor(), cd);
    assert!(tracked.same_owner(&cod.share()));

    {
        let b = job
            .import_f64(
                &from_raw(&[0x3ff0000000000000, 0x3d08000000000001, 0x0000000000000000]),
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
        assert_eq!(sr.common.output_shape, [2, 1]);
        assert_eq!(sr.common.residual_shape, [1, 1]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[0x3ff0000000000000, 0x3ff0000000000000]
        );
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x0000000000000000]
        );
        assert_eq!(sr.common.requested_bytes, [24, 16, 8]);
        assert_eq!(sr.common.actual_capacity_bytes, [24, 16, 8]);
        assert_eq!(sr.common.reserved_work, 1932);
        assert_eq!(after.work_spent - before.work_spent, 1932);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 24);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 216);
        assert_eq!(sr.common.counts.polls, 23);
        assert_eq!(sr.common.counts.output_init_words, 2);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 1);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 2);
        assert_eq!(sr.common.counts.staged_columns, 1);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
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
        assert_eq!(sr.common.counts.norm_zero_returns, 1, "norm_zero_returns");
        assert_eq!(
            sr.common.counts.normalization_attempts, 3,
            "normalization_attempts"
        );
        assert_eq!(sr.common.counts.normalized_words, 3, "normalized_words");
        assert_eq!(sr.common.counts.owner_scan_words, 3, "owner_scan_words");
        assert_eq!(sr.cod_counts.cod_scatter_words, 2, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 2, "copy_words");
        assert_eq!(sr.cod_counts.forward_add_attempts, 1, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 2, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 2,
            "forward_numerator"
        );
        assert_eq!(sr.cod_counts.forward_product_attempts, 1, "forward_product");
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
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d3a_v_tall100000() {
    // Exact total paid ingress: A 100000*3*8 + two RHS 100000*2*8 each.
    let (ctx, limits) = context_with_payload(5_600_000);
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &repeat_columns(
                &[
                    0x3ff0000000000000,
                    0x3ff0000000000000,
                    0xbff0000000000000,
                    0xbff0000000000000,
                    0x4000000000000000,
                    0xc000000000000000,
                    0x4000000000000000,
                    0xc000000000000000,
                    0x4010000000000000,
                    0x4010000000000000,
                    0xc010000000000000,
                    0xc010000000000000,
                ],
                100000,
            ),
            &NO,
        )
        .unwrap()
        .0;
    let (f, _) = job
        .factor_native_dense_qr_ranked_v2(&a, 100000, 3, &NO)
        .unwrap();
    let fd = f.descriptor();
    let before = ctx.snapshot().unwrap();
    let (cod, cr) = job.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let cd = cod.descriptor();
    let after = ctx.snapshot().unwrap();
    assert_eq!(fd.rank.numerical_rank, 2);
    assert_eq!(
        hex(&fd.common.factor_digest),
        "636abbf1081214b2b56923e6c0153c41f306e5ea244b4d46482a1da693d5e470"
    );
    assert_eq!(
        hex(&fd.common.source_digest),
        "d6f48f2f0ce607f7afebaaa43cad43715a8b2d27cffdb399da8eb9addeedacc5"
    );
    assert_eq!(cr.reserved_work, 303959);
    assert_eq!(after.work_spent - before.work_spent, 303959);
    assert_eq!(cr.descriptor, cd);
    assert_eq!(cd.primary, fd);
    assert_eq!(cr.view_counts.stored_reads, 10);
    assert_eq!(cr.view_counts.implicit_zero_reads, 2);
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners - before.live_owners, 3);
    assert_eq!(after.committed_bytes - before.committed_bytes, 80);
    assert_eq!(after.live_reservations, before.live_reservations);
    let sd = cd.secondary.unwrap();
    let sc = cr.secondary.unwrap();
    assert_eq!(sc.descriptor, sd);
    assert_eq!(sd.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!((sd.m, sd.n), (3, 2));
    assert_eq!(sd.source_capacity_bytes, 2400000);
    assert_eq!(
        hex(&sd.source_digest),
        "cf8300228b5f6ec6d19e2e909488493f99c4e2f15e11d4188ea2cc5723917d3e"
    );
    assert_eq!(
        hex(&sd.factor_digest),
        "4d2acf57acaccaa69cb51d3ab1f65e87b69020823b281b6627b7ec1092465dad"
    );
    assert_eq!(sd.scale_bits, 0x4073c3a4edfa9759);
    assert_eq!(sd.rank_threshold_bits, 0x3d08bd171a07e220);
    assert_eq!(sd.initial_max_norm_bits, 0x3ff07e0f66afec15);
    assert_eq!(
        raw(cod.words().unwrap()).as_slice(),
        &[
            0x3ff07e0f66afec15,
            0xbbf98345ba3ed991,
            0x3fbf83d9abfb23fe,
            0x3ca8654781e06b3b,
            0xbfdffffffffff06f,
            0xbcc8620a8904085f
        ]
    );
    assert_eq!(
        raw(cod.tau().unwrap()).as_slice(),
        &[0x3fff85b424695872, 0x4000000000000000]
    );
    assert_eq!(cod.permutation().unwrap(), &[0, 1]);
    assert_eq!(sc.reserved_work, 303959);
    assert_eq!(sc.requested_bytes, [48, 16, 16]);
    assert_eq!(sc.actual_capacity_bytes, [48, 16, 16]);
    assert_eq!(sd.factor_capacity_bytes, [48, 16, 16]);
    assert_eq!(sc.counts.source_hash_bytes, 155);
    assert_eq!(sc.counts.factor_hash_bytes, 164);
    assert_eq!(sc.counts.affine_reads, 12);
    assert_eq!(sc.counts.owner_scan_words, 300000);
    assert_eq!(sc.counts.polls, 1205);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0], sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1], sd.factor_owner_ids[2]);
    assert!(
        sd.factor_owner_ids
            .iter()
            .all(|id| !fd.common.factor_owner_ids.contains(id))
    );
    assert_eq!(sc.counts.arithmetic.norm_add, 8, "arithmetic.norm_add");
    assert_eq!(
        sc.counts.arithmetic.norm_divide, 8,
        "arithmetic.norm_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.norm_rescale, 3,
        "arithmetic.norm_rescale"
    );
    assert_eq!(sc.counts.arithmetic.norm_sqrt, 3, "arithmetic.norm_sqrt");
    assert_eq!(
        sc.counts.arithmetic.norm_square, 8,
        "arithmetic.norm_square"
    );
    assert_eq!(
        sc.counts.arithmetic.normalize_divide, 6,
        "arithmetic.normalize_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.rank_threshold, 1,
        "arithmetic.rank_threshold"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_add, 2,
        "arithmetic.reflector_dot_add"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_dot_product, 2,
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
        sc.counts.arithmetic.reflector_tail_divide, 3,
        "arithmetic.reflector_tail_divide"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_product, 2,
        "arithmetic.reflector_tail_product"
    );
    assert_eq!(
        sc.counts.arithmetic.reflector_tail_subtract, 2,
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
    assert_eq!(sc.counts.norm_max_words, 8, "norm_max_words");
    assert_eq!(sc.counts.norm_scaled_words, 8, "norm_scaled_words");
    assert_eq!(
        sc.counts.normalization_attempts, 6,
        "normalization_attempts"
    );
    assert_eq!(sc.counts.normalized_words, 6, "normalized_words");
    assert_eq!(sc.counts.pivot_comparisons, 1, "pivot_comparisons");
    assert_eq!(sc.counts.pivots_completed, 2, "pivots_completed");
    assert_eq!(
        sc.counts.reflector_applications, 1,
        "reflector_applications"
    );
    assert_eq!(sc.counts.visible_scale_words, 6, "visible_scale_words");
    let tracked = cod.share();
    assert!(tracked.same_owner(&tracked.clone()));
    drop(cod);
    let cod = job
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert_eq!(cod.descriptor(), cd);
    assert!(tracked.same_owner(&cod.share()));

    {
        let b = job
            .import_f64(
                &repeat_columns(
                    &[
                        0xbffc000000000000,
                        0x4017000000000000,
                        0xc019000000000000,
                        0x4002000000000000,
                        0x4022800000000000,
                        0x401b000000000000,
                        0xc020800000000000,
                        0xc01f000000000000,
                    ],
                    100000,
                ),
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
        assert_eq!(sr.common.rhs_shape, [100000, 2]);
        assert_eq!(sr.common.output_shape, [3, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0x3fbe1e1e1e1dfe47,
                0xc000000000001455,
                0x3fde1e1e1e1e1acc,
                0x3fde1e1e1e1e1478,
                0x3fd0000000002400,
                0x3ffe1e1e1e1e31cc
            ]
        );
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x4053c3a4edfa9a95, 0x406da57764f7edb4]
        );
        assert_eq!(sr.common.requested_bytes, [800000, 48, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [800000, 48, 16]);
        assert_eq!(sr.common.reserved_work, 8008246);
        assert_eq!(after.work_spent - before.work_spent, 8008246);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 64);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 6400128);
        assert_eq!(sr.common.counts.polls, 6296);
        assert_eq!(sr.common.counts.output_init_words, 6);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 6);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 6);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 199996,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 199996,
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
            sr.common.counts.arithmetic.norm_square, 199996,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 200004,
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
        assert_eq!(sr.common.counts.norm_max_words, 199996, "norm_max_words");
        assert_eq!(
            sr.common.counts.norm_scaled_words, 199996,
            "norm_scaled_words"
        );
        assert_eq!(
            sr.common.counts.normalization_attempts, 200000,
            "normalization_attempts"
        );
        assert_eq!(
            sr.common.counts.normalized_words, 200000,
            "normalized_words"
        );
        assert_eq!(
            sr.common.counts.owner_scan_words, 200000,
            "owner_scan_words"
        );
        assert_eq!(
            sr.common.counts.reflector_applications, 8,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 6, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 6, "copy_words");
        assert_eq!(sr.cod_counts.forward_add_attempts, 2, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 4, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator"
        );
        assert_eq!(sr.cod_counts.forward_product_attempts, 2, "forward_product");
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
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }

    {
        let b = job
            .import_f64(
                &repeat_columns(
                    &[
                        0xbff8000000000000,
                        0xc01a000000000000,
                        0x4016000000000000,
                        0x4004000000000000,
                        0x3fe8000000000000,
                        0x4015000000000000,
                        0xc006000000000000,
                        0xc00a000000000000,
                    ],
                    100000,
                ),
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
        assert_eq!(sr.common.rhs_shape, [100000, 2]);
        assert_eq!(sr.common.output_shape, [3, 2]);
        assert_eq!(sr.common.residual_shape, [1, 2]);
        assert_eq!(sr.common.output_owner_id, o.solution().owner_id());
        assert_eq!(sr.common.residual_owner_id, o.residual().owner_id());
        assert_ne!(sr.common.output_owner_id, sr.common.residual_owner_id);
        assert_eq!(
            raw(o.solution().as_slice()).as_slice(),
            &[
                0xbfce1e1e1e1e0008,
                0x3ff0000000001049,
                0xbfee1e1e1e1e1d23,
                0x3fc6969696967566,
                0xbfe0000000000d91,
                0x3fe6969696968b47
            ]
        );
        assert_eq!(
            raw(o.residual().as_slice()).as_slice(),
            &[0x4063c3a4edfa8ace, 0x4078b48e29793d8b]
        );
        assert_eq!(sr.common.requested_bytes, [800000, 48, 16]);
        assert_eq!(sr.common.actual_capacity_bytes, [800000, 48, 16]);
        assert_eq!(sr.common.reserved_work, 8008246);
        assert_eq!(after.work_spent - before.work_spent, 8008246);
        assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
        assert_eq!(after.live_owners - before.live_owners, 2);
        assert_eq!(after.committed_bytes - before.committed_bytes, 64);
        assert_eq!(after.live_reservations, before.live_reservations);
        assert_eq!(sr.common.distinct_input_bytes, 6400128);
        assert_eq!(sr.common.counts.polls, 6296);
        assert_eq!(sr.common.counts.output_init_words, 6);
        assert_eq!(sr.common.counts.output_adopt_scan_words, 6);
        assert_eq!(sr.common.counts.residual_adopt_scan_words, 2);
        assert_eq!(sr.common.counts.output_adoptions, 1);
        assert_eq!(sr.common.counts.residual_adoptions, 1);
        assert_eq!(sr.common.counts.scatter_words, 6);
        assert_eq!(sr.common.counts.staged_columns, 2);
        assert_eq!(sr.common.counts.back_rows_completed, 0);
        assert_eq!(sr.common.counts.arithmetic.back_product, 0);
        assert_eq!(sr.common.counts.arithmetic.back_add, 0);
        assert_eq!(sr.common.counts.arithmetic.back_numerator, 0);
        assert_eq!(sr.common.counts.arithmetic.back_divide, 0);
        assert_eq!(
            sr.common.counts.arithmetic.norm_add, 199996,
            "arithmetic.norm_add"
        );
        assert_eq!(
            sr.common.counts.arithmetic.norm_divide, 199996,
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
            sr.common.counts.arithmetic.norm_square, 199996,
            "arithmetic.norm_square"
        );
        assert_eq!(
            sr.common.counts.arithmetic.normalize_divide, 200004,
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
        assert_eq!(sr.common.counts.norm_max_words, 199996, "norm_max_words");
        assert_eq!(
            sr.common.counts.norm_scaled_words, 199996,
            "norm_scaled_words"
        );
        assert_eq!(
            sr.common.counts.normalization_attempts, 200000,
            "normalization_attempts"
        );
        assert_eq!(
            sr.common.counts.normalized_words, 200000,
            "normalized_words"
        );
        assert_eq!(
            sr.common.counts.owner_scan_words, 200000,
            "owner_scan_words"
        );
        assert_eq!(
            sr.common.counts.reflector_applications, 8,
            "reflector_applications"
        );
        assert_eq!(sr.cod_counts.cod_scatter_words, 6, "cod_scatter_words");
        assert_eq!(sr.cod_counts.copy_words, 6, "copy_words");
        assert_eq!(sr.cod_counts.forward_add_attempts, 2, "forward_add");
        assert_eq!(sr.cod_counts.forward_divide_attempts, 4, "forward_divide");
        assert_eq!(
            sr.cod_counts.forward_numerator_attempts, 4,
            "forward_numerator"
        );
        assert_eq!(sr.cod_counts.forward_product_attempts, 2, "forward_product");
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
            "COD actual work {} polls {} X {:x?} R {:x?}",
            sr.common.reserved_work,
            sr.common.counts.polls,
            raw(o.solution().as_slice()).as_slice(),
            raw(o.residual().as_slice())
        );
        drop(o);
        let cleared = ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners, before.live_owners);
        assert_eq!(cleared.committed_bytes, before.committed_bytes);
    }
}

#[test]
fn n7d3a_v_full_rank_strict_reference() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    let a = job
        .import_f64(
            &from_raw(&[
                0x4000000000000000,
                0xc014000000000000,
                0x0000000000000000,
                0x3ff0000000000000,
                0xc008000000000000,
                0xbff0000000000000,
                0xc000000000000000,
                0x4010000000000000,
                0x4010000000000000,
                0x4000000000000000,
                0xc014000000000000,
                0xbff0000000000000,
                0x4000000000000000,
                0x4000000000000000,
                0xc010000000000000,
                0x4000000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let b = job
        .import_f64(
            &from_raw(&[
                0x403c000000000000,
                0x4026000000000000,
                0xc03b000000000000,
                0xc000000000000000,
                0xbff8000000000000,
                0x4004000000000000,
                0x3ff0000000000000,
                0xc01c000000000000,
            ]),
            &NO,
        )
        .unwrap()
        .0;
    let (f, _) = job.factor_native_dense_qr_v1(&a, 4, 4, &NO).unwrap();
    let (o, _) = job.solve_native_dense_qr_v1(&a, &f, &b, 2, &NO).unwrap();
    assert_eq!(
        raw(o.solution().as_slice()).as_slice(),
        &[
            0x3ff0000000000002,
            0xc000000000000001,
            0x4007ffffffffffff,
            0x4010000000000002,
            0xbff0000000000002,
            0x3fe0000000000009,
            0x4000000000000000,
            0xc008000000000003
        ]
    );
    assert_eq!(raw(o.residual().as_slice()).as_slice(), &[0, 0]);
}
