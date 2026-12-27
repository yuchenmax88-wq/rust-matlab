//! Public synthetic demonstration of one factor reused for multiple RHS.
use ruat::runtime_experimental::host::{Handle, factor_v1::*};
use std::sync::atomic::AtomicBool;
fn hex(x: [u8; 32]) -> String {
    x.iter().map(|b| format!("{b:02x}")).collect()
}
fn raw(x: &Handle) -> String {
    x.array_f64_span()
        .unwrap()
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cancel = AtomicBool::new(false);
    let a = Handle::dense_f64_nd(&[3, 3], vec![0., 1., 2., 2., 1., 0., 1., 0., 4.])?;
    let q = factor_quote(&a)?;
    let (f, receipt) = factor(&a, LuLimitsV1::default(), &cancel)?;
    assert_eq!(
        f.source_digest(),
        [
            0x34, 0x45, 0x2b, 0x8a, 0x6b, 0x0d, 0xe7, 0x9f, 0xc4, 0xbb, 0xdf, 0x8a, 0x9d, 0x4e,
            0xfb, 0x1c, 0x6c, 0xcf, 0x3a, 0x02, 0x1d, 0x3e, 0xa8, 0xba, 0x7e, 0x2c, 0x7f, 0x5e,
            0x5b, 0x5c, 0xcb, 0x02
        ]
    );
    assert_eq!(
        (q.resident_bytes, q.work, q.payload_bytes, q.poll),
        (168, 1929, 1704, 19)
    );
    println!(
        "A0401_FACTOR|source={}|factor={}|resident={}|work={}|polls={}|pivots={}|swaps={}",
        hex(f.source_digest()),
        hex(f.factor_digest()),
        receipt.factor_numeric_resident_bytes,
        receipt.reserved_work,
        receipt.counts.polls,
        receipt.counts.pivots_completed,
        receipt.counts.pivot_suffix_swaps
    );
    for (name, axes, values, expected) in [
        ("first", [3, 1], vec![-1., -1., 14.], vec![1., -2., 3.]),
        ("second", [3, 1], vec![10., 3., 6.], vec![-1., 4., 2.]),
        (
            "pair",
            [3, 2],
            vec![-1., -1., 14., 10., 3., 6.],
            vec![1., -2., 3., -1., 4., 2.],
        ),
    ] {
        let b = Handle::dense_f64_nd(&axes, values)?;
        let q = f.solve_quote(&b)?;
        let (x, r) = f.solve(&b, LuLimitsV1::default(), &cancel)?;
        assert_eq!(x.array_f64_span()?, expected);
        assert_eq!(r.counts.output_adoptions, 1);
        println!(
            "A0401_SOLVE|name={name}|x={}|resident={}|work={}|polls={}|forward={}|adoptions={}",
            raw(&x),
            r.solve_numeric_resident_bytes,
            q.work,
            r.counts.polls,
            r.counts.forward_pivots_completed,
            r.counts.output_adoptions
        );
    }
    println!("A0401_PASS|same_immutable_factor|no_refactor");
    Ok(())
}
