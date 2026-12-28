use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::*;
use std::sync::atomic::AtomicBool;
fn main() {
    println!(
        "symbolic metadata roles {:?}",
        CONTEXT_SYMBOLIC_METADATA_ROLES_V2
    );
    let l = ResourceLimitsV1 {
        resident_bytes: 4096,
        work_credits: 100000,
        payload_bytes: 4096,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 2,
        owners: 16,
        reservations: 10,
        pins: 20,
        metadata_bytes: 32768,
    };
    let c = AtomicBool::new(false);
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots, &c).unwrap();
    for width in [
        ContextSparseIndexWidthV1::CompactU32,
        ContextSparseIndexWidthV1::WideU64,
    ] {
        let j = ctx.open_job(l, &c).unwrap();
        let (p, _) = j.import_u64(&[0, 2, 5, 7], &c).unwrap();
        let (r, _) = j.import_u64(&[0, 1, 0, 1, 2, 1, 2], &c).unwrap();
        let (v, _) = j.import_f64(&[4., -1., -1., 4., -1., -1., 4.], &c).unwrap();
        let view = j
            .validate_csc(CscShapeV1 { rows: 3, cols: 3 }, &p, &r, &v, &c)
            .unwrap();
        let (plan, receipt) = j
            .analyze_sparse_symbolic(&view, ContextSparseOrderV1::Natural, width, None, None, &c)
            .unwrap();
        println!("{:?} {:?}", plan.descriptor(), receipt);
        assert_eq!(plan.descriptor().f, 5);
        assert_eq!(plan.descriptor().u, 2);
        let bad = j
            .analyze_sparse_symbolic(
                &view,
                ContextSparseOrderV1::Natural,
                width,
                Some(4),
                None,
                &c,
            )
            .err()
            .unwrap();
        println!("bad {:?}", bad);
        drop(v);
        drop(r);
        drop(p);
        drop(j);
        let new = ctx.open_job(l, &c).unwrap();
        let pin = new.pin_sparse_symbolic(&plan, &c).unwrap();
        match pin.arrays() {
            ContextSparseArraysV1::Compact {
                p,
                q,
                lptr,
                lrows,
                incptr,
                pairs,
            } => {
                assert_eq!(p, [0, 1, 2]);
                assert_eq!(q, [0, 1, 2]);
                assert_eq!(lptr, [0, 2, 4, 5]);
                assert_eq!(lrows, [0, 1, 1, 2, 2]);
                assert_eq!(incptr, [0, 0, 1, 2]);
                assert_eq!(pairs, [0, 1, 1, 3]);
            }
            ContextSparseArraysV1::Wide {
                p,
                q,
                lptr,
                lrows,
                incptr,
                pairs,
            } => {
                assert_eq!(p, [0, 1, 2]);
                assert_eq!(q, [0, 1, 2]);
                assert_eq!(lptr, [0, 2, 4, 5]);
                assert_eq!(lrows, [0, 1, 1, 2, 2]);
                assert_eq!(incptr, [0, 0, 1, 2]);
                assert_eq!(pairs, [0, 1, 1, 3]);
            }
        }
        drop(plan);
        drop(pin);
        drop(new);
        assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    }
}
