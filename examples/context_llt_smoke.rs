use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::*;
use std::sync::atomic::AtomicBool;
fn main() {
    println!("roles {:?}", CONTEXT_LLT_METADATA_ROLES_V2);
    let lim = ResourceLimitsV1 {
        resident_bytes: 16384,
        work_credits: 500000,
        payload_bytes: 16384,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 2,
        owners: 32,
        reservations: 10,
        pins: 40,
        metadata_bytes: 65536,
    };
    let c = AtomicBool::new(false);
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), slots, &c).unwrap();
    for width in [
        ContextSparseIndexWidthV1::CompactU32,
        ContextSparseIndexWidthV1::WideU64,
    ] {
        let j = ctx.open_job(lim, &c).unwrap();
        let (p, _) = j.import_u64(&[0, 2, 5, 7], &c).unwrap();
        let (r, _) = j.import_u64(&[0, 1, 0, 1, 2, 1, 2], &c).unwrap();
        let (v, _) = j.import_f64(&[4., -1., -1., 4., -1., -1., 4.], &c).unwrap();
        let view = j
            .validate_csc(CscShapeV1 { rows: 3, cols: 3 }, &p, &r, &v, &c)
            .unwrap();
        let (plan, _) = j
            .analyze_sparse_symbolic(&view, ContextSparseOrderV1::Natural, width, None, None, &c)
            .unwrap();
        let pp = j.pin_sparse_symbolic(&plan, &c).unwrap();
        let (factor, receipt) = j.factor_sparse_llt(&view, &pp, &c).unwrap();
        println!("{:?} {:?}", factor.descriptor(), receipt);
        assert_eq!(factor.descriptor().f, 5);
        let bad_v = j
            .import_f64(&[4., -1., -1.0000000000000002, 4., -1., -1., 4.], &c)
            .unwrap()
            .0;
        let bad = j
            .validate_csc(CscShapeV1 { rows: 3, cols: 3 }, &p, &r, &bad_v, &c)
            .unwrap();
        let err = j.factor_sparse_llt(&bad, &pp, &c).err().unwrap();
        println!("asymmetry {:?}", err);
        drop(bad_v);
        drop(pp);
        drop(plan);
        drop(v);
        drop(r);
        drop(p);
        drop(j);
        let new = ctx.open_job(lim, &c).unwrap();
        let fp = new.pin_sparse_llt(&factor, &c).unwrap();
        let x = fp.factor_values();
        assert_eq!(x.len(), 5);
        assert!((x[0] - 1.).abs() < 1e-14);
        assert!((x[1] + 0.25).abs() < 1e-14);
        assert!((x[2] - 0.9375_f64.sqrt()).abs() < 1e-14);
        assert!((x[3] + 0.25 / x[2]).abs() < 1e-14);
        assert!((x[4] - (1. - x[3] * x[3]).sqrt()).abs() < 1e-14);
        assert_eq!(new.snapshot().unwrap().distinct_pins, 10);
        drop(factor);
        drop(fp);
        drop(new);
        assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    }
    irregular();
}

fn irregular() {
    let lim = ResourceLimitsV1 {
        resident_bytes: 65536,
        work_credits: 2_000_000,
        payload_bytes: 65536,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 2,
        owners: 32,
        reservations: 10,
        pins: 40,
        metadata_bytes: 65536,
    };
    let c = AtomicBool::new(false);
    let ctx = create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim), slots, &c).unwrap();
    let a = [
        [8.0, -1.0, 0.0, -0.5],
        [-1.0, 8.0, -0.75, 0.0],
        [0.0, -0.75, 8.0, -1.25],
        [-0.5, 0.0, -1.25, 8.0],
    ];
    let mut previous = None;
    for exp in [-500, 0, 500] {
        for width in [
            ContextSparseIndexWidthV1::CompactU32,
            ContextSparseIndexWidthV1::WideU64,
        ] {
            let j = ctx.open_job(lim, &c).unwrap();
            let (p, _) = j.import_u64(&[0, 3, 6, 9, 12], &c).unwrap();
            let (r, _) = j
                .import_u64(&[0, 1, 3, 0, 1, 2, 1, 2, 3, 0, 2, 3], &c)
                .unwrap();
            let vs = [
                8., -1., -0.5, -1., 8., -0.75, -0.75, 8., -1.25, -0.5, -1.25, 8.,
            ]
            .map(|x| x * 2_f64.powi(exp));
            let (v, _) = j.import_f64(&vs, &c).unwrap();
            let (o, _) = j.import_u64(&[2, 0, 3, 1], &c).unwrap();
            let view = j
                .validate_csc(CscShapeV1 { rows: 4, cols: 4 }, &p, &r, &v, &c)
                .unwrap();
            let (plan, _) = j
                .analyze_sparse_symbolic(
                    &view,
                    ContextSparseOrderV1::Provided(&o),
                    width,
                    None,
                    None,
                    &c,
                )
                .unwrap();
            let pp = j.pin_sparse_symbolic(&plan, &c).unwrap();
            let (factor, _) = j.factor_sparse_llt(&view, &pp, &c).unwrap();
            assert_eq!(factor.descriptor().f, 9);
            let fp = j.pin_sparse_llt(&factor, &c).unwrap();
            let mut ll = [[0.0_f64; 4]; 4];
            let map = [2, 0, 3, 1];
            match fp.plan_arrays() {
                ContextSparseArraysV1::Compact { lptr, lrows, .. } => {
                    for j in 0..4 {
                        for s in lptr[j] as usize..lptr[j + 1] as usize {
                            ll[lrows[s] as usize][j] = fp.factor_values()[s];
                        }
                    }
                }
                ContextSparseArraysV1::Wide { lptr, lrows, .. } => {
                    for j in 0..4 {
                        for s in lptr[j] as usize..lptr[j + 1] as usize {
                            ll[lrows[s] as usize][j] = fp.factor_values()[s];
                        }
                    }
                }
            }
            let mut residual = 0.0_f64;
            for i in 0..4 {
                for j in 0..4 {
                    let got = (0..4).map(|k| ll[i][k] * ll[j][k]).sum::<f64>();
                    residual = residual.max((got - a[map[i]][map[j]] / 8.0).abs());
                }
            }
            assert!(residual < 5e-15);
            let bits = fp
                .factor_values()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>();
            if let Some(ref old) = previous {
                assert_eq!(&bits, old);
            } else {
                previous = Some(bits);
            }
            println!(
                "irregular exp={exp} width={width:?} residual={residual:e} F={} U={}",
                factor.descriptor().f,
                factor.descriptor().u
            );
            drop(fp);
            drop(factor);
            drop(pp);
            drop(plan);
            drop(o);
            drop(v);
            drop(r);
            drop(p);
            drop(j);
            assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
        }
    }
}
