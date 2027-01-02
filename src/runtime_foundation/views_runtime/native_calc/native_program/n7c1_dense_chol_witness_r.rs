//! Actual primary witness rejects tampered dense-Cholesky counts before execution.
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
        "F=dense_chol(A); out=dense_chol_solve(A,F,B);",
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
fn n7c1_r_actual_dense_chol_witness_counter_tamper() {
    for field in 0..4 {
        let mut p = plan();
        assert!(p.verify_witness().is_ok());
        assert_eq!((p.quote.chol_factors, p.quote.chol_solves), (1, 1));
        if field == 0 {
            p.quote.chol_factors = 0;
        } else if field == 1 {
            p.quote.chol_solves = 2;
        } else {
            let Node::Region { ops, .. } = &mut p.tree.nodes[0] else {
                panic!("actual Cholesky region")
            };
            assert_eq!((ops.chol_factors, ops.chol_solves), (1, 1));
            if field == 2 {
                ops.chol_factors = 0;
            } else {
                ops.chol_solves = 2;
            }
        }
        assert_eq!(p.verify_witness().unwrap_err().code, "R_CONTROL_PROOF");
    }
}
// Append to native_calc/native_program/n7c1_dense_chol_witness_r.rs.
// Independently reconstruct the actual pre-N7c1 quote and Node shapes.
#[test]
fn n7c1_r_actual_compact_quote_retains_pre_chol_layout() {
    use std::mem::{align_of as a, size_of as z};
    #[allow(dead_code)]
    struct OldOperationQuote {
        new_words: u128,
        work: u128,
        scale_calls: usize,
        gemm_calls: usize,
        two_sources: bool,
        view_calls: usize,
        materialize_calls: usize,
        dynamic_index_calls: u128,
        dynamic_selector_reads: u128,
        new_owners: usize,
        lu_factors: usize,
        lu_solves: usize,
        lu_reservations: u32,
        dense_factors: usize,
        dense_solves: usize,
    }
    #[allow(dead_code)]
    struct OldControlQuote {
        work: u128,
        resident: u128,
        owners: u128,
        two_sources: bool,
        lu_factors: usize,
        lu_solves: usize,
        lu_reservations: u32,
        dense_factors: usize,
        dense_solves: usize,
    }
    #[allow(dead_code)]
    enum OldNode {
        Call {
            site: Arc<CallSite>,
            id: usize,
            owner: OwnerProof,
        },
        Region {
            region: VerifiedNativeRegion,
            span: Span,
            ops: OldOperationQuote,
            owner: OwnerProof,
        },
        If {
            left: Scalar,
            right: Scalar,
            yes: TypedBlock,
            no: TypedBlock,
            span: Span,
            owner: OwnerProof,
        },
        Repeat {
            count: Scalar,
            max: u64,
            body: TypedBlock,
            span: Span,
            owner: OwnerProof,
            carry: OwnerProof,
        },
    }
    assert_eq!(z::<[DenseOpCount; 8]>(), 16);
    #[cfg(target_pointer_width = "64")]
    assert_eq!(z::<[DenseOpCount; 8]>(), 2 * z::<usize>());
    #[cfg(target_pointer_width = "32")]
    {
        assert!(z::<NativeOperationQuote>() >= z::<OldOperationQuote>());
        assert!(z::<ControlQuote>() >= z::<OldControlQuote>());
        assert!(z::<Node>() >= z::<OldNode>());
        assert!(a::<NativeOperationQuote>() >= a::<OldOperationQuote>());
        assert!(a::<ControlQuote>() >= a::<OldControlQuote>());
        assert!(a::<Node>() >= a::<OldNode>());
    }
    // The real verifier/compiler's existing region size is at most 4096,
    // not a new limit on numerical shape, work or execution progress.
    assert!(u64::from(DenseOpCount::MAX) >= 4096);
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        (z::<NativeOperationQuote>(), a::<NativeOperationQuote>()),
        (z::<OldOperationQuote>(), a::<OldOperationQuote>())
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        (z::<ControlQuote>(), a::<ControlQuote>()),
        (z::<OldControlQuote>(), a::<OldControlQuote>())
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!((z::<Node>(), a::<Node>()), (z::<OldNode>(), a::<OldNode>()));
}
fn n7c1_old_plan(source: &str) -> StructuredProgram {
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
#[test]
fn n7c1_r_actual_legacy_zero_chol_witness_injection_rejects() {
    for source in ["out=A+B;", "F=dense_lu(A); out=dense_solve(A,F,B);"] {
        for field in 0..4 {
            let mut p = n7c1_old_plan(source);
            assert!(p.verify_witness().is_ok());
            assert_eq!((p.quote.chol_factors, p.quote.chol_solves), (0, 0));
            let Node::Region { ops, .. } = &p.tree.nodes[0] else {
                panic!("actual old region")
            };
            assert_eq!((ops.chol_factors, ops.chol_solves), (0, 0));
            match field {
                0 => p.quote.chol_factors = 1,
                1 => p.quote.chol_solves = 1,
                _ => {
                    let Node::Region { ops, .. } = &mut p.tree.nodes[0] else {
                        panic!("actual old region")
                    };
                    if field == 2 {
                        ops.chol_factors = 1
                    } else {
                        ops.chol_solves = 1
                    }
                }
            }
            assert_eq!(p.verify_witness().unwrap_err().code, "R_CONTROL_PROOF");
        }
    }
}
