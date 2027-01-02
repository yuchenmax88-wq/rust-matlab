//! Actual rectangular compiler-only hint, sealed verifier and owner branch
//! remain within existing reserved transient roles. Child structured.rs.
use super::*;
#[test]
fn n7d4b_r_actual_rect_compiler_and_sealed_scan_role() {
    use std::mem::{align_of as a, size_of as z};
    #[allow(dead_code)]
    struct OldCompiler {
        p: Policy,
        plan: Plan,
        env: BTreeMap<String, usize>,
    }
    // The actual Compiler size (not an imagined packed flag) is priced.
    // It is transient; its unchanged Plan/NativeSignature are existing
    // compiler-owned bodies and no new flag is persisted/sealed.
    assert!(z::<Compiler>() <= z::<OldCompiler>() + a::<Compiler>());
    let compile =
        z::<Compiler>() + 2 * z::<bool>() + z::<&native_layout::NativeSignature>() + z::<&[u64]>();
    let verify = z::<Option<&Inst>>()
        + z::<&native_layout::NativeSignature>()
        + z::<std::slice::Iter<'static, Inst>>()
        + z::<&[u64]>();
    assert_eq!(
        (QR_RECT_COMPILER_LOCAL_ROLE, QR_RECT_VERIFY_LOCAL_ROLE),
        (compile, verify)
    );
    assert!(compile <= 512 && verify <= 512);
    // Conservative additional actual predicate arguments (find borrows the
    // current instruction, shape pattern borrows two axes) still fit the
    // same 512-byte preadmitted fixed frontend capacity, no new retained role.
    assert!(verify + z::<&&Inst>() + 2 * z::<&u64>() <= 512);
    let source = "F=dense_qr_ranked(A); C=qr_cod_factor(A,F);";
    let expected = 512 + source.len() as u128 + 256 * source.len() as u128;
    assert_eq!(lexical_metadata(source, expected as u64).unwrap(), expected);
    assert_eq!(
        lexical_metadata(source, expected as u64 - 1)
            .unwrap_err()
            .code,
        "R_NATIVE_METADATA_LIMIT"
    );
}
#[test]
fn n7d4b_r_actual_rect_owner_scratch_branch_role() {
    use std::mem::size_of as z;
    // Scratch selection is a scalar-only alternative BEFORE observe_pairs
    // expansion. Actual m,n,p,x,cap and converted scratch, cod index and
    // u128 sum; no extra retained Class, Vec, or physical owner.
    let scratch_select = 6 * z::<u64>() + z::<usize>() + z::<u128>();
    assert!(scratch_select <= QR_PAIR_ANALYSIS_ROLE);
    // Existing role is the actual pair expansion and its retained class map,
    // unchanged from narrow COD and QR.
    let pair = z::<Vec<PairClasses>>()
        + 3 * z::<Class>()
        + z::<PairClasses>()
        + z::<&[PairClasses]>()
        + z::<&[Class]>()
        + z::<BTreeMap<usize, (u128, u128)>>()
        + z::<(usize, (u128, u128))>()
        + z::<(u128, u128)>()
        + 2 * z::<u128>()
        + z::<usize>();
    assert_eq!(QR_PAIR_ANALYSIS_ROLE, pair);
}
