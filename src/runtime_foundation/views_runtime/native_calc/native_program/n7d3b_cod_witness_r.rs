//! Actual compiler rank cap owner/witness. Child structured.rs.
use super::*;
fn plan(src: &str) -> StructuredProgram {
    let spec = |axes: &[u64]| {
        let shape = Shape::new(axes, native_layout::POLICY).unwrap();
        NativeInputSpec {
            desc: Desc {
                kind: Kind::DenseF64,
                shape,
                nnz: 0,
            },
            layout: Some(native_layout::from_shape(shape, ROOT).unwrap()),
        }
    };
    let inputs = vec![("A".into(), spec(&[4, 3])), ("B".into(), spec(&[4, 2]))];
    let owners = BTreeMap::from([
        (
            "A".into(),
            OwnerSeed {
                class: 0,
                bytes: 96,
            },
        ),
        (
            "B".into(),
            OwnerSeed {
                class: 1,
                bytes: 64,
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
const CODE: &str = "F=dense_qr_ranked(A); G=F; C=qr_cod_factor(A,G); D=C; P=qr_cod_solve(A,F,D,B); Q=P; X=qr_solution(P); R=qr_residual(Q); X2=qr_solution(Q); R2=qr_residual(P); out=X2+R2;";
#[test]
fn n7d3b_r_actual_compiled_authorized_cap_and_alias_classes() {
    let default = plan(CODE);
    let two = plan(&CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,2)"));
    let zero = plan(&CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,0)"));
    for (p, res, owners, work) in [
        (&default, 536, 11, 9161),
        (&two, 496, 11, 8655),
        (&zero, 416, 8, 5613),
    ] {
        assert!(p.verify_witness().is_ok());
        assert_eq!(
            (p.quote.resident, p.quote.owners, p.quote.work),
            (res, owners, work)
        );
        let Node::Region { owner, ops, .. } = &p.tree.nodes[0] else {
            panic!("actual fresh region")
        };
        assert_eq!(
            (
                ops.qr_factors,
                ops.qr_solves,
                ops.qr_solution_calls,
                ops.qr_residual_calls
            ),
            (1, 0, 2, 2)
        );
        for (n, rep) in [("G", "F"), ("D", "C"), ("Q", "P"), ("X2", "X"), ("R2", "R")] {
            assert!(
                owner
                    .0
                    .iter()
                    .any(|(a, b, root)| a == n && b == rep && root.is_none()),
                "{n} {rep}"
            );
        }
    }
    assert_ne!(default.witness, two.witness);
    assert_ne!(two.witness, zero.witness);
    assert_eq!(default.cod_counts().unwrap(), (1, 1, 10));
    assert_eq!(two.cod_counts().unwrap(), (1, 1, 10));
    assert_eq!(zero.cod_counts().unwrap(), (1, 1, 7));
}

// A plausible cap change must fail existing sealed leaf then trusted compiler
// witness even if the changed plan fingerprint is recomputed.
#[test]
fn n7d3b_r_actual_cod_cap_leaf_tamper_rejected() {
    let mut p = plan(&CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,2)"));
    let Node::Region { region, .. } = &mut p.tree.nodes[0] else {
        panic!("actual region")
    };
    let i = region
        .plan
        .inst
        .iter_mut()
        .find(|i| matches!(i.op, Op::NativeQrCodFactor { .. }))
        .unwrap();
    let Op::NativeQrCodFactor {
        matrix,
        factor,
        capacity: 2,
    } = i.op
    else {
        panic!("actual authorized cap")
    };
    i.op = Op::NativeQrCodFactor {
        matrix,
        factor,
        capacity: 3,
    };
    assert_eq!(
        verify_signature_version(
            &region.plan,
            &region.plan.inputs,
            super::super::super::native_limits(),
            10
        )
        .unwrap_err()
        .kind,
        "R_PLAN_IDENTITY"
    );
    region.plan.seal = fingerprint(&region.plan);
    assert_eq!(
        verify_compiler_witness(&region.plan).unwrap_err().kind,
        "R_IR_COMPILER_WITNESS"
    );
}
