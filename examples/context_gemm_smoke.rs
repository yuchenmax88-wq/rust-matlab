use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
fn main() {
    let lim = ResourceLimitsV1 {
        resident_bytes: 32_000_000,
        work_credits: 500_000_000,
        payload_bytes: 32_000_000,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 3,
        owners: 12,
        reservations: 4,
        pins: 16,
        metadata_bytes: 32768,
    };
    let c = AtomicBool::new(false);
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), slots, &c).unwrap();
    for (m, k, n) in [(7, 5, 9), (17, 17, 17), (513, 257, 385)] {
        let j = ctx.open_job(lim, &c).unwrap();
        let ai = (0..m * k)
            .map(|i| ((i * 17 + 13) % 63) as i128 - 31)
            .collect::<Vec<_>>();
        let bi = (0..k * n)
            .map(|i| ((i * 29 + 7) % 59) as i128 - 29)
            .collect::<Vec<_>>();
        let a = ai.iter().map(|&x| x as f64 / 16.).collect::<Vec<_>>();
        let b = bi.iter().map(|&x| x as f64 / 32.).collect::<Vec<_>>();
        let (ap, _) = j.import_f64(&a, &c).unwrap();
        let (bp, _) = j.import_f64(&b, &c).unwrap();
        let before = ctx.snapshot().unwrap();
        let (o, r) = j
            .gemm_f64(&ap, [m as u64, k as u64], &bp, [k as u64, n as u64], &c)
            .unwrap();
        let cc = m * n;
        let w = (m * k + k * n + 2 * cc + 2 * cc * k) as u128;
        assert_eq!(r.work.authorized, w);
        assert_eq!(r.work.prepaid, w);
        assert_eq!(r.work.unused, 0);
        assert_eq!(
            r.completed,
            [
                (m * k) as u128,
                (k * n) as u128,
                cc as u128,
                (cc * k) as u128,
                cc as u128
            ]
        );
        assert_eq!(
            ctx.snapshot().unwrap().allocator_attempts,
            before.allocator_attempts + 1
        );
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes + r.actual_capacity_bytes
        );
        for i in (0..cc).step_by(if cc < 1000 { 1 } else { 17 }) {
            let row = i % m;
            let col = i / m;
            let exact = (0..k)
                .map(|t| ai[t * m + row] * bi[col * k + t])
                .sum::<i128>();
            assert_eq!(o.as_slice()[i], exact as f64 / 512.);
        }
        assert_eq!(ap.as_slice(), a);
        assert_eq!(bp.as_slice(), b);
        let tracked = o.share();
        drop(o);
        drop(ap);
        drop(bp);
        drop(j);
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            r.actual_capacity_bytes
        );
        let jp = ctx.open_job(lim, &c).unwrap();
        let pinned = jp.pin_f64(&tracked, &c).unwrap();
        assert_eq!(pinned.len(), cc as u64);
        drop(pinned);
        drop(jp);
        drop(tracked);
        assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
        println!(
            "shape {m}x{k}x{n}: authorized={w}, output={}, actual bytes={}, prepay refills={}",
            cc, r.actual_capacity_bytes, r.work.refills
        );
    }
    let j = ctx.open_job(lim, &c).unwrap();
    let (a, _) = j.import_f64(&[1., 2., 3., 4.], &c).unwrap();
    let (o, r) = j.gemm_f64(&a, [2, 2], &a, [2, 2], &c).unwrap();
    assert_eq!(o.as_slice(), [7., 10., 15., 22.]);
    assert_eq!(r.completed, [4, 4, 4, 8, 4]);
    drop(o);
    let (max, _) = j.import_f64(&[f64::MAX], &c).unwrap();
    let (two, _) = j.import_f64(&[2.], &c).unwrap();
    let before = ctx.snapshot().unwrap();
    let e = j.gemm_f64(&max, [1, 1], &two, [1, 1], &c).err().unwrap();
    assert!(matches!(
        e.kind,
        NativeGemmErrorKindV1::Kernel(GemmCoreRejectV1::NonFinite {
            phase: GemmCorePhaseV1::Finalize,
            offset: 0,
            ..
        })
    ));
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
    assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
    drop(two);
    drop(max);
    drop(a);
    drop(j);
    assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    println!("alias and overflow rollback verified");
}
