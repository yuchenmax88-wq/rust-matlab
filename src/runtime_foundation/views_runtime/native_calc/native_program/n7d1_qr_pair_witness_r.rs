//! Actual compiled native owner proof and QR-only sealed counters. Uses
//! genuine parser/IR compiler; no synthesized Classes or receipt slots.
use super::*;
fn plan(source: &str, three: bool) -> StructuredProgram {
    let shape = Shape::new(&[3, 2], native_layout::POLICY).unwrap();
    let spec = NativeInputSpec {
        desc: Desc {
            kind: Kind::DenseF64,
            shape,
            nnz: 0,
        },
        layout: Some(native_layout::from_shape(shape, ROOT).unwrap()),
    };
    let names = if three {
        vec!["A", "B", "C"]
    } else {
        vec!["A", "B"]
    };
    let inputs = names.iter().map(|n| ((*n).to_owned(), spec)).collect();
    let owners = names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            (
                (*n).to_owned(),
                OwnerSeed {
                    class: i,
                    bytes: 48,
                },
            )
        })
        .collect();
    StructuredProgram::compile_profiled(
        source,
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
const REPEAT: &str = "F=dense_qr(A); G=F; P=dense_qr_solve(A,G,B); Q=P; X=qr_solution(P); R=qr_residual(Q); X2=qr_solution(Q); R2=qr_residual(P); out=X2+R2;";
#[test]
fn n7d1_r_actual_pair_owner_proof_component_alias_and_distinct() {
    let p = plan(REPEAT, false);
    assert!(p.verify_witness().is_ok());
    let q = &p.quote;
    assert_eq!(
        (
            q.qr_factors,
            q.qr_solves,
            q.qr_solution_calls,
            q.qr_residual_calls
        ),
        (1, 1, 2, 2)
    );
    assert_eq!((q.resident, q.owners), (256, 8));
    let Node::Region { owner, ops, .. } = &p.tree.nodes[0] else {
        panic!("actual QR region")
    };
    assert_eq!(ops.new_owners, 6); // three factor + two solve + one addition
    assert_eq!(ops.view_calls, 4);
    for (n, rep) in [("G", "F"), ("Q", "P"), ("X2", "X"), ("R2", "R")] {
        assert!(
            owner
                .0
                .iter()
                .any(|(a, b, root)| a == n && b == rep && root.is_none()),
            "actual alias {n} to {rep}"
        );
    }
    assert!(!owner.0.iter().any(|(a, b, _)| matches!(
        (a.as_str(), b.as_str()),
        ("R", "X") | ("X", "R") | ("R2", "X") | ("X2", "R")
    )));
    let once = plan(
        "F=dense_qr(A); P=dense_qr_solve(A,F,B); X=qr_solution(P); R=qr_residual(P); out=X+R;",
        false,
    );
    assert_eq!(
        (once.quote.resident, once.quote.owners, once.quote.work),
        (q.resident, q.owners, q.work)
    );
    let two = plan(
        "F=dense_qr(A); P=dense_qr_solve(A,F,B); Q=dense_qr_solve(A,F,C); X=qr_solution(P); R=qr_residual(Q); out=X+R;",
        true,
    );
    assert_eq!(
        (
            two.quote.qr_factors,
            two.quote.qr_solves,
            two.quote.resident,
            two.quote.owners
        ),
        (1, 2, 352, 11)
    );
    let Node::Region { owner, .. } = &two.tree.nodes[0] else {
        panic!("actual distinct solve region")
    };
    assert!(!owner.0.iter().any(|(a, b, _)| a == "Q" && b == "P"));
}
#[test]
fn n7d1_r_actual_qr_all_four_counter_witness_mutations() {
    for field in 0..8 {
        let mut p = plan(REPEAT, false);
        assert!(p.verify_witness().is_ok());
        if field < 4 {
            match field {
                0 => p.quote.qr_factors = 0,
                1 => p.quote.qr_solves = 0,
                2 => p.quote.qr_solution_calls = 0,
                _ => p.quote.qr_residual_calls = 0,
            }
        } else {
            let Node::Region { ops, .. } = &mut p.tree.nodes[0] else {
                panic!("actual QR region")
            };
            match field {
                4 => ops.qr_factors = 0,
                5 => ops.qr_solves = 0,
                6 => ops.qr_solution_calls = 0,
                _ => ops.qr_residual_calls = 0,
            }
        }
        assert_eq!(p.verify_witness().unwrap_err().code, "R_CONTROL_PROOF");
    }
    for field in 0..8 {
        let mut p = plan("out=A+B;", false);
        assert!(p.verify_witness().is_ok());
        assert_eq!(
            (
                p.quote.qr_factors,
                p.quote.qr_solves,
                p.quote.qr_solution_calls,
                p.quote.qr_residual_calls
            ),
            (0, 0, 0, 0)
        );
        if field < 4 {
            match field {
                0 => p.quote.qr_factors = 1,
                1 => p.quote.qr_solves = 1,
                2 => p.quote.qr_solution_calls = 1,
                _ => p.quote.qr_residual_calls = 1,
            }
        } else {
            let Node::Region { ops, .. } = &mut p.tree.nodes[0] else {
                panic!("actual old region")
            };
            match field {
                4 => ops.qr_factors = 1,
                5 => ops.qr_solves = 1,
                6 => ops.qr_solution_calls = 1,
                _ => ops.qr_residual_calls = 1,
            }
        }
        assert_eq!(p.verify_witness().unwrap_err().code, "R_CONTROL_PROOF");
    }
}
#[test]
fn n7d1_r_actual_pair_analysis_metadata_role() {
    use std::mem::size_of as z;
    // Each true pair side table entry carries its two concrete classes; priced
    // Vec capacity is checked after allocation, before any owner analysis.
    assert_eq!(
        QR_PAIR_ANALYSIS_ROLE,
        z::<Vec<PairClasses>>()
            + 3 * z::<Class>()
            + z::<PairClasses>()
            + z::<&[PairClasses]>()
            + z::<&[Class]>()
            + z::<BTreeMap<usize, (u128, u128)>>()
            + z::<(usize, (u128, u128))>()
            + z::<(u128, u128)>()
            + 2 * z::<u128>()
            + z::<usize>()
    );
}
