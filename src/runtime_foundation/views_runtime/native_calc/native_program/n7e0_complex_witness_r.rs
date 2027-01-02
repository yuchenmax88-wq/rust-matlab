//! Actual trusted plan owner-class and lexical-authority tests; child structured.rs.
use super::*;
const CODE: &str = "C=complex(A,B); D=C; X=real(D); Y=imag(C); E=complex(X,Y);";
fn plan(src: &str, shared: bool) -> StructuredProgram {
    let shape = Shape::new(&[257, 1], native_layout::POLICY).unwrap();
    let spec = NativeInputSpec {
        desc: Desc {
            kind: Kind::DenseF64,
            shape,
            nnz: 0,
        },
        layout: Some(native_layout::from_shape(shape, ROOT).unwrap()),
    };
    let inputs = vec![("A".into(), spec), ("B".into(), spec)];
    let owners = BTreeMap::from([
        (
            "A".into(),
            OwnerSeed {
                class: 0,
                bytes: 2056,
            },
        ),
        (
            "B".into(),
            OwnerSeed {
                class: if shared { 0 } else { 1 },
                bytes: 2056,
            },
        ),
    ]);
    StructuredProgram::compile_profiled(
        src,
        inputs,
        super::super::super::native_limits(),
        NativeBindingPolicy::FreshInputsFrozen,
        &owners,
        0,
        16 * 1024 * 1024,
        GemmProfile::OrdinaryF64V1,
    )
    .unwrap()
}
#[test]
fn n7e0_r_actual_complex_sealed_pair_classes_no_numeric_owners() {
    for shared in [false, true] {
        let p = plan(CODE, shared);
        assert!(p.verify_witness().is_ok());
        assert_eq!(p.quote.resident, if shared { 2056 } else { 4112 });
        assert_eq!(p.quote.owners, if shared { 1 } else { 2 });
        assert_eq!(p.quote.work, 0);
        let Node::Region {
            owner, region, ops, ..
        } = &p.tree.nodes[0]
        else {
            panic!()
        };
        assert_eq!(
            region
                .plan
                .inst
                .iter()
                .filter(|i| matches!(i.op, Op::NativeComplex { .. }))
                .count(),
            2
        );
        assert_eq!(
            region
                .plan
                .inst
                .iter()
                .filter(|i| matches!(i.op, Op::NativeComplexProject { .. }))
                .count(),
            2
        );
        assert!(ops.view_calls >= 4);
        for (a, b) in [
            ("D", "C"),
            ("X", "A"),
            ("Y", if shared { "A" } else { "B" }),
        ] {
            assert!(
                owner
                    .0
                    .iter()
                    .any(|(n, rep, root)| n == a && (rep == b || root.as_deref() == Some(b))),
                "{a}/{b} {:?}",
                owner.0
            );
        }
    }
}
#[test]
fn n7e0_r_actual_resealed_counterfeit_complex_operand_refuses() {
    let mut p = plan("C=complex(A,B); X=real(C);", false);
    let Node::Region { region, .. } = &mut p.tree.nodes[0] else {
        panic!()
    };
    let real = region
        .plan
        .inst
        .iter()
        .find_map(|i| match i.op {
            Op::NativeComplex { real, .. } => Some(real),
            _ => None,
        })
        .unwrap();
    let last = region.plan.inst.last_mut().unwrap();
    assert!(matches!(last.op, Op::NativeComplexProject { .. }));
    last.op = Op::NativeComplexProject {
        source: real,
        imag: false,
    };
    region.plan.seal = fingerprint(&region.plan);
    assert!(p.verify_witness().is_err());
}
