//! Private R3 linear verified VM using immutable shared dense views.
//! R1/R2 remain copy-mode and never admit View inputs.
use super::*;
pub(super) mod sparse_runtime;
use crate::value_foundation::DenseBacking;
use sparse_runtime::{Budget, Trace};
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "runtime-foundation-experimental")]
pub mod host;
mod native_branch;
#[cfg(feature = "runtime-foundation-experimental")]
mod primary_calc;
mod region_execution;
#[cfg(feature = "runtime-foundation-experimental")]
pub(crate) use primary_calc::run_primary_calc;
#[cfg(feature = "runtime-foundation-experimental")]
pub use primary_calc::{TypedReplReply, TypedReplSession};
#[derive(Clone, Copy, Debug)]
struct ViewLimits {
    legacy: Limits,
    resident: u64,
}
impl Default for ViewLimits {
    fn default() -> Self {
        Self {
            legacy: Limits::default(),
            resident: 8 * 1024 * 1024,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct InputGuard {
    name: String,
    desc: Desc,
    backing: Option<DenseBacking>,
}
#[derive(Clone, Debug)]
struct ViewPlan {
    version: u32,
    linear: Plan,
    guards: Vec<InputGuard>,
    seal: [u8; 32],
    control_witness: Option<[u8; 32]>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ViewEstimate {
    legacy: Estimate,
    retained_dense_bound: u64,
    adapter_peak: u64,
    work: u64,
    payload: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct StorageReceipt {
    cow_detaches: u64,
    cow_copied_bytes: u64,
    cow_written_bytes: u64,
    view_ops: usize,
    view_numeric_bytes_copied: u64,
    created_dense_buffers: usize,
    created_dense_capacity: u64,
    plan_literal_refs: usize,
    plan_literal_capacity: u64,
    view_adapter_calls: usize,
    view_adapter_bytes: u64,
    gemm_calls: usize,
    gemm_work: u64,
    gemm_borrowed_bytes: u64,
    gemm_input_copy_bytes: u64,
    gemm_scratch_heap_peak: u64,
    gemm_output_bytes: u64,
    gemm_adopted_buffers: usize,
    gemm_coeff_sum: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ViewReceipt {
    legacy: Receipt,
    estimate: ViewEstimate,
    storage: StorageReceipt,
    sparse: Option<Trace>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Point {
    Entry,
    Kernel,
    BeforeCommit,
}
fn failure(kind: &'static str, s: Span, k: usize) -> Failure {
    Failure {
        kind,
        span: s,
        kernels_started: k,
    }
}
pub(super) fn inspect(v: &Value, l: Limits, s: Span) -> R<(Desc, Option<DenseBacking>)> {
    let d = match v {
        Value::DenseView(view) if view.dtype() == DType::F64 && view.finite_policy() => {
            let shape = v.shape();
            if shape.axes().len() != 2 || shape.logical() == 0 {
                return Err(err("R3_VALUE_SHAPE", s));
            }
            Desc {
                kind: Kind::DenseF64,
                shape,
                nnz: 0,
            }
        }
        _ => desc(v, s)?,
    };
    d.quote(l.value, s)?;
    if matches!(d.kind, Kind::CscF64 | Kind::CooF64) {
        return Ok((d, None));
    }
    let b = v
        .dense_backing_info(l.value)
        .map_err(|_| err("R3_VIEW_LAYOUT", s))?;
    let [rows, _] = d.shape.axes() else {
        return Err(err("R3_VALUE_SHAPE", s));
    };
    let mut strides = [0i64; 8];
    strides[0] = 1;
    strides[1] = i64::try_from(*rows).map_err(|_| err("R3_VIEW_LAYOUT", s))?;
    if b.shape != d.shape
        || b.strides != strides
        || b.backing_shape.axes().len() != 2
        || b.backing_shape.logical() == 0
        || checked_add(b.offset, b.shape.logical(), s)? > b.backing_shape.logical()
        || b.capacity < checked_mul(b.backing_shape.logical(), 8, s)?
    {
        return Err(err("R3_VIEW_LAYOUT", s));
    }
    Ok((d, Some(b)))
}
fn guards(base: &Session, l: Limits) -> R<Vec<InputGuard>> {
    base.bindings
        .iter()
        .map(|(name, v)| {
            let (desc, backing) = inspect(v, l, ROOT)?;
            Ok(InputGuard {
                name: name.clone(),
                desc,
                backing,
            })
        })
        .collect()
}
fn signatures(g: &[InputGuard]) -> Vec<(String, Desc)> {
    g.iter().map(|g| (g.name.clone(), g.desc)).collect()
}
fn seal(p: &ViewPlan) -> [u8; 32] {
    crate::content_digest::sha256(format!("{:?}", (p.version, p.linear.seal, &p.guards)).as_bytes())
}
fn finish_view_plan(version: u32, linear: Plan, guards: Vec<InputGuard>) -> ViewPlan {
    let mut p = ViewPlan {
        version,
        linear,
        guards,
        seal: [0; 32],
        control_witness: None,
    };
    p.seal = seal(&p);
    issue_control_witness(&mut p.control_witness, p.seal);
    p
}
#[rustfmt::skip] fn verify_views(p: &ViewPlan, base: &Session, l: ViewLimits) -> R<(ViewEstimate, Vec<u64>)> {
    let q = &p.linear;
    if !matches!((p.version, q.version), (3, 1) | (4, 4) | (5, 5) | (6, 6))
        || p.guards.len() > 128
        || p.seal != seal(p)
        || q.source.len() > 128 * 1024
        || !q.source.is_ascii()
        || q.inst
            .iter()
            .any(|i| i.span.start > i.span.end || i.span.end > q.source.len())
    {
        return Err(err("R3_IDENTITY", ROOT));
    }
    if p.version == 6 {
        let t = sparse_runtime::actual_guards(base, l.legacy)?;
        if t != p.guards {
            return Err(err("R_A02_REBIND_SIGNATURE", ROOT));
        }
        let old = verify_signature_version(q, &signatures(&t), l.legacy, 6)?;
        let b = Budget::new(t[0].desc, q.source.len(), l.legacy, l.resident)?;
        return Ok((
            ViewEstimate {
                legacy: old,
                retained_dense_bound: b.backing,
                adapter_peak: 0,
                work: b.work,
                payload: b.payload,
            },
            vec![0; q.inst.len()],
        ));
    }
    let actual = guards(base, l.legacy)?;
    if actual != p.guards {
        return Err(err("R3_BACKING_SIGNATURE", ROOT));
    }
    let old = verify_signature_version(q, &signatures(&actual), l.legacy, q.version)?;
    let mut retained = 0u64;
    let mut adapter_peak = 0u64;
    let mut extra_work = 0u64;
    let mut bounds = Vec::with_capacity(q.inst.len());
    // Input names and contiguous views can refer to the same physical
    // immutable Dense backing. Charge genuine distinct live owners, not
    // the number of aliases. This does not change logical payload quotes.
    let mut seen:Vec<&Value>=Vec::with_capacity(actual.len());
    for g in &actual {
        if let Some(b) = g.backing {
            let v=base.bindings.get(&g.name).ok_or(err("R3_BACKING_SIGNATURE",ROOT))?.as_ref();
            if !seen.iter().any(|old|v.shares_dense_backing(old)){
                retained=checked_add(retained,b.capacity,ROOT)?;
                seen.push(v);
            }
        }
    }
    for ins in &q.inst {
        let s = ins.span;
        let cap = match &ins.op {
            Op::Input(i) => actual
                .get(*i)
                .ok_or(err("R_IR_INPUT", s))?
                .backing
                .map_or(0, |b| b.capacity),
            Op::Flatten(i) | Op::Column(i, _) => {
                extra_work = checked_add(extra_work, 8, s)?;
                *bounds.get(*i).ok_or(err("R_IR_REGISTER", s))?
            }
            Op::CowSet(..)
            | Op::Literal(_)
            | Op::Scalar(..)
            | Op::Spmv { .. }
            | Op::GemmF64 { .. } => {
                let n = checked_mul(ins.desc.shape.logical(), 8, s)?;
                retained = checked_add(retained, n, s)?;
                n
            }
            Op::MakeCsc { .. } => 0,
            #[cfg(feature="runtime-scalable-value-experimental")] Op::ScaleF64(..)|Op::NativeLiteral{..}|Op::NativeFill{..}|Op::NativeBinary{..}|Op::NativeIndex{..}|Op::NativeIndexAssign{..}|Op::NativeDynamicIndex{..}|Op::NativeCscLu{..}|Op::NativeCscSolve{..}|Op::NativeDenseLu(..)|Op::NativeDenseSolve{..}|Op::NativeDenseChol(..)|Op::NativeDenseCholSolve{..}|Op::NativeDenseQr(..)|Op::NativeDenseQrRanked(..)|Op::NativeQrCodFactor{..}|Op::NativeQrCodSolve{..}|Op::NativeComplex{..}|Op::NativeComplexProject{..}|Op::NativeFft{..}|Op::NativeDenseQrSolve{..}|Op::NativeQrProject{..}=>return Err(err("R_PLAN_PROFILE",s)),
            Op::NativeCoo(..) | Op::NativeSpmv(..) => return Err(err("R_PLAN_PROFILE", s)), #[cfg(feature = "runtime-mixed-array-experimental")] Op::ArrayTransform { .. } => return Err(err("R_PLAN_PROFILE", s)),
        };
        match &ins.op {
            Op::MakeCsc { source, .. } | Op::Spmv { rhs: source, .. } => {
                let n = reg(&q.inst, *source, s)?.desc.shape.logical();
                adapter_peak = adapter_peak.max(checked_mul(n, 8, s)?);
                extra_work = checked_add(extra_work, checked_mul(n, 2, s)?, s)?;
            }
            _ => {}
        }
        bounds.push(cap);
    }
    if checked_add(retained, adapter_peak, ROOT)? > l.resident {
        return Err(err("R3_RESIDENT_LIMIT", ROOT));
    }
    let payload = checked_add(
        checked_add(old.payload, retained, ROOT)?,
        adapter_peak,
        ROOT,
    )?;
    let work = checked_add(old.work, extra_work, ROOT)?;
    if work > l.legacy.work {
        return Err(err("R_WORK_LIMIT", ROOT));
    }
    if payload > l.legacy.payload {
        return Err(err("R_PAYLOAD_LIMIT", ROOT));
    }
    Ok((
        ViewEstimate {
            legacy: old,
            retained_dense_bound: retained,
            adapter_peak,
            work,
            payload,
        },
        bounds,
    ))
}
#[cfg(test)]
fn compile_views(source: &str, base: &Session, l: ViewLimits) -> R<ViewPlan> {
    compile_views_version(source, base, l, 3)
}
fn compile_ordinary_views(source: &str, base: &Session, l: ViewLimits) -> R<ViewPlan> {
    compile_views_version(source, base, l, 4)
}
fn compile_views_version(source: &str, base: &Session, l: ViewLimits, version: u32) -> R<ViewPlan> {
    if !matches!(version, 3..=5) {
        return Err(err("R3_IDENTITY", ROOT));
    }
    let guards = guards(base, l.legacy)?;
    let linear = if version == 3 {
        compile_signature(source, signatures(&guards), l.legacy)?
    } else {
        compile_signature_version(source, signatures(&guards), l.legacy, version)?
    };
    let p = finish_view_plan(version, linear, guards);
    verify_views(&p, base, l)?;
    Ok(p)
}
pub(super) struct EvalState {
    bounds: Vec<u64>,
    resident: u64,
    storage: StorageReceipt,
    sparse: Option<Trace>,
}
impl EvalState {
    pub(super) fn resident(&self) -> u64 {
        self.resident
    }
    /// Registers and staged bindings retain immutable values. Detach only the
    /// visible contiguous span, including when the input is an offset view.
    pub(super) fn cow_set(
        &mut self,
        (at, src): (usize, usize),
        input: &Value,
        edit: CowEdit,
        l: Limits,
        s: Span,
    ) -> R<Value> {
        let (d, _) = inspect(input, l, s)?;
        let k = edit.offset(d, s)?;
        let lanes = input
            .dense_canonical_f64(l.value, self.bounds[src])
            .map_err(|_| err("R_A01_LAYOUT", s))?;
        let needed = std::mem::size_of_val(lanes) as u64;
        if needed != self.bounds[at] {
            return Err(err("R3_BACKING_BOUND", s));
        }
        let mut out = Vec::new();
        out.try_reserve_exact(lanes.len())
            .map_err(|_| err("R_A01_ALLOCATION", s))?;
        if out.capacity() != lanes.len() {
            return Err(err("R3_BACKING_BOUND", s));
        }
        out.extend_from_slice(lanes);
        let copied = std::mem::size_of_val(out.as_slice()) as u64;
        let word = out.get_mut(k).ok_or(err("R_INDEX", s))?;
        *word = f64::from_bits(edit.bits);
        let written = std::mem::size_of_val(word) as u64;
        let ptr = out.as_ptr();
        let result = Value::from_owned_dense_f64(d.shape, out, l.value)
            .map_err(|_| err("R_A01_ADOPT", s))?;
        let adopted = result
            .dense_canonical_f64(l.value, self.bounds[at])
            .map_err(|_| err("R_A01_ADOPT", s))?;
        if adopted.as_ptr() != ptr || result.shares_dense_backing(input) {
            return Err(err("R_A01_ADOPT", s));
        }
        self.storage.cow_detaches = checked_add(self.storage.cow_detaches, 1, s)?;
        self.storage.cow_copied_bytes = checked_add(self.storage.cow_copied_bytes, copied, s)?;
        self.storage.cow_written_bytes = checked_add(self.storage.cow_written_bytes, written, s)?;
        Ok(result)
    }
    #[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)]    pub(super) fn gemm(
        &mut self,
        (at, left, right): (usize, usize, usize),
        (a, b): (&Value, &Value),
        l: Limits,
        (s, k): (Span, usize), #[cfg(feature = "runtime-mixed-array-experimental")] array:Option<&array_proof::ArrayExecution>,
    ) -> R<Value> {
        (|| -> R<Value> { #[cfg(feature = "runtime-mixed-array-experimental")] let a_array=if let Some(p)=array{Some(p.check(a,None,array_proof::MetaSite::GemmOperand,s)?)}else{None}; #[cfg(feature = "runtime-mixed-array-experimental")] let b_array=if let Some(p)=array{Some(p.check(b,None,array_proof::MetaSite::GemmOperand,s)?)}else{None};
            #[cfg(feature = "runtime-mixed-array-experimental")] let (ad,ab)=if let Some((_,info))=a_array{(Desc{kind:Kind::DenseF64,shape:info.shape,nnz:0},Some(info))}else{inspect(a,l,s)?}; #[cfg(not(feature = "runtime-mixed-array-experimental"))] let (ad, ab) = inspect(a, l, s)?;
            #[cfg(feature = "runtime-mixed-array-experimental")] let (bd,bb)=if let Some((_,info))=b_array{(Desc{kind:Kind::DenseF64,shape:info.shape,nnz:0},Some(info))}else{inspect(b,l,s)?}; #[cfg(not(feature = "runtime-mixed-array-experimental"))] let (bd, bb) = inspect(b, l, s)?;
            let ab = ab.ok_or(err("R4_GEMM_TYPE", s))?;
            let bb = bb.ok_or(err("R4_GEMM_TYPE", s))?;
            if ab.capacity > self.bounds[left] || bb.capacity > self.bounds[right] {
                return Err(err("R3_BACKING_BOUND", s));
            }
            let (d, q) = gemm_quote(ad, bd, l.value, s)?;
            if q.output_bytes as u64 != self.bounds[at] {
                return Err(err("R4_GEMM_RESOURCE", s));
            }
            #[cfg(feature = "runtime-mixed-array-experimental")] let ar=if let Some((lanes,info))=a_array{Value::checked_array_span(lanes,info)}else{a.dense_canonical_f64(l.value,self.bounds[left])}.map_err(|_|err("R4_GEMM_LAYOUT",s))?; #[cfg(not(feature = "runtime-mixed-array-experimental"))] let ar = a
                .dense_canonical_f64(l.value, self.bounds[left])
                .map_err(|_| err("R4_GEMM_LAYOUT", s))?;
            #[cfg(feature = "runtime-mixed-array-experimental")] let br=if let Some((lanes,info))=b_array{Value::checked_array_span(lanes,info)}else{b.dense_canonical_f64(l.value,self.bounds[right])}.map_err(|_|err("R4_GEMM_LAYOUT",s))?; #[cfg(not(feature = "runtime-mixed-array-experimental"))] let br = b
                .dense_canonical_f64(l.value, self.bounds[right])
                .map_err(|_| err("R4_GEMM_LAYOUT", s))?;
            if !std::ptr::eq(
                ar.as_ptr(),
                a.dense_f64_at(&[0, 0])
                    .map_err(|_| err("R4_GEMM_LAYOUT", s))?,
            ) || !std::ptr::eq(
                br.as_ptr(),
                b.dense_f64_at(&[0, 0])
                    .map_err(|_| err("R4_GEMM_LAYOUT", s))?,
            ) || ar.len() as u64 != ad.shape.logical()
                || br.len() as u64 != bd.shape.logical()
                || ar
                    .len()
                    .checked_add(br.len())
                    .and_then(|n| n.checked_mul(8))
                    != Some(q.borrowed_input_bytes)
            {
                return Err(err("R4_GEMM_LAYOUT", s));
            }
            #[cfg(all(test,feature="runtime-mixed-array-experimental"))] if array.is_some(){array_proof::observer::update(|o|o.gemm_native_entries+=1);} let actual = ordinary::ordinary_f64_v1_typed(
                ordinary_dims(ad, s)?,
                ar,
                ordinary_dims(bd, s)?,
                br,
                usize::try_from(l.work).unwrap_or(usize::MAX),
                usize::try_from(self.bounds[at]).map_err(|_| err("R4_GEMM_RESOURCE", s))?,
            )
            .map_err(|e| gemm_failure(e, s, k))?;
            let coeff = q.inner.checked_mul(4).ok_or(err("R4_GEMM_RESOURCE", s))?;
            if actual.quote != q
                || actual.scratch_heap_bytes != 0
                || actual.copied_input_bytes != 0
                || actual.output.len().checked_mul(8) != Some(q.output_bytes)
                || actual.output.capacity().checked_mul(8) != Some(q.output_bytes)
                || actual.scale_multiplier_2pow_minus53 != coeff
                || actual.additive_multiplier_2pow_minus1075 != coeff
            {
                return Err(err("R4_GEMM_RECEIPT", s));
            }
            let ptr = actual.output.as_ptr();
            let result = Value::from_owned_dense_f64(d.shape, actual.output, l.value)
                .map_err(|_| err("R4_GEMM_ADOPT", s))?;
            let borrowed = result
                .dense_canonical_f64(l.value, self.bounds[at])
                .map_err(|_| err("R4_GEMM_ADOPT", s))?;
            if borrowed.as_ptr() != ptr || borrowed.len().checked_mul(8) != Some(q.output_bytes) {
                return Err(err("R4_GEMM_ADOPT", s));
            }
            self.storage.gemm_calls += 1;
            self.storage.gemm_adopted_buffers += 1;
            self.storage.gemm_work = checked_add(self.storage.gemm_work, q.work as u64, s)?;
            self.storage.gemm_borrowed_bytes = checked_add(
                self.storage.gemm_borrowed_bytes,
                q.borrowed_input_bytes as u64,
                s,
            )?;
            self.storage.gemm_input_copy_bytes = checked_add(
                self.storage.gemm_input_copy_bytes,
                actual.copied_input_bytes as u64,
                s,
            )?;
            self.storage.gemm_scratch_heap_peak = self
                .storage
                .gemm_scratch_heap_peak
                .max(actual.scratch_heap_bytes as u64);
            self.storage.gemm_output_bytes =
                checked_add(self.storage.gemm_output_bytes, q.output_bytes as u64, s)?;
            self.storage.gemm_coeff_sum =
                checked_add(self.storage.gemm_coeff_sum, coeff as u64, s)?;
            Ok(result)
        })()
        .map_err(|mut f| {
            f.kernels_started = k;
            f
        })
    }
    pub(super) fn numeric(
        &mut self,
        i: usize,
        v: &Value,
        l: Limits,
        s: Span,
        k: usize,
        kind: &'static str,
    ) -> R<Numeric> {
        let (_, b) = inspect(v, l, s).map_err(|mut f| {
            f.kernels_started = k;
            f
        })?;
        let b = b.ok_or(failure(kind, s, k))?;
        if b.capacity > self.bounds[i] {
            return Err(failure("R3_BACKING_BOUND", s, k));
        }
        let (n, bytes) = v
            .view_to_numeric_checked(l.value, self.bounds[i])
            .map_err(|_| failure(kind, s, k))?;
        if bytes != checked_mul(b.shape.logical(), 8, s)? {
            return Err(failure("R3_ADAPTER_BYTES", s, k));
        }
        if matches!(v, Value::DenseView(_)) {
            self.storage.view_adapter_calls += 1;
            self.storage.view_adapter_bytes =
                checked_add(self.storage.view_adapter_bytes, bytes, s)?;
        }
        Ok(n)
    }
    #[cfg_attr(any(all(test, feature = "runtime-mixed-csc-experimental"),feature="runtime-mixed-array-experimental"), rustfmt::skip)] #[cfg_attr(feature="runtime-mixed-csc-experimental",expect(clippy::too_many_arguments,reason="feature-only invocation proof accompanies the existing evaluator boundary"))]    pub(super) fn observe(
        &mut self,
        at: usize,
        ins: &Inst,
        regs: &[Arc<Value>],
        value: &Arc<Value>,
        l: Limits,
        k: usize, #[cfg(feature = "runtime-mixed-csc-experimental")] csc:Option<&csc_proof::CscExecution<'_>>, #[cfg(feature = "runtime-mixed-array-experimental")] array:Option<&array_proof::ArrayExecution>,
    ) -> R<Desc> {
        let s = ins.span; #[cfg(feature = "runtime-mixed-array-experimental")] if let Some(array)=array {return self.observe_array(at,ins,regs,value,array).map_err(|mut f|{f.kernels_started=k;f});} #[cfg(feature = "runtime-mixed-csc-experimental")] if let Some(csc)=csc && (ins.desc.kind==Kind::CscF64 || matches!(value.as_ref(),Value::SparseCsc(_))) { if !matches!(ins.op,Op::Input(_)) { return Err(failure("C8_CSC_PROVENANCE",s,k)); } let cap=self.bounds.get(at).copied().ok_or(failure("C8_CSC_PROVENANCE",s,k))?; let got=csc.check(value,Some((ins.desc,cap)),s).map_err(|mut f|{f.kernels_started=k;f})?; return Ok(Desc{kind:Kind::CscF64,shape:value.shape(),nnz:got.nnz}); }
        let (d, b) = inspect(value, l, s).map_err(|mut f| {
            f.kernels_started = k;
            f
        })?;
        if let Some(trace) = &mut self.sparse {
            sparse_runtime::observe_sparse(trace, ins, value, l, s).map_err(|mut f| {
                f.kernels_started = k;
                f
            })?;
            return Ok(d);
        }
        if b.map_or(0, |x| x.capacity) > self.bounds[at] {
            return Err(failure("R3_BACKING_BOUND", s, k));
        }
        match &ins.op {
            Op::Flatten(i) | Op::Column(i, _) => {
                let b = b.ok_or(failure("R3_VIEW_LAYOUT", s, k))?;
                let (_, old) = inspect(&regs[*i], l, s).map_err(|mut f| {
                    f.kernels_started = k;
                    f
                })?;
                let old = old.ok_or(failure("R3_VIEW_LAYOUT", s, k))?;
                let expected_offset = match &ins.op {
                    Op::Column(_, col) => {
                        checked_add(old.offset, checked_mul(old.shape.axes()[0], *col, s)?, s)?
                    }
                    _ => old.offset,
                };
                if !matches!(value.as_ref(), Value::DenseView(_))
                    || !value.shares_dense_backing(&regs[*i])
                    || b.capacity != old.capacity
                    || b.backing_shape != old.backing_shape
                    || b.offset != expected_offset
                {
                    return Err(failure("R3_VIEW_NOT_SHARED", s, k));
                }
                self.storage.view_ops += 1;
            }
            Op::Literal(lit) => {
                let b = b.ok_or(failure("R3_BACKING_BOUND", s, k))?;
                if !matches!(value.as_ref(), Value::Dense(_))
                    || !Arc::ptr_eq(value, &lit.value)
                    || b.capacity != self.bounds[at]
                {
                    return Err(failure("R3_BACKING_BOUND", s, k));
                }
                self.storage.plan_literal_refs += 1;
                self.storage.plan_literal_capacity =
                    checked_add(self.storage.plan_literal_capacity, b.capacity, s)?;
            } #[cfg(feature="runtime-mixed-csc-experimental")] Op::NativeSpmv(..) if csc.is_some()=>{ let b=b.ok_or(failure("R3_BACKING_BOUND",s,k))?; if !matches!(value.as_ref(),Value::Dense(_)) || b.capacity!=self.bounds[at] { return Err(failure("R3_BACKING_BOUND",s,k)); } self.storage.created_dense_buffers+=1; self.storage.created_dense_capacity=checked_add(self.storage.created_dense_capacity,b.capacity,s)?; }
            Op::CowSet(..) | Op::Scalar(..) | Op::Spmv { .. } | Op::GemmF64 { .. } => {
                let b = b.ok_or(failure("R3_BACKING_BOUND", s, k))?;
                if !matches!(value.as_ref(), Value::Dense(_)) {
                    return Err(failure("R3_BACKING_BOUND", s, k));
                }
                self.storage.created_dense_buffers += 1;
                self.storage.created_dense_capacity =
                    checked_add(self.storage.created_dense_capacity, b.capacity, s)?;
            }
            _ => {}
        }
        Ok(d)
    }
}
fn execute_views_with_probe(
    p: &ViewPlan,
    base: &mut Session,
    l: ViewLimits,
    probe: &mut impl FnMut(Point, usize) -> bool,
) -> R<ViewReceipt> {
    execute_views_with_probe_retained(p, base, l, 0, probe)
}
fn execute_views_with_probe_retained(
    p: &ViewPlan,
    base: &mut Session,
    l: ViewLimits,
    held: u64,
    probe: &mut impl FnMut(Point, usize) -> bool,
) -> R<ViewReceipt> {
    execute_views_with_probe_retained_enclosed(p, base, l, held, None, probe)
}
#[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)] fn execute_views_with_probe_retained_enclosed(
    p: &ViewPlan,
    base: &mut Session,
    l: ViewLimits,
    held: u64,
    parent: Option<EnclosingWitness>,
    probe: &mut impl FnMut(Point, usize) -> bool,
) -> R<ViewReceipt> {
    if probe(Point::Entry, 0) {
        return Err(failure("R_CANCELLED", ROOT, 0));
    }
    let (mut estimate, bounds) = verify_views(p, base, l)?;
    let mut held = held;
    if p.version == 6 {
        let prospective = base
            .bindings
            .keys()
            .chain(p.linear.binds.iter().map(|(name, _)| name))
            .collect::<std::collections::BTreeSet<_>>();
        if prospective.len() > 128 {
            return Err(err("R_BINDINGS", ROOT));
        }
        // Public replay is a fresh session; a private transactional rebind may
        // still own previous values until commit. Count each distinct live
        // numeric backing once before any kernel and extend the bound.
        let prior = sparse_runtime::retained_prior_capacity(base, l.legacy)?;
        estimate.retained_dense_bound = checked_add(estimate.retained_dense_bound, prior, ROOT)?;
        estimate.payload = checked_add(estimate.payload, prior, ROOT)?;
        estimate.legacy.payload = checked_add(estimate.legacy.payload, prior, ROOT)?;
        held = checked_add(held, prior, ROOT)?;
        if estimate.retained_dense_bound > l.resident.min(sparse_runtime::CAP)
            || held > estimate.retained_dense_bound
        {
            return Err(err("R_A02_BACKING_LIMIT", ROOT));
        }
        if estimate.payload > l.legacy.payload {
            return Err(err("R_A02_PAYLOAD_LIMIT", ROOT));
        }
    }
    let mut state = EvalState {
        bounds,
        resident: l.resident,
        storage: StorageReceipt::default(),
        sparse: if p.version == 6 {
            Some(sparse_runtime::trace_inputs(
                base,
                held,
                estimate.retained_dense_bound,
                l.legacy,
            )?)
        } else {
            None
        },
    };
    verify_compiler_witness(&p.linear)?;
    verify_control_witness(p.control_witness, p.seal)?;
    verify_enclosing_witness(parent)?;
    let (regs, legacy) = eval_verified_mode(
        &p.linear,
        base,
        l.legacy,
        estimate.legacy,
        &mut |s, k| {
            if probe(Point::Kernel, k) {
                Err(failure("R_CANCELLED", s, k))
            } else {
                Ok(())
            }
        },
        Some(&mut state), #[cfg(feature = "runtime-mixed-csc-experimental")] None, #[cfg(feature = "runtime-mixed-array-experimental")] None, #[cfg(feature="runtime-scalable-value-experimental")] None,
    )?;
    if probe(Point::BeforeCommit, legacy.kernels) {
        return Err(failure("R_CANCELLED", ROOT, legacy.kernels));
    }
    for (n, r) in &p.linear.binds {
        base.bindings.insert(n.clone(), regs[*r].clone());
    }
    Ok(ViewReceipt {
        legacy,
        estimate,
        storage: state.storage,
        sparse: state.sparse,
    })
}
fn execute_views(
    p: &ViewPlan,
    base: &mut Session,
    l: ViewLimits,
    cancel: &AtomicBool,
) -> R<ViewReceipt> {
    execute_views_with_probe(p, base, l, &mut |_, _| cancel.load(Ordering::Acquire))
}
#[cfg(feature = "runtime-foundation-experimental")]
mod public_api {
    use super::*;
    use crate::runtime_experimental::Diagnostic;
    use std::fmt::{self, Write};
    type Out<T> = std::result::Result<T, Diagnostic>;
    const MAX_RESPONSE: usize = 2 * 1024 * 1024;
    fn diag(code: &'static str, s: Span, kernels_started: usize) -> Diagnostic {
        Diagnostic {
            code,
            start: s.start,
            end: s.end,
            kernels_started,
        }
    }
    fn from_failure(f: Failure) -> Diagnostic {
        diag(f.kind, f.span, f.kernels_started)
    }
    pub(super) struct BoundedJson {
        pub(super) text: String,
        bound: usize,
    }
    impl BoundedJson {
        pub(super) fn new(bound: usize, k: usize) -> Out<Self> {
            let fail = || diag("R5_RESPONSE_RESOURCE", ROOT, k);
            if bound > MAX_RESPONSE {
                return Err(fail());
            }
            let mut text = String::new();
            text.try_reserve_exact(bound).map_err(|_| fail())?;
            if text.capacity() < bound || text.capacity() > MAX_RESPONSE {
                return Err(fail());
            }
            Ok(Self { text, bound })
        }
    }
    impl Write for BoundedJson {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            if self
                .text
                .len()
                .checked_add(s.len())
                .is_none_or(|n| n > self.bound)
            {
                return Err(fmt::Error);
            }
            self.text.push_str(s);
            Ok(())
        }
    }
    fn hex(j: &mut BoundedJson, digest: [u8; 32]) -> fmt::Result {
        for b in digest {
            write!(j, "{b:02x}")?;
        }
        Ok(())
    }
    fn serialize(
        identity: (u32, [u8; 32]),
        name: &str,
        shape: Shape,
        lanes: &[f64],
        r: ViewReceipt,
        cancel: &AtomicBool,
        branch: Option<native_branch::BranchStats>,
    ) -> Out<String> {
        let (version, source_digest) = identity;
        let k = r.legacy.kernels;
        let fail = || diag("R5_RESPONSE_RESOURCE", ROOT, k);
        let [rows, cols] = shape.axes() else {
            return Err(diag("R5_RESULT_TYPE", ROOT, k));
        };
        let n = usize::try_from(shape.logical()).map_err(|_| fail())?;
        if n == 0 || n != lanes.len() {
            return Err(diag("R5_RESULT_ENCODING", ROOT, k));
        }
        let bound = n
            .checked_mul(19)
            .and_then(|x| x.checked_add(4096))
            .ok_or_else(fail)?;
        if cancel.load(Ordering::Acquire) {
            return Err(diag("R_CANCELLED", ROOT, k));
        }
        let mut j = BoundedJson::new(bound, k)?;
        if version == 7 {
            j.write_str(r#"{"schema":1,"status":"computed","scope":"dense-runtime-experimental","profile":"ordinary-f64-v1","plan_version":7,"plan":"branch-v1","source_sha256":""#).map_err(|_|fail())?;
        } else if version == 5 {
            j.write_str(r#"{"schema":1,"status":"computed","scope":"dense-runtime-experimental","profile":"ordinary-f64-v1","plan_version":5,"plan":"cow-v1","source_sha256":""#).map_err(|_|fail())?;
        } else {
            j.write_str(r#"{"schema":1,"status":"computed","scope":"dense-runtime-experimental","profile":"ordinary-f64-v1","plan_version":4,"source_sha256":""#).map_err(|_|fail())?;
        }
        hex(&mut j, source_digest).map_err(|_| fail())?;
        write!(&mut j,r#"","result":{{"name":"{name}","dtype":"f64","shape":[{rows},{cols}],"order":"column-major","encoding":"ieee754-binary64-hex-word","raw_le_sha256":""#).map_err(|_|fail())?;
        let digest = crate::content_digest::sha256_f64_le(lanes).ok_or_else(fail)?;
        hex(&mut j, digest).map_err(|_| fail())?;
        j.write_str(r#"","bits":["#).map_err(|_| fail())?;
        for (i, &word) in lanes.iter().enumerate() {
            if i.is_multiple_of(1024) && cancel.load(Ordering::Acquire) {
                return Err(diag("R_CANCELLED", ROOT, k));
            }
            let bits = word.to_bits();
            if !word.is_finite() {
                return Err(diag("R5_RESULT_ENCODING", ROOT, k));
            }
            if i != 0 {
                j.write_char(',').map_err(|_| fail())?;
            }
            write!(&mut j, "\"{bits:016x}\"").map_err(|_| fail())?;
        }
        let st = r.storage;
        let e = r.estimate;
        // One-shot receipt includes literal backing allocations during compilation;
        // internal replay receipt distinguishes reused constants from execution allocations.
        let created_buffers = st
            .created_dense_buffers
            .checked_add(st.plan_literal_refs)
            .ok_or_else(fail)?;
        let created_capacity = st
            .created_dense_capacity
            .checked_add(st.plan_literal_capacity)
            .ok_or_else(fail)?;

        write!(&mut j,r#"]}},"receipt":{{"kernels_started":{},"gemm_calls":{},"gemm_work":{},"gemm_borrowed_bytes":{},"gemm_input_copy_bytes":{},"gemm_scratch_heap_peak":{},"gemm_output_bytes":{},"gemm_adopted_buffers":{},"view_ops":{},"view_numeric_bytes_copied":{},"created_dense_buffers":{},"created_dense_capacity":{},"estimated_work":{},"estimated_payload":{},"retained_dense_backing_bound":{},"adapter_input_peak":{},"response_bound_bytes":{}"#,
            k,st.gemm_calls,st.gemm_work,st.gemm_borrowed_bytes,st.gemm_input_copy_bytes,st.gemm_scratch_heap_peak,st.gemm_output_bytes,st.gemm_adopted_buffers,st.view_ops,st.view_numeric_bytes_copied,created_buffers,created_capacity,e.work,e.payload,e.retained_dense_bound,e.adapter_peak,bound).map_err(|_|fail())?;
        if matches!(version, 5 | 7) {
            write!(
                &mut j,
                r#","cow_detaches":{},"cow_copied_bytes":{},"cow_written_bytes":{}"#,
                st.cow_detaches, st.cow_copied_bytes, st.cow_written_bytes
            )
            .map_err(|_| fail())?;
        }
        if let Some(b) = branch {
            write!(&mut j, r#","predicate_evaluations":1,"taken_then":{},"pre_kernels":{},"then_kernels":{},"else_kernels":{},"post_kernels":{},"all_plan_literal_bytes":{},"potential_owned_output_bytes":{},"executed_literal_bytes":{},"cow_gemm_output_bytes":{}"#,
                b.taken_then,b.kernels[0],b.kernels[1],b.kernels[2],b.kernels[3],b.literal_bytes,b.output_bytes,st.plan_literal_capacity,st.created_dense_capacity).map_err(|_|fail())?;
        }
        j.write_str("}}").map_err(|_| fail())?;
        if cancel.load(Ordering::Acquire) {
            return Err(diag("R_CANCELLED", ROOT, k));
        }
        Ok(j.text)
    }
    pub(crate) fn run_branch_result(
        source: &str,
        result: &str,
        cancel: &AtomicBool,
        resident: u64,
    ) -> Out<String> {
        use super::super::control;
        use super::native_branch::*;
        if cancel.load(Ordering::Acquire) {
            return Err(diag("R_CANCELLED", ROOT, 0));
        }
        let defaults = ViewLimits::default();
        if resident > defaults.resident {
            return Err(diag("R_CLI_USAGE", ROOT, 0));
        }
        if !crate::identifier(result) {
            return Err(diag("R5_RESULT_NAME", ROOT, 0));
        }
        let l = ViewLimits {
            resident,
            ..defaults
        };
        let mut base = Session::default();
        let p = compile_native(source, &base, l).map_err(from_failure)?;
        let d = control::output(&p.post)
            .map_err(from_failure)?
            .get(result)
            .copied()
            .ok_or_else(|| diag("R5_RESULT_NAME", ROOT, 0))?;
        let bound = response_bound(d).map_err(from_failure)?;
        let (r, stats) = execute_native(&p, &mut base, l, bound, &mut |_, _| {
            cancel.load(Ordering::Acquire)
        })
        .map_err(from_failure)?;
        let k = r.legacy.kernels;
        let v = &base.bindings[result];
        let (actual, b) = inspect(v, l.legacy, ROOT).map_err(|f| diag(f.kind, f.span, k))?;
        let b = b.ok_or_else(|| diag("R5_RESULT_TYPE", ROOT, k))?;
        if actual != d
            || v.quote()
                != d.quote(l.legacy.value, ROOT)
                    .map_err(|f| diag(f.kind, f.span, k))?
        {
            return Err(diag("R5_RESULT_TYPE", ROOT, k));
        }
        let lanes = v
            .dense_canonical_f64(l.legacy.value, b.capacity)
            .map_err(|_| diag("R5_RESULT_ENCODING", ROOT, k))?;
        serialize(
            (7, p.source_digest),
            result,
            d.shape,
            lanes,
            r,
            cancel,
            Some(stats),
        )
    }
    pub(crate) fn run_ordinary_result(
        source: &str,
        result: &str,
        cancel: &AtomicBool,
    ) -> Out<String> {
        run_result(source, result, cancel, 4, ViewLimits::default())
    }
    pub(crate) fn run_cow_result(
        source: &str,
        result: &str,
        cancel: &AtomicBool,
        resident: u64,
    ) -> Out<String> {
        let defaults = ViewLimits::default();
        if resident > defaults.resident {
            return Err(diag("R_CLI_USAGE", ROOT, 0));
        }
        run_result(
            source,
            result,
            cancel,
            5,
            ViewLimits {
                resident,
                ..defaults
            },
        )
    }
    fn run_result(
        source: &str,
        result: &str,
        cancel: &AtomicBool,
        version: u32,
        l: ViewLimits,
    ) -> Out<String> {
        if cancel.load(Ordering::Acquire) {
            return Err(diag("R_CANCELLED", ROOT, 0));
        }
        if !crate::identifier(result) {
            return Err(diag("R5_RESULT_NAME", ROOT, 0));
        }
        let mut base = Session::default();
        let p = if version == 4 {
            compile_ordinary_views(source, &base, l)
        } else {
            compile_views_version(source, &base, l, version)
        }
        .map_err(from_failure)?;
        if let Some(i) = p.linear.inst.iter().find(|i| {
            !matches!(
                &i.op,
                Op::CowSet(..)
                    | Op::Input(_)
                    | Op::Literal(_)
                    | Op::Flatten(_)
                    | Op::Column(..)
                    | Op::Scalar(..)
                    | Op::GemmF64 { .. }
            )
        }) {
            return Err(diag("R5_SCOPE", i.span, 0));
        }
        let reg_index = p
            .linear
            .binds
            .iter()
            .rev()
            .find(|(name, _)| name == result)
            .map(|(_, r)| *r)
            .ok_or_else(|| diag("R5_RESULT_NAME", ROOT, 0))?;
        let selected = reg(&p.linear.inst, reg_index, ROOT).map_err(from_failure)?;
        let shape = selected.desc.shape;
        let s = selected.span;
        if selected.desc.kind != Kind::DenseF64 || shape.axes().len() != 2 || shape.logical() == 0 {
            return Err(diag("R5_RESULT_TYPE", s, 0));
        }
        let r = execute_views(&p, &mut base, l, cancel).map_err(from_failure)?;
        let k = r.legacy.kernels;
        let v = base
            .bindings
            .get(result)
            .ok_or_else(|| diag("R5_RESULT_NAME", s, k))?;
        let (d, b) = inspect(v, l.legacy, s).map_err(|f| diag(f.kind, f.span, k))?;
        let b = b.ok_or_else(|| diag("R5_RESULT_TYPE", s, k))?;
        if d != selected.desc
            || v.quote()
                != d.quote(l.legacy.value, s)
                    .map_err(|f| diag(f.kind, f.span, k))?
        {
            return Err(diag("R5_RESULT_TYPE", s, k));
        }
        let lanes = v
            .dense_canonical_f64(l.legacy.value, b.capacity)
            .map_err(|_| diag("R5_RESULT_ENCODING", s, k))?;
        serialize(
            (p.version, p.linear.source_digest),
            result,
            shape,
            lanes,
            r,
            cancel,
            None,
        )
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(crate) use public_api::{run_branch_result, run_cow_result, run_ordinary_result};

#[cfg(test)]
fn compare_view_structure(
    a: &ViewPlan,
    e: &ViewPlan,
    policy: Policy,
    route: &str,
    comparison: &mut super::trusted_compare::Comparison,
) -> super::trusted_compare::CompareResult {
    use super::trusted_compare::{MismatchKind::*, compare_numeric_structure, ordered, require};
    let linear_route = format!("{route}.linear");
    require(
        a.linear.source.as_bytes() == e.linear.source.as_bytes(),
        SourceBytes,
        &linear_route,
        None,
    )?;
    require(a.version == e.version, Profile, route, None)?;
    ordered(&a.guards, &e.guards, Guards, route)?;
    compare_numeric_structure(&a.linear, &e.linear, policy, &linear_route, comparison)?;
    comparison.identity(route, None, Some(a.seal), Some(e.seal));
    comparison.identity(route, None, a.control_witness, e.control_witness);
    Ok(())
}
#[cfg(test)]
fn compare_trusted_view(
    candidate: &ViewPlan,
    source: &str,
    base: &Session,
    l: ViewLimits,
    version: u32,
) -> super::trusted_compare::CompareResult {
    use super::trusted_compare::{Comparison, MismatchKind::*, mismatch, require};
    let route = "view";
    require(
        candidate.linear.source.as_bytes() == source.as_bytes(),
        SourceBytes,
        "view.linear",
        None,
    )?;
    require(candidate.version == version, Profile, route, None)?;
    let expected = if version == 6 {
        let guards = sparse_runtime::actual_guards(base, l.legacy)
            .map_err(|_| mismatch(TrustedCompile, route, None))?;
        let t = guards
            .iter()
            .find(|g| g.name == "T")
            .ok_or_else(|| mismatch(TrustedCompile, route, None))?
            .desc;
        sparse_runtime::compile_pair(source, t, l)
    } else {
        compile_views_version(source, base, l, version)
    }
    .map_err(|_| mismatch(TrustedCompile, route, None))?;
    let mut comparison = Comparison::default();
    compare_view_structure(candidate, &expected, l.legacy.value, route, &mut comparison)?;
    comparison.finish()
}

#[cfg(all(test, feature = "runtime-foundation-experimental"))]
mod c1;

mod c2;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_a03e0b2b2_public_trusted_gemm_actual_and_direct_comparison() {
        use crate::runtime_foundation::trusted_compare::{MismatchKind, mismatch};
        let l = ViewLimits::default();
        let make = || {
            let mk = |w: Vec<f64>| {
                Arc::new(
                    Value::from_owned_dense_f64(
                        Shape::new(&[2, 2], l.legacy.value).unwrap(),
                        w,
                        l.legacy.value,
                    )
                    .unwrap(),
                )
            };
            Session {
                bindings: BTreeMap::from([
                    ("A".into(), mk(vec![2., 1., 4., 3.])),
                    ("B".into(), mk(vec![3., 2., 1., 5.])),
                ]),
            }
        };
        let source = "Y=gemm_f64(A,B);";
        let alternate = "Y=gemm_f64(B,A);";
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let p = compile_views_version(source, &make(), l, 4).unwrap();
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        let q = compile_views_version(alternate, &make(), l, 4).unwrap();
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        let mut bad = p.clone();
        let index = bad
            .linear
            .inst
            .iter()
            .position(|i| matches!(i.op, Op::GemmF64 { .. }))
            .unwrap();
        let Op::GemmF64 { left, right, .. } = &mut bad.linear.inst[index].op else {
            panic!()
        };
        std::mem::swap(left, right);
        bad.linear.seal = fingerprint(&bad.linear);
        bad.linear.compiler_witness = Some(bad.linear.seal);
        bad.seal = seal(&bad);
        bad.control_witness = Some(bad.seal);
        verify_views(&bad, &make(), l).unwrap();
        verify_compiler_witness(&bad.linear).unwrap();
        verify_control_witness(bad.control_witness, bad.seal).unwrap();
        compare_trusted_view(&p, source, &make(), l, 4).unwrap();
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        assert_eq!(
            compare_trusted_view(&bad, source, &make(), l, 4).unwrap_err(),
            mismatch(MismatchKind::Operands, "view.linear", Some(index))
        );
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        compare_trusted_view(&q, alternate, &make(), l, 4).unwrap();
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        assert_eq!(
            compare_trusted_view(&q, source, &make(), l, 4)
                .unwrap_err()
                .kind,
            MismatchKind::SourceBytes
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let mut identity = p.clone();
        identity.control_witness = None;
        assert_eq!(
            compare_trusted_view(&identity, source, &make(), l, 4)
                .unwrap_err()
                .kind,
            MismatchKind::Identity
        );
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        let mut guards = p.clone();
        guards.guards.swap(0, 1);
        assert_eq!(
            compare_trusted_view(&guards, source, &make(), l, 4)
                .unwrap_err()
                .kind,
            MismatchKind::Guards
        );
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        for (plan, want) in [
            (&p, [14., 9., 22., 16.]),
            (&bad, [7., 9., 15., 23.]),
            (&q, [7., 9., 15., 23.]),
        ] {
            let mut s = make();
            let r = execute_views_with_probe(plan, &mut s, l, &mut |_, _| false).unwrap();
            assert_eq!(r.legacy.kernels, 1);
            assert_eq!(bits(&s, "Y"), want.map(f64::to_bits));
            assert_compiler_replay(1);
            assert_eq!(take_control_issues(), 0);
        }
    }

    #[test]
    fn runtime_a03e0b2b1_view_whole_issued_linear_replacement() {
        let l = ViewLimits::default();
        let off = AtomicBool::new(false);
        let make = || Session {
            bindings: BTreeMap::from([
                ("A".into(), dense(2, 1, vec![3., 5.], l.legacy)),
                ("B".into(), dense(2, 1, vec![7., 11.], l.legacy)),
            ]),
        };
        for version in [3, 4, 5] {
            let mut base = make();
            let prior = base.bindings.clone();
            take_control_issues();
            take_compiler_observations();
            take_source_ownership_count();
            let p = compile_views_version("Y=A;", &base, l, version).unwrap();
            assert_compiler_issued(1);
            assert_eq!(take_control_issues(), 1);
            let q = compile_views_version("Y=B;", &base, l, version).unwrap();
            assert_compiler_issued(1);
            assert_eq!(take_control_issues(), 1);
            let mut bad = p.clone();
            bad.linear = q.linear.clone();
            bad.seal = seal(&bad);
            assert_ne!(bad.seal, p.seal);
            assert_eq!(bad.control_witness, p.control_witness);
            verify_compiler_witness(&bad.linear).unwrap();
            verify_views(&bad, &base, l).unwrap();
            assert_eq!(
                execute_views(&bad, &mut base, l, &off).unwrap_err(),
                err("R_IR_CONTROL_WITNESS", ROOT)
            );
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            unchanged(&base, &prior);
            let mut draft = p.clone();
            draft.control_witness = None;
            assert_eq!(
                execute_views(&draft, &mut base, l, &off).unwrap_err(),
                err("R_IR_CONTROL_WITNESS", ROOT)
            );
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let mut mixed = bad.clone();
            mixed.linear.binds[0].1 = 0;
            mixed.linear.seal = fingerprint(&mixed.linear);
            mixed.seal = seal(&mixed);
            verify_views(&mixed, &base, l).unwrap();
            assert_eq!(
                execute_views(&mixed, &mut base, l, &off).unwrap_err(),
                err("R_IR_COMPILER_WITNESS", ROOT)
            );
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let tight = ViewLimits { resident: 0, ..l };
            let old = verify_views(&bad, &base, tight).unwrap_err();
            assert_eq!(
                execute_views(&bad, &mut base, tight, &off).unwrap_err(),
                old
            );
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            for (plan, name) in [(&p, "A"), (&q, "B"), (&p, "A")] {
                let mut s = make();
                let v = s.bindings[name].clone();
                let r = execute_views(plan, &mut s, l, &off).unwrap();
                assert_eq!(r.legacy.kernels, 0);
                assert!(Arc::ptr_eq(&s.bindings["Y"], &v));
                assert_compiler_replay(1);
                assert_eq!(take_control_issues(), 0);
            }
        }
    }

    #[test]
    fn runtime_a03e0b2a_public_noncommuting_compiler_witness() {
        let l = ViewLimits::default();
        let off = AtomicBool::new(false);
        let mk = || Session {
            bindings: BTreeMap::from([
                (
                    "A".into(),
                    Arc::new(
                        Value::from_owned_dense_f64(
                            Shape::new(&[2, 2], l.legacy.value).unwrap(),
                            vec![1., 0., 2., 1.],
                            l.legacy.value,
                        )
                        .unwrap(),
                    ),
                ),
                (
                    "B".into(),
                    Arc::new(
                        Value::from_owned_dense_f64(
                            Shape::new(&[2, 2], l.legacy.value).unwrap(),
                            vec![1., 3., 0., 1.],
                            l.legacy.value,
                        )
                        .unwrap(),
                    ),
                ),
            ]),
        };
        let mut base = mk();
        let before = base.bindings.clone();
        take_compiler_observations();
        take_source_ownership_count();
        let p = compile_views_version("Y=gemm_f64(A,B);", &base, l, 4).unwrap();
        assert_compiler_issued(1);
        let mut bad = p.clone();
        let inst = bad
            .linear
            .inst
            .iter_mut()
            .find(|i| matches!(i.op, Op::GemmF64 { .. }))
            .unwrap();
        let Op::GemmF64 { left, right, .. } = &mut inst.op else {
            panic!("fixture GEMM")
        };
        std::mem::swap(left, right);
        bad.linear.seal = fingerprint(&bad.linear);
        bad.seal = seal(&bad);
        assert_eq!(bad.linear.compiler_witness, p.linear.compiler_witness);
        assert_ne!(bad.linear.seal, p.linear.seal);
        let (old, _) = verify_views(&bad, &base, l).unwrap();
        for (lim, code) in [
            (
                ViewLimits {
                    resident: old.retained_dense_bound - 1,
                    ..l
                },
                "R3_RESIDENT_LIMIT",
            ),
            (
                ViewLimits {
                    legacy: Limits {
                        work: old.work - 1,
                        ..l.legacy
                    },
                    ..l
                },
                "R_WORK_LIMIT",
            ),
            (
                ViewLimits {
                    legacy: Limits {
                        payload: old.payload - 1,
                        ..l.legacy
                    },
                    ..l
                },
                "R_PAYLOAD_LIMIT",
            ),
        ] {
            assert_eq!(
                execute_views(&bad, &mut base, lim, &off).unwrap_err().kind,
                code
            );
            assert_compiler_replay(0);
            unchanged(&base, &before);
        }
        assert_eq!(
            execute_views(&bad, &mut base, l, &AtomicBool::new(true))
                .unwrap_err()
                .kind,
            "R_CANCELLED"
        );
        assert_compiler_replay(0);
        assert_eq!(
            execute_views(&bad, &mut base, l, &off).unwrap_err(),
            err("R_IR_COMPILER_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        unchanged(&base, &before);
        assert_eq!(bits(&base, "A"), [1., 0., 2., 1.].map(f64::to_bits));
        assert_eq!(bits(&base, "B"), [1., 3., 0., 1.].map(f64::to_bits));
        let q = compile_views_version("Y=gemm_f64(B,A);", &base, l, 4).unwrap();
        assert_compiler_issued(1);
        assert_ne!(p.linear.source_digest, q.linear.source_digest);
        assert_ne!(p.seal, q.seal);
        for (plan, wanted) in [
            (&p, [7., 3., 2., 1.]),
            (&q, [1., 3., 2., 7.]),
            (&p, [7., 3., 2., 1.]),
        ] {
            let mut base = mk();
            let r = execute_views(plan, &mut base, l, &off).unwrap();
            assert_eq!(r.legacy.kernels, 1);
            assert_eq!(bits(&base, "Y"), wanted.map(f64::to_bits));
            assert_compiler_replay(1);
        }
    }
    #[test]
    fn runtime_a03e0b2a_literal_column_cow_span_and_binding_reseals() {
        let l = ViewLimits::default();
        let off = AtomicBool::new(false);
        let mut base = Session::default();
        base.bindings
            .insert("A".into(), dense(2, 2, vec![1., 2., 3., 4.], l.legacy));
        let before = base.bindings.clone();
        take_compiler_observations();
        take_source_ownership_count();
        let p =
            compile_views_version("C=A(:,1);D=cow_set_f64(A,1,1,-0);Z=-0;", &base, l, 5).unwrap();
        assert_compiler_issued(1);
        for variant in 0..5 {
            let mut bad = p.clone();
            match variant {
                0 => {
                    let i = bad
                        .linear
                        .inst
                        .iter_mut()
                        .find(|i| matches!(i.op, Op::Column(..)))
                        .unwrap();
                    let Op::Column(_, col) = &mut i.op else {
                        panic!()
                    };
                    *col = 1;
                }
                1 => {
                    let i = bad
                        .linear
                        .inst
                        .iter_mut()
                        .find(|i| matches!(i.op, Op::CowSet(..)))
                        .unwrap();
                    let Op::CowSet(_, edit) = &mut i.op else {
                        panic!()
                    };
                    edit.bits = 0f64.to_bits();
                }
                2 => {
                    let i = bad
                        .linear
                        .inst
                        .iter_mut()
                        .find(|i| matches!(i.op, Op::Literal(_)))
                        .unwrap();
                    let Op::Literal(lit) = &mut i.op else {
                        panic!()
                    };
                    *lit =
                        Literal::from_owned(lit.shape, vec![0.], l.legacy.value, i.span).unwrap();
                }
                3 => {
                    let i = bad
                        .linear
                        .inst
                        .iter_mut()
                        .find(|i| matches!(i.op, Op::Column(..)))
                        .unwrap();
                    i.span.start += 1;
                }
                4 => {
                    bad.linear
                        .binds
                        .iter_mut()
                        .find(|(name, _)| name == "D")
                        .unwrap()
                        .1 = 0;
                }
                _ => unreachable!(),
            }
            bad.linear.seal = fingerprint(&bad.linear);
            bad.seal = seal(&bad);
            assert_ne!(bad.linear.seal, p.linear.seal);
            assert_eq!(bad.linear.compiler_witness, p.linear.compiler_witness);
            verify_views(&bad, &base, l).unwrap();
            assert_eq!(
                execute_views(&bad, &mut base, l, &off).unwrap_err(),
                err("R_IR_COMPILER_WITNESS", ROOT)
            );
            assert_compiler_replay(0);
            unchanged(&base, &before);
        }
        let mut bad = p.clone();
        let i = bad
            .linear
            .inst
            .iter_mut()
            .find(|i| matches!(i.op, Op::Literal(_)))
            .unwrap();
        let Op::Literal(lit) = &mut i.op else {
            panic!()
        };
        lit.value =
            Arc::new(Value::from_owned_dense_f64(lit.shape, vec![0.], l.legacy.value).unwrap());
        i.span.start += 1;
        bad.linear.seal = fingerprint(&bad.linear);
        bad.seal = seal(&bad);
        assert_ne!(bad.linear.seal, p.linear.seal);
        assert_eq!(
            execute_views(&bad, &mut base, l, &off).unwrap_err().kind,
            "R_IR_LITERAL"
        );
        assert_compiler_replay(0);
        unchanged(&base, &before);
        let r = execute_views(&p, &mut base, l, &off).unwrap();
        assert_eq!(r.legacy.kernels, 3);
        assert_eq!(bits(&base, "Z"), [(-0f64).to_bits()]);
        assert_compiler_replay(1);
    }

    use crate::Matrix;
    fn dense(rows: usize, cols: usize, v: Vec<f64>, l: Limits) -> Arc<Value> {
        Arc::new(Value::dense(
            Dense::from_legacy_numeric(
                &Numeric::from(Matrix::new(rows, cols, v).unwrap()),
                l.value,
            )
            .unwrap(),
        ))
    }
    fn num(s: &Session, n: &str, l: Limits) -> Numeric {
        s.bindings[n].to_numeric(l.value).unwrap()
    }
    fn bits(s: &Session, n: &str) -> Vec<u64> {
        let v = &s.bindings[n];
        let shape = v.shape();
        let [r, c] = shape.axes() else { panic!() };
        let mut out = vec![];
        for j in 0..*c {
            for i in 0..*r {
                out.push(v.dense_f64_at(&[i, j]).unwrap().to_bits());
            }
        }
        out
    }
    fn unchanged(s: &Session, b: &BTreeMap<String, Arc<Value>>) {
        assert!(s.bindings.keys().eq(b.keys()));
        for (n, v) in b {
            assert!(Arc::ptr_eq(v, &s.bindings[n]));
        }
    }
    #[test]
    fn runtime_a01_transaction_detach_identity_and_replay() {
        let l = ViewLimits::default();
        let mut base = Session::default();
        let seed = compile_views_version("A=[1,-0,3;4,5,6];B=A;C=A(:,2);", &base, l, 5).unwrap();
        let off = AtomicBool::new(false);
        execute_views(&seed, &mut base, l, &off).unwrap();
        let before = base.bindings.clone();
        let original: BTreeMap<_, _> = before.keys().map(|n| (n.clone(), bits(&base, n))).collect();
        assert!(Arc::ptr_eq(&before["B"], &before["A"]));
        assert!(before["A"].shares_dense_backing(&before["C"]));
        let p = compile_views_version(
            "B=cow_set_f64(B,2,2,-7);D=cow_set_f64(C,2,1,-0);",
            &base,
            l,
            5,
        )
        .unwrap();
        let e = execute_views_with_probe(&p, &mut base, l, &mut |point, k| {
            point == Point::BeforeCommit && k == 2
        })
        .unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_CANCELLED", 2));
        unchanged(&base, &before);
        for (n, w) in &original {
            assert_eq!(&bits(&base, n), w);
        }
        let r = execute_views(&p, &mut base, l, &off).unwrap();
        assert_eq!(
            (
                r.storage.cow_detaches,
                r.storage.cow_copied_bytes,
                r.storage.cow_written_bytes
            ),
            (2, 64, 16)
        );
        assert!(!base.bindings["B"].shares_dense_backing(&before["B"]));
        assert!(!base.bindings["D"].shares_dense_backing(&before["C"]));
        for n in ["A", "C"] {
            assert!(Arc::ptr_eq(&before[n], &base.bindings[n]));
            assert_eq!(bits(&base, n), original[n]);
        }
        assert_eq!(bits(&base, "D"), vec![(-0.0f64).to_bits(); 2]);
        let mut expected = original["A"].clone();
        expected[3] = (-7.0f64).to_bits();
        assert_eq!(bits(&base, "B"), expected);
    }
    #[test]
    fn runtime_a01_resealed_semantic_controls() {
        let l = ViewLimits::default();
        let mut base = Session::default();
        let p = compile_views_version("A=[1,2;3,4];B=cow_set_f64(A,2,1,9);", &base, l, 5).unwrap();
        for (variant, code) in [
            "R_IR_REGISTER",
            "R_IR_TYPE",
            "R_INDEX",
            "R_INDEX",
            "R_A01_TYPE",
            "R_PLAN_PROFILE",
        ]
        .into_iter()
        .enumerate()
        {
            let mut bad = p.clone();
            let inst = bad.linear.inst.last_mut().unwrap();
            let Op::CowSet(i, edit) = &mut inst.op else {
                panic!()
            };
            match variant {
                0 => *i = usize::MAX,
                1 => inst.desc.shape = Shape::new(&[1, 4], l.legacy.value).unwrap(),
                2 => edit.row = 2,
                3 => edit.col = u64::MAX,
                4 => edit.bits = f64::NAN.to_bits(),
                5 => {
                    bad.version = 4;
                    bad.linear.version = 4;
                }
                _ => unreachable!(),
            }
            bad.linear.seal = fingerprint(&bad.linear);
            bad.seal = seal(&bad);
            let e = execute_views(&bad, &mut base, l, &AtomicBool::new(false)).unwrap_err();
            assert_eq!((e.kind, e.kernels_started), (code, 0));
            assert!(base.bindings.is_empty());
        }
    }
    #[test]
    fn runtime_r3_vm_views_and_legacy_adapter_exact() {
        let l = ViewLimits::default();
        let mut base = Session::default();
        base.bindings
            .insert("A".into(), dense(2, 2, vec![1., 3., 2., 4.], l.legacy));
        let a = base.bindings["A"].clone();
        let old_info = a.dense_backing_info(l.legacy.value).unwrap();
        let source =
            "B=A(:); C=A(:,end); D=B(4); T=[1 1 2;2 2 3]; S=sparse(T,2,2); Y=spmv(S,C); Alias=C;";
        let mut legacy = Session {
            bindings: base.bindings.clone(),
        };
        let q = compile(source, &legacy, l.legacy).unwrap();
        execute(&q, &mut legacy, l.legacy).unwrap();
        let p = compile_views(source, &base, l).unwrap();
        let r = execute_views(&p, &mut base, l, &AtomicBool::new(false)).unwrap();
        for (name, want) in [
            ("B", vec![1., 2., 3., 4.]),
            ("C", vec![3., 4.]),
            ("D", vec![4.]),
            ("Y", vec![6., 12.]),
        ] {
            assert_eq!(num(&base, name, l.legacy).real().values(), want.as_slice());
            assert_eq!(num(&base, name, l.legacy), num(&legacy, name, l.legacy));
        }
        assert_eq!(base.bindings["B"].shape().axes(), &[4, 1]);
        assert_eq!(base.bindings["C"].shape().axes(), &[2, 1]);
        for n in ["B", "C"] {
            assert!(matches!(base.bindings[n].as_ref(), Value::DenseView(_)));
            assert!(a.shares_dense_backing(&base.bindings[n]));
            assert_eq!(
                base.bindings[n]
                    .dense_backing_info(l.legacy.value)
                    .unwrap()
                    .capacity,
                old_info.capacity
            );
            assert!(!a.shares_dense_backing(&legacy.bindings[n]));
        }
        assert_eq!(
            base.bindings["B"].dense_f64_at(&[2, 0]).unwrap() as *const f64,
            a.dense_f64_at(&[0, 1]).unwrap() as *const f64
        );
        assert_eq!(
            base.bindings["C"].dense_f64_at(&[1, 0]).unwrap() as *const f64,
            a.dense_f64_at(&[1, 1]).unwrap() as *const f64
        );
        assert_eq!(
            base.bindings["C"]
                .dense_backing_info(l.legacy.value)
                .unwrap()
                .offset,
            2
        );
        assert!(Arc::ptr_eq(&base.bindings["C"], &base.bindings["Alias"]));
        assert_eq!(a.dense_backing_info(l.legacy.value).unwrap(), old_info);
        assert_eq!(
            (
                r.storage.view_ops,
                r.storage.view_numeric_bytes_copied,
                r.storage.view_adapter_calls,
                r.storage.view_adapter_bytes
            ),
            (2, 0, 1, 16)
        );
        assert_eq!(
            (
                r.legacy.constructors,
                r.legacy.csr_adapter_builds,
                r.legacy.products
            ),
            (1, 1, 1)
        );
        assert_eq!(
            (
                r.storage.created_dense_buffers,
                r.storage.created_dense_capacity,
                r.storage.plan_literal_refs,
                r.storage.plan_literal_capacity
            ),
            (2, 24, 1, 48)
        );
        assert_eq!(bits(&base, "A"), bits(&legacy, "A"));
        println!(
            "RUNTIME_R3 two actual VM views share original backing/word addresses; old copy mode independent equality; one view→legacy adapter16B and sparse result[6,12]: {r:?}"
        );
    }
    #[test]
    fn runtime_r3_nested_view_bit_identity() {
        let l = ViewLimits::default();
        let mut base = Session::default();
        let words = [0u64, (-0.0f64).to_bits(), 1, f64::MAX.to_bits()];
        let raw: Vec<u8> = words.iter().flat_map(|x| x.to_le_bytes()).collect();
        base.bindings.insert(
            "A".into(),
            Arc::new(Value::dense(
                Dense::from_wire(
                    Shape::new(&[2, 2], l.legacy.value).unwrap(),
                    DType::F64,
                    &raw,
                    Endian::Little,
                    FloatPolicy::Finite,
                    l.legacy.value,
                )
                .unwrap(),
            )),
        );
        let a = base.bindings["A"].clone();
        let p = compile_views("B=A(:); C=A(:,end); D=C(:); E=B(2);", &base, l).unwrap();
        let r = execute_views(&p, &mut base, l, &AtomicBool::new(false)).unwrap();
        assert_eq!(bits(&base, "B"), words);
        assert_eq!(bits(&base, "C"), words[2..]);
        assert_eq!(bits(&base, "D"), words[2..]);
        assert_eq!(bits(&base, "E"), words[1..2]);
        for n in ["B", "C", "D"] {
            assert!(a.shares_dense_backing(&base.bindings[n]));
        }
        assert_eq!(
            base.bindings["D"].dense_f64_at(&[0, 0]).unwrap() as *const f64,
            a.dense_f64_at(&[0, 1]).unwrap() as *const f64
        );
        assert_eq!(
            (
                r.storage.view_ops,
                r.storage.view_numeric_bytes_copied,
                r.storage.created_dense_buffers,
                r.storage.view_adapter_calls
            ),
            (3, 0, 1, 0)
        );
        println!(
            "RUNTIME_R3 nested nonzero-offset view, signed zero, smallest subnormal and MAX preserve raw bits; scalar explicitly copies8B"
        );
    }
    #[test]
    fn runtime_r3_backing_guard_large_retained_small_view() {
        let l = ViewLimits::default();
        let mut base = Session::default();
        base.bindings
            .insert("A".into(), dense(1000, 100, vec![1.; 100000], l.legacy));
        let a = base.bindings["A"].clone();
        let p = compile_views("C=A(:,end); A=1;", &base, l).unwrap();
        execute_views(&p, &mut base, l, &AtomicBool::new(false)).unwrap();
        let c = base.bindings["C"].clone();
        assert!(a.shares_dense_backing(&c));
        assert!(!a.shares_dense_backing(&base.bindings["A"]));
        let info = c.dense_backing_info(l.legacy.value).unwrap();
        assert_eq!(
            (
                info.shape.logical(),
                info.backing_shape.logical(),
                info.offset
            ),
            (1000, 100000, 99000)
        );
        assert!(info.capacity >= 800000);
        drop(a);
        let mut replay = Session::default();
        replay.bindings.insert("C".into(), c.clone());
        let before = replay.bindings.clone();
        let p = compile_views("D=C;", &replay, l).unwrap();
        let exact = ViewLimits {
            resident: info.capacity,
            ..l
        };
        let (e, _) = verify_views(&p, &replay, exact).unwrap();
        assert_eq!(e.retained_dense_bound, info.capacity);
        let f = execute_views(
            &p,
            &mut replay,
            ViewLimits {
                resident: info.capacity - 1,
                ..l
            },
            &AtomicBool::new(false),
        )
        .unwrap_err();
        assert_eq!((f.kind, f.kernels_started), ("R3_RESIDENT_LIMIT", 0));
        unchanged(&replay, &before);
        assert_eq!(
            compile("D=C;", &replay, l.legacy).unwrap_err().kind,
            "R_VALUE_TYPE"
        );
        let r = execute_views(&p, &mut replay, exact, &AtomicBool::new(false)).unwrap();
        assert_eq!(r.legacy.kernels, 0);
        assert!(Arc::ptr_eq(&replay.bindings["D"], &c));
        println!(
            "RUNTIME_R3 visible1000 retains100000 backing words, exact capacity{} passes, one-short refuses before kernels",
            info.capacity
        );
    }
    #[test]
    fn runtime_r3_resealed_guards_budgets_and_failure_rollback() {
        let l = ViewLimits::default();
        let mut base = Session::default();
        base.bindings
            .insert("A".into(), dense(2, 2, vec![1., 3., 2., 4.], l.legacy));
        base.bindings
            .insert("T".into(), dense(1, 3, vec![0., 1., 2.], l.legacy));
        let before = base.bindings.clone();
        let cancel = AtomicBool::new(false);
        assert_eq!(
            compile_views("C=A(:,3);", &base, l).unwrap_err().kind,
            "R_INDEX"
        );
        let p = compile_views("B=A(:); C=A(:,end);", &base, l).unwrap();
        let mut wrong = p.clone();
        wrong.guards[0].backing.as_mut().unwrap().offset += 1;
        wrong.seal = seal(&wrong);
        assert_eq!(
            execute_views(&wrong, &mut base, l, &cancel)
                .unwrap_err()
                .kind,
            "R3_BACKING_SIGNATURE"
        );
        let mut wrong = p.clone();
        let i = wrong
            .linear
            .inst
            .iter()
            .position(|i| matches!(&i.op, Op::Flatten(_)))
            .unwrap();
        wrong.linear.inst[i].op = Op::Flatten(usize::MAX);
        wrong.linear.seal = fingerprint(&wrong.linear);
        wrong.seal = seal(&wrong);
        assert_eq!(
            execute_views(&wrong, &mut base, l, &cancel)
                .unwrap_err()
                .kind,
            "R_IR_REGISTER"
        );
        let (e, _) = verify_views(&p, &base, l).unwrap();
        for (tight, kind) in [
            (
                ViewLimits {
                    legacy: Limits {
                        work: e.work - 1,
                        ..l.legacy
                    },
                    ..l
                },
                "R_WORK_LIMIT",
            ),
            (
                ViewLimits {
                    legacy: Limits {
                        payload: e.payload - 1,
                        ..l.legacy
                    },
                    ..l
                },
                "R_PAYLOAD_LIMIT",
            ),
        ] {
            let f = execute_views(&p, &mut base, tight, &cancel).unwrap_err();
            assert_eq!((f.kind, f.kernels_started), (kind, 0));
        }
        for point in [Point::Entry, Point::Kernel, Point::BeforeCommit] {
            let f = execute_views_with_probe(&p, &mut base, l, &mut |c, k| {
                c == point && (c != Point::Kernel || k >= 1)
            })
            .unwrap_err();
            assert_eq!(f.kind, "R_CANCELLED");
            unchanged(&base, &before);
        }
        let late = compile_views("B=A(:); C=A(:,end); S=sparse(T,1,1);", &base, l).unwrap();
        let f = execute_views(&late, &mut base, l, &cancel).unwrap_err();
        assert_eq!((f.kind, f.kernels_started), ("R_TRIPLET_INDEX", 3));
        unchanged(&base, &before);
        println!(
            "RUNTIME_R3 static malformed refs/guard and aggregate one-short refuse; staged views discarded on cancellation/late triplet failure with original Arc identities"
        );
    }

    #[test]
    fn runtime_r4_ordinary_gemm_borrow_and_adopt_in_vm() {
        let l = ViewLimits::default();
        let mut s = Session::default();
        s.bindings.insert(
            "A".into(),
            dense(2, 3, vec![1., 2., 3., 4., 5., 6.], l.legacy),
        );
        s.bindings.insert(
            "B".into(),
            dense(3, 2, vec![7., 8., 9., 10., 11., 12.], l.legacy),
        );
        s.bindings
            .insert("D".into(), dense(1, 2, vec![2., -1.], l.legacy));
        let a = s.bindings["A"].clone();
        let b = s.bindings["B"].clone();
        let d = s.bindings["D"].clone();
        let source = "Y=gemm_f64(A,B); C=A(:,end); Z=gemm_f64(C,D); P=Y(:);";
        assert_eq!(
            compile(source, &s, l.legacy).unwrap_err().kind,
            "R_UNSUPPORTED_CALL"
        );
        assert_eq!(
            compile_views(source, &s, l).unwrap_err().kind,
            "R_UNSUPPORTED_CALL"
        );
        let p = compile_ordinary_views(source, &s, l).unwrap();
        assert_eq!((p.version, p.linear.version), (4, 4));
        let r = execute_views(&p, &mut s, l, &AtomicBool::new(false)).unwrap();
        assert_eq!(
            num(&s, "Y", l.legacy).real().values(),
            &[58., 64., 139., 154.]
        );
        assert_eq!(num(&s, "Z", l.legacy).real().values(), &[6., -3., 12., -6.]);
        assert_eq!(
            num(&s, "P", l.legacy).real().values(),
            &[58., 139., 64., 154.]
        );
        assert!(a.shares_dense_backing(&s.bindings["C"]));
        assert!(s.bindings["Y"].shares_dense_backing(&s.bindings["P"]));
        assert_eq!(
            s.bindings["P"].dense_f64_at(&[2, 0]).unwrap() as *const f64,
            s.bindings["Y"].dense_f64_at(&[0, 1]).unwrap() as *const f64
        );
        for (n, x) in [("A", a), ("B", b), ("D", d)] {
            assert!(Arc::ptr_eq(&s.bindings[n], &x));
        }
        assert_eq!(
            (
                r.storage.gemm_calls,
                r.storage.gemm_work,
                r.storage.gemm_borrowed_bytes,
                r.storage.gemm_output_bytes
            ),
            (2, 56, 128, 64)
        );
        assert_eq!(
            (
                r.storage.gemm_input_copy_bytes,
                r.storage.gemm_scratch_heap_peak,
                r.storage.gemm_adopted_buffers,
                r.storage.gemm_coeff_sum
            ),
            (0, 0, 2, 16)
        );
        assert_eq!(
            (
                r.storage.view_ops,
                r.storage.view_adapter_calls,
                r.storage.created_dense_buffers,
                r.legacy.products
            ),
            (2, 0, 2, 0)
        );
        println!(
            "RUNTIME_R4 ordinary two GEMMs with owning and true view operands, zero actual packing/copy scratch, adopted output Vec, independent exact integer dots: {r:?}"
        );
    }
    #[test]
    fn runtime_r4_ordinary_semantics_no_reference_fallback_and_alias() {
        let l = ViewLimits::default();
        let mut s = Session::default();
        s.bindings
            .insert("A".into(), dense(1, 3, vec![1e16, 1., -1e16], l.legacy));
        s.bindings
            .insert("B".into(), dense(3, 1, vec![1., 1., 1.], l.legacy));
        let p = compile_ordinary_views("Y=gemm_f64(A,B);", &s, l).unwrap();
        let r = execute_views(&p, &mut s, l, &AtomicBool::new(false)).unwrap();
        let av = num(&s, "A", l.legacy);
        let bv = num(&s, "B", l.legacy);
        let terms: Vec<i128> = av
            .real()
            .values()
            .iter()
            .zip(bv.real().values())
            .map(|(&a, &b)| {
                assert!(a.fract() == 0. && b.fract() == 0.);
                (a as i128) * (b as i128)
            })
            .collect();
        let exact = terms.iter().sum::<i128>();
        let magnitude = terms.iter().map(|v| v.unsigned_abs()).sum::<u128>();
        assert_eq!(exact, 1);
        assert_eq!(bits(&s, "Y"), vec![0]);
        assert!(u128::from(r.storage.gemm_coeff_sum) * magnitude >= (exact.unsigned_abs() << 53));
        assert_eq!((r.storage.gemm_calls, r.storage.gemm_coeff_sum), (1, 12));
        let mut alias = Session::default();
        alias
            .bindings
            .insert("A".into(), dense(2, 2, vec![1., 2., 3., 4.], l.legacy));
        let a = alias.bindings["A"].clone();
        let p = compile_ordinary_views("Y=gemm_f64(A,A);", &alias, l).unwrap();
        let r = execute_views(&p, &mut alias, l, &AtomicBool::new(false)).unwrap();
        assert_eq!(
            num(&alias, "Y", l.legacy).real().values(),
            &[7., 10., 15., 22.]
        );
        assert!(Arc::ptr_eq(&a, &alias.bindings["A"]));
        assert_eq!(
            (
                r.storage.gemm_borrowed_bytes,
                r.storage.gemm_input_copy_bytes,
                r.storage.gemm_adopted_buffers
            ),
            (64, 0, 1)
        );
        println!(
            "RUNTIME_R4 explicit ordinary ordered result0 vs independent exact1, absolute profile bound includes error; no reference fallback; alias input borrowed twice"
        );
    }
    #[test]
    fn runtime_r4_verified_profile_resources_cancel_and_refusal_rollback() {
        let l = ViewLimits::default();
        let mut s = Session::default();
        s.bindings
            .insert("A".into(), dense(2, 2, vec![1., 2., 3., 4.], l.legacy));
        let before = s.bindings.clone();
        let cancel = AtomicBool::new(false);
        assert_eq!(
            compile_ordinary_views("Y=gemm_f64(A,[1 2 3]);", &s, l)
                .unwrap_err()
                .kind,
            "R4_GEMM_SHAPE"
        );
        assert_eq!(
            compile_ordinary_views("S=sparse([1 1 2],1,1);Y=gemm_f64(S,[2]);", &s, l)
                .unwrap_err()
                .kind,
            "R4_GEMM_TYPE"
        );
        let mut too = Session::default();
        too.bindings
            .insert("X".into(), dense(1000, 1, vec![1.; 1000], l.legacy));
        too.bindings
            .insert("Z".into(), dense(1, 1000, vec![1.; 1000], l.legacy));
        assert_eq!(
            compile_ordinary_views("Y=gemm_f64(X,Z);", &too, l)
                .unwrap_err()
                .kind,
            "R4_GEMM_RESOURCE"
        );
        let p = compile_ordinary_views("Y=gemm_f64(A,A);", &s, l).unwrap();
        let (e, _) = verify_views(&p, &s, l).unwrap();
        let mut forged = p.clone();
        forged.version = 3;
        forged.linear.version = 1;
        forged.linear.seal = fingerprint(&forged.linear);
        forged.seal = seal(&forged);
        let f = execute_views(&forged, &mut s, l, &cancel).unwrap_err();
        assert_eq!((f.kind, f.kernels_started), ("R_PLAN_PROFILE", 0));
        assert_eq!(
            execute(&forged.linear, &mut s, l.legacy).unwrap_err().kind,
            "R_PLAN_PROFILE"
        );
        for (tight, kind) in [
            (
                ViewLimits {
                    legacy: Limits {
                        work: e.work - 1,
                        ..l.legacy
                    },
                    ..l
                },
                "R_WORK_LIMIT",
            ),
            (
                ViewLimits {
                    legacy: Limits {
                        payload: e.payload - 1,
                        ..l.legacy
                    },
                    ..l
                },
                "R_PAYLOAD_LIMIT",
            ),
            (
                ViewLimits {
                    resident: e.retained_dense_bound + e.adapter_peak - 1,
                    ..l
                },
                "R3_RESIDENT_LIMIT",
            ),
        ] {
            let f = execute_views(&p, &mut s, tight, &cancel).unwrap_err();
            assert_eq!((f.kind, f.kernels_started), (kind, 0));
            unchanged(&s, &before);
        }
        for point in [Point::Entry, Point::Kernel, Point::BeforeCommit] {
            let f = execute_views_with_probe(&p, &mut s, l, &mut |c, k| {
                c == point && (c != Point::Kernel || k >= 1)
            })
            .unwrap_err();
            assert_eq!(f.kind, "R_CANCELLED");
            if point != Point::Entry {
                assert_eq!(f.kernels_started, 1);
            }
            unchanged(&s, &before);
        }
        let mut bad = Session::default();
        bad.bindings
            .insert("A".into(), dense(1, 1, vec![f64::MAX], l.legacy));
        bad.bindings
            .insert("B".into(), dense(1, 1, vec![2.], l.legacy));
        let before = bad.bindings.clone();
        let p = compile_ordinary_views("C=A(:); Y=gemm_f64(C,B);", &bad, l).unwrap();
        let f = execute_views(&p, &mut bad, l, &cancel).unwrap_err();
        assert_eq!((f.kind, f.kernels_started), ("R4_GEMM_NONFINITE_OUTPUT", 2));
        unchanged(&bad, &before);
        println!(
            "RUNTIME_R4 type/shape/output-size, forged old profile, one-short work/payload/resident refuse, cancellation/finite-output overflow rollback entire staged workspace"
        );
    }
    #[test]
    fn runtime_r7_literal_plan_replay_and_raw_identity() {
        let l = ViewLimits::default();
        let cancel = AtomicBool::new(false);
        let src = "A=[1 -0 3;4 5 6]; C=A(:,2); F=C(:); Z=F(1);";
        let p = compile_views(src, &Session::default(), l).unwrap();
        let q = p.clone();
        let independently = compile_views(src, &Session::default(), l).unwrap();
        assert_eq!(independently.linear.seal, p.linear.seal);
        // Independent Python hashlib canonical record encoding witness.
        assert_eq!(
            p.linear.seal,
            [
                0x29, 0xb5, 0x7a, 0xf2, 0x62, 0xe4, 0x49, 0xa6, 0xf5, 0x7f, 0x6c, 0x68, 0xc1, 0x04,
                0x32, 0x5a, 0xe3, 0x11, 0xdd, 0x67, 0x6c, 0x1c, 0x51, 0x5d, 0xa7, 0xc1, 0xc8, 0xb6,
                0x9c, 0x19, 0xb0, 0x90
            ]
        );
        let (Op::Literal(a), Op::Literal(b), Op::Literal(c)) = (
            &p.linear.inst[0].op,
            &q.linear.inst[0].op,
            &independently.linear.inst[0].op,
        ) else {
            panic!("literal");
        };
        assert!(Arc::ptr_eq(&a.value, &b.value));
        assert!(!Arc::ptr_eq(&a.value, &c.value));
        assert_eq!(
            a.raw_le_sha,
            [
                0x74, 0x0b, 0x6d, 0x9a, 0xf5, 0x05, 0xfc, 0xc8, 0x07, 0xbb, 0x58, 0xe2, 0xd5, 0x33,
                0xcc, 0x9c, 0x6d, 0x86, 0x5f, 0x66, 0x7b, 0xa3, 0xd8, 0x28, 0x7d, 0x76, 0x11, 0x06,
                0x3b, 0x3d, 0xb4, 0xab
            ]
        );
        let ptr = a.value.dense_f64_at(&[0, 1]).unwrap() as *const f64;
        let mut x = Session::default();
        let mut y = Session::default();
        let ra = execute_views(&p, &mut x, l, &cancel).unwrap();
        let rb = execute_views(&q, &mut y, l, &cancel).unwrap();
        assert_eq!(ra, rb);
        assert_eq!(
            (
                ra.estimate.legacy.work,
                ra.estimate.legacy.payload,
                ra.estimate.retained_dense_bound,
                ra.estimate.adapter_peak,
                ra.estimate.work,
                ra.estimate.payload
            ),
            (19, 304, 56, 0, 35, 360)
        );
        assert_eq!(
            (
                ra.legacy.kernels,
                ra.storage.view_ops,
                ra.storage.created_dense_buffers,
                ra.storage.created_dense_capacity,
                ra.storage.plan_literal_refs,
                ra.storage.plan_literal_capacity
            ),
            (4, 2, 1, 8, 1, 48)
        );
        let words = [
            1_f64.to_bits(),
            4_f64.to_bits(),
            (-0_f64).to_bits(),
            5_f64.to_bits(),
            3_f64.to_bits(),
            6_f64.to_bits(),
        ];
        for s in [&x, &y] {
            assert!(Arc::ptr_eq(&s.bindings["A"], &a.value));
            assert_eq!(bits(s, "A"), words);
            for name in ["C", "F"] {
                assert_eq!(bits(s, name), words[2..4]);
                assert!(s.bindings[name].shares_dense_backing(&s.bindings["A"]));
                assert_eq!(
                    s.bindings[name].dense_f64_at(&[0, 0]).unwrap() as *const f64,
                    ptr
                );
            }
            assert_eq!(bits(s, "Z"), words[2..3]);
            assert!(!s.bindings["Z"].shares_dense_backing(&s.bindings["A"]));
        }
        assert!(!Arc::ptr_eq(&x.bindings["Z"], &y.bindings["Z"]));
        let owners = Arc::strong_count(&a.value);
        let mut clean = Session::default();
        for (point, kernels) in [(Point::Entry, 0), (Point::BeforeCommit, 4)] {
            let e =
                execute_views_with_probe(&p, &mut clean, l, &mut |c, _| c == point).unwrap_err();
            assert_eq!((e.kind, e.kernels_started), ("R_CANCELLED", kernels));
            assert!(clean.bindings.is_empty());
            assert_eq!(Arc::strong_count(&a.value), owners);
        }
        for (tight, kind) in [
            (ViewLimits { resident: 55, ..l }, "R3_RESIDENT_LIMIT"),
            (
                ViewLimits {
                    legacy: Limits {
                        work: 34,
                        ..l.legacy
                    },
                    ..l
                },
                "R_WORK_LIMIT",
            ),
            (
                ViewLimits {
                    legacy: Limits {
                        payload: 359,
                        ..l.legacy
                    },
                    ..l
                },
                "R_PAYLOAD_LIMIT",
            ),
        ] {
            let e = execute_views(&p, &mut clean, tight, &cancel).unwrap_err();
            assert_eq!((e.kind, e.kernels_started), (kind, 0));
            assert!(clean.bindings.is_empty());
        }
        let tight = ViewLimits {
            resident: 56,
            legacy: Limits {
                work: 35,
                payload: 360,
                ..l.legacy
            },
        };
        let actual = execute_views(&p, &mut clean, tight, &cancel).unwrap();
        assert_eq!(actual, ra);
        drop(q);
        drop(p);
        drop(independently);
        assert_eq!(bits(&x, "A"), words);
        assert_eq!(bits(&x, "C"), words[2..4]);
    }

    #[test]
    fn runtime_r7_literal_resealed_mutations_and_total_budget() {
        let l = ViewLimits::default();
        let cancel = AtomicBool::new(false);
        let mut base = Session::default();
        let p = compile_views("A=[0 -0 1;2 3 4];", &base, l).unwrap();
        let mut bad = p.clone();
        let Op::Literal(lit) = &mut bad.linear.inst[0].op else {
            panic!()
        };
        lit.raw_le_sha[0] ^= 1;
        assert_eq!(
            execute_views(&bad, &mut base, l, &cancel).unwrap_err().kind,
            "R_PLAN_IDENTITY"
        );
        bad.linear.seal = fingerprint(&bad.linear);
        bad.seal = seal(&bad);
        let e = execute_views(&bad, &mut base, l, &cancel).unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_IR_LITERAL", 0));
        let mut bad = p.clone();
        let Op::Literal(lit) = &mut bad.linear.inst[0].op else {
            panic!()
        };
        lit.value = Arc::new(
            Value::from_owned_dense_f64(lit.shape, vec![0., 2., 0., 3., 1., 4.], l.legacy.value)
                .unwrap(),
        );
        bad.linear.seal = fingerprint(&bad.linear);
        bad.seal = seal(&bad);
        let e = execute_views(&bad, &mut base, l, &cancel).unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_IR_LITERAL", 0));
        let mut bad = p.clone();
        let Op::Literal(lit) = &mut bad.linear.inst[0].op else {
            panic!()
        };
        lit.value = Arc::new(Value::dense(
            Dense::from_wire(
                lit.shape,
                DType::U64,
                &[0; 48],
                Endian::Little,
                FloatPolicy::Finite,
                l.legacy.value,
            )
            .unwrap(),
        ));
        bad.linear.seal = fingerprint(&bad.linear);
        bad.seal = seal(&bad);
        let e = execute_views(&bad, &mut base, l, &cancel).unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_IR_LITERAL", 0));
        let mut bad = p.clone();
        let Op::Literal(lit) = &mut bad.linear.inst[0].op else {
            panic!()
        };
        lit.value = Arc::new(lit.value.view_column(1, l.legacy.value, 48).unwrap());
        bad.linear.seal = fingerprint(&bad.linear);
        bad.seal = seal(&bad);
        let e = execute_views(&bad, &mut base, l, &cancel).unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_IR_LITERAL", 0));
        let mut bad = p.clone();
        let one = bad.linear.inst[0].clone();
        for _ in 0..1365 {
            bad.linear.inst.push(one.clone());
        }
        assert_eq!(bad.linear.inst.len(), 1366);
        bad.linear.seal = fingerprint(&bad.linear);
        bad.seal = seal(&bad);
        let e = execute_views(&bad, &mut base, l, &cancel).unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_IR_LITERAL", 0));
        assert!(base.bindings.is_empty());
    }
}

#[cfg(feature = "runtime-mixed-csc-experimental")]
pub(super) mod csc_proof;

#[cfg(feature = "runtime-mixed-array-experimental")]
pub(super) mod array_proof;

#[cfg(feature = "runtime-mixed-array-experimental")]
mod array_runtime;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(super) mod native_calc;
