use super::super::builder::{self, DraftDefinitionV1, DraftPieceV1, DraftSeqV1, DraftTapeV1};
use super::*;
fn seq(p: impl IntoIterator<Item = DraftPieceV1>) -> DraftSeqV1 {
    let mut s = DraftSeqV1::new();
    for p in p {
        s.push(p).unwrap();
    }
    s
}
fn plan() -> ProductionPlan {
    let mut t = DraftTapeV1::new();
    let a = t.numeric("Saved=X; P=Z;").unwrap();
    let b = t.numeric("P=gemm_f64(H,X);").unwrap();
    let c = t.numeric("Y=X;").unwrap();
    let d = t.numeric("R=gemm_f64(V,U);").unwrap();
    let branch = DraftPieceV1::if_else(
        "P",
        "Z",
        seq([DraftPieceV1::call("step", &["K", "X"], "X").unwrap()]),
        seq([DraftPieceV1::identity()]),
    )
    .unwrap();
    let repeat = DraftPieceV1::repeat("N", 2, seq([b, branch])).unwrap();
    let child = DraftDefinitionV1::new("step", &["U", "V"], "R", seq([d])).unwrap();
    let specs = [
        InputSpec::dense("H", [1, 3], 24, false),
        InputSpec::dense("X", [3, 1], 48, true),
        InputSpec::dense("K", [1, 1], 8, false),
        InputSpec::dense("Z", [1, 1], 8, false),
        InputSpec::dense("N", [1, 1], 8, false),
    ];
    let compile = compile_price(t.tape_bytes()).unwrap();
    let v = sealed::seal(builder::finish(t, seq([a, repeat, c]), child, &specs).unwrap()).unwrap();
    take_control_issues();
    let p = ProductionPlan::new(v, compile).unwrap();
    assert_eq!(take_control_issues(), 1);
    p
}
fn values() -> Named {
    [
        ("H", [1, 3], vec![1., 0., 0.]),
        ("X", [3, 1], vec![-4., 8., -0.]),
        ("K", [1, 1], vec![0.5]),
        ("Z", [1, 1], vec![2.]),
        ("N", [1, 1], vec![2.]),
    ]
    .into_iter()
    .map(|(n, s, v)| (n.into(), Handle::dense(s, v).unwrap()))
    .collect()
}
fn reset() {
    take_compiler_observations();
    take_source_ownership_count();
    take_control_issues();
    runtime::take_sink_observations();
    crate::runtime_foundation::views_runtime::region_execution::observer::take();
}
fn failure(p: &ProductionPlan, code: &str) {
    reset();
    let v = values();
    let e = p
        .admit(
            &v,
            JobLimits::default(),
            ControlLimits::default(),
            &mut |_| false,
        )
        .unwrap_err();
    assert_eq!((e.kind, e.span, e.kernels_started), (code, ROOT, 0));
    assert_eq!(take_compiler_observations(), (0, 0, 0));
    assert_eq!(take_source_ownership_count(), 0);
    assert_eq!(take_control_issues(), 0);
}
#[test]
fn runtime_c7b2_price_current_and_original_witness_controls() {
    let mut p = plan();
    p.price.execution_layout_work ^= 1;
    failure(&p, "C7_PRICE_IDENTITY");
    p.price_id = price_digest(p.structural.seal_id(), &p.price).unwrap();
    failure(&p, "R_IR_CONTROL_WITNESS");
    let mut p = plan();
    p.witness = None;
    failure(&p, "R_IR_CONTROL_WITNESS");
}
#[test]
fn runtime_c7b2_actual_priced_quiet_failure_and_recovery() {
    let p = plan();
    let v = values();
    let id = p.price_id;
    for stop in [1, 2, 3, 39, 65, 101] {
        reset();
        let mut count = 0;
        let a = runtime::run_priced(&p, &v, JobLimits::default(), &mut |_| {
            count += 1;
            count == stop
        });
        assert_eq!(count, stop);
        assert_eq!(a.result.unwrap_err().code, "R_CANCELLED");
        let o = runtime::take_sink_observations();
        assert_eq!(
            (
                o.record_initial,
                o.record_reserve,
                o.record_push,
                o.record_cuts,
                o.reference_arrays,
                o.alias_rows,
                o.cut_callbacks,
                o.allocation_calls
            ),
            (0, 0, 0, 0, 0, 0, 0, 0)
        );
        assert_eq!(o.driver_calls, usize::from(stop > 3));
        assert_eq!(p.price_id, id);
    }
    reset();
    let a = runtime::run_priced(&p, &v, JobLimits::default(), &mut |_| false);
    let o = runtime::take_sink_observations();
    assert_eq!(
        (
            o.driver_calls,
            o.numeric_dispatches,
            o.record_initial,
            o.alias_rows,
            o.allocation_calls
        ),
        (1, 6, 0, 0, 0)
    );
    let r = a.result.unwrap();
    assert_eq!(r.bindings["Y"].as_f64().unwrap(), &[-1., 2., 0.]);
    assert_eq!(a.production_quote.unwrap().total_work, 208303);
    assert_eq!(a.ingress_unique_roots, 5);
    assert_eq!(
        (
            r.receipt.census_cuts,
            a.scalars.references,
            r.receipt.census_candidates
        ),
        (17, 252, 167)
    );
}
