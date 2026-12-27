use ruat::runtime_experimental::host::*;
use std::{
    fmt::{self, Write},
    sync::atomic::AtomicBool,
};
const SOURCE: &str = "function R=step(M,S)\nKeep=S;\nS=cow_set_f64(S,2,1,-0);\nR=gemm_f64(M,S);\nend\nfunction R=twice(M,S)\nT=call(step,M,S);\nR=call(step,M,T);\nend\nSaved=X;\nY=call(twice,A,X);\n";
const LIMIT: usize = 32768;
type Out<T> = Result<T, String>;
fn err(code: &'static str) -> String {
    FunctionError {
        code,
        stage: "serialize",
        call_id: 0,
        depth: 0,
        kernels_started: 0,
        calls_completed: 0,
        start: 0,
        end: 0,
    }
    .json()
}
fn host_err(e: HostError) -> String {
    FunctionError {
        code: e.code,
        stage: e.stage,
        call_id: 0,
        depth: 0,
        kernels_started: e.kernels_started,
        calls_completed: 0,
        start: e.start,
        end: e.end,
    }
    .json()
}
fn fail(_: fmt::Error) -> String {
    err("R_A03D_RESPONSE_LIMIT")
}
struct Json(String);
impl Json {
    fn new() -> Out<Self> {
        let mut s = String::new();
        s.try_reserve_exact(LIMIT)
            .map_err(|_| err("R_A03D_RESPONSE_LIMIT"))?;
        if s.capacity() != LIMIT {
            return Err(err("R_A03D_RESPONSE_LIMIT"));
        }
        Ok(Self(s))
    }
}
impl Write for Json {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if self.0.len().checked_add(s.len()).is_none_or(|n| n > LIMIT) {
            return Err(fmt::Error);
        }
        self.0.push_str(s);
        Ok(())
    }
}
fn hex(j: &mut Json, h: [u8; 32]) -> Out<()> {
    for b in h {
        write!(j, "{b:02x}").map_err(fail)?;
    }
    Ok(())
}
fn dense(j: &mut Json, h: &Handle) -> Out<()> {
    let d = h.descriptor().map_err(host_err)?;
    let v = h.as_f64().map_err(host_err)?;
    if v.len() > 4 {
        return Err(err("R_A03D_RESPONSE_LIMIT"));
    }
    let mut raw = [0u8; 32];
    for (o, x) in raw.as_chunks_mut::<8>().0.iter_mut().zip(v) {
        o.copy_from_slice(&x.to_bits().to_le_bytes());
    }
    write!(
        j,
        r#"{{"shape":[{},{}],"raw_le_sha256":""#,
        d.shape[0], d.shape[1]
    )
    .map_err(fail)?;
    hex(j, ruat::content_digest::sha256(&raw[..v.len() * 8]))?;
    j.write_str(r#"","bits":["#).map_err(fail)?;
    for (i, x) in v.iter().enumerate() {
        if i != 0 {
            j.write_char(',').map_err(fail)?;
        }
        write!(j, "\"{:016x}\"", x.to_bits()).map_err(fail)?;
    }
    j.write_str("]}").map_err(fail)
}
fn values<'a>(j: &mut Json, items: impl Iterator<Item = (&'a str, &'a Handle)>) -> Out<()> {
    j.write_char('{').map_err(fail)?;
    for (i, (name, h)) in items.enumerate() {
        if i != 0 {
            j.write_char(',').map_err(fail)?;
        }
        write!(j, "\"{name}\":").map_err(fail)?;
        dense(j, h)?;
    }
    j.write_char('}').map_err(fail)
}
fn identities(j: &mut Json, inputs: &Named, result: &FunctionResult) -> Out<()> {
    let mut labels: Vec<_> = inputs
        .iter()
        .map(|(n, h)| (format!("input.{n}"), h))
        .chain(result.bindings().map(|(n, h)| (format!("output.{n}"), h)))
        .collect();
    labels.sort_by(|a, b| a.0.cmp(&b.0));
    j.write_str(r#"{"outputs":{"#).map_err(fail)?;
    for (i, (n, h)) in result.bindings().enumerate() {
        if i != 0 {
            j.write_char(',').map_err(fail)?;
        }
        let d = h.descriptor().map_err(host_err)?;
        write!(
            j,
            r#""{n}":{{"backing_bytes":{},"column_view":{},"offset_bytes":{}}}"#,
            d.backing_bytes,
            d.column_view,
            h.offset_bytes().map_err(host_err)?
        )
        .map_err(fail)?;
    }
    j.write_char('}').map_err(fail)?;
    for (key, backing) in [("same_handle_pairs", false), ("same_backing_pairs", true)] {
        write!(j, ",\"{key}\":[").map_err(fail)?;
        let mut count = 0;
        for (i, (a, h)) in labels.iter().enumerate() {
            for (b, k) in &labels[i + 1..] {
                let same = if backing {
                    h.shares_backing(k)
                } else {
                    h.same_handle(k)
                };
                if same {
                    if count != 0 {
                        j.write_char(',').map_err(fail)?;
                    }
                    count += 1;
                    write!(j, "[\"{a}\",\"{b}\"]").map_err(fail)?;
                }
            }
        }
        j.write_char(']').map_err(fail)?;
    }
    j.write_char('}').map_err(fail)
}
fn receipt(j: &mut Json, r: &FunctionReceipt) -> Out<()> {
    write!(
        j,
        "{{\"ingress_unique_capacity_bytes\":{}",
        r.ingress_unique_capacity_bytes
    )
    .map_err(fail)?;
    macro_rules! nums{($($k:ident),*$(,)?)=>{$(write!(j,",\"{}\":{}",stringify!($k),r.$k).map_err(fail)?;)*}}
    macro_rules! arrays{($($k:ident),*$(,)?)=>{$(write!(j,",\"{}\":{:?}",stringify!($k),r.$k).map_err(fail)?;)*}}
    nums!(
        pin_binding_work_bound,
        host_binding_work_bound,
        plan_literal_bytes,
        potential_generated_bytes,
        combined_backing_bound,
        combined_work_bound,
        combined_payload_bound,
        response_bound_bytes,
        region_compute_work_bound,
        region_boundary_work_bound,
        region_payload_bound,
        call_entry_control_work_bound,
        call_return_control_work_bound,
        call_formal_binding_work_bound,
        call_return_binding_work_bound,
        call_caller_boundary_work_bound,
        call_frame_payload_bound,
        function_definitions,
        compiled_numeric_regions,
        expanded_call_count,
        max_call_depth,
        calls_started,
        calls_completed,
        numeric_regions_executed,
        max_call_depth_seen,
        total_kernels,
        accounted_numeric_backing_peak_bytes,
        final_live_numeric_backing_bytes,
        frame_numeric_copy_bytes,
        return_numeric_copy_bytes,
        generated_dense_buffers,
        generated_dense_bytes,
        plan_literal_refs,
        executed_literal_bytes,
        cow_detaches,
        cow_copied_bytes,
        cow_written_bytes,
        gemm_calls,
        gemm_work,
        gemm_borrowed_bytes,
        gemm_input_copy_bytes,
        gemm_output_bytes,
        gemm_scratch_heap_peak,
        view_ops,
        view_numeric_bytes_copied
    );
    arrays!(
        region_call_ids,
        region_kernels,
        region_peak_numeric_backing_bytes,
        after_region_numeric_backing_bytes,
        call_entry_occurrence_ids,
        call_entry_depths,
        call_entry_live_numeric_backing_bytes,
        call_return_occurrence_ids,
        call_return_depths,
        call_return_live_numeric_backing_bytes,
        call_return_kernel_counts
    );
    j.write_char('}').map_err(fail)
}
fn run() -> Out<String> {
    let p = FunctionPlan::compile(
        SOURCE,
        &[
            InputSpec::dense("A", [2, 2], 32, false),
            InputSpec::dense("X", [2, 1], 16, false),
        ],
    )
    .map_err(|e| e.json())?;
    let mut j = Json::new()?;
    j.write_str(r#"{"schema":1,"status":"computed","scope":"typed-functions-experimental","function_plan_version":1,"source_sha256":""#).map_err(fail)?;
    hex(&mut j, p.source_sha256())?;
    j.write_str(r#"","plan_id":""#).map_err(fail)?;
    hex(&mut j, p.identity())?;
    j.write_str(r#"","cases":["#).map_err(fail)?;
    let mut completed = 0;
    for x in [vec![8., 4.], vec![4., 8.]] {
        let input = vec![
            (
                "A".into(),
                Handle::dense([2, 2], vec![0.5, 0., 0.25, 0.5]).map_err(host_err)?,
            ),
            ("X".into(), Handle::dense([2, 1], x).map_err(host_err)?),
        ];
        let r = execute_functions(
            &p,
            &input,
            &[],
            JobLimits::default(),
            &AtomicBool::new(false),
        )
        .map_err(|e| e.json())?;
        if completed != 0 {
            j.write_char(',').map_err(fail)?;
        }
        completed += 1;
        j.write_str(r#"{"inputs":"#).map_err(fail)?;
        values(&mut j, input.iter().map(|(n, h)| (n.as_str(), h)))?;
        j.write_str(r#", "outputs":"#).map_err(fail)?;
        values(&mut j, r.bindings())?;
        j.write_str(r#", "identity":"#).map_err(fail)?;
        identities(&mut j, &input, &r)?;
        j.write_str(r#", "parents":{},"pins":[],"input_views":{},"receipt":"#)
            .map_err(fail)?;
        receipt(&mut j, &r.receipt)?;
        j.write_char('}').map_err(fail)?;
    }
    write!(
        &mut j,
        r#"],"compile_count":1,"execute_count":{completed},"example_bound_bytes":{LIMIT}}}"#
    )
    .map_err(fail)?;
    Ok(j.0)
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(record) => {
            println!("{record}");
            std::process::ExitCode::SUCCESS
        }
        Err(record) => {
            println!("{record}");
            std::process::ExitCode::from(2)
        }
    }
}
