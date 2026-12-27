//! Actual release public mixed host and sparse/repeat workflow checks.
use super::support::*;
use ruat::runtime_experimental::host::mixed_v1::*;
use ruat::runtime_experimental::host::{
    Handle, HostPlan, InputSpec, JobLimits, PlanKind, RepeatPlan, ValueKind, execute_repeat,
    execute_stage,
};
use std::sync::atomic::{AtomicBool, Ordering};
macro_rules! rec {
    ($e:expr,$label:expr,$tag:expr,$val:expr; $($field:ident),+ $(,)?) => {$($e.field($label,$tag,stringify!($field),$val.$field)?;)+};
}
pub fn run(tier: &str, e: &mut Evidence) -> Result<()> {
    match tier {
        "core" => {
            for c in CORE {
                run_case(c, e)?;
            }
            pipeline(e)?;
        }
        "boundary" => {
            for c in BOUNDARY {
                run_case(c, e)?;
            }
            let flag = AtomicBool::new(false);
            for (label, m) in [("Q33259", 33259), ("Q33260", 33260)] {
                let p = build(m, 6, &flag)?;
                plan_record(e, label, m, 6, 16 * m + 24, &p)?;
                e.status(label, "quote-only")?;
            }
            let f = build(100001, 1, &flag).expect_err("invalid declared shape");
            let d = f
                .downcast_ref::<MixedDiagnosticV1>()
                .ok_or("unexpected compile error type")?;
            diagnostic(e, "Shape_declared", d)?;
            assert_refusal(d, "R_A03B_SHAPE", MixedStageV1::Compile, None);
            e.status("Shape_declared", "refused")?;
            let d = Handle::dense([100000, 2], Vec::new()).expect_err("invalid backing shape");
            let key = "Shape_backing";
            rec!(e,key,"HOST_DIAG",d;code,stage,case,kernels_started,start,end);
            e.field(key, "HOST_DIAG", "api", "Handle::dense")?;
            assert_eq!(
                (d.code, d.stage, d.kernels_started, d.start, d.end),
                ("R_A03B_SHAPE", "preflight", 0, 0, 0)
            );
            e.status(key, "refused")?;
        }
        _ => return Err("tier must be core or boundary".into()),
    }
    e.status("CHECK", tier)
}
fn refusal(
    e: &mut Evidence,
    c: Case,
    g: &Given,
    p: &VerifiedMixedPlanV1,
    limit: MixedJobLimitsV1,
    flag: &AtomicBool,
    expected: (&str, &str, MixedPhaseV1),
) -> Result<()> {
    let (label, code, phase) = expected;
    plan_record(e, label, c.m, c.max, c.ingress(), p)?;
    given_record(e, label, "IN", g)?;
    e.field(label, "LIMIT", "resident_bytes", limit.resident_bytes)?;
    e.field(label, "LIMIT", "work", limit.work)?;
    e.field(label, "LIMIT", "payload_bytes", limit.payload_bytes)?;
    e.field(label, "LIMIT", "response_bytes", limit.response_bytes)?;
    e.field(
        label,
        "LIMIT",
        "cancel",
        u8::from(flag.load(Ordering::Acquire)),
    )?;
    let x = p.execute(&g.vals, limit, flag);
    if let Ok(r) = x {
        result_record(e, label, g, &r)?;
        e.status(label, "unexpected-success")?;
        return Err(format!("{label} unexpectedly admitted").into());
    }
    let d = x.expect_err("checked refusal");
    diagnostic(e, label, &d)?;
    given_record(e, label, "AFTER", g)?;
    assert_refusal(&d, code, MixedStageV1::Run, Some(phase));
    assert_given(c, g)?;
    e.status(label, "refused")?;
    Ok(())
}
fn successful(
    e: &mut Evidence,
    c: Case,
    g: &Given,
    p: &VerifiedMixedPlanV1,
    flag: &AtomicBool,
) -> Result<MixedResultV1> {
    let q = plan_record(e, c.label, c.m, c.max, c.ingress(), p)?;
    given_record(e, c.label, "IN", g)?;
    match p.execute(&g.vals, limits(q), flag) {
        Ok(r) => {
            result_record(e, c.label, g, &r)?;
            assert_result(c, g, p, &r)?;
            e.status(c.label, "passed")?;
            Ok(r)
        }
        Err(d) => {
            diagnostic(e, c.label, &d)?;
            given_record(e, c.label, "AFTER", g)?;
            e.status(c.label, "unexpected-refusal")?;
            Err(Box::new(d))
        }
    }
}
fn run_case(c: Case, e: &mut Evidence) -> Result<()> {
    let flag = AtomicBool::new(false);
    let p = build(c.m, c.max, &flag)?;
    let g = given(c, Seed::Raw, None)?;
    assert_given(c, &g)?;
    let q = p.quote(c.ingress())?;
    let mut cap = limits(q);
    let failure = match c.label {
        "S6" => {
            cap.resident_bytes -= 1;
            Some(("S6_short", "C7_BACKING_LIMIT", MixedPhaseV1::AfterCount))
        }
        "V6" => {
            cap.work -= 1;
            Some(("V6_short", "C7_WORK_LIMIT", MixedPhaseV1::AfterCount))
        }
        "X1" => {
            cap.payload_bytes -= 1;
            Some(("X1_short", "C7_PAYLOAD_LIMIT", MixedPhaseV1::AfterCount))
        }
        "O6" => {
            flag.store(true, Ordering::Release);
            Some(("O6_cancel", "R_CANCELLED", MixedPhaseV1::Entry))
        }
        "X2_refuse" => {
            assert!(q.payload_bytes > 16 * 1024 * 1024);
            return refusal(
                e,
                c,
                &g,
                &p,
                MixedJobLimitsV1::default(),
                &flag,
                (c.label, "C7_PAYLOAD_LIMIT", MixedPhaseV1::AfterCount),
            );
        }
        _ => None,
    };
    if let Some((label, code, phase)) = failure {
        refusal(e, c, &g, &p, cap, &flag, (label, code, phase))?;
        flag.store(false, Ordering::Release);
    }
    let r = successful(e, c, &g, &p, &flag)?;
    drop(r);
    if let Some((label, _, _)) = failure {
        e.field(label, "RECOVERY", "case", c.label)?;
        e.flush()?;
    }
    Ok(())
}
fn csv<T: std::fmt::Display>(xs: &[T]) -> String {
    xs.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}
fn pipeline(e: &mut Evidence) -> Result<()> {
    let m = PIPE.m;
    let flag = AtomicBool::new(false);
    let p = HostPlan::compile(
        PlanKind::Sparse,
        "S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n",
        &[
            InputSpec::coo("T", [m, m], m),
            InputSpec::dense("X", [m, 1], 8 * m, false),
        ],
    )?;
    let mut triples = Vec::with_capacity(m as usize);
    for i in (0..m).rev() {
        triples.push([i + 1, i + 1, diagonal(i).to_bits()]);
    }
    let t = Handle::coo([m, m], triples)?;
    let x = h([m, 1], vector(m, |i| raw_x(i, false)))?;
    let label = "pipeline_sparse";
    snapshot(e, label, "IN", "T", &t)?;
    snapshot(e, label, "IN", "X", &x)?;
    e.words(label, "IN", "T", t.as_coo()?.iter().flatten().copied())?;
    let ingress = vec![("T".into(), t.clone()), ("X".into(), x.clone())];
    let r = execute_stage(&p, &ingress, JobLimits::default(), &flag)?;
    assert_eq!(
        r.bindings().map(|(n, _)| n).collect::<Vec<_>>(),
        ["Alias", "S", "T", "X", "Y"]
    );
    let s = r.get("S").expect("sparse S");
    let alias = r.get("Alias").expect("sparse Alias");
    let sy = r.get("Y").expect("sparse product");
    assert!(s.same_handle(alias));
    assert!(r.get("T").expect("T").same_handle(&t));
    assert!(r.get("X").expect("X").same_handle(&x));
    let d = s.descriptor()?;
    assert_eq!(
        (
            d.kind,
            d.shape,
            d.stored_entries,
            d.backing_bytes,
            d.column_view
        ),
        (ValueKind::Csc, [m, m], m, 24 * m + 8, false)
    );
    let (ptr, rows, raw) = s.as_csc()?;
    assert!(ptr.iter().copied().eq(0..=m));
    assert!(rows.iter().copied().eq(0..m));
    assert_eq!(raw.len() as u64, 8 * m);
    let (words, remainder) = raw.as_chunks::<8>();
    assert!(remainder.is_empty());
    for (i, v) in words.iter().enumerate() {
        assert_eq!(*v, diagonal(i as u64).to_bits().to_le_bytes());
    }
    assert_words(sy, m, |i| Seed::Diagonal.word(PIPE, i))?;
    assert_words(&x, m, |i| raw_x(i, false))?;
    assert!(t.as_coo()?.iter().copied().eq((0..m).rev().map(|i| [
        i + 1,
        i + 1,
        diagonal(i).to_bits()
    ])));
    for (n, h) in r.bindings() {
        snapshot(e, label, "OUT", n, h)?;
    }
    e.words(label, "OUT", "S_ptr", ptr.iter().copied())?;
    e.words(label, "OUT", "S_rows", rows.iter().copied())?;
    e.bytes(label, "OUT", "S_values", raw)?;
    e.words(
        label,
        "OUT",
        "T",
        r.get("T").expect("T").as_coo()?.iter().flatten().copied(),
    )?;
    snapshot(e, label, "AFTER", "T", &t)?;
    e.words(label, "AFTER", "T", t.as_coo()?.iter().flatten().copied())?;
    snapshot(e, label, "AFTER", "X", &x)?;
    e.field(label, "ALIAS", "S_Alias", u8::from(s.same_handle(alias)))?;
    e.field(
        label,
        "ALIAS",
        "T_ingress",
        u8::from(r.get("T").expect("T").same_handle(&t)),
    )?;
    e.field(
        label,
        "ALIAS",
        "X_ingress",
        u8::from(r.get("X").expect("X").same_handle(&x)),
    )?;
    let st = r.receipt;
    rec!(e,label,"STAGE",st;kernels_started,producer_peak_local_bytes,predicate_evaluations,cow_detaches,cow_copied_bytes,cow_written_bytes,gemm_calls,gemm_borrowed_bytes,gemm_input_copy_bytes,gemm_output_bytes,gemm_scratch_heap_peak,generated_dense_bytes,executed_literal_bytes,view_ops,view_numeric_bytes_copied);
    e.field(label, "STAGE", "region_kernels", csv(&st.region_kernels))?;
    e.field(
        label,
        "STAGE",
        "taken_then",
        st.taken_then
            .map_or("-".into(), |b| u8::from(b).to_string()),
    )?;
    assert_eq!(
        (
            st.kernels_started,
            st.gemm_input_copy_bytes,
            st.view_numeric_bytes_copied
        ),
        (2, 0, 0)
    );
    e.status(label, "passed")?;

    let mp = build(m, 6, &flag)?;
    let g = given(PIPE, Seed::Diagonal, Some(sy.clone()))?;
    assert!(g.get("X").same_handle(sy));
    let out = successful(e, PIPE, &g, &mp, &flag)?;
    assert!(out.get("Saved").expect("Saved").same_handle(sy));
    e.field(
        "pipeline_mixed",
        "HANDOFF",
        "producer_Y_same",
        u8::from(g.get("X").same_handle(sy)),
    )?;
    let y = out.get("Y").expect("mixed Y");
    let rp = RepeatPlan::compile(
        "Initial=X;\nrepeat(N,1)\nX=gemm_f64(X,K);\nend\nY=X;\n",
        &[
            InputSpec::dense("X", [m, 1], 8 * m, false),
            InputSpec::dense("K", [1, 1], 8, false),
            InputSpec::dense("N", [1, 1], 8, false),
        ],
    )?;
    for n in [0u64, 1] {
        let label = if n == 0 {
            "pipeline_repeat0"
        } else {
            "pipeline_repeat1"
        };
        let inp: Vec<(String, Handle)> = vec![
            ("X".into(), y.clone()),
            ("K".into(), h([1, 1], vec![2.])?),
            ("N".into(), h([1, 1], vec![n as f64])?),
        ];
        for (name, value) in &inp {
            snapshot(e, label, "IN", name, value)?;
        }
        let rr = execute_repeat(&rp, &inp, &[], JobLimits::default(), &flag)?;
        assert_eq!(
            rr.bindings().map(|(name, _)| name).collect::<Vec<_>>(),
            ["Initial", "K", "N", "X", "Y"]
        );
        assert!(rr.get("Initial").expect("Initial").same_handle(y));
        let end = rr.get("Y").expect("end Y");
        assert!(end.same_handle(rr.get("X").expect("end X")));
        assert_eq!(end.same_handle(y), n == 0);
        assert_words(end, m, |i| {
            canonical(Seed::Diagonal.word(PIPE, i) / (if n == 0 { 64. } else { 32. }))
        })?;
        assert_words(y, m, |i| canonical(Seed::Diagonal.word(PIPE, i) / 64.))?;
        assert_eq!(rr.receipt.iterations_completed, n);
        assert_eq!(rr.receipt.gemm_input_copy_bytes, 0);
        for (name, value) in rr.bindings() {
            snapshot(e, label, "OUT", name, value)?;
        }
        for (name, value) in &inp {
            snapshot(e, label, "AFTER", name, value)?;
        }
        e.field(
            label,
            "ALIAS",
            "Initial_ingress",
            u8::from(rr.get("Initial").expect("Initial").same_handle(y)),
        )?;
        e.field(
            label,
            "ALIAS",
            "Y_X",
            u8::from(end.same_handle(rr.get("X").expect("X"))),
        )?;
        e.field(label, "ALIAS", "Y_ingress", u8::from(end.same_handle(y)))?;
        e.field(
            label,
            "ALIAS",
            "ingress_producer",
            u8::from(inp[0].1.same_handle(y)),
        )?;
        let st = &rr.receipt;
        rec!(e,label,"REPEAT",st;ingress_unique_capacity_bytes,plan_literal_bytes,pre_potential_generated_bytes,body_potential_generated_bytes_per_iteration,post_potential_generated_bytes,combined_backing_bound,host_binding_work_bound,pin_binding_work_bound,count_control_work,iteration_control_work,pre_boundary_work,body_boundary_work,post_boundary_work,pre_region_work,body_region_work,post_region_work,combined_work_bound,pre_region_payload,body_region_payload,post_region_payload,combined_payload_bound,response_bound_bytes,max_iterations,iterations_requested,iterations_completed,pre_kernels,post_kernels,total_kernels,final_live_numeric_backing_bytes,accounted_numeric_backing_peak_bytes,generated_dense_buffers,generated_dense_bytes,plan_literal_refs,executed_literal_bytes,cow_detaches,cow_copied_bytes,cow_written_bytes,gemm_calls,gemm_work,gemm_borrowed_bytes,gemm_input_copy_bytes,gemm_output_bytes,gemm_scratch_heap_peak,view_ops,view_numeric_bytes_copied);
        e.field(label, "REPEAT", "body_kernels", csv(&st.body_kernels))?;
        e.field(
            label,
            "REPEAT",
            "region_peak_numeric_backing_bytes",
            csv(&st.region_peak_numeric_backing_bytes),
        )?;
        e.field(
            label,
            "REPEAT",
            "after_region_numeric_backing_bytes",
            csv(&st.after_region_numeric_backing_bytes),
        )?;
        e.status(label, "passed")?;
    }
    // All three separate transactions leave the original caller-owned producer handles intact.
    assert_words(sy, m, |i| Seed::Diagonal.word(PIPE, i))?;
    assert_words(&x, m, |i| raw_x(i, false))?;
    assert!(s.same_handle(alias));
    e.flush()?;
    Ok(())
}
