//! Actual build-only profile3/v9 N-dimensional array capability.
//! This example deliberately checks compilation/pricing only; no execution.
use ruat::runtime_experimental::host::{Handle, mixed_array_v1::*};
use std::sync::atomic::AtomicBool;
type E = Box<dyn std::error::Error>;
fn seq(parts: impl IntoIterator<Item = MixedPieceV1>) -> Result<MixedSequenceV1, E> {
    let mut s = MixedSequenceV1::new();
    for p in parts {
        s.push(p)?;
    }
    Ok(s)
}
fn hex(a: [u8; 32]) -> String {
    a.iter().map(|x| format!("{x:02x}")).collect()
}
fn main() -> Result<(), E> {
    // Exact native owner and rank-aware metadata; no array result is claimed.
    let lanes = vec![1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 11., 12.];
    let ptr = lanes.as_ptr();
    let a = Handle::dense_f64_nd(&[2, 3, 2], lanes)?;
    let d = a.array_descriptor()?;
    assert_eq!(
        (
            d.rank,
            d.parent_rank,
            d.logical,
            d.backing_bytes,
            d.offset_elements
        ),
        (3, 3, 12, 96, 0)
    );
    assert_eq!(d.strides, [1, 2, 6, 0, 0, 0, 0, 0]);
    assert_eq!(a.array_f64_span()?.as_ptr(), ptr);
    assert_eq!(a.array_f64_at(&[2, 3, 2])?, 12.);
    assert!(a.as_f64().is_err());
    let mut t = MixedArrayBuilderV1::new();
    let pre = t.numeric("Saved=A;V=nd_slice(A,2,1,2,1);P=Z;")?;
    let sense = t.numeric("P=gemm_f64(H,Y);")?;
    let yes = t.numeric("V=nd_permute(nd_slice(A,2,2,2,-1),3,1,2);")?;
    let no = t.numeric("V=nd_permute(nd_slice(A,2,2,2,1),2,1,3);")?;
    let after = t.numeric("Y=gemm_f64(nd_reshape(U,4,2),K);")?;
    let post = t.numeric("Out=Y;ViewOut=V;TypedOut=U;")?;
    let child = t.numeric("R=nd_materialize(T);")?;
    let branch = MixedPieceV1::if_else("P", "Z", seq([yes])?, seq([no])?)?;
    let call = MixedPieceV1::call("copy", &["V"], "U")?;
    let root = seq([
        pre,
        MixedPieceV1::repeat("N", 3, seq([sense, branch, call, after])?)?,
        post,
    ])?;
    let child = MixedDefinitionV1::new("copy", &["T"], "R", seq([child])?)?;
    let specs = [
        MixedValueSpecV1::dense_owned("A", &[2, 3, 2], 96)?,
        MixedValueSpecV1::dense_owned("U", &[2, 2, 2], 64)?,
        MixedValueSpecV1::dense_owned("Y", &[4, 1], 32)?,
        MixedValueSpecV1::dense_owned("H", &[1, 4], 32)?,
        MixedValueSpecV1::dense_owned("K", &[2, 1], 16)?,
        MixedValueSpecV1::dense_owned("Z", &[1, 1], 8)?,
        MixedValueSpecV1::dense_owned("N", &[1, 1], 8)?,
    ];
    let compile = t.compile_quote()?;
    assert_eq!(
        (compile.source_bytes, compile.work, compile.payload_bytes),
        (217, 81029504, 1186944)
    );
    let p = t.compile(root, child, &specs, &AtomicBool::new(false))?;
    assert_eq!(
        [
            hex(p.source_sha256()),
            hex(p.request_id()),
            hex(p.identity()),
            hex(p.price_id())
        ],
        [
            "89092c254ef50439fe09f2ed193703c9930d41eaff0f6f4da314dfe5b3f6b7e9",
            "66e0a95ecd30dff5f1668df6bdc1017a2812f5292abf90253fdfc42307a7e645",
            "df5dd7ea1530759177d6a828d37ecfddc361b69fa7796a441370510ebb46b5a7",
            "835b7e6ca42cbe5761c501ff409c3d5efa8ec01d204d4eedadd38f07f3c80401"
        ]
    );
    assert_eq!((p.request_bytes(), p.structural_bytes()), (695, 21048));
    let price = p.price();
    let common = &price.common;
    // Independently predicted frozen public field values; not observations
    // used to tune the contract. Each actual field printed after equality.
    macro_rules! field {($v:expr;$($n:ident=$w:expr),+$(,)?)=>{
        $(assert_eq!($v.$n,$w,stringify!($n));println!("A0102_PRICE|{}={}",stringify!($n),$v.$n);)+
    }}
    field!(common;compile_work=81029504,compile_payload=1186944,source_bytes=217,source_fragments=7,sites=7,input_records=58,instructions=67,bindings=11,weighted_bindings=21,blocks=13,edges=14,maps=126,closure_limit=41,closure_passes=1,declared_roots=7,final_slots=13,max_region_instructions=12,max_ingress_bytes=256,generated_bytes=312,legacy_payload_without_ingress=12824,edge_payload=4992,execution_metadata_payload=24448,response_metadata=0,root_binding_work=104,initial_ledger_work=35,initial_reference_work=28,execution_base_work=33523,execution_layout_work=112256,execution_dispatch_work=1984,execution_probe_work=9984,execution_transition_work=2432,execution_instruction_work=8256,execution_binding_work=1344,execution_edge_work=19968,execution_result_work=832,source_hash_blocks=4,numeric_hash_blocks=637,structural_hash_blocks=330,price_hash_blocks=10,source_hash_bytes=217,numeric_hash_bytes=20604,structural_hash_bytes=21048,price_hash_bytes=570,hash_work=105223,admission_metadata_work=175808,admission_work=286890,execution_work=921203,total_work=1208093,payload_without_ingress=42264);
    field!(price;canonical_admission_work=0,csc_execution_guard_work=0,native_apply_extra_work=0,native_apply_calls_max=0,native_apply_terms_max=0,native_apply_output_bytes_max=0,dense_ingress_extra_work=5688,array_layout_extra_work=730624,array_metadata_payload_extra=14848,metadata_transform_calls_max=16,metadata_transform_work_max=7168,materialize_calls_max=3,materialize_words_max=24,materialize_copy_bytes_max=192,materialize_work_max=4032);
    let q = p.quote(256)?;
    assert_eq!(
        (
            q.ingress_bytes,
            q.backing_bytes,
            q.admission_work,
            q.execution_work,
            q.total_work,
            q.payload_bytes,
            q.response_bytes
        ),
        (256, 568, 286890, 921203, 1208093, 42520, 0)
    );
    assert_eq!(p.quote(257).unwrap_err().code, "C7_BACKING_LIMIT");
    println!(
        "A0102_STATIC|source_sha={}|request_id={}|structure_id={}|price_id={}|request_bytes={}|structural_bytes={}",
        hex(p.source_sha256()),
        hex(p.request_id()),
        hex(p.identity()),
        hex(p.price_id()),
        p.request_bytes(),
        p.structural_bytes()
    );
    println!("A0102_STATIC_ONLY|passed|actual_owned_handle_compile_and_price|no_numeric_execution");
    Ok(())
}
