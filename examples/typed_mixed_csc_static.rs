//! Build-only price and identity evidence for explicit CSC mixed profile.
use ruat::runtime_experimental::host::mixed_csc_v1::*;
use std::sync::atomic::AtomicBool;
type E = Box<dyn std::error::Error>;
fn seq(p: impl IntoIterator<Item = MixedPieceV1>) -> Result<MixedSequenceV1, E> {
    let mut s = MixedSequenceV1::new();
    for p in p {
        s.push(p)?;
    }
    Ok(s)
}
fn hex(a: [u8; 32]) -> String {
    a.iter().map(|x| format!("{x:02x}")).collect()
}
fn main() -> Result<(), E> {
    let mut t = MixedCscBuilderV1::new();
    let pre = t.numeric("SavedY=Y;M=B;P=Z;")?;
    let sense = t.numeric("P=gemm_f64(H,Y);")?;
    let yes = t.numeric("M=A;")?;
    let no = t.numeric("M=B;")?;
    let post = t.numeric("Out=Y;")?;
    let child = t.numeric("R=spmv(U,V);")?;
    let branch = MixedPieceV1::if_else("P", "Z", seq([yes])?, seq([no])?)?;
    let call = MixedPieceV1::call("step", &["M", "X"], "Y")?;
    let root = seq([
        pre,
        MixedPieceV1::repeat("N", 6, seq([sense, branch, call])?)?,
        post,
    ])?;
    let child = MixedDefinitionV1::new("step", &["U", "V"], "R", seq([child])?)?;
    let specs = [
        MixedCscInputSpecV1::csc("A", [3, 2], 4, 88),
        MixedCscInputSpecV1::csc("B", [3, 2], 4, 88),
        MixedCscInputSpecV1::dense("H", [1, 3], 24, false),
        MixedCscInputSpecV1::dense("X", [2, 1], 16, false),
        MixedCscInputSpecV1::dense("Y", [3, 1], 24, false),
        MixedCscInputSpecV1::dense("Z", [1, 1], 8, false),
        MixedCscInputSpecV1::dense("N", [1, 1], 8, false),
    ];
    let compile = t.compile_quote()?;
    assert_eq!(
        (compile.source_bytes, compile.work, compile.payload_bytes),
        (65, 48107904, 1036416)
    );
    let p = t.compile(root, child, &specs, &AtomicBool::new(false))?;
    println!(
        "A0202_STATIC|source_sha256={}|request_id={}|request_bytes={}|structure_id={}|structural_bytes={}|price_id={}",
        hex(p.source_sha256()),
        hex(p.request_id()),
        p.request_bytes(),
        hex(p.identity()),
        p.structural_bytes(),
        hex(p.price_id())
    );
    let price = p.price();
    let c = &price.common;
    macro_rules! field {($v:expr; $($n:ident=$w:expr),+$(,)?)=>{
        $(println!("A0202_PRICE|{}={}",stringify!($n),$v.$n);assert_eq!($v.$n,$w,stringify!($n));)+
    }}
    field!(c;
        compile_work=48107904,compile_payload=1036416,source_bytes=65,source_fragments=6,sites=6,input_records=49,instructions=51,bindings=8,weighted_bindings=28,
        blocks=12,edges=13,maps=116,closure_limit=31,closure_passes=1,declared_roots=7,final_slots=11,max_region_instructions=11,max_ingress_bytes=256,
        generated_bytes=192,legacy_payload_without_ingress=14840,edge_payload=8656,execution_metadata_payload=10032,response_metadata=0,
        root_binding_work=102,initial_ledger_work=35,initial_reference_work=28,execution_base_work=34337,execution_layout_work=174976,
        execution_dispatch_work=3328,execution_probe_work=13184,execution_transition_work=3968,execution_instruction_work=10304,execution_binding_work=1792,
        execution_edge_work=34624,execution_result_work=704,source_hash_blocks=2,numeric_hash_blocks=511,structural_hash_blocks=287,price_hash_blocks=8,
        source_hash_bytes=65,numeric_hash_bytes=16072,structural_hash_bytes=18326,price_hash_bytes=498,hash_work=86673,
        admission_metadata_work=153060,admission_work=240142,execution_work=306825,total_work=546967,payload_without_ingress=33528);
    field!(price;canonical_admission_work=240,csc_execution_guard_work=29200,native_apply_extra_work=408,native_apply_calls_max=6,native_apply_terms_max=24,native_apply_output_bytes_max=144);
    assert_eq!(
        hex(p.source_sha256()),
        "d86b4f2cddae9210854a89026f64ee6733fbd0971b2ede3c1a5cedcdecd59052"
    );
    assert_eq!(
        hex(p.request_id()),
        "898f86b61a8dc171c110d20b6f2986d46967bfd7b12a43a4c59bc1874feabc4c"
    );
    assert_eq!((p.request_bytes(), p.structural_bytes()), (540, 18326));
    for (name, f, b, payload) in [
        ("canonical", 240, 432, 33768),
        ("empty_A", 192, 384, 33720),
        ("shared", 152, 344, 33680),
        ("equal_distinct", 224, 416, 33752),
        ("legacy_slack", 256, 448, 33784),
    ] {
        let q = p.quote(f)?;
        println!(
            "A0202_HYPOTHETICAL|case={name}|F={}|B={}|Wa={}|We={}|W={}|P={}|R={}",
            q.ingress_bytes,
            q.backing_bytes,
            q.admission_work,
            q.execution_work,
            q.total_work,
            q.payload_bytes,
            q.response_bytes
        );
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
            (f, b, 240142, 306825, 546967, payload, 0)
        );
    }
    assert_eq!(p.quote(257).unwrap_err().code, "C7_BACKING_LIMIT");
    println!("A0202_STATIC_ONLY|passed|no_numeric_execution");
    Ok(())
}
