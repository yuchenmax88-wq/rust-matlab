//! Actual primary witness rejects tampered dense-LU counts before execution.
use super::*;
fn plan() -> StructuredProgram {
    let shape = Shape::new(&[2, 2], native_layout::POLICY).unwrap();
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
                bytes: 32,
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
        "F=dense_lu(A); out=dense_solve(A,F,B);",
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
fn n7b1_r_actual_dense_lu_witness_counter_tamper() {
    for field in 0..4 {
        let mut p = plan();
        assert!(p.verify_witness().is_ok());
        assert_eq!((p.quote.dense_factors, p.quote.dense_solves), (1, 1));
        if field == 0 {
            p.quote.dense_factors = 0;
        } else if field == 1 {
            p.quote.dense_solves = 2;
        } else {
            let Node::Region { ops, .. } = &mut p.tree.nodes[0] else {
                panic!("actual LU region")
            };
            assert_eq!((ops.dense_factors, ops.dense_solves), (1, 1));
            if field == 2 {
                ops.dense_factors = 0;
            } else {
                ops.dense_solves = 2;
            }
        }
        assert_eq!(p.verify_witness().unwrap_err().code, "R_CONTROL_PROOF");
    }
}
