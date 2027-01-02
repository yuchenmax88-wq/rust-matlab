//! Actual sealed FFT op counts, exact physical owner/slot class and counterfeit witness.
//! Child native_program/structured.rs.
use super::*;
fn plan(src: &str, complex: bool, n: u64) -> StructuredProgram {
    let shape = Shape::new(&[n, 1], native_layout::POLICY).unwrap();
    let spec = NativeInputSpec {
        desc: Desc {
            kind: if complex {
                Kind::DenseC64
            } else {
                Kind::DenseF64
            },
            shape,
            nnz: 0,
        },
        layout: if complex {
            None
        } else {
            Some(native_layout::from_shape(shape, ROOT).unwrap())
        },
    };
    let seeds = BTreeMap::from([(
        "A".into(),
        OwnerSeed {
            class: 0,
            bytes: n * if complex { 16 } else { 8 },
        },
    )]);
    StructuredProgram::compile_profiled(
        src,
        vec![("A".into(), spec)],
        super::super::super::native_limits(),
        NativeBindingPolicy::FreshInputsFrozen,
        &seeds,
        0,
        16 * 1024 * 1024,
        GemmProfile::OrdinaryF64V1,
    )
    .unwrap()
}
#[test]
fn n7e2_r_actual_sealed_fft_owner_class_no_extra_scratch() {
    for (src, complex, work, resident, owners, pins, counts) in [
        (
            "F=fft(A); X=real(F); Y=imag(F);",
            false,
            124,
            96,
            3,
            3,
            [1, 0],
        ),
        (
            "C=complex(A,A); F=fft(C); X=real(F); Y=imag(F);",
            false,
            128,
            96,
            3,
            3,
            [1, 0],
        ),
        (
            "F=fft(A); X=real(F); Y=imag(F);",
            true,
            128,
            128,
            4,
            4,
            [1, 0],
        ),
        (
            "C=complex(A,A); F=fft(C); G=ifft(F); X=real(G); Y=imag(G);",
            false,
            288,
            160,
            5,
            4,
            [1, 1],
        ),
    ] {
        let p = plan(src, complex, 4);
        assert!(p.verify_witness().is_ok());
        assert_eq!(
            (
                p.quote.work,
                p.quote.resident,
                p.quote.owners,
                p.quote.fft_pins
            ),
            (work, resident, owners, pins)
        );
        assert_eq!(p.fft_counts().unwrap(), counts);
        let Node::Region { region, owner, .. } = &p.tree.nodes[0] else {
            panic!()
        };
        assert_eq!(
            region
                .plan
                .inst
                .iter()
                .filter(|i| matches!(i.op, Op::NativeFft { .. }))
                .count(),
            counts.into_iter().sum()
        );
        assert!(
            region
                .plan
                .inst
                .iter()
                .filter(|i| matches!(i.op, Op::NativeFft { .. }))
                .all(|i| i.desc.kind == Kind::DenseC64 && i.native_layout.is_none())
        );
        assert!(
            owner
                .0
                .iter()
                .filter(|(n, _, _)| n == "X" || n == "Y")
                .all(|(_, _, root)| root.is_none())
        );
    }
    let p = plan("F=fft(A);", false, 0);
    assert_eq!(
        (
            p.quote.work,
            p.quote.resident,
            p.quote.owners,
            p.quote.fft_pins
        ),
        (0, 0, 3, 3)
    );
    assert_eq!(p.fft_counts().unwrap(), [1, 0]);
}
#[test]
fn n7e2_r_actual_resealed_fft_leaf_mismatch_refuses() {
    let mut p = plan("F=fft(A); G=ifft(F);", false, 4);
    let Node::Region { region, .. } = &mut p.tree.nodes[0] else {
        panic!()
    };
    let ins = region
        .plan
        .inst
        .iter_mut()
        .find(|i| matches!(i.op, Op::NativeFft { inverse: false, .. }))
        .unwrap();
    let Op::NativeFft { inverse, .. } = &mut ins.op else {
        panic!()
    };
    *inverse = true;
    region.plan.seal = fingerprint(&region.plan);
    assert!(
        p.verify_witness().is_err(),
        "actual root witness must reject independently resealed changed direction"
    );
}
