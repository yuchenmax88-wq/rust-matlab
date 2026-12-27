//! Actual profile3/v9 mixed N-dimensional array execution.
//! One immutable typed plan, borrowed affine views and explicit materialization.
use ruat::runtime_experimental::host::{Handle, mixed_array_v1::*};
use std::sync::atomic::AtomicBool;
type E = Box<dyn std::error::Error>;
fn seq(parts: impl IntoIterator<Item = MixedPieceV1>) -> Result<MixedSequenceV1, E> {
    let mut s = MixedSequenceV1::new();
    for p in parts {
        s.push(p)?;
    }
    Ok(s)
}

fn main() -> Result<(), E> {
    let mut t = MixedArrayBuilderV1::new();
    let pre = t.numeric("Saved=A;V=nd_slice(A,2,1,2,1);P=Z;")?;
    let sense = t.numeric("P=gemm_f64(H,Y);")?;
    let yes = t.numeric("V=nd_permute(nd_slice(A,2,2,2,-1),3,1,2);")?;
    let no = t.numeric("V=nd_permute(nd_slice(A,2,2,2,1),2,1,3);")?;
    let after = t.numeric("Y=gemm_f64(nd_reshape(U,4,2),K);")?;
    let post = t.numeric("Out=Y;ViewOut=V;TypedOut=U;")?;
    let child = t.numeric("R=nd_materialize(T);")?;
    let branch = MixedPieceV1::if_else("P", "Z", seq([yes])?, seq([no])?)?;
    let call = MixedPieceV1::call("copy", &["V"], "U")?;
    let root = seq([
        pre,
        MixedPieceV1::repeat("N", 3, seq([sense, branch, call, after])?)?,
        post,
    ])?;
    let child = MixedDefinitionV1::new("copy", &["T"], "R", seq([child])?)?;
    let specs = [
        MixedValueSpecV1::dense_owned("A", &[2, 3, 2], 96)?,
        MixedValueSpecV1::dense_owned("U", &[2, 2, 2], 64)?,
        MixedValueSpecV1::dense_owned("Y", &[4, 1], 32)?,
        MixedValueSpecV1::dense_owned("H", &[1, 4], 32)?,
        MixedValueSpecV1::dense_owned("K", &[2, 1], 16)?,
        MixedValueSpecV1::dense_owned("Z", &[1, 1], 8)?,
        MixedValueSpecV1::dense_owned("N", &[1, 1], 8)?,
    ];

    let p = t.compile(root, child, &specs, &AtomicBool::new(false))?;
    let a = Handle::dense_f64_nd(&[2, 3, 2], (1..=12).map(|i| i as f64).collect())?;
    let u = Handle::dense_f64_nd(&[2, 2, 2], vec![0., -0., 0., 0., -0., 0., 0., -0.])?;
    let y = Handle::dense_f64_nd(&[4, 1], vec![-1., 0., -0., 0.])?;
    let h = Handle::dense_f64_nd(&[1, 4], vec![1., 0., 0., 0.])?;
    let k = Handle::dense_f64_nd(&[2, 1], vec![1., -2.])?;
    let z = Handle::dense_f64_nd(&[1, 1], vec![0.])?;
    let q = p.quote(256)?;
    let limits = MixedJobLimitsV1 {
        resident_bytes: q.backing_bytes,
        work: q.total_work,
        payload_bytes: q.payload_bytes,
        response_bytes: q.response_bytes,
    };

    let expected_y: [[u64; 4]; 4] = [
        [
            0xbff0000000000000,
            0x0000000000000000,
            0x8000000000000000,
            0x0000000000000000,
        ],
        [
            0x3ff0000000000000,
            0xc014000000000000,
            0x0000000000000000,
            0xc018000000000000,
        ],
        [
            0xc02e000000000000,
            0xc031000000000000,
            0xc030000000000000,
            0xc032000000000000,
        ],
        [
            0x3ff0000000000000,
            0xc014000000000000,
            0x0000000000000000,
            0xc018000000000000,
        ],
    ];
    let expected_u: [[u64; 8]; 4] = [
        [
            0x0000000000000000,
            0x8000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x8000000000000000,
            0x0000000000000000,
            0x0000000000000000,
            0x8000000000000000,
        ],
        [
            0x4008000000000000,
            0x4022000000000000,
            0x4010000000000000,
            0x4024000000000000,
            0x3ff0000000000000,
            0x401c000000000000,
            0x4000000000000000,
            0x4020000000000000,
        ],
        [
            0x4008000000000000,
            0x4014000000000000,
            0x4010000000000000,
            0x4018000000000000,
            0x4022000000000000,
            0x4026000000000000,
            0x4024000000000000,
            0x4028000000000000,
        ],
        [
            0x4008000000000000,
            0x4022000000000000,
            0x4010000000000000,
            0x4024000000000000,
            0x3ff0000000000000,
            0x401c000000000000,
            0x4000000000000000,
            0x4020000000000000,
        ],
    ];

    for n in 0..=3usize {
        let values = [
            ("A", a.clone()),
            ("U", u.clone()),
            ("Y", y.clone()),
            ("H", h.clone()),
            ("K", k.clone()),
            ("Z", z.clone()),
            ("N", Handle::dense_f64_nd(&[1, 1], vec![n as f64])?),
        ]
        .map(|(name, h)| (name.to_owned(), h));
        let result = p.execute(&values, limits, &AtomicBool::new(false))?;
        let out = result.get("Out").expect("admitted Out binding");
        let typed = result.get("TypedOut").expect("admitted TypedOut binding");
        let view = result.get("ViewOut").expect("admitted ViewOut binding");
        assert!(view.shares_backing(&a));
        assert!(result.get("Saved").unwrap().same_handle(&a));
        assert!(out.same_handle(result.get("Y").unwrap()));
        assert!(typed.same_handle(result.get("U").unwrap()));
        assert!(
            out.array_f64_span()?
                .iter()
                .map(|f| f.to_bits())
                .eq(expected_y[n])
        );
        assert!(
            typed
                .array_f64_span()?
                .iter()
                .map(|f| f.to_bits())
                .eq(expected_u[n])
        );
        let r = result.receipt;
        assert_eq!(r.common.quote, q);
        assert_eq!(r.array.ingress_full_scans, 7);
        assert_eq!(r.array.materialize_calls, n as u64);
        assert_eq!(r.array.materialize_copy_bytes, 64 * n as u64);
        assert_eq!(r.common.storage.gemm_input_copy_bytes, 0);
        let d = view.array_descriptor()?;
        println!(
            "A0102_RUN|N={n}|Y={:?}|materialized={}|borrowed_gemm={}|peak={}|final={}|view_shape={:?}|view_stride={:?}|owner_bytes={}",
            out.array_f64_span()?,
            r.array.materialize_copy_bytes,
            r.common.storage.gemm_borrowed_bytes,
            r.common.progress.peak,
            r.common.progress.final_live,
            &d.axes[..usize::from(d.rank)],
            &d.strides[..usize::from(d.rank)],
            d.backing_bytes
        );
    }
    println!("A0102_RUN|passed|actual_native_gemm_explicit_materialization_same_mixed_driver");
    Ok(())
}
