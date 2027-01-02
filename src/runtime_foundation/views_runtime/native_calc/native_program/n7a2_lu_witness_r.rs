//! Actual structured compiler witness rejects mutated LU count/reservation projections.
use super::*;

fn plan() -> StructuredProgram {
    let matrix = Shape::new(&[2, 2], native_layout::POLICY).unwrap();
    let rhs = Shape::new(&[2, 1], native_layout::POLICY).unwrap();
    let inputs = vec![
        (
            "A".into(),
            NativeInputSpec {
                desc: Desc {
                    kind: Kind::CscF64,
                    shape: matrix,
                    nnz: 4,
                },
                layout: None,
            },
        ),
        (
            "b".into(),
            NativeInputSpec {
                desc: Desc {
                    kind: Kind::DenseF64,
                    shape: rhs,
                    nnz: 0,
                },
                layout: Some(native_layout::from_shape(rhs, ROOT).unwrap()),
            },
        ),
    ];
    let owners = BTreeMap::from([
        (
            "A".into(),
            OwnerSeed {
                class: 0,
                bytes: 88,
            },
        ),
        (
            "b".into(),
            OwnerSeed {
                class: 1,
                bytes: 16,
            },
        ),
    ]);
    StructuredProgram::compile_profiled(
        "F=csc_lu(A,4,1,0); out=csc_solve(A,F,b,1,0);",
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
fn n7a2_r_actual_lu_witness_counter_and_capacity_tampering() {
    for field in 0..6 {
        let mut p = plan();
        assert!(p.verify_witness().is_ok());
        assert_eq!(
            (
                p.quote.lu_factors,
                p.quote.lu_solves,
                p.quote.lu_reservations
            ),
            (1, 1, 4)
        );
        if field < 3 {
            match field {
                0 => p.quote.lu_factors = 0,
                1 => p.quote.lu_solves = 2,
                _ => p.quote.lu_reservations = 3,
            }
        } else {
            let Node::Region { ops, .. } = &mut p.tree.nodes[0] else {
                panic!("actual LU region")
            };
            assert_eq!(
                (ops.lu_factors, ops.lu_solves, ops.lu_reservations),
                (1, 1, 4)
            );
            match field {
                3 => ops.lu_factors = 0,
                4 => ops.lu_solves = 2,
                _ => ops.lu_reservations = 3,
            }
        }
        assert_eq!(p.verify_witness().unwrap_err().code, "R_CONTROL_PROOF");
    }
}
