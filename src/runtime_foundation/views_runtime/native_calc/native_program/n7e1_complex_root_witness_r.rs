//! Actual source-root classes and private root-plane ownership witness.
//! Child native_program/structured.rs.
use super::*;
fn plan(src: &str, shared: bool) -> StructuredProgram {
    let shape = Shape::new(&[257, 1], native_layout::POLICY).unwrap();
    let spec = NativeInputSpec {
        desc: Desc {
            kind: Kind::DenseC64,
            shape,
            nnz: 0,
        },
        layout: None,
    };
    let input = vec![("C".into(), spec), ("D".into(), spec)];
    let owners = BTreeMap::from([
        (
            "C".into(),
            OwnerSeed {
                class: 0,
                bytes: 4112,
            },
        ),
        (
            "D".into(),
            OwnerSeed {
                class: usize::from(!shared),
                bytes: 4112,
            },
        ),
    ]);
    StructuredProgram::compile_profiled(
        src,
        input,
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
fn n7e1_r_actual_root_pair_classes_alias_unused_and_projection() {
    for shared in [false, true] {
        let alias = plan("Z=C;", shared);
        assert!(alias.verify_witness().is_ok());
        assert_eq!(alias.complex_counts().unwrap(), [0, 0, 0]);
        assert_eq!(
            (alias.quote.resident, alias.quote.owners, alias.quote.work),
            if shared { (4112, 2, 0) } else { (8224, 4, 0) }
        );
        let p = plan(
            "Z=C; X=real(Z); Y=imag(C); U=real(D); V=imag(D); E=complex(Y,X);",
            shared,
        );
        assert!(p.verify_witness().is_ok());
        assert_eq!(p.complex_counts().unwrap(), [1, 2, 2]);
        assert_eq!(
            (p.quote.resident, p.quote.owners, p.quote.work),
            if shared { (4112, 2, 0) } else { (8224, 4, 0) }
        );
        let Node::Region { region, owner, .. } = &p.tree.nodes[0] else {
            panic!()
        };
        assert_eq!(
            region
                .plan
                .inst
                .iter()
                .filter(|i| matches!(i.op, Op::NativeComplexProject { .. }))
                .count(),
            4
        );
        assert!(
            owner
                .0
                .iter()
                .any(|(n, _, root)| n == "X" && root.as_deref() == Some("\0RC"))
        );
        assert!(
            owner
                .0
                .iter()
                .any(|(n, _, root)| n == "Y" && root.as_deref() == Some("\0IC"))
        );
        let expected = if shared { "\0RC" } else { "\0RD" };
        assert!(
            owner
                .0
                .iter()
                .any(|(n, _, root)| n == "U" && root.as_deref() == Some(expected))
        );
    }
}
