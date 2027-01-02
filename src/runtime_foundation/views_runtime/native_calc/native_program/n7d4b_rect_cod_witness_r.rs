//! Actual compiler resource class and sealed COD authorization. Child structured.rs.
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
    let inputs = vec![("A".into(), spec(&[2, 3])), ("B".into(), spec(&[2, 2]))];
    let owners = BTreeMap::from([
        (
            "A".into(),
            OwnerSeed {
                class: 0,
                bytes: 48,
            },
        ),
        (
            "B".into(),
            OwnerSeed {
                class: 1,
                bytes: 32,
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
const CODE: &str = "F=dense_qr_ranked(A); G=F; C=qr_cod_factor(A,G); D=C; P=qr_cod_solve(A,F,D,B); Q=P; X=qr_solution(P); R=qr_residual(Q); X2=qr_solution(Q); R2=qr_residual(P);";
#[test]
fn n7d4b_r_actual_wide_cap_sealed_class_scratch_and_alias() {
    for (cap, peak, owners, work, pins) in [
        (2, 344, 10, 7831, 10),
        (1, 304, 10, 7426, 10),
        (0, 256, 7, 4871, 7),
    ] {
        let code = CODE.replace("qr_cod_factor(A,G)", &format!("qr_cod_factor(A,G,{cap})"));
        let p = plan(&code);
        assert!(p.verify_witness().is_ok());
        assert_eq!(
            (p.quote.resident, p.quote.owners, p.quote.work),
            (peak, owners, work)
        );
        assert_eq!(p.cod_counts().unwrap(), (1, 1, pins));
        let Node::Region {
            owner, region, ops, ..
        } = &p.tree.nodes[0]
        else {
            panic!("actual region")
        };
        assert!(
            region
                .plan
                .inst
                .iter()
                .any(|i| matches!(i.op,Op::NativeQrCodFactor{capacity,..}if capacity==cap))
        );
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
                    .any(|(a, b, root)| a == n && b == rep && root.is_none())
            );
        }
    }
    let p = plan(CODE);
    let Node::Region { region, .. } = &p.tree.nodes[0] else {
        panic!()
    };
    assert!(
        region
            .plan
            .inst
            .iter()
            .any(|i| matches!(i.op, Op::NativeQrCodFactor { capacity: 2, .. }))
    );
}
#[test]
fn n7d4b_r_actual_resealed_wide_without_cod_op_refuses() {
    // Keep the real original lexical COD source, but remove every actual
    // COD instruction and binding from a valid plan. Recompute leaf seal
    // to ensure rejection is not merely stale fingerprint.
    let mut p = plan("F=dense_qr_ranked(A); X=B; C=qr_cod_factor(A,F);");
    let Node::Region { region, .. } = &mut p.tree.nodes[0] else {
        panic!("actual region")
    };
    let last = region.plan.inst.len() - 1;
    assert!(matches!(
        region.plan.inst[last].op,
        Op::NativeQrCodFactor { .. }
    ));
    region.plan.inst.pop();
    region.plan.binds.retain(|(name, _)| name != "C");
    assert!(
        region
            .plan
            .inst
            .iter()
            .any(|i| matches!(i.op, Op::NativeDenseQrRanked(..)))
    );
    assert!(!region.plan.inst.iter().any(|i| matches!(
        i.op,
        Op::NativeQrCodFactor { .. } | Op::NativeQrCodSolve { .. }
    )));
    region.plan.seal = fingerprint(&region.plan);
    let e = verify_signature_version(
        &region.plan,
        &region.plan.inputs,
        super::super::super::native_limits(),
        10,
    )
    .unwrap_err();
    assert_ne!(e.kind, "R_PLAN_IDENTITY");
    assert!(matches!(
        e.kind,
        "R_NATIVE_DENSE_QR_SHAPE" | "R_NATIVE_DENSE_QR_COD_SCOPE" | "R_PLAN_PROFILE"
    ));
}
