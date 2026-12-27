use ruat::runtime_experimental::host::*;
use std::{
    fmt::{self, Write},
    sync::atomic::AtomicBool,
};
const SOURCE: &str = "Initial=X;\nrepeat(N,4)\nX=gemm_f64(A,X);\nend\nY=X;\n";
const LIMIT: usize = 32768;
type Out<T> = Result<T, String>;
fn err(code: &'static str) -> String {
    RepeatError {
        code,
        stage: "serialize",
        iteration: 0,
        kernels_started: 0,
        iterations_completed: 0,
        start: 0,
        end: 0,
    }
    .json()
}
fn host_err(e: HostError) -> String {
    RepeatError {
        code: e.code,
        stage: e.stage,
        iteration: 0,
        kernels_started: e.kernels_started,
        iterations_completed: 0,
        start: e.start,
        end: e.end,
    }
    .json()
}
fn failure(_: fmt::Error) -> String {
    err("R_A03C_RESPONSE_LIMIT")
}
struct Json(String);
impl Json {
    fn new() -> Out<Self> {
        let mut s = String::new();
        s.try_reserve_exact(LIMIT)
            .map_err(|_| err("R_A03C_RESPONSE_LIMIT"))?;
        if s.capacity() != LIMIT {
            return Err(err("R_A03C_RESPONSE_LIMIT"));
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
fn hex(j: &mut Json, digest: [u8; 32]) -> Out<()> {
    for b in digest {
        write!(j, "{b:02x}").map_err(failure)?;
    }
    Ok(())
}
fn dense(j: &mut Json, h: &Handle) -> Out<()> {
    let d = h.descriptor().map_err(host_err)?;
    let v = h.as_f64().map_err(host_err)?;
    if v.len() > 4 {
        return Err(err("R_A03C_RESPONSE_LIMIT"));
    }
    let mut raw = [0u8; 32];
    for (out, w) in raw.as_chunks_mut::<8>().0.iter_mut().zip(v) {
        out.copy_from_slice(&w.to_bits().to_le_bytes());
    }
    write!(
        j,
        r#"{{"shape":[{},{}],"raw_le_sha256":""#,
        d.shape[0], d.shape[1]
    )
    .map_err(failure)?;
    hex(j, ruat::content_digest::sha256(&raw[..v.len() * 8]))?;
    j.write_str(r#"","bits":["#).map_err(failure)?;
    for (i, w) in v.iter().enumerate() {
        if i != 0 {
            j.write_char(',').map_err(failure)?;
        }
        write!(j, "\"{:016x}\"", w.to_bits()).map_err(failure)?;
    }
    j.write_str("]}").map_err(failure)
}
fn receipt(j: &mut Json, r: &RepeatReceipt) -> Out<()> {
    write!(
        j,
        "{{\"ingress_unique_capacity_bytes\":{}",
        r.ingress_unique_capacity_bytes
    )
    .map_err(failure)?;
    macro_rules! fields{($($f:ident),*$(,)?)=>{$(write!(j,",\"{}\":{}",stringify!($f),r.$f).map_err(failure)?;)*}}
    fields!(
        plan_literal_bytes,
        pre_potential_generated_bytes,
        body_potential_generated_bytes_per_iteration,
        post_potential_generated_bytes,
        combined_backing_bound,
        host_binding_work_bound,
        pin_binding_work_bound,
        count_control_work,
        iteration_control_work,
        pre_boundary_work,
        body_boundary_work,
        post_boundary_work,
        pre_region_work,
        body_region_work,
        post_region_work,
        combined_work_bound,
        pre_region_payload,
        body_region_payload,
        post_region_payload,
        combined_payload_bound,
        response_bound_bytes,
        max_iterations,
        iterations_requested,
        iterations_completed,
        pre_kernels,
        post_kernels,
        total_kernels,
        final_live_numeric_backing_bytes,
        accounted_numeric_backing_peak_bytes,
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
    write!(j,r#", "body_kernels":{:?},"region_peak_numeric_backing_bytes":{:?},"after_region_numeric_backing_bytes":{:?}}}"#,r.body_kernels,r.region_peak_numeric_backing_bytes,r.after_region_numeric_backing_bytes).map_err(failure)
}
fn run() -> Out<String> {
    let plan = RepeatPlan::compile(
        SOURCE,
        &[
            InputSpec::dense("A", [2, 2], 32, false),
            InputSpec::dense("N", [1, 1], 8, false),
            InputSpec::dense("X", [2, 1], 16, false),
        ],
    )
    .map_err(|e| e.json())?;
    let mut j = Json::new()?;
    j.write_str(r#"{"schema":1,"status":"computed","scope":"typed-repeat-experimental","repeat_plan_version":1,"source_sha256":""#).map_err(failure)?;
    hex(&mut j, plan.source_sha256())?;
    j.write_str(r#"","plan_id":""#).map_err(failure)?;
    hex(&mut j, plan.identity())?;
    write!(
        &mut j,
        r#"","entry_carry_caps":{:?},"closed_carry_caps":{:?},"cases":["#,
        plan.entry_carry_caps(),
        plan.closed_carry_caps()
    )
    .map_err(failure)?;
    let mut completed = 0;
    for (n, x) in [(0., vec![8., 4.]), (3., vec![4., 8.]), (4., vec![4., 8.])] {
        let a = Handle::dense([2, 2], vec![0.5, 0., 0.25, 0.5]).map_err(host_err)?;
        let original = Handle::dense([2, 1], x).map_err(host_err)?;
        let count = Handle::dense([1, 1], vec![n]).map_err(host_err)?;
        let input = vec![
            ("A".into(), a.clone()),
            ("N".into(), count.clone()),
            ("X".into(), original.clone()),
        ];
        let r = execute_repeat(
            &plan,
            &input,
            &[],
            JobLimits::default(),
            &AtomicBool::new(false),
        )
        .map_err(|e| e.json())?;
        if completed != 0 {
            j.write_char(',').map_err(failure)?;
        }
        completed += 1;
        j.write_str(r#"{"inputs":{"A":"#).map_err(failure)?;
        dense(&mut j, &a)?;
        j.write_str(r#", "N":"#).map_err(failure)?;
        dense(&mut j, &count)?;
        j.write_str(r#", "X":"#).map_err(failure)?;
        dense(&mut j, &original)?;
        j.write_char('}').map_err(failure)?;
        let init = r.get("Initial").ok_or_else(|| err("R_A03C_CAPABILITY"))?;
        let x = r.get("X").ok_or_else(|| err("R_A03C_CAPABILITY"))?;
        let y = r.get("Y").ok_or_else(|| err("R_A03C_CAPABILITY"))?;
        for (name, h) in [("Initial", init), ("X", x), ("Y", y)] {
            write!(&mut j, ",\"{name}\":").map_err(failure)?;
            dense(&mut j, h)?;
        }
        let d = x.descriptor().map_err(host_err)?;
        write!(&mut j,r#", "identity":{{"final_x_backing_bytes":{},"final_x_column_view":{},"final_x_same_original_x":{},"final_x_shares_a":{},"final_x_shares_original_x":{},"initial_same_original_x":{},"y_same_final_x":{}}},"parent":null,"pins":[],"receipt":"#,d.backing_bytes,d.column_view,x.same_handle(&original),x.shares_backing(&a),x.shares_backing(&original),init.same_handle(&original),y.same_handle(x)).map_err(failure)?;
        receipt(&mut j, &r.receipt)?;
        j.write_char('}').map_err(failure)?;
    }
    write!(
        &mut j,
        r#"],"compile_count":1,"execute_count":{completed},"example_bound_bytes":{LIMIT}}}"#
    )
    .map_err(failure)?;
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
