//! Public SPD example: factor once and solve two independent or paired RHS.
use ruat::runtime_experimental::host::{Handle, chol_v1::*};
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
    let a = Handle::dense_f64_nd(&[3, 3], vec![16., 4., -4., 4., 5., 1., -4., 1., 6.])?;
    let q = factor_quote(&a)?;
    let (f, r) = factor(&a, CholLimitsV1::default(), &cancel)?;
    assert!(f.source_same_handle(&a));
    assert_eq!(
        (q.resident_bytes, q.work, q.payload_bytes, q.poll),
        (120, 2679, 2168, 27)
    );
    println!(
        "A0403_FACTOR|source={}|factor={}|resident={}|work={}|polls={}|condition={}",
        hex(f.source_digest()),
        hex(f.factor_digest()),
        r.factor_numeric_resident_bytes,
        r.reserved_work,
        r.counts.polls,
        f.condition_status()
    );
    for (name, shape, values) in [
        ("first", [3, 1], vec![-4., -3., 12.]),
        ("second", [3, 1], vec![-8., 18., 20.]),
        ("paired", [3, 2], vec![-4., -3., 12., -8., 18., 20.]),
    ] {
        let b = Handle::dense_f64_nd(&shape, values)?;
        let q = f.solve_quote(&b)?;
        let (x, r) = f.solve(&b, CholLimitsV1::default(), &cancel)?;
        assert_eq!(r.counts.output_adoptions, 1);
        assert_eq!(q.resident_bytes, r.solve_numeric_resident_bytes);
        println!(
            "A0403_SOLVE|name={name}|x={}|resident={}|work={}|polls={}|adoptions={}",
            raw(&x),
            q.resident_bytes,
            r.reserved_work,
            r.counts.polls,
            r.counts.output_adoptions
        );
    }
    println!("A0403_PASS|same_immutable_factor|no_refactor|atomic_X");
    Ok(())
}
