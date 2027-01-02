//! Actual compiler rank-policy op identity, paired owner proof and tariff.
//! Child of structured.rs; uses same existing verified compiler and witness.
use super::*;
fn ranked_plan(src: &str) -> StructuredProgram {
    let shape = Shape::new(&[3, 2], native_layout::POLICY).unwrap();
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
                bytes: 48,
            },
        ),
        (
            "B".into(),
            OwnerSeed {
                class: 1,
                bytes: 48,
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
const RANKED: &str = "F=dense_qr_ranked(A); G=F; P=dense_qr_solve(A,G,B); Q=P; X=qr_solution(P); R=qr_residual(Q); X2=qr_solution(Q); R2=qr_residual(P); out=X2+R2;";
#[test]
fn n7d2_r_actual_rank_mode_compiler_witness_and_pair_roles() {
    let r = ranked_plan(RANKED);
    let old = ranked_plan(&RANKED.replace("dense_qr_ranked", "dense_qr"));
    assert!(r.verify_witness().is_ok() && old.verify_witness().is_ok());
    assert_eq!(r.qr_modes(), (false, true));
    assert_eq!(old.qr_modes(), (true, false));
    assert_ne!(r.witness, old.witness);
    assert_eq!(
        (r.quote.resident, r.quote.owners),
        (old.quote.resident, old.quote.owners)
    );
    assert_eq!((r.quote.resident, r.quote.owners), (256, 8));
    assert_eq!(r.quote.work - old.quote.work, (2766 - 2594) + (1997 - 1961));
    let Node::Region { owner, ops, .. } = &r.tree.nodes[0] else {
        panic!("genuine ranked region")
    };
    assert_eq!(
        (
            ops.qr_factors,
            ops.qr_solves,
            ops.qr_solution_calls,
            ops.qr_residual_calls
        ),
        (1, 1, 2, 2)
    );
    for (n, rep) in [("G", "F"), ("Q", "P"), ("X2", "X"), ("R2", "R")] {
        assert!(
            owner
                .0
                .iter()
                .any(|(a, b, root)| a == n && b == rep && root.is_none())
        );
    }
    let mixed = ranked_plan(
        "F=dense_qr_ranked(A); G=dense_qr(A); P=dense_qr_solve(A,F,B); X=qr_solution(P);",
    );
    assert_eq!(mixed.qr_modes(), (true, true));
    assert!(mixed.verify_witness().is_ok()); // actual primary rejects this valid typed plan before admission.
}
#[test]
fn n7d2_r_actual_rank_mode_leaf_policy_tamper_rejects() {
    let mut p = ranked_plan(RANKED);
    let Node::Region { region, .. } = &mut p.tree.nodes[0] else {
        panic!("genuine ranked region")
    };
    let inst = region
        .plan
        .inst
        .iter_mut()
        .find(|i| matches!(i.op, Op::NativeDenseQrRanked(..)))
        .unwrap();
    let Op::NativeDenseQrRanked(a) = inst.op else {
        unreachable!()
    };
    inst.op = Op::NativeDenseQr(a);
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
    ); // actual leaf and enclosing compiler witness.
}
