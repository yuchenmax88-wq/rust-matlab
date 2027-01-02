//! Independent direct native FFT owner, exact quotient/work/slot and authority proof.
//! Child ledger_v1.rs.
use super::*;
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
fn ctx(
    res: u64,
    work: u128,
    payload: u64,
    owners: u32,
    pins: u32,
    reservations: u32,
    jobs: u32,
) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: res,
        work_credits: work,
        payload_bytes: payload,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(ResourceLimitsV1 { workers: jobs, ..l }),
            LedgerSlotsV1 {
                jobs,
                owners,
                pins,
                reservations,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn clean(c: &ResourceContextV1) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.pending_bytes,
            s.committed_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.active_jobs
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
}
fn resource(s: ResourceContextSnapshotV1) -> (u128, u64, u64, u64, u64, u32, u32, u32) {
    (
        s.work_spent,
        s.payload_spent,
        s.allocator_attempts,
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
    )
}
#[test]
fn n7e2_r_actual_fft_closed_quote_and_distinct_owners() {
    for (n, complex, inverse, w, b, t, q) in [
        (0, false, false, 0, 0, 0, 0),
        (1, false, true, 6, 0, 0, 0),
        (1, true, true, 7, 0, 0, 0),
        (2, false, false, 38, 1, 1, 0),
        (4, true, true, 160, 4, 3, 4),
        (512, false, false, 55804, 2304, 511, 0),
        (512, true, false, 56316, 2304, 511, 0),
        (512, true, true, 60412, 2304, 511, 512),
        (1024, true, true, 132092, 5120, 1023, 1024),
    ] {
        let x = native_fft_quote_v1(n, complex, inverse).unwrap();
        assert_eq!(
            (
                x.n,
                x.complex,
                x.inverse,
                x.work,
                x.output_bytes,
                x.copied_pairs,
                x.twiddles,
                x.butterflies,
                x.normalized_pairs,
                x.adoption_words
            ),
            (n, complex, inverse, w, [8 * n; 2], n, t, b, q, 2 * n)
        );
    }
    assert!(native_fft_quote_v1(6, true, false).is_none());
    assert!(native_fft_quote_v1(u64::MAX, true, false).is_none());
    for (complex, alias, inverse, fee, peak, alloc, pins) in [
        (false, false, false, 55804, 12288, 3, 3),
        (true, false, false, 56316, 16384, 4, 4),
        (true, true, false, 56316, 12288, 3, 3),
        (true, false, true, 60412, 16384, 4, 4),
    ] {
        let ingress = if complex && !alias { 3072 } else { 1536 };
        let payload = if complex && !alias { 8192 } else { 4096 };
        let (c, l) = ctx(peak, ingress + fee, payload, alloc, pins, 2, 1);
        let j = c.open_job(l, &NO).unwrap();
        let mut words = vec![0.; 512];
        words[0] = 1.;
        let a = j.import_f64(&words, &NO).unwrap().0;
        let b = if complex && !alias {
            words[0] = 2.;
            Some(j.import_f64(&words, &NO).unwrap().0)
        } else {
            None
        };
        let srcids = [
            Some(a.owner_id()),
            if complex {
                Some(b.as_ref().unwrap_or(&a).owner_id())
            } else {
                None
            },
        ];
        // Re-pin actual source handles to the same active job, so the existing
        // source pins and both new handles share actual slot identities.
        let pair = if complex {
            Some([
                j.pin_f64(&a.share(), &NO).unwrap(),
                j.pin_f64(&b.as_ref().unwrap_or(&a).share(), &NO).unwrap(),
            ])
        } else {
            None
        };
        let (out, r) = if let Some(pair) = &pair {
            j.fft_native_c64_v1(pair, inverse, &NO).unwrap()
        } else {
            j.fft_native_f64_v1(&a, inverse, &NO).unwrap()
        };
        assert_eq!(
            (r.n, r.complex, r.inverse, r.reserved_work, r.paid_work),
            (512, complex, inverse, fee, fee)
        );
        assert_eq!(
            (
                r.counts.copied_pairs,
                r.counts.twiddles,
                r.counts.butterflies,
                r.counts.normalized_pairs,
                r.counts.adoption_words
            ),
            (512, 511, 2304, if inverse { 512 } else { 0 }, 1024)
        );
        assert_eq!(r.source_owner_ids, srcids);
        assert_eq!(
            r.source_capacity_bytes,
            [Some(4096), if complex { Some(4096) } else { None }]
        );
        assert_eq!(r.output_owner_ids, [out[0].owner_id(), out[1].owner_id()]);
        assert_eq!(r.output_capacity_bytes, [4096, 4096]);
        assert_ne!(out[0].owner_id(), out[1].owner_id());
        for o in &out {
            assert_ne!(o.owner_id(), a.owner_id());
            if let Some(b) = &b {
                assert_ne!(o.owner_id(), b.owner_id());
            }
        }
        assert_eq!(a.as_slice()[0].to_bits(), 1f64.to_bits());
        if let Some(b) = &b {
            assert_eq!(b.as_slice()[0].to_bits(), 2f64.to_bits());
        }
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.peak_resident_bytes,
                s.work_spent,
                s.payload_spent,
                s.accepted_allocations,
                s.live_owners,
                s.live_pin_slots,
                s.live_reservations
            ),
            (
                peak,
                ingress + fee,
                payload,
                u64::from(alloc),
                alloc,
                pins,
                0
            )
        );
        drop((out, pair, b, a));
        drop(j);
        clean(&c);
    }
}
#[test]
fn n7e2_r_actual_fft_group_one_short_before_any_output_pay_or_alloc() {
    // Two source planes already admitted/pinned, whole group request 8192 and W56316.
    for (r, w, o, p, re, code, dim) in [
        (16383, 59388, 4, 4, 2, C::ResidentLimit, D::ResidentBytes),
        (16384, 59387, 4, 4, 2, C::WorkLimit, D::WorkCredits),
        (16384, 59388, 3, 4, 2, C::MetadataLimit, D::OwnerSlots),
        (16384, 59388, 4, 3, 2, C::MetadataLimit, D::PinSlots),
        (16384, 59388, 4, 4, 1, C::MetadataLimit, D::ReservationSlots),
    ] {
        let (c, l) = ctx(r, w, 8192, o, p, re, 1);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&[1.; 512], &NO).unwrap().0;
        let b = j.import_f64(&[2.; 512], &NO).unwrap().0;
        let old = resource(c.snapshot().unwrap());
        let pair = [a, b];
        let e = j.fft_native_c64_v1(&pair, false, &NO).err().unwrap();
        assert!(
            matches!(e.cause,NativeFftCauseV1::Ledger(e)if(e.code,e.dimension)==(code,Some(dim)))
        );
        assert_eq!(e.paid_work, 0);
        assert_eq!(
            (
                e.counts.copied_pairs,
                e.counts.twiddles,
                e.counts.butterflies,
                e.counts.normalized_pairs,
                e.counts.adoption_words
            ),
            (0, 0, 0, 0, 0)
        );
        assert_eq!(resource(c.snapshot().unwrap()), old);
        drop(pair);
        drop(j);
        clean(&c);
    }
}
#[test]
fn n7e2_r_actual_fft_foreign_context_wrong_job_and_bad_length_prepaid_zero() {
    let (c, l) = ctx(1024, 100000, 1024, 8, 8, 2, 2);
    let j = c.open_job(l, &NO).unwrap();
    let j2 = c.open_job(l, &NO).unwrap();
    let (f, fl) = ctx(1024, 100000, 1024, 8, 8, 2, 1);
    let fj = f.open_job(fl, &NO).unwrap();
    let a = j.import_f64(&[1.; 4], &NO).unwrap().0;
    let wrong = j2.import_f64(&[1.; 4], &NO).unwrap().0;
    let foreign = fj.import_f64(&[1.; 4], &NO).unwrap().0;
    let short = j.import_f64(&[1.; 6], &NO).unwrap().0;
    let old = resource(c.snapshot().unwrap());
    for (owner, other, cause) in [
        (&wrong, &j2, NativeFftCauseV1::WrongJob),
        (&foreign, &fj, NativeFftCauseV1::ForeignContext),
    ] {
        let pair = [
            j.pin_f64(&a.share(), &NO).unwrap(),
            other.pin_f64(&owner.share(), &NO).unwrap(),
        ];
        let e = j.fft_native_c64_v1(&pair, false, &NO).err().unwrap();
        assert_eq!(e.cause, cause);
        assert_eq!(e.paid_work, 0);
        drop(pair);
        assert_eq!(resource(c.snapshot().unwrap()), old);
    }
    let e = j.fft_native_f64_v1(&short, false, &NO).err().unwrap();
    assert_eq!(e.cause, NativeFftCauseV1::Length);
    assert_eq!(e.paid_work, 0);
    assert_eq!(resource(c.snapshot().unwrap()), old);
    let authentic = [
        j.pin_f64(&a.share(), &NO).unwrap(),
        j.pin_f64(&wrong.share(), &NO).unwrap(),
    ];
    let (out, r) = j.fft_native_c64_v1(&authentic, false, &NO).unwrap();
    assert_eq!(
        r.source_owner_ids,
        [Some(a.owner_id()), Some(wrong.owner_id())]
    );
    assert_eq!(r.paid_work, 128);
    drop((out, authentic, a, wrong, short, foreign));
    drop((j, j2, fj));
    clean(&c);
    clean(&f);
}
