//! Real opt-in Rust host public-surface demonstration (no product serializer).
use ruat::runtime_experimental::host::mixed_v1::*;
use ruat::runtime_experimental::host::{
    self, Handle, HostPlan, InputSpec, JobLimits, PlanKind, RepeatPlan, execute_repeat,
    execute_stage,
};
use std::sync::atomic::AtomicBool;
type E = Box<dyn std::error::Error>;
fn seq(p: impl IntoIterator<Item = MixedPieceV1>) -> Result<MixedSequenceV1, E> {
    let mut s = MixedSequenceV1::new();
    for p in p {
        s.push(p)?;
    }
    Ok(s)
}
fn plan(m: u64, cancel: &AtomicBool) -> Result<VerifiedMixedPlanV1, E> {
    let mut t = MixedBuilderV1::new();
    let a = t.numeric("Saved=X; P=Z;")?;
    let b = t.numeric("P=gemm_f64(H,X);")?;
    let c = t.numeric("Y=X;")?;
    let d = t.numeric("R=gemm_f64(V,U);")?;
    let branch = MixedPieceV1::if_else(
        "P",
        "Z",
        seq([MixedPieceV1::call("step", &["K", "X"], "X")?])?,
        seq([MixedPieceV1::identity()])?,
    )?;
    let root = seq([a, MixedPieceV1::repeat("N", 2, seq([b, branch])?)?, c])?;
    let child = MixedDefinitionV1::new("step", &["U", "V"], "R", seq([d])?)?;
    let sp = [
        InputSpec::dense("H", [1, m], 8 * m, false),
        InputSpec::dense("X", [m, 1], 16 * m, true),
        InputSpec::dense("K", [1, 1], 8, false),
        InputSpec::dense("Z", [1, 1], 8, false),
        InputSpec::dense("N", [1, 1], 8, false),
    ];
    let pre = t.compile_quote()?;
    assert_eq!(
        (pre.source_bytes, pre.work, pre.payload_bytes),
        (53, 48080256, 1034880)
    );
    Ok(t.compile(root, child, &sp, cancel)?)
}
fn h(shape: [u64; 2], v: Vec<f64>) -> Result<Handle, E> {
    Ok(Handle::dense(shape, v)?)
}
fn values(m: u64, x: Handle, z: f64, n: f64) -> Result<host::Named, E> {
    let mut sense = vec![0.; m as usize];
    sense[0] = 1.;
    Ok(vec![
        ("H".into(), h([1, m], sense)?),
        ("X".into(), x),
        ("K".into(), h([1, 1], vec![0.5])?),
        ("Z".into(), h([1, 1], vec![z])?),
        ("N".into(), h([1, 1], vec![n])?),
    ])
}
fn hex(id: [u8; 32]) -> String {
    id.iter().map(|v| format!("{v:02x}")).collect()
}
fn run() -> Result<(), E> {
    let cancel = AtomicBool::new(false);
    let p = plan(3, &cancel)?;
    assert_eq!(
        hex(p.price_id()),
        "5d2bcdbb11c0acda54edde783c6bba9eedd89bafc430c5aae9eae5dabac9d888"
    );
    let q = plan(128, &cancel)?;
    assert_eq!(
        hex(q.price_id()),
        "0d766859a2bd29840fa7e51146327a5259c5f58b02db15d24227fda1ec200940"
    );
    let xs: Vec<f64> = (0..128)
        .map(|i| match i {
            0 => -8.,
            1 => -0.,
            _ => f64::from(i % 17 - 8),
        })
        .collect();
    let inp = values(128, h([128, 1], xs.clone())?, 2., 2.)?;
    let a = q.execute(&inp, MixedJobLimitsV1::default(), &cancel)?;
    assert!(
        a.get("Y")
            .ok_or("missing Y")?
            .as_f64()?
            .iter()
            .map(|v| v.to_bits())
            .eq(xs
                .iter()
                .map(|v| if *v == 0. { 0 } else { (v / 4.).to_bits() }))
    );
    assert_eq!(
        (
            a.receipt.quote.backing_bytes,
            a.receipt.quote.total_work,
            a.receipt.quote.payload_bytes
        ),
        (4136, 221928, 37432)
    );

    let producer = HostPlan::compile(
        PlanKind::Sparse,
        "S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n",
        &[
            InputSpec::coo("T", [3, 3], 5),
            InputSpec::dense("X", [3, 1], 24, false),
        ],
    )?;
    let triples = vec![
        [1, 1, 2f64.to_bits()],
        [1, 2, (-1f64).to_bits()],
        [2, 3, 4f64.to_bits()],
        [3, 1, 1f64.to_bits()],
        [3, 1, (-1f64).to_bits()],
    ];
    let stage = execute_stage(
        &producer,
        &vec![
            ("T".into(), Handle::coo([3, 3], triples)?),
            ("X".into(), h([3, 1], vec![3., 9., 7.])?),
        ],
        JobLimits::default(),
        &cancel,
    )?;
    let original = stage.get("Y").ok_or("missing producer Y")?;
    assert_eq!(original.as_f64()?, &[-3., 28., 0.]);
    let inp = values(3, original.clone(), 0., 2.)?;
    let mixed = p.execute(&inp, MixedJobLimitsV1::default(), &cancel)?;
    assert!(
        mixed
            .get("Saved")
            .ok_or("missing Saved")?
            .same_handle(original)
    );
    let y = mixed.get("Y").ok_or("missing mixed Y")?;
    assert_eq!(y.as_f64()?, &[-0.75, 7., 0.]);
    assert_eq!(
        (
            mixed.receipt.progress.frame_copy_bytes,
            mixed.receipt.progress.return_copy_bytes,
            mixed.receipt.storage.gemm_input_copy_bytes
        ),
        (0, 0, 0)
    );
    let repeat = RepeatPlan::compile(
        "Initial=X;\nrepeat(N,1)\nX=gemm_f64(X,K);\nend\nY=X;\n",
        &[
            InputSpec::dense("X", [3, 1], 24, false),
            InputSpec::dense("K", [1, 1], 8, false),
            InputSpec::dense("N", [1, 1], 8, false),
        ],
    )?;
    for n in [0., 1.] {
        let out = execute_repeat(
            &repeat,
            &vec![
                ("X".into(), y.clone()),
                ("K".into(), h([1, 1], vec![0.5])?),
                ("N".into(), h([1, 1], vec![n])?),
            ],
            &[],
            JobLimits::default(),
            &cancel,
        )?;
        assert!(out.get("Initial").ok_or("missing Initial")?.same_handle(y));
        let end = out.get("Y").ok_or("missing repeat Y")?;
        if n == 0. {
            assert!(end.same_handle(y));
        } else {
            assert_eq!(end.as_f64()?, &[-0.375, 3.5, 0.]);
        }
        assert_eq!(out.receipt.gemm_input_copy_bytes, 0);
    }
    println!(
        "C7B2_PUBLIC_RELEASE|m3={}|m128={}|sparse-mixed-repeat=passed",
        hex(p.price_id()),
        hex(q.price_id())
    );
    Ok(())
}
fn main() -> Result<(), E> {
    run()
}
