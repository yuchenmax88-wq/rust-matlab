//! Executable bounded CSC mixed-host example: one sealed plan, five jobs.
//! No external solver, sparse adapter, matrix densification or file dialect.
use ruat::runtime_experimental::host::{Handle, mixed_csc_v1::*};
use std::sync::atomic::AtomicBool;
type E = Box<dyn std::error::Error>;

fn seq(p: impl IntoIterator<Item = MixedPieceV1>) -> Result<MixedSequenceV1, E> {
    let mut s = MixedSequenceV1::new();
    for p in p {
        s.push(p)?;
    }
    Ok(s)
}
fn le(words: &[f64]) -> Vec<u8> {
    words
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect::<Vec<_>>()
        .into_boxed_slice()
        .into_vec()
}
fn words(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}
fn hex(a: [u8; 32]) -> String {
    a.iter().map(|x| format!("{x:02x}")).collect()
}
fn main() -> Result<(), E> {
    let mut t = MixedCscBuilderV1::new();
    let pre = t.numeric("SavedY=Y;M=B;P=Z;")?;
    let sense = t.numeric("P=gemm_f64(H,Y);")?;
    let yes = t.numeric("M=A;")?;
    let no = t.numeric("M=B;")?;
    let post = t.numeric("Out=Y;")?;
    let child = t.numeric("R=spmv(U,V);")?;
    let branch = MixedPieceV1::if_else("P", "Z", seq([yes])?, seq([no])?)?;
    let call = MixedPieceV1::call("step", &["M", "X"], "Y")?;
    let root = seq([
        pre,
        MixedPieceV1::repeat("N", 6, seq([sense, branch, call])?)?,
        post,
    ])?;
    let child = MixedDefinitionV1::new("step", &["U", "V"], "R", seq([child])?)?;
    let specs = [
        MixedCscInputSpecV1::csc("A", [3, 2], 4, 88),
        MixedCscInputSpecV1::csc("B", [3, 2], 4, 88),
        MixedCscInputSpecV1::dense("H", [1, 3], 24, false),
        MixedCscInputSpecV1::dense("X", [2, 1], 16, false),
        MixedCscInputSpecV1::dense("Y", [3, 1], 24, false),
        MixedCscInputSpecV1::dense("Z", [1, 1], 8, false),
        MixedCscInputSpecV1::dense("N", [1, 1], 8, false),
    ];
    let cancel = AtomicBool::new(false);
    let p = t.compile(root, child, &specs, &cancel)?;
    let a = Handle::csc_canonical([3, 2], vec![0, 2, 3], vec![0, 2, 1], le(&[0.5, 1.0, -0.5]))?;
    let b = Handle::csc_canonical(
        [3, 2],
        vec![0, 2, 4],
        vec![0, 1, 1, 2],
        le(&[-1.0, 0.25, 0.5, -0.5]),
    )?;
    let h = Handle::dense([1, 3], vec![1.0, 0.0, 0.0])?;
    let x = Handle::dense([2, 1], vec![2.0, -4.0])?;
    let seed = Handle::dense([3, 1], vec![-1.0, 0.0, 0.0])?;
    let z = Handle::dense([1, 1], vec![0.0])?;
    let q = p.quote(240)?;
    assert_eq!(
        (
            q.ingress_bytes,
            q.backing_bytes,
            q.admission_work,
            q.execution_work,
            q.total_work,
            q.payload_bytes,
            q.response_bytes
        ),
        (240, 432, 240142, 306825, 546967, 33768, 0)
    );
    let limits = MixedJobLimitsV1 {
        resident_bytes: q.backing_bytes,
        work: q.total_work,
        payload_bytes: q.payload_bytes,
        response_bytes: q.response_bytes,
    };
    println!(
        "A0202_RUN|scope=bounded-csc-mixed-host-experimental|request_id={}|structure_id={}|price_id={}",
        hex(p.request_id()),
        hex(p.identity()),
        hex(p.price_id())
    );
    let mut previous: Option<Handle> = None;
    // Independent exact public arithmetic, receipts and owner-class expectations.
    for (n, want, score, checks, comparisons, terms, visible) in [
        (0u64, [-1.0, 0.0, 0.0], 0.0, 52, 84, 0, 0),
        (1, [1.0, 2.0, 2.0], -1.0, 140, 203, 3, 72),
        (2, [-2.0, -1.5, 2.0], 1.0, 228, 348, 7, 160),
        (5, [1.0, 2.0, 2.0], -2.0, 492, 731, 17, 392),
        (6, [-2.0, -1.5, 2.0], 1.0, 580, 876, 21, 480),
    ] {
        let values = vec![
            ("A".into(), a.clone()),
            ("B".into(), b.clone()),
            ("H".into(), h.clone()),
            ("X".into(), x.clone()),
            ("Y".into(), seed.clone()),
            ("Z".into(), z.clone()),
            ("N".into(), Handle::dense([1, 1], vec![n as f64])?),
        ];
        let r = p.execute(&values, limits, &cancel)?;
        let out = r.get("Out").expect("sealed output");
        let score_handle = r.get("P").expect("sealed score");
        let selected = r.get("M").expect("selected immutable CSC");
        assert_eq!(words(out.as_f64()?), words(&want));
        assert_eq!(words(score_handle.as_f64()?), words(&[score]));
        assert!(r.get("A").unwrap().same_handle(&a));
        assert!(r.get("B").unwrap().same_handle(&b));
        assert!(r.get("X").unwrap().same_handle(&x));
        assert!(r.get("SavedY").unwrap().same_handle(&seed));
        assert!(out.same_handle(r.get("Y").unwrap()));
        assert_eq!(out.same_handle(&seed), n == 0);
        assert_eq!(score_handle.same_handle(&z), n == 0);
        assert!(selected.same_handle(if n % 2 == 0 { &b } else { &a }));
        if let Some(old) = &previous {
            assert!(!out.shares_backing(old));
        }
        assert_eq!(r.receipt.common.quote, q);
        assert_eq!(r.receipt.common.progress.kernels, 2 * n);
        assert_eq!(
            (
                r.receipt.common.progress.started,
                r.receipt.common.progress.returned,
                r.receipt.common.progress.latches
            ),
            (n, n, n)
        );
        assert_eq!(
            (
                r.receipt.common.storage.created_dense_buffers,
                r.receipt.common.storage.created_dense_capacity
            ),
            (2 * n, 32 * n)
        );
        assert_eq!(
            r.receipt.csc_proof,
            CscProofReceiptV1 {
                ingress_scans: 2,
                ingress_visible_bytes: 160,
                unique_roots: 2,
                membership_checks: checks,
                membership_comparisons: comparisons,
            }
        );
        assert_eq!(
            r.receipt.native_spmv,
            NativeSpmvReceiptV1 {
                calls: n,
                terms,
                borrowed_csc_bytes: visible,
                borrowed_rhs_bytes: 16 * n,
                output_bytes: 24 * n,
                adopted_buffers: n,
                ..NativeSpmvReceiptV1::default()
            }
        );
        // These are actual runtime receipt fields, not measured memory/RSS or
        // comparisons against a commercial solver.
        println!(
            "A0202_CASE|N={n}|out={:?}|score={:?}|proof={:?}|native={:?}|progress={:?}|generic_storage={:?}",
            out.as_f64()?,
            score_handle.as_f64()?,
            r.receipt.csc_proof,
            r.receipt.native_spmv,
            r.receipt.common.progress,
            r.receipt.common.storage
        );
        previous = Some(out.clone());
    }
    assert_eq!(words(seed.as_f64()?), words(&[-1.0, 0.0, 0.0]));
    println!("A0202_RUNTIME|passed|5_jobs|1_sealed_plan");
    Ok(())
}
