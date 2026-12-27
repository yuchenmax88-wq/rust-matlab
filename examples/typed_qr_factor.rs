//! Public synthetic nonzero-residual fit: one reusable CPQR for two RHS.
use ruat::runtime_experimental::host::{Handle, qr_v1::*};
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
    let a = Handle::dense_f64_nd(
        &[4, 3],
        vec![1., 2., 1., 0., 2., 1., 0., 0.5, 4., 0., 3., 1.],
    )?;
    let q = factor_quote(&a)?;
    let (f, r) = factor(&a, QrLimitsV1::default(), &cancel)?;
    assert!(f.source_same_handle(&a));
    assert_eq!(
        (q.resident_bytes, q.work, q.payload_bytes, q.poll),
        (240, 3303, 2288, 53)
    );
    println!(
        "A0402_FACTOR|source={}|factor={}|resident={}|work={}|polls={}|rank={}|condition={}",
        hex(f.source_digest()),
        hex(f.factor_digest()),
        r.factor_numeric_resident_bytes,
        r.reserved_work,
        r.counts.polls,
        f.numerical_rank(),
        f.condition_status()
    );
    let inputs = [
        ("first", [4, 1], vec![8., 0.375, 10.25, 5.25]),
        ("second", [4, 1], vec![15.5, 1.8125, 4.875, 2.375]),
        (
            "paired",
            [4, 2],
            vec![8., 0.375, 10.25, 5.25, 15.5, 1.8125, 4.875, 2.375],
        ),
    ];
    for (name, shape, values) in inputs {
        let b = Handle::dense_f64_nd(&shape, values)?;
        let q = f.solve_quote(&b)?;
        let ((x, residual), r) = f.solve(&b, QrLimitsV1::default(), &cancel)?;
        assert_eq!(
            (r.counts.output_adoptions, r.counts.residual_adoptions),
            (1, 1)
        );
        assert_eq!(q.resident_bytes, r.solve_numeric_resident_bytes);
        println!(
            "A0402_SOLVE|name={name}|x={}|residual={}|resident={}|work={}|polls={}|adoptions={}/{}",
            raw(&x),
            raw(&residual),
            q.resident_bytes,
            r.reserved_work,
            r.counts.polls,
            r.counts.output_adoptions,
            r.counts.residual_adoptions
        );
    }
    println!("A0402_PASS|same_immutable_factor|no_refactor|pair_atomic");
    Ok(())
}
