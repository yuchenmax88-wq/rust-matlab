//! Bounded immutable typed host facade. No file dialect, IO, or extra interpreter.
use super::*;
use crate::runtime_foundation::control::{self, BranchPlan, Checkpoint, Sig};
use crate::value_foundation::Coo;
use std::fmt;
type H<T> = Result<T, HostError>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostError {
    pub code: &'static str,
    pub stage: &'static str,
    pub case: usize,
    pub kernels_started: usize,
    pub start: usize,
    pub end: usize,
}
impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} case {} ({} kernels)",
            self.code, self.stage, self.case, self.kernels_started
        )
    }
}
impl std::error::Error for HostError {}
impl HostError {
    pub fn json(&self) -> String {
        format!(
            r#"{{"schema":1,"status":"error","scope":"typed-host-replay-experimental","code":"{}","stage":"{}","case":{},"kernels_started":{},"start":{},"end":{}}}"#,
            self.code, self.stage, self.case, self.kernels_started, self.start, self.end
        )
    }
}
fn bad(code: &'static str) -> HostError {
    HostError {
        code,
        stage: "preflight",
        case: 0,
        kernels_started: 0,
        start: 0,
        end: 0,
    }
}
fn at(mut e: HostError, stage: &'static str, case: usize, prior: usize) -> HostError {
    e.stage = stage;
    e.case = case;
    e.kernels_started += prior;
    e
}
fn inner(f: Failure) -> HostError {
    HostError {
        code: f.kind,
        start: f.span.start,
        end: f.span.end,
        kernels_started: f.kernels_started,
        ..bad(f.kind)
    }
}
fn add(a: u64, b: u64) -> H<u64> {
    checked_add(a, b, ROOT).map_err(inner)
}
fn mul(a: u64, b: u64) -> H<u64> {
    checked_mul(a, b, ROOT).map_err(inner)
}
fn shape(axes: [u64; 2]) -> H<Shape> {
    if axes.contains(&0) {
        return Err(bad("R_A03B_SHAPE"));
    }
    Shape::new(&axes, Policy::default()).map_err(|_| bad("R_A03B_SHAPE"))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind {
    Dense,
    Coo,
    Csc,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub kind: ValueKind,
    pub shape: [u64; 2],
    pub stored_entries: u64,
    pub backing_bytes: u64,
    pub column_view: bool,
}
#[derive(Clone)]
pub struct Handle(Arc<Value>);
impl fmt::Debug for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Handle")
            .field("descriptor", &self.descriptor())
            .finish()
    }
}
fn capacity(v: &Value) -> H<u64> {
    let l = Limits::default();
    match v {
        Value::Dense(_) | Value::DenseView(_) => Ok(v
            .dense_backing_info(l.value)
            .map_err(|_| bad("R_A03B_LAYOUT"))?
            .capacity),
        Value::SparseCoo(t) => mul(t.triples.capacity() as u64, 24),
        Value::SparseCsc(c) => c.native_capacities().into_iter().try_fold(0, add),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Value::TrackedCsc(..)
        | Value::TrackedLu(..)
        | Value::TrackedDenseLu(..)
        | Value::TrackedDenseChol(..)
        | Value::TrackedDenseQr(..)
        | Value::TrackedDenseQrRanked(..)
        | Value::TrackedDenseQrCod(..)
        | Value::TrackedQrResult(..) => Err(bad("R_A03B_TYPE")),
    }
}
impl Handle {
    pub fn offset_bytes(&self) -> H<u64> {
        let b = self
            .0
            .dense_backing_info(Policy::default())
            .map_err(|_| bad("R_A03B_TYPE"))?;
        mul(b.offset, 8)
    }
    pub fn dense(axes: [u64; 2], values: Vec<f64>) -> H<Self> {
        let sh = shape(axes)?;
        dense_quote(sh, DType::F64, Policy::default()).map_err(|_| bad("R_A03B_SHAPE"))?;
        if sh.logical() != values.len() as u64 {
            return Err(bad("R_A03B_SHAPE"));
        }
        if values.capacity() != values.len() {
            return Err(bad("R_A03B_LAYOUT"));
        }
        if values.iter().any(|v| !v.is_finite()) {
            return Err(bad("R_A03B_NONFINITE"));
        }
        let ptr = values.as_ptr();
        let v = Self(Arc::new(
            Value::from_owned_dense_f64(sh, values, Policy::default())
                .map_err(|_| bad("R_A03B_LAYOUT"))?,
        ));
        if v.as_f64()?.as_ptr() != ptr {
            return Err(bad("R_A03B_LAYOUT"));
        }
        Ok(v)
    }
    pub fn coo(axes: [u64; 2], triples: Vec<[u64; 3]>) -> H<Self> {
        let sh = shape(axes)?;
        crate::value_foundation::coo_quote(sh, triples.len() as u64, Policy::default())
            .map_err(|_| bad("R_A03B_SHAPE"))?;
        if triples.capacity() != triples.len() {
            return Err(bad("R_A03B_LAYOUT"));
        }
        if triples.iter().any(|v| !f64::from_bits(v[2]).is_finite()) {
            return Err(bad("R_A03B_NONFINITE"));
        }
        let ptr = triples.as_ptr();
        let v = Self(Arc::new(Value::SparseCoo(
            Coo::from_owned(sh, triples, Policy::default()).map_err(|_| bad("R_A03B_STRUCTURE"))?,
        )));
        if v.as_coo()?.as_ptr() != ptr {
            return Err(bad("R_A03B_LAYOUT"));
        }
        Ok(v)
    }
    pub fn column(&self, one_based: u64) -> H<Self> {
        let k = one_based
            .checked_sub(1)
            .ok_or_else(|| bad("R_A03B_SHAPE"))?;
        let v = Self(Arc::new(
            self.0
                .view_column(k, Policy::default(), capacity(&self.0)?)
                .map_err(|_| bad("R_A03B_LAYOUT"))?,
        ));
        if !v.shares_backing(self) {
            return Err(bad("R_A03B_LAYOUT"));
        }
        Ok(v)
    }
    pub fn descriptor(&self) -> H<Descriptor> {
        let (d, _) = inspect(&self.0, Limits::default(), ROOT).map_err(inner)?;
        Ok(Descriptor {
            kind: match d.kind {
                Kind::DenseF64 => ValueKind::Dense,
                Kind::CooF64 => ValueKind::Coo,
                Kind::CscF64 => ValueKind::Csc,
                Kind::CscLuFactor
                | Kind::DenseLuFactor
                | Kind::DenseCholFactor
                | Kind::DenseQrFactor
                | Kind::DenseQrCodFactor
                | Kind::DenseQrResult
                | Kind::DenseC64 => {
                    return Err(bad("R_A03B_TYPE"));
                }
            },
            shape: [d.dims().0, d.dims().1],
            stored_entries: d.nnz,
            backing_bytes: capacity(&self.0)?,
            column_view: matches!(&*self.0, Value::DenseView(_)),
        })
    }
    pub fn as_f64(&self) -> H<&[f64]> {
        self.0
            .dense_canonical_f64(Policy::default(), capacity(&self.0)?)
            .map_err(|_| bad("R_A03B_TYPE"))
    }
    pub fn as_coo(&self) -> H<&[[u64; 3]]> {
        match &*self.0 {
            Value::SparseCoo(c) => Ok(&c.triples),
            _ => Err(bad("R_A03B_TYPE")),
        }
    }
    pub fn as_csc(&self) -> H<(&[u64], &[u64], &[u8])> {
        match &*self.0 {
            Value::SparseCsc(c) => Ok(c.native_buffers()),
            _ => Err(bad("R_A03B_TYPE")),
        }
    }
    pub fn same_handle(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
    pub fn shares_backing(&self, other: &Self) -> bool {
        self.same_handle(other) || self.0.shares_dense_backing(&other.0)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputKind {
    Dense {
        max_backing_bytes: u64,
        allow_column: bool,
    },
    Coo {
        raw_count: u64,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputSpec {
    pub name: String,
    pub shape: [u64; 2],
    pub kind: InputKind,
}
impl InputSpec {
    pub fn dense(
        name: impl Into<String>,
        shape: [u64; 2],
        max_backing_bytes: u64,
        allow_column: bool,
    ) -> Self {
        Self {
            name: name.into(),
            shape,
            kind: InputKind::Dense {
                max_backing_bytes,
                allow_column,
            },
        }
    }
    pub fn coo(name: impl Into<String>, shape: [u64; 2], raw_count: u64) -> Self {
        Self {
            name: name.into(),
            shape,
            kind: InputKind::Coo { raw_count },
        }
    }
    fn checked(&self) -> H<Guard> {
        if !crate::identifier(&self.name) {
            return Err(bad("R_A03B_NAME"));
        }
        let shape = shape(self.shape)?;
        let (d, cap, view) = match self.kind {
            InputKind::Dense {
                max_backing_bytes: cap,
                allow_column: view,
            } => {
                let logical = mul(shape.logical(), 8)?;
                if cap < logical
                    || cap > CAP
                    || cap % 8 != 0
                    || (!view && cap != logical)
                    || (view && self.shape[1] != 1)
                {
                    return Err(bad("R_A03B_CAPABILITY"));
                }
                (
                    Desc {
                        kind: Kind::DenseF64,
                        shape,
                        nnz: 0,
                    },
                    cap,
                    view,
                )
            }
            InputKind::Coo { raw_count } => (
                Desc {
                    kind: Kind::CooF64,
                    shape,
                    nnz: raw_count,
                },
                mul(raw_count, 24)?,
                false,
            ),
        };
        d.quote(Policy::default(), ROOT)
            .map_err(|_| bad("R_A03B_SHAPE"))?;
        Ok(Guard { d, cap, view })
    }
}
const CAP: u64 = 8 * 1024 * 1024;
const WORK: u64 = 200_000_000;
const PAYLOAD: u64 = 16 * 1024 * 1024;
const RESPONSE: u64 = 2 * 1024 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobLimits {
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
}
impl Default for JobLimits {
    fn default() -> Self {
        Self {
            resident_bytes: CAP,
            work: WORK,
            payload_bytes: PAYLOAD,
            response_bytes: RESPONSE,
        }
    }
}
impl JobLimits {
    fn validate(self) -> H<()> {
        if self.resident_bytes > CAP
            || self.work > WORK
            || self.payload_bytes > PAYLOAD
            || self.response_bytes > RESPONSE
        {
            return Err(bad("R_A03B_CAPABILITY"));
        }
        Ok(())
    }
    fn engine(self) -> ViewLimits {
        ViewLimits {
            resident: self.resident_bytes,
            legacy: Limits {
                work: self.work,
                payload: self.payload_bytes,
                ..Limits::default()
            },
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Guard {
    d: Desc,
    cap: u64,
    view: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanKind {
    Sparse,
    Branch,
}
enum Engine {
    Sparse(Box<ViewPlan>),
    Branch(Box<BranchPlan>),
}
pub struct HostPlan {
    specs: Vec<InputSpec>,
    guards: BTreeMap<String, Guard>,
    body: Engine,
    seal: [u8; 32],
    control_witness: Option<[u8; 32]>,
}
impl fmt::Debug for HostPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HostPlan")
            .field("kind", &self.kind())
            .field("id", &self.seal)
            .finish()
    }
}
fn guards_for(specs: &[InputSpec]) -> H<BTreeMap<String, Guard>> {
    if specs.len() > 128 {
        return Err(bad("R_A03B_BINDINGS"));
    }
    let mut g = BTreeMap::new();
    for s in specs {
        let x = s.checked()?;
        if g.insert(s.name.clone(), x).is_some() {
            return Err(bad("R_A03B_NAME"));
        }
    }
    Ok(g)
}
fn sig(g: &BTreeMap<String, Guard>) -> Sig {
    g.iter().map(|(k, v)| (k.clone(), v.d)).collect()
}
fn caps(g: &BTreeMap<String, Guard>) -> BTreeMap<String, u64> {
    g.iter().map(|(k, v)| (k.clone(), v.cap)).collect()
}
impl HostPlan {
    pub fn compile(kind: PlanKind, source: &str, specs: &[InputSpec]) -> H<Self> {
        let g = guards_for(specs)?;
        let l = ViewLimits::default();
        let body = match kind {
            PlanKind::Sparse => {
                let (t, _) = sparse_specs(&g)?;
                Engine::Sparse(Box::new(
                    sparse_runtime::compile_pair(source, t, l).map_err(inner)?,
                ))
            }
            PlanKind::Branch => {
                if g.values().any(|v| v.d.kind != Kind::DenseF64) {
                    return Err(bad("R_A03B_TYPE"));
                }
                Engine::Branch(Box::new(
                    control::compile_branch_regions(source, sig(&g), l.legacy, 7).map_err(inner)?,
                ))
            }
        };
        let mut p = Self {
            specs: specs.to_vec(),
            guards: g,
            body,
            seal: [0; 32],
            control_witness: None,
        };
        p.seal = p.fingerprint();
        p.verify()?;
        issue_control_witness(&mut p.control_witness, p.seal);
        Ok(p)
    }
    pub fn kind(&self) -> PlanKind {
        match self.body {
            Engine::Sparse(_) => PlanKind::Sparse,
            Engine::Branch(_) => PlanKind::Branch,
        }
    }
    pub fn identity(&self) -> [u8; 32] {
        self.seal
    }
    pub fn source_sha256(&self) -> [u8; 32] {
        match &self.body {
            Engine::Sparse(p) => p.linear.source_digest,
            Engine::Branch(p) => p.source_digest,
        }
    }
    fn fingerprint(&self) -> [u8; 32] {
        let inner = match &self.body {
            Engine::Sparse(p) => p.seal,
            Engine::Branch(p) => p.seal,
        };
        crate::content_digest::sha256(
            format!("{:?}", (&self.specs, &self.guards, self.kind(), inner)).as_bytes(),
        )
    }
    fn verify(&self) -> H<()> {
        if self.seal != self.fingerprint() || self.guards != guards_for(&self.specs)? {
            return Err(bad("R_A03B_CAPABILITY"));
        }
        let l = ViewLimits::default();
        match &self.body {
            Engine::Sparse(p) => {
                sparse_specs(&self.guards)?;
                if p.version != 6
                    || p.seal != seal(p)
                    || p.linear.inputs != control::vector(&sig(&self.guards))
                    || p.guards
                        != self
                            .guards
                            .iter()
                            .map(|(name, g)| InputGuard {
                                name: name.clone(),
                                desc: g.d,
                                backing: None,
                            })
                            .collect::<Vec<_>>()
                {
                    return Err(bad("R_A03B_CAPABILITY"));
                }
                verify_signature_version(
                    &p.linear,
                    &control::vector(&sig(&self.guards)),
                    l.legacy,
                    6,
                )
                .map_err(inner)?;
            }
            Engine::Branch(p) => {
                if self.guards.values().any(|v| v.d.kind != Kind::DenseF64) {
                    return Err(bad("R_A03B_TYPE"));
                }
                native_branch::admit_declared(p, &sig(&self.guards), &caps(&self.guards), l)
                    .map_err(inner)?;
            }
        }
        Ok(())
    }
    fn output(&self, name: &str) -> H<Desc> {
        let p = match &self.body {
            Engine::Sparse(p) => &p.linear,
            Engine::Branch(p) => &p.post,
        };
        control::output(p)
            .map_err(inner)?
            .get(name)
            .copied()
            .ok_or_else(|| bad("R_A03B_EDGE"))
    }
}
fn sparse_specs(g: &BTreeMap<String, Guard>) -> H<(Desc, Desc)> {
    let t = g.get("T").ok_or_else(|| bad("R_A03B_BINDINGS"))?;
    let x = g.get("X").ok_or_else(|| bad("R_A03B_BINDINGS"))?;
    if g.len() != 2 {
        return Err(bad("R_A03B_BINDINGS"));
    }
    if t.d.kind != Kind::CooF64 || x.d.kind != Kind::DenseF64 {
        return Err(bad("R_A03B_TYPE"));
    }
    if x.d.shape.axes() != [t.d.dims().1, 1] {
        return Err(bad("R_A03B_SHAPE"));
    }
    if x.view || x.cap != 8 * x.d.shape.logical() {
        return Err(bad("R_A03B_CAPABILITY"));
    }
    Ok((t.d, x.d))
}
pub type Named = Vec<(String, Handle)>;
fn verify_handle(h: &Handle, g: Guard) -> H<()> {
    let d = h.descriptor()?;
    let actual = match d.kind {
        ValueKind::Dense => Kind::DenseF64,
        ValueKind::Coo => Kind::CooF64,
        ValueKind::Csc => Kind::CscF64,
    };
    if actual != g.d.kind {
        return Err(bad("R_A03B_TYPE"));
    }
    if d.shape != [g.d.dims().0, g.d.dims().1] || d.stored_entries != g.d.nnz {
        return Err(bad("R_A03B_SHAPE"));
    }
    if d.backing_bytes > g.cap || (!g.view && d.column_view) {
        return Err(bad("R_A03B_LAYOUT"));
    }
    match &*h.0 {
        Value::Dense(_) | Value::DenseView(_) => {
            let values = h.as_f64()?;
            if values.iter().any(|v| !v.is_finite()) {
                return Err(bad("R_A03B_NONFINITE"));
            }
            if !d.column_view && d.backing_bytes != mul(values.len() as u64, 8)? {
                return Err(bad("R_A03B_LAYOUT"));
            }
        }
        Value::SparseCoo(c) => {
            if c.triples.len() != c.triples.capacity() {
                return Err(bad("R_A03B_LAYOUT"));
            }
            if c.triples.iter().any(|t| !f64::from_bits(t[2]).is_finite()) {
                return Err(bad("R_A03B_NONFINITE"));
            }
            if c.triples
                .iter()
                .any(|t| t[0] == 0 || t[1] == 0 || t[0] > d.shape[0] || t[1] > d.shape[1])
            {
                return Err(bad("R_A03B_STRUCTURE"));
            }
        }
        _ => return Err(bad("R_A03B_TYPE")),
    }
    Ok(())
}
#[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)] fn bind(p: &HostPlan, values: &[(String, Handle)], skip: Option<&str>) -> H<Session> {
    bind_guards(&p.guards, values, skip, #[cfg(feature = "runtime-mixed-csc-experimental")] None, #[cfg(feature="runtime-mixed-array-experimental")] None)
}
#[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)] fn bind_guards(
    guards: &BTreeMap<String, Guard>,
    values: &[(String, Handle)],
    skip: Option<&str>, #[cfg(feature = "runtime-mixed-csc-experimental")] mut csc:Option<&mut super::csc_proof::CscIngress>, #[cfg(feature="runtime-mixed-array-experimental")] mut array:Option<&mut super::array_proof::ArrayIngress>,
) -> H<Session> {
    if values.len() > 128 {
        return Err(bad("R_A03B_BINDINGS"));
    }
    let mut m = BTreeMap::new();
    for (name, h) in values {
        if !crate::identifier(name) || m.contains_key(name) {
            return Err(bad("R_A03B_NAME"));
        }
        if Some(name.as_str()) == skip {
            return Err(bad("R_A03B_BINDINGS"));
        }
        let g = guards.get(name).ok_or_else(|| bad("R_A03B_BINDINGS"))?; #[cfg(feature="runtime-mixed-array-experimental")] let array_bound=if let Some(a)=array.as_deref_mut(){a.bind(&h.0,g.d,g.cap,g.view,ROOT).map_err(inner)?;true}else{false}; #[cfg(feature="runtime-mixed-array-experimental")] if !array_bound { if g.d.kind==Kind::CscF64{canonical_csc::verify_csc_ingress(h,*g,csc.as_deref_mut().ok_or_else(||bad("R_A03B_TYPE"))?)?;}else{verify_handle(h,*g)?;} } #[cfg(all(feature = "runtime-mixed-csc-experimental",not(feature="runtime-mixed-array-experimental")))] if g.d.kind==Kind::CscF64 { canonical_csc::verify_csc_ingress(h,*g,csc.as_deref_mut().ok_or_else(||bad("R_A03B_TYPE"))?)?; } else { verify_handle(h,*g)?; }
        #[cfg(not(feature = "runtime-mixed-csc-experimental"))] verify_handle(h, *g)?;
        m.insert(name.clone(), h.0.clone());
    }
    if guards
        .keys()
        .filter(|n| Some(n.as_str()) != skip)
        .any(|n| !m.contains_key(n))
    {
        return Err(bad("R_A03B_BINDINGS"));
    }
    Ok(Session { bindings: m })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageReceipt {
    pub kernels_started: usize,
    pub producer_peak_local_bytes: u64,
    pub predicate_evaluations: usize,
    pub taken_then: Option<bool>,
    pub region_kernels: [usize; 4],
    pub cow_detaches: u64,
    pub cow_copied_bytes: u64,
    pub cow_written_bytes: u64,
    pub gemm_calls: usize,
    pub gemm_borrowed_bytes: u64,
    pub gemm_input_copy_bytes: u64,
    pub gemm_output_bytes: u64,
    pub gemm_scratch_heap_peak: u64,
    pub generated_dense_bytes: u64,
    pub executed_literal_bytes: u64,
    pub view_ops: usize,
    pub view_numeric_bytes_copied: u64,
}
pub struct StageResult {
    bindings: BTreeMap<String, Handle>,
    retained: Vec<Arc<Value>>,
    pub receipt: StageReceipt,
}
impl fmt::Debug for StageResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StageResult")
            .field("bindings", &self.bindings)
            .field("receipt", &self.receipt)
            .finish_non_exhaustive()
    }
}
impl StageResult {
    pub fn get(&self, name: &str) -> Option<&Handle> {
        self.bindings.get(name)
    }
    pub fn bindings(&self) -> impl Iterator<Item = (&str, &Handle)> {
        self.bindings.iter().map(|(n, h)| (n.as_str(), h))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Entry,
    Kernel,
    BeforePredicate,
    AfterPredicate,
    StageCommit,
    Handoff,
    BetweenCases,
    PairCommit,
    Serialize,
}
fn checkpoint(point: Checkpoint) -> Phase {
    match point {
        Checkpoint::Entry => Phase::Entry,
        Checkpoint::Kernel => Phase::Kernel,
        Checkpoint::BeforePredicate => Phase::BeforePredicate,
        Checkpoint::AfterPredicate => Phase::AfterPredicate,
        Checkpoint::BeforeCommit => Phase::StageCommit,
    }
}
fn run_bound(
    p: &HostPlan,
    mut base: Session,
    l: ViewLimits,
    probe: &mut impl FnMut(Phase, usize) -> bool,
) -> H<StageResult> {
    let parent = Some((p.control_witness, p.seal));
    let mut retained = vec![];
    let (r, b) = match &p.body {
        Engine::Sparse(p) => (
            execute_views_with_probe_retained_enclosed(
                p,
                &mut base,
                l,
                0,
                parent,
                &mut |point, k| {
                    probe(
                        match point {
                            Point::Entry => Phase::Entry,
                            Point::Kernel => Phase::Kernel,
                            Point::BeforeCommit => Phase::StageCommit,
                        },
                        k,
                    )
                },
            )
            .map_err(inner)?,
            None,
        ),
        Engine::Branch(p) => {
            let (r, b) = native_branch::execute_native_retaining_enclosed(
                p,
                &mut base,
                l,
                0,
                Some(&mut retained),
                parent,
                &mut |point, k| probe(checkpoint(point), k),
            )
            .map_err(inner)?;
            (r, Some(b))
        }
    };
    let s = r.storage;
    Ok(StageResult {
        bindings: base
            .bindings
            .into_iter()
            .map(|(n, v)| (n, Handle(v)))
            .collect(),
        retained,
        receipt: StageReceipt {
            kernels_started: r.legacy.kernels,
            producer_peak_local_bytes: r.sparse.map_or(0, |t| t.peak),
            predicate_evaluations: usize::from(b.is_some()),
            taken_then: b.map(|x| x.taken_then),
            region_kernels: b.map_or([0; 4], |x| x.kernels),
            cow_detaches: s.cow_detaches,
            cow_copied_bytes: s.cow_copied_bytes,
            cow_written_bytes: s.cow_written_bytes,
            gemm_calls: s.gemm_calls,
            gemm_borrowed_bytes: s.gemm_borrowed_bytes,
            gemm_input_copy_bytes: s.gemm_input_copy_bytes,
            gemm_output_bytes: s.gemm_output_bytes,
            gemm_scratch_heap_peak: s.gemm_scratch_heap_peak,
            generated_dense_bytes: s.created_dense_capacity,
            executed_literal_bytes: s.plan_literal_capacity,
            view_ops: s.view_ops,
            view_numeric_bytes_copied: s.view_numeric_bytes_copied,
        },
    })
}
/// One independent stage transaction. Never modifies caller-owned inputs.
pub fn execute_stage(
    p: &HostPlan,
    values: &Named,
    limits: JobLimits,
    cancel: &AtomicBool,
) -> H<StageResult> {
    limits.validate()?;
    p.verify()?;
    if cancel.load(Ordering::Acquire) {
        return Err(bad("R_CANCELLED"));
    }
    let binder = p
        .guards
        .values()
        .try_fold(0u64, |acc, g| add(acc, binding_cost(g.d)?))?;
    let work = limits
        .work
        .checked_sub(binder)
        .ok_or_else(|| bad("R_A03B_WORK_LIMIT"))?;
    let mut engine = limits.engine();
    engine.legacy.work = work;
    let base = bind(p, values, None)?;
    let mut result = run_bound(p, base, engine, &mut |_, _| cancel.load(Ordering::Acquire))?;
    result.retained.clear();
    Ok(result)
}
#[derive(Clone, Debug)]
pub struct PairCase {
    pub producer: Named,
    pub consumer: Named,
}
#[derive(Clone, Debug)]
pub struct Edge {
    pub from: String,
    pub to: String,
}
#[derive(Debug)]
pub struct CaseResult {
    pub producer: StageResult,
    pub consumer: StageResult,
    pub handoff_arc_shared: bool,
    pub handoff_span_shared: bool,
    pub producer_retained_new_bytes: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairReceipt {
    pub ingress_unique_capacity_bytes: u64,
    pub combined_backing_bound: u64,
    pub combined_work_bound: u64,
    pub combined_payload_bound: u64,
    pub response_bound_bytes: u64,
    pub backing_checkpoints: [u64; 5],
    pub accounted_numeric_backing_peak_bytes: u64,
    pub consumer_plan_literal_bytes: u64,
    pub consumer_potential_output_bytes_per_case: u64,
    pub sparse_backing_bound_per_case: u64,
    pub sparse_new_capacity_bound_per_case: u64,
    pub sparse_pair_work_bound: u64,
    pub branch_work_bound_per_case: u64,
    pub branch_region_payload_per_case: u64,
    pub host_binding_work_bound: u64,
    pub reserved_sparse_response_bound: u64,
    pub handoff_numeric_copy_bytes: u64,
    pub total_kernels: usize,
}
#[derive(Debug)]
pub struct PairResult {
    pub cases: [CaseResult; 2],
    pub receipt: PairReceipt,
}
#[derive(Clone, Debug)]
pub struct EvidenceNames {
    pub sparse: String,
    pub scalar: String,
    pub alias: String,
    pub cow: String,
    pub gemm: String,
}
#[derive(Clone, Debug)]
pub struct EvidenceRequest {
    pub names: EvidenceNames,
    pub limits: JobLimits,
}
#[derive(Clone, Default)]
#[rustfmt::skip] struct Ledger {
    values: Vec<Handle>,
    bytes: u64, #[cfg(feature="runtime-mixed-array-experimental")] array_layout:bool, #[cfg(feature="runtime-mixed-array-experimental")] array_capacity_checks:u64,
}
impl Ledger {
    #[rustfmt::skip]    fn add(&mut self, h: &Handle) -> H<()> {
        if !self.values.iter().any(|old| old.shares_backing(h)) {
            #[cfg(feature="runtime-mixed-array-experimental")] if self.array_layout{#[cfg(test)] super::array_proof::observer::update(|o|o.ledger_capacity_checks+=1);let(_,b)=super::array_proof::metadata(&h.0,None,ROOT).map_err(inner)?;self.bytes=add(self.bytes,b.capacity)?;self.array_capacity_checks=add(self.array_capacity_checks,1)?;}else{self.bytes=add(self.bytes,capacity(&h.0)?)?;} #[cfg(not(feature="runtime-mixed-array-experimental"))] {self.bytes = add(self.bytes, capacity(&h.0)?)?;}
            self.values.push(h.clone());
        }
        Ok(())
    }
    fn stage(&mut self, s: &StageResult) -> H<()> {
        for v in s.bindings.values() {
            self.add(v)?;
        }
        for v in &s.retained {
            self.add(&Handle(v.clone()))?;
        }
        Ok(())
    }
}
// Temporary live-set union only; never retain completed numeric generations.
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] fn live_numeric_backing(fixed: &Ledger, active: &[Session], regs: &[Arc<Value>], #[cfg(feature = "runtime-mixed-array-experimental")] array:Option<&array_proof::ArrayExecution>) -> H<u64> {
    let mut live = fixed.clone();
    for v in active
        .iter()
        .flat_map(|f| f.bindings.values())
        .chain(regs.iter())
    {
        live.add(&Handle(v.clone()))?;
    }
    #[cfg(feature = "runtime-mixed-array-experimental")] if let Some(array)=array{array.ledger(live.array_capacity_checks.checked_sub(fixed.array_capacity_checks).ok_or_else(||bad("C8_ARRAY_PROVENANCE"))?,ROOT).map_err(inner)?;} Ok(live.bytes)
}
#[cfg_attr(any(all(test,feature="runtime-mixed-csc-experimental"),feature="runtime-mixed-array-experimental"),rustfmt::skip)] fn check_region_boundary(
    base: &Session,
    expected: &Sig,
    caps: &BTreeMap<String, u64>,
    mismatch_code: &'static str, #[cfg(feature = "runtime-mixed-csc-experimental")] csc:Option<&csc_proof::CscExecution<'_>>, #[cfg(feature = "runtime-mixed-array-experimental")] array:Option<&array_proof::ArrayExecution>,
) -> H<()> {
    if !base.bindings.keys().eq(expected.keys()) || !caps.keys().eq(expected.keys()) {
        return Err(bad(mismatch_code));
    }
    for (name, &d) in expected { #[cfg(feature = "runtime-mixed-csc-experimental")] if let Some(csc)=csc { let v=&base.bindings[name]; if d.kind==Kind::CscF64 || matches!(v.as_ref(),Value::SparseCsc(_)) { csc.check(v,Some((d,caps[name])),ROOT).map_err(inner)?; continue; } } #[cfg(feature = "runtime-mixed-array-experimental")] if let Some(array)=array{array.check(&base.bindings[name],Some((d,caps[name])),array_proof::MetaSite::Boundary,ROOT).map_err(inner)?;continue;}
        verify_handle(
            &Handle(base.bindings[name].clone()),
            Guard {
                d,
                cap: caps[name],
                view: d.shape.axes()[1] == 1,
            },
        )?;
    }
    Ok(())
}
fn pin_check(h: &Handle) -> H<()> {
    let d = h.descriptor()?;
    if d.backing_bytes > CAP {
        return Err(bad("R_A03B_LAYOUT"));
    }
    match &*h.0 {
        Value::SparseCsc(c) => c
            .validate_sum_drop(Policy::default())
            .map_err(|_| bad("R_A03B_STRUCTURE")),
        _ => verify_handle(
            h,
            Guard {
                d: inspect(&h.0, Limits::default(), ROOT).map_err(inner)?.0,
                cap: d.backing_bytes,
                view: d.column_view,
            },
        ),
    }
}
fn check_edge(p: &HostPlan, c: &HostPlan, e: &Edge) -> H<Desc> {
    if !crate::identifier(&e.from) || !crate::identifier(&e.to) {
        return Err(bad("R_A03B_NAME"));
    }
    let (Engine::Sparse(a), Engine::Branch(_)) = (&p.body, &c.body) else {
        return Err(bad("R_A03B_EDGE"));
    };
    let d = p.output(&e.from)?;
    let reg = a
        .linear
        .binds
        .iter()
        .find(|(name, _)| name == &e.from)
        .map(|(_, r)| *r)
        .ok_or_else(|| bad("R_A03B_EDGE"))?;
    if !matches!(a.linear.inst[reg].op, Op::NativeSpmv(..)) {
        return Err(bad("R_A03B_EDGE"));
    }
    let to = c.guards.get(&e.to).ok_or_else(|| bad("R_A03B_EDGE"))?;
    if to.d != d || to.cap < mul(d.shape.logical(), 8)? {
        return Err(bad("R_A03B_EDGE"));
    }
    Ok(d)
}
fn bound_reg(p: &Plan, name: &str) -> Option<usize> {
    p.binds
        .iter()
        .rev()
        .find(|(n, _)| n == name)
        .map(|(_, r)| *r)
}
fn input_name(p: &Plan, r: usize) -> Option<&str> {
    match &p.inst.get(r)?.op {
        Op::Input(i) => Some(p.inputs.get(*i)?.0.as_str()),
        _ => None,
    }
}
fn keeps(p: &Plan, name: &str) -> bool {
    match bound_reg(p, name) {
        Some(r) => input_name(p, r) == Some(name),
        None => p.inputs.iter().any(|(n, _)| n == name),
    }
}
fn verify_evidence_roles(p: &HostPlan, c: &HostPlan, e: &Edge, n: &EvidenceNames) -> H<()> {
    let (Engine::Sparse(a), Engine::Branch(b)) = (&p.body, &c.body) else {
        return Err(bad("R_A03B_EDGE"));
    };
    let y = p.output(&e.from)?;
    let names = [
        e.to.as_str(),
        n.scalar.as_str(),
        n.alias.as_str(),
        n.cow.as_str(),
        n.gemm.as_str(),
    ];
    if names
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        != names.len()
    {
        return Err(bad("R_A03B_EDGE"));
    }
    let scalar = c.guards.get(&n.scalar).ok_or_else(|| bad("R_A03B_EDGE"))?.d;
    if !control::scalar_desc(scalar)
        || c.output(&n.scalar)? != scalar
        || c.output(&n.alias)? != y
        || c.output(&n.cow)? != y
        || c.output(&n.gemm)? != y
        || c.output(&e.to)? != y
    {
        return Err(bad("R_A03B_EDGE"));
    }
    let Some(sr) = bound_reg(&a.linear, &n.sparse) else {
        return Err(bad("R_A03B_EDGE"));
    };
    let Some(Inst {
        op: Op::NativeCoo(t),
        ..
    }) = a.linear.inst.get(sr)
    else {
        return Err(bad("R_A03B_EDGE"));
    };
    let Some(Inst {
        op: Op::NativeSpmv(matrix, x),
        ..
    }) = bound_reg(&a.linear, &e.from).and_then(|r| a.linear.inst.get(r))
    else {
        return Err(bad("R_A03B_EDGE"));
    };
    if input_name(&a.linear, *t) != Some("T")
        || *matrix != sr
        || input_name(&a.linear, *x) != Some("X")
        || !keeps(&a.linear, "T")
        || !keeps(&a.linear, "X")
        || !a
            .linear
            .binds
            .iter()
            .any(|(name, _)| name != &n.sparse && bound_reg(&a.linear, name) == Some(sr))
    {
        return Err(bad("R_A03B_EDGE"));
    }
    if bound_reg(&b.pre, &n.alias).and_then(|r| input_name(&b.pre, r)) != Some(e.to.as_str()) {
        return Err(bad("R_A03B_EDGE"));
    }
    for region in [&b.pre, &b.yes, &b.no, &b.post] {
        if !keeps(region, &e.to) || !keeps(region, &n.scalar) {
            return Err(bad("R_A03B_EDGE"));
        }
    }
    for region in [&b.yes, &b.no, &b.post] {
        if !keeps(region, &n.alias) {
            return Err(bad("R_A03B_EDGE"));
        }
    }
    for arm in [&b.yes, &b.no] {
        let Some(Inst {
            op: Op::CowSet(src, _),
            ..
        }) = bound_reg(arm, &n.cow).and_then(|r| arm.inst.get(r))
        else {
            return Err(bad("R_A03B_EDGE"));
        };
        let source = input_name(arm, *src);
        if source != Some(e.to.as_str()) && source != Some(n.alias.as_str()) {
            return Err(bad("R_A03B_EDGE"));
        }
    }
    if !keeps(&b.post, &n.cow) {
        return Err(bad("R_A03B_EDGE"));
    }
    let Some(Inst {
        op: Op::GemmF64 { left, right, .. },
        ..
    }) = bound_reg(&b.post, &n.gemm).and_then(|r| b.post.inst.get(r))
    else {
        return Err(bad("R_A03B_EDGE"));
    };
    if input_name(&b.post, *left) != Some(n.cow.as_str())
        || input_name(&b.post, *right) != Some(n.scalar.as_str())
    {
        return Err(bad("R_A03B_EDGE"));
    }
    Ok(())
}

fn response_quote(p: &HostPlan, c: &HostPlan, e: &Edge, n: &EvidenceNames) -> H<u64> {
    verify_evidence_roles(p, c, e, n)?;
    let s = p.output(&n.sparse)?;
    if s.kind != Kind::CscF64 {
        return Err(bad("R_A03B_EDGE"));
    }
    let mut words = 0;
    for d in [
        p.output("X")?,
        c.output(&n.scalar)?,
        p.output(&e.from)?,
        c.output(&n.alias)?,
        c.output(&n.cow)?,
        c.output(&n.gemm)?,
    ] {
        if d.kind != Kind::DenseF64 {
            return Err(bad("R_A03B_EDGE"));
        }
        words = add(words, d.shape.logical())?;
    }
    add(8192, mul(38, words)?)
}
fn binding_cost(d: Desc) -> H<u64> {
    add(
        d.quote(Policy::default(), ROOT)
            .map_err(inner)?
            .validation_words,
        8,
    )
}
struct PairRequest<'a> {
    p: &'a HostPlan,
    c: &'a HostPlan,
    edge: &'a Edge,
    cases: &'a [PairCase; 2],
    pins: &'a [Handle],
    limits: JobLimits,
    evidence: Option<&'a EvidenceNames>,
}
fn preflight(q: &PairRequest<'_>) -> H<(Ledger, PairReceipt)> {
    q.limits.validate()?;
    q.p.verify()?;
    q.c.verify()?;
    let y = check_edge(q.p, q.c, q.edge)?;
    let (Engine::Sparse(p), Engine::Branch(c)) = (&q.p.body, &q.c.body) else {
        return Err(bad("R_A03B_EDGE"));
    };
    if q.pins.len() > 128 {
        return Err(bad("R_A03B_BINDINGS"));
    }
    let mut ledger = Ledger::default();
    for pin in q.pins {
        pin_check(pin)?;
        ledger.add(pin)?;
    }
    let mut binder = 0;
    for (_, g) in q.p.guards.iter().chain(&q.c.guards) {
        binder = add(binder, binding_cost(g.d)?)?;
    }
    binder = mul(4, binder)?;
    for pin in q.pins {
        binder = add(binder, mul(2, add(pin.0.quote().validation_words, 8)?)?)?;
    }
    for (i, case) in q.cases.iter().enumerate() {
        let a = bind(q.p, &case.producer, None).map_err(|e| at(e, "preflight", i + 1, 0))?;
        let b = bind(q.c, &case.consumer, Some(&q.edge.to))
            .map_err(|e| at(e, "preflight", i + 1, 0))?;
        for v in a.bindings.values().chain(b.bindings.values()) {
            ledger.add(&Handle(v.clone()))?;
        }
    }
    let ingress = ledger.bytes;
    for region in [&c.pre, &c.yes, &c.no, &c.post] {
        for ins in &region.inst {
            if let Op::Literal(lit) = &ins.op {
                ledger.add(&Handle(lit.value.clone()))?;
            }
        }
    }
    let literal = ledger.bytes - ingress;
    let (td, xd) = sparse_specs(&q.p.guards)?;
    let b6 = Budget::new(td, p.linear.source.len(), Limits::default(), CAP).map_err(inner)?;
    let external = add(mul(td.nnz, 24)?, mul(xd.shape.logical(), 8)?)?;
    let new6 = b6
        .backing
        .checked_sub(external)
        .ok_or_else(|| bad("R_A03B_CAPABILITY"))?;
    let mut declared_caps = caps(&q.c.guards);
    declared_caps.insert(q.edge.to.clone(), mul(y.shape.logical(), 8)?);
    let a7 =
        native_branch::admit_declared(c, &sig(&q.c.guards), &declared_caps, ViewLimits::default())
            .map_err(inner)?;
    let b = add(add(ledger.bytes, mul(2, new6)?)?, mul(2, a7.output_bytes)?)?;
    let w = add(add(b6.work, mul(2, a7.estimate.work)?)?, binder)?;
    let r = match q.evidence {
        None => 0,
        Some(n) => response_quote(q.p, q.c, q.edge, n)?,
    };
    let payload = add(
        add(add(b, b6.response)?, mul(2, a7.estimate.legacy.payload)?)?,
        r,
    )?;
    for (v, max, code) in [
        (b, q.limits.resident_bytes, "R_A03B_BACKING_LIMIT"),
        (w, q.limits.work, "R_A03B_WORK_LIMIT"),
        (payload, q.limits.payload_bytes, "R_A03B_PAYLOAD_LIMIT"),
        (r, q.limits.response_bytes, "R_A03B_RESPONSE_LIMIT"),
    ] {
        if v > max {
            return Err(bad(code));
        }
    }
    let receipt = PairReceipt {
        ingress_unique_capacity_bytes: ingress,
        combined_backing_bound: b,
        combined_work_bound: w,
        combined_payload_bound: payload,
        response_bound_bytes: r,
        backing_checkpoints: [ledger.bytes, 0, 0, 0, 0],
        accounted_numeric_backing_peak_bytes: ledger.bytes,
        consumer_plan_literal_bytes: literal,
        consumer_potential_output_bytes_per_case: a7.output_bytes,
        sparse_backing_bound_per_case: b6.backing,
        sparse_new_capacity_bound_per_case: new6,
        sparse_pair_work_bound: b6.work,
        branch_work_bound_per_case: a7.estimate.work,
        branch_region_payload_per_case: a7.estimate.legacy.payload,
        host_binding_work_bound: binder,
        reserved_sparse_response_bound: b6.response,
        handoff_numeric_copy_bytes: 0,
        total_kernels: 0,
    };
    Ok((ledger, receipt))
}
fn verify_host_witness(p: &HostPlan) -> H<()> {
    match &p.body {
        Engine::Sparse(p) => verify_compiler_witness(&p.linear),
        Engine::Branch(p) => control::verify_branch_witness(p),
    }
    .map_err(inner)
}
fn verify_host_control_witness(p: &HostPlan) -> H<()> {
    match &p.body {
        Engine::Sparse(view) => verify_control_witness(view.control_witness, view.seal),
        Engine::Branch(branch) => verify_control_witness(branch.control_witness, branch.seal),
    }
    .map_err(inner)?;
    verify_control_witness(p.control_witness, p.seal).map_err(inner)
}
fn cancel_at(
    probe: &mut impl FnMut(Phase, usize, usize) -> bool,
    phase: Phase,
    stage: &'static str,
    case: usize,
    k: usize,
) -> H<()> {
    if probe(phase, case, k) {
        Err(at(bad("R_CANCELLED"), stage, case, k))
    } else {
        Ok(())
    }
}
fn run_pair_probed(
    q: &PairRequest<'_>,
    probe: &mut impl FnMut(Phase, usize, usize) -> bool,
) -> H<PairResult> {
    cancel_at(probe, Phase::Entry, "preflight", 0, 0)?;
    let (mut ledger, mut receipt) = preflight(q)?;
    verify_host_witness(q.p)?;
    verify_host_witness(q.c)?;
    verify_host_control_witness(q.p)?;
    verify_host_control_witness(q.c)?;
    let mut results = Vec::with_capacity(2);
    for (i, case) in q.cases.iter().enumerate() {
        let ci = i + 1;
        let prior = receipt.total_kernels;
        cancel_at(probe, Phase::Entry, "producer", ci, prior)?;
        let base = bind(q.p, &case.producer, None).map_err(|e| at(e, "producer", ci, prior))?;
        let ingress = (|| -> H<u64> {
            add(
                capacity(&base.bindings["T"])?,
                capacity(&base.bindings["X"])?,
            )
        })()
        .map_err(|e| at(e, "producer", ci, prior))?;
        let before = ledger.bytes;
        let p = run_bound(q.p, base, ViewLimits::default(), &mut |phase, k| {
            probe(phase, ci, prior + k)
        })
        .map_err(|e| at(e, "producer", ci, prior))?;
        receipt.total_kernels = receipt
            .total_kernels
            .checked_add(p.receipt.kernels_started)
            .ok_or_else(|| at(bad("R_A03B_CAPABILITY"), "producer", ci, prior))?;
        let pk = receipt.total_kernels;
        let peak = p
            .receipt
            .producer_peak_local_bytes
            .checked_sub(ingress)
            .ok_or_else(|| at(bad("R_A03B_CAPABILITY"), "producer", ci, pk))?;
        receipt.accounted_numeric_backing_peak_bytes = receipt
            .accounted_numeric_backing_peak_bytes
            .max(add(before, peak).map_err(|e| at(e, "producer", ci, pk))?);
        ledger.stage(&p).map_err(|e| at(e, "producer", ci, pk))?;
        let generated = ledger
            .bytes
            .checked_sub(before)
            .ok_or_else(|| at(bad("R_A03B_LAYOUT"), "producer", ci, pk))?;
        receipt.backing_checkpoints[1 + 2 * i] = ledger.bytes;
        receipt.accounted_numeric_backing_peak_bytes = receipt
            .accounted_numeric_backing_peak_bytes
            .max(ledger.bytes);
        if receipt.accounted_numeric_backing_peak_bytes > receipt.combined_backing_bound {
            return Err(at(bad("R_A03B_BACKING_LIMIT"), "producer", ci, pk));
        }
        cancel_at(probe, Phase::Handoff, "handoff", ci, receipt.total_kernels)?;
        let output = p
            .get(&q.edge.from)
            .ok_or_else(|| at(bad("R_A03B_EDGE"), "handoff", ci, receipt.total_kernels))?;
        let mut binding = case.consumer.clone();
        binding.push((q.edge.to.clone(), output.clone()));
        let base =
            bind(q.c, &binding, None).map_err(|e| at(e, "consumer", ci, receipt.total_kernels))?;
        let passed = &base.bindings[&q.edge.to];
        let shared = Arc::ptr_eq(&output.0, passed) && output.0.shares_dense_backing(passed);
        let old = output
            .as_f64()
            .map_err(|e| at(e, "handoff", ci, receipt.total_kernels))?;
        let cap = capacity(passed).map_err(|e| at(e, "handoff", ci, receipt.total_kernels))?;
        let span = passed
            .dense_canonical_f64(Policy::default(), cap)
            .map_err(|_| at(bad("R_A03B_LAYOUT"), "handoff", ci, receipt.total_kernels))?;
        let same_span = old.len() == span.len() && old.as_ptr() == span.as_ptr();
        if !shared || !same_span {
            return Err(at(
                bad("R_A03B_LAYOUT"),
                "handoff",
                ci,
                receipt.total_kernels,
            ));
        }
        let prior = receipt.total_kernels;
        let before = ledger.bytes;
        let c = run_bound(q.c, base, ViewLimits::default(), &mut |phase, k| {
            probe(phase, ci, prior + k)
        })
        .map_err(|e| at(e, "consumer", ci, prior))?;
        receipt.total_kernels = receipt
            .total_kernels
            .checked_add(c.receipt.kernels_started)
            .ok_or_else(|| at(bad("R_A03B_CAPABILITY"), "consumer", ci, prior))?;
        let ck = receipt.total_kernels;
        ledger.stage(&c).map_err(|e| at(e, "consumer", ci, ck))?;
        if ledger.bytes.checked_sub(before) != Some(c.receipt.generated_dense_bytes) {
            return Err(at(
                bad("R_A03B_LAYOUT"),
                "consumer",
                ci,
                receipt.total_kernels,
            ));
        }
        receipt.backing_checkpoints[2 + 2 * i] = ledger.bytes;
        receipt.accounted_numeric_backing_peak_bytes = receipt
            .accounted_numeric_backing_peak_bytes
            .max(ledger.bytes);
        if receipt.accounted_numeric_backing_peak_bytes > receipt.combined_backing_bound {
            return Err(at(
                bad("R_A03B_BACKING_LIMIT"),
                "consumer",
                ci,
                receipt.total_kernels,
            ));
        }
        results.push(CaseResult {
            producer: p,
            consumer: c,
            handoff_arc_shared: shared,
            handoff_span_shared: same_span,
            producer_retained_new_bytes: generated,
        });
        cancel_at(
            probe,
            Phase::BetweenCases,
            "pair",
            ci,
            receipt.total_kernels,
        )?;
    }
    for h in q.pins {
        pin_check(h).map_err(|e| at(e, "pair", 0, receipt.total_kernels))?;
    }
    cancel_at(probe, Phase::PairCommit, "pair", 0, receipt.total_kernels)?;
    let cases = results.try_into().map_err(|_| bad("R_A03B_BINDINGS"))?;
    Ok(PairResult { cases, receipt })
}
/// Two-stage, two-case opaque replay. Neither case escapes until both complete.
pub fn run_pair(
    p: &HostPlan,
    c: &HostPlan,
    edge: &Edge,
    cases: &[PairCase; 2],
    pins: &[Handle],
    limits: JobLimits,
    cancel: &AtomicBool,
) -> H<PairResult> {
    let q = PairRequest {
        p,
        c,
        edge,
        cases,
        pins,
        limits,
        evidence: None,
    };
    let mut result = run_pair_probed(&q, &mut |_, _, _| cancel.load(Ordering::Acquire))?;
    for case in &mut result.cases {
        case.producer.retained.clear();
        case.consumer.retained.clear();
    }
    Ok(result)
}
struct Json {
    out: String,
    limit: usize,
}
impl fmt::Write for Json {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if self
            .out
            .len()
            .checked_add(s.len())
            .is_none_or(|n| n > self.limit)
        {
            return Err(fmt::Error);
        }
        self.out.push_str(s);
        Ok(())
    }
}
fn hex(x: [u8; 32]) -> String {
    use fmt::Write;
    let mut out = String::with_capacity(64);
    for b in x {
        write!(&mut out, "{b:02x}").expect("bounded hex");
    }
    out
}
fn hash_words(words: impl IntoIterator<Item = u64>) -> H<[u8; 32]> {
    let mut h = crate::content_digest::StreamSha::new();
    for w in words {
        h.update(&w.to_le_bytes())
            .ok_or_else(|| bad("R_A03B_RESPONSE_LIMIT"))?;
    }
    Ok(h.finish())
}
fn fmt_error(_: fmt::Error) -> HostError {
    bad("R_A03B_RESPONSE_LIMIT")
}
fn dense_json(j: &mut Json, h: &Handle, probe: &mut impl FnMut() -> bool) -> H<()> {
    use fmt::Write;
    let d = h.descriptor()?;
    let v = h.as_f64()?;
    let hash =
        crate::content_digest::sha256_f64_le(v).ok_or_else(|| bad("R_A03B_RESPONSE_LIMIT"))?;
    write!(
        j,
        r#"{{"shape":[{},{}],"raw_le_sha256":"{}","bits":["#,
        d.shape[0],
        d.shape[1],
        hex(hash)
    )
    .map_err(fmt_error)?;
    for (i, x) in v.iter().enumerate() {
        if i.is_multiple_of(1024) && probe() {
            return Err(bad("R_CANCELLED"));
        }
        if i != 0 {
            j.write_char(',').map_err(fmt_error)?;
        }
        write!(j, "\"{:016x}\"", x.to_bits()).map_err(fmt_error)?;
    }
    j.write_str("]}").map_err(fmt_error)
}
fn get<'a>(s: &'a StageResult, n: &str) -> H<&'a Handle> {
    s.get(n).ok_or_else(|| bad("R_A03B_EDGE"))
}
fn case_json(
    j: &mut Json,
    r: &CaseResult,
    e: &Edge,
    n: &EvidenceNames,
    idx: usize,
    probe: &mut impl FnMut() -> bool,
) -> H<()> {
    use fmt::Write;
    let p = &r.producer;
    let c = &r.consumer;
    let s = c.receipt;
    let y = get(p, &e.from)?;
    let alias = get(c, &n.alias)?;
    let b = get(c, &e.to)?;
    let cp = get(c, &n.cow)?;
    let d = get(c, &n.gemm)?;
    let sparse = get(p, &n.sparse)?;
    let (ptr, row, vals) = sparse.as_csc()?;
    let shape = sparse.descriptor()?.shape;
    let t = get(p, "T")?;
    let th = hash_words(t.as_coo()?.iter().flat_map(|t| t.iter().copied()))?;
    let shared_s_alias = p
        .bindings()
        .any(|(name, h)| name != n.sparse && h.same_handle(sparse));
    let shared_y_b_alias = r.handoff_arc_shared
        && r.handoff_span_shared
        && y.same_handle(b)
        && y.same_handle(alias)
        && y.as_f64()?.as_ptr() == b.as_f64()?.as_ptr()
        && y.as_f64()?.as_ptr() == alias.as_f64()?.as_ptr();
    let cow_detached = !cp.shares_backing(y) && !cp.descriptor()?.column_view && s.cow_detaches > 0;
    let gemm_owned = !d.shares_backing(cp)
        && !d.shares_backing(get(c, &n.scalar)?)
        && !d.descriptor()?.column_view
        && s.gemm_calls > 0;
    if !shared_y_b_alias || !shared_s_alias || !cow_detached || !gemm_owned {
        return Err(bad("R_A03B_EDGE"));
    }
    write!(j,r#"{{"case":{idx},"taken_then":{},"input":{{"T_le_sha256":"{}"}},"csc":{{"shape":[{},{}],"nnz":{},"col_ptr_le_sha256":"{}","row_idx_le_sha256":"{}","value_le_sha256":"{}"}},"producer_kernels":{},"consumer_kernels":{},"predicate_evaluations":{},"pre_kernels":{},"then_kernels":{},"else_kernels":{},"post_kernels":{},"cow_detaches":{},"cow_copied_bytes":{},"cow_written_bytes":{},"gemm_borrowed_bytes":{},"gemm_input_copy_bytes":{},"gemm_output_bytes":{},"gemm_scratch_heap_peak":{},"handoff_numeric_copy_bytes":0,"shared_y_b_alias":{},"shared_s_alias":{},"cow_detached":{},"gemm_owned":{}"#,
 s.taken_then.ok_or_else(||bad("R_A03B_EDGE"))?,hex(th),shape[0],shape[1],row.len(),hex(hash_words(ptr.iter().copied())?),hex(hash_words(row.iter().copied())?),hex(crate::content_digest::sha256_direct(vals)),p.receipt.kernels_started,s.kernels_started,s.predicate_evaluations,s.region_kernels[0],s.region_kernels[1],s.region_kernels[2],s.region_kernels[3],s.cow_detaches,s.cow_copied_bytes,s.cow_written_bytes,s.gemm_borrowed_bytes,s.gemm_input_copy_bytes,s.gemm_output_bytes,s.gemm_scratch_heap_peak,shared_y_b_alias,shared_s_alias,cow_detached,gemm_owned).map_err(fmt_error)?;
    write!(j,r#","gemm_calls":{},"handoff_same_handle":{},"handoff_shares_backing":{},"handoff_same_ptr":{},"alias_same_handle":{},"c_new_backing":{},"d_new_backing":{}"#,s.gemm_calls,y.same_handle(b),y.shares_backing(b),y.as_f64()?.as_ptr()==b.as_f64()?.as_ptr(),y.same_handle(alias),!cp.shares_backing(y),!d.shares_backing(cp)&&!d.shares_backing(get(c,&n.scalar)?)).map_err(fmt_error)?;
    for (key, h) in [
        ("X", get(p, "X")?),
        ("P", get(c, &n.scalar)?),
        ("Y", y),
        ("Alias", alias),
        ("C", cp),
        ("D", d),
    ] {
        write!(j, ",\"{key}\":").map_err(fmt_error)?;
        dense_json(j, h, probe)?;
    }
    j.write_char('}').map_err(fmt_error)
}
fn per_case(j: &mut Json, key: &str, a: u64, b: u64) -> H<()> {
    use fmt::Write;
    if a == b {
        write!(j, ",\"{key}\":{a}").map_err(fmt_error)
    } else {
        write!(j, ",\"{key}\":[{a},{b}]").map_err(fmt_error)
    }
}
fn serialize_pair(
    q: &PairRequest<'_>,
    r: &PairResult,
    probe: &mut impl FnMut(Phase, usize, usize) -> bool,
) -> H<String> {
    use fmt::Write;
    let n = q.evidence.ok_or_else(|| bad("R_A03B_RESPONSE_LIMIT"))?;
    let b = &r.receipt;
    let k = b.total_kernels;
    let mut guard = || probe(Phase::Serialize, 0, k);
    let serialize = (|| -> H<String> {
        if guard() {
            return Err(bad("R_CANCELLED"));
        }
        let limit =
            usize::try_from(b.response_bound_bytes).map_err(|_| bad("R_A03B_RESPONSE_LIMIT"))?;
        let mut out = String::new();
        out.try_reserve_exact(limit)
            .map_err(|_| bad("R_A03B_RESPONSE_LIMIT"))?;
        if out.capacity() != limit {
            return Err(bad("R_A03B_RESPONSE_LIMIT"));
        }
        let mut j = Json { out, limit };
        write!(&mut j,r#"{{"schema":1,"status":"computed","scope":"typed-host-replay-experimental","producer_plan_version":6,"consumer_plan_version":7,"producer_source_sha256":"{}","consumer_source_sha256":"{}","producer_plan_id":"{}","consumer_plan_id":"{}","producer_compile_count":1,"consumer_compile_count":1,"producer_execute_count":2,"consumer_execute_count":2,"cases":["#,hex(q.p.source_sha256()),hex(q.c.source_sha256()),hex(q.p.identity()),hex(q.c.identity())).map_err(fmt_error)?;
        for (i, c) in r.cases.iter().enumerate() {
            if i != 0 {
                j.write_char(',').map_err(fmt_error)?;
            }
            case_json(&mut j, c, q.edge, n, i + 1, &mut guard)?;
        }
        write!(&mut j,r#"],"receipt":{{"ingress_unique_capacity_bytes":{},"combined_backing_bound":{},"combined_work_bound":{},"combined_payload_bound":{},"response_bound_bytes":{},"backing_checkpoints":[{},{},{},{},{}],"accounted_numeric_backing_peak_bytes":{},"consumer_plan_literal_bytes":{},"consumer_potential_output_bytes_per_case":{},"sparse_backing_bound_per_case":{},"sparse_new_capacity_bound_per_case":{},"sparse_pair_work_bound":{},"branch_work_bound_per_case":{},"branch_region_payload_per_case":{},"host_binding_work_bound":{},"reserved_sparse_response_bound":{},"handoff_numeric_copy_bytes":{},"total_kernels":{}"#,
 b.ingress_unique_capacity_bytes,b.combined_backing_bound,b.combined_work_bound,b.combined_payload_bound,b.response_bound_bytes,b.backing_checkpoints[0],b.backing_checkpoints[1],b.backing_checkpoints[2],b.backing_checkpoints[3],b.backing_checkpoints[4],b.accounted_numeric_backing_peak_bytes,b.consumer_plan_literal_bytes,b.consumer_potential_output_bytes_per_case,b.sparse_backing_bound_per_case,b.sparse_new_capacity_bound_per_case,b.sparse_pair_work_bound,b.branch_work_bound_per_case,b.branch_region_payload_per_case,b.host_binding_work_bound,b.reserved_sparse_response_bound,b.handoff_numeric_copy_bytes,b.total_kernels).map_err(fmt_error)?;
        let [a, c] = &r.cases;
        for (name, x, y) in [
            (
                "branch_predicate_evaluations_per_case",
                a.consumer.receipt.predicate_evaluations as u64,
                c.consumer.receipt.predicate_evaluations as u64,
            ),
            (
                "consumer_generated_bytes_per_case",
                a.consumer.receipt.generated_dense_bytes,
                c.consumer.receipt.generated_dense_bytes,
            ),
            (
                "consumer_kernels_per_case",
                a.consumer.receipt.kernels_started as u64,
                c.consumer.receipt.kernels_started as u64,
            ),
            (
                "cow_copied_bytes_per_case",
                a.consumer.receipt.cow_copied_bytes,
                c.consumer.receipt.cow_copied_bytes,
            ),
            (
                "cow_written_bytes_per_case",
                a.consumer.receipt.cow_written_bytes,
                c.consumer.receipt.cow_written_bytes,
            ),
            (
                "producer_kernels_per_case",
                a.producer.receipt.kernels_started as u64,
                c.producer.receipt.kernels_started as u64,
            ),
            (
                "producer_peak_local_bytes",
                a.producer.receipt.producer_peak_local_bytes,
                c.producer.receipt.producer_peak_local_bytes,
            ),
            (
                "producer_retained_new_bytes_per_case",
                a.producer_retained_new_bytes,
                c.producer_retained_new_bytes,
            ),
        ] {
            per_case(&mut j, name, x, y)?;
        }
        j.write_str("}}").map_err(fmt_error)?;
        if guard() {
            return Err(bad("R_CANCELLED"));
        }
        Ok(j.out)
    })();
    serialize.map_err(|e| at(e, "serialize", 0, k))
}
/// Like opaque replay, but reserves and emits one complete bounded evidence record.
pub fn run_pair_evidence(
    p: &HostPlan,
    c: &HostPlan,
    edge: &Edge,
    cases: &[PairCase; 2],
    pins: &[Handle],
    request: &EvidenceRequest,
    cancel: &AtomicBool,
) -> H<String> {
    let q = PairRequest {
        p,
        c,
        edge,
        cases,
        pins,
        limits: request.limits,
        evidence: Some(&request.names),
    };
    let mut probe = |_, _, _| cancel.load(Ordering::Acquire);
    let r = run_pair_probed(&q, &mut probe)?;
    serialize_pair(&q, &r, &mut probe)
}
#[cfg(test)]
fn compare_trusted_host(
    candidate: &HostPlan,
    kind: PlanKind,
    source: &str,
    specs: &[InputSpec],
) -> crate::runtime_foundation::trusted_compare::CompareResult {
    use crate::runtime_foundation::trusted_compare::{
        Comparison, MismatchKind::*, mismatch, ordered, require,
    };
    let route = "host";
    let raw = match &candidate.body {
        Engine::Sparse(p) => p.linear.source.as_ref(),
        Engine::Branch(p) => p.source.as_ref(),
    };
    require(
        raw.as_bytes() == source.as_bytes(),
        SourceBytes,
        route,
        None,
    )?;
    require(candidate.kind() == kind, Profile, route, None)?;
    let expected = HostPlan::compile(kind, source, specs)
        .map_err(|_| mismatch(TrustedCompile, route, None))?;
    ordered(&candidate.specs, &expected.specs, Specs, route)?;
    require(candidate.guards == expected.guards, Guards, route, None)?;
    let mut comparison = Comparison::default();
    // Host's normal compiler uses the fixed default Policy and compile Limits.
    let policy = Policy::default();
    match &expected.body {
        Engine::Sparse(e) => {
            let Engine::Sparse(a) = &candidate.body else {
                return Err(mismatch(Profile, route, None));
            };
            compare_view_structure(a, e, policy, "host.sparse", &mut comparison)?;
        }
        Engine::Branch(e) => {
            let Engine::Branch(a) = &candidate.body else {
                return Err(mismatch(Profile, route, None));
            };
            control::compare_branch_structure(a, e, policy, "host.branch", &mut comparison)?;
        }
    }
    comparison.identity(route, None, Some(candidate.seal), Some(expected.seal));
    comparison.identity(
        route,
        None,
        candidate.control_witness,
        expected.control_witness,
    );
    comparison.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_a03e0b2b2_trusted_host_specs_and_nested_operands() {
        use crate::runtime_foundation::trusted_compare::{MismatchKind, mismatch};
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        let ps = [
            InputSpec::coo("T", [3, 3], 5),
            InputSpec::dense("X", [3, 1], 24, false),
        ];
        let cs = [
            InputSpec::dense("B", [3, 1], 24, false),
            InputSpec::dense("P", [1, 1], 8, false),
        ];
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let (p, mut c, _, _, _) = fixture();
        let (i, low, e) = take_compiler_observations();
        assert_eq!((i, e), (5, 0));
        assert!(low > 0);
        assert_eq!(take_source_ownership_count(), 2);
        assert_eq!(take_control_issues(), 4);
        compare_trusted_host(&p, PlanKind::Sparse, P, &ps).unwrap();
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 2);
        compare_trusted_host(&c, PlanKind::Branch, C, &cs).unwrap();
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 2);
        c.specs[0].kind = InputKind::Dense {
            max_backing_bytes: 24,
            allow_column: true,
        };
        c.guards = guards_for(&c.specs).unwrap();
        c.seal = c.fingerprint();
        c.control_witness = Some(c.seal);
        c.verify().unwrap();
        verify_host_witness(&c).unwrap();
        verify_host_control_witness(&c).unwrap();
        assert_eq!(
            compare_trusted_host(&c, PlanKind::Branch, C, &cs).unwrap_err(),
            mismatch(MismatchKind::Specs, "host", Some(0))
        );
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 2);
        let vals = vec![
            (
                "B".into(),
                Handle::dense([3, 1], vec![1., 28., 0.]).unwrap(),
            ),
            ("P".into(), Handle::dense([1, 1], vec![-2.]).unwrap()),
        ];
        execute_stage(&c, &vals, l, &off).unwrap();
        assert_compiler_replay(3);
        assert_eq!(take_control_issues(), 0);
        c.specs = cs.to_vec();
        c.guards = guards_for(&c.specs).unwrap();
        let Engine::Branch(b) = &mut c.body else {
            panic!()
        };
        let index = b
            .yes
            .inst
            .iter()
            .position(|i| matches!(i.op, Op::CowSet(..)))
            .unwrap();
        let Op::CowSet(_, edit) = &mut b.yes.inst[index].op else {
            panic!()
        };
        edit.bits = 0f64.to_bits();
        b.yes.seal = fingerprint(&b.yes);
        b.yes.compiler_witness = Some(b.yes.seal);
        b.seal = control::seal(b);
        b.control_witness = Some(b.seal);
        c.seal = c.fingerprint();
        c.control_witness = Some(c.seal);
        c.verify().unwrap();
        verify_host_witness(&c).unwrap();
        verify_host_control_witness(&c).unwrap();
        assert_eq!(
            compare_trusted_host(&c, PlanKind::Branch, C, &cs).unwrap_err(),
            mismatch(MismatchKind::Operands, "host.branch.then", Some(index))
        );
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 2);
        let r = execute_stage(&c, &vals, l, &off).unwrap();
        assert_eq!(words(r.get("C").unwrap())[0], 0f64.to_bits());
        assert_compiler_replay(3);
        assert_eq!(take_control_issues(), 0);
    }

    #[test]
    fn runtime_a03e0b2b1_host_outer_at_deep_admission_and_pair_numeric_priority() {
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        take_control_issues();
        take_compiler_observations();
        take_source_ownership_count();
        let (mut p, mut c, e, cases, names) = fixture();
        let (issued, lowered, evals) = take_compiler_observations();
        assert_eq!((issued, evals), (5, 0));
        assert!(lowered > 0);
        assert_eq!(take_source_ownership_count(), 2);
        assert_eq!(take_control_issues(), 4);
        let saved = cases.clone();
        let old_c = c.control_witness;
        c.specs.iter_mut().find(|s| s.name == "B").unwrap().kind = InputKind::Dense {
            max_backing_bytes: 24,
            allow_column: true,
        };
        c.guards = guards_for(&c.specs).unwrap();
        c.seal = c.fingerprint();
        assert_eq!(c.control_witness, old_c);
        assert_ne!(Some(c.seal), old_c);
        c.verify().unwrap();
        verify_host_witness(&c).unwrap();
        let vals = vec![
            ("B".into(), Handle::dense([3, 1], vec![1., 2., 3.]).unwrap()),
            ("P".into(), Handle::dense([1, 1], vec![2.]).unwrap()),
        ];
        assert_eq!(
            execute_stage(&c, &vals, l, &off).unwrap_err(),
            bad("R_IR_CONTROL_WITNESS")
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let err = execute_stage(
            &c,
            &vals,
            JobLimits {
                resident_bytes: 0,
                ..l
            },
            &off,
        )
        .unwrap_err();
        assert_eq!((err.code, err.kernels_started), ("R3_RESIDENT_LIMIT", 0));
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let err = execute_stage(&c, &vals[1..].to_vec(), l, &off).unwrap_err();
        assert_eq!(err.code, "R_A03B_BINDINGS");
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let q = PairRequest {
            p: &p,
            c: &c,
            edge: &e,
            cases: &cases,
            pins: &[],
            limits: l,
            evidence: Some(&names),
        };
        preflight(&q).unwrap();
        assert_eq!(
            run_pair_probed(&q, &mut |_, _, _| false).unwrap_err(),
            bad("R_IR_CONTROL_WITNESS")
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let req = EvidenceRequest {
            names: names.clone(),
            limits: l,
        };
        assert_eq!(
            run_pair_evidence(&p, &c, &e, &cases, &[], &req, &off).unwrap_err(),
            bad("R_IR_CONTROL_WITNESS")
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let mut duplicate = cases.clone();
        let dup = duplicate[1].producer[0].clone();
        duplicate[1].producer.push(dup);
        let err = run_pair(&p, &c, &e, &duplicate, &[], l, &off).unwrap_err();
        assert_eq!(
            (err.code, err.stage, err.case, err.kernels_started),
            ("R_A03B_NAME", "preflight", 2, 0)
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        assert_eq!(
            run_pair(&p, &c, &e, &cases, &[], JobLimits { work: 0, ..l }, &off).unwrap_err(),
            bad("R_A03B_WORK_LIMIT")
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let req = EvidenceRequest {
            names: names.clone(),
            limits: JobLimits {
                response_bytes: 0,
                ..l
            },
        };
        assert_eq!(
            run_pair_evidence(&p, &c, &e, &cases, &[], &req, &off).unwrap_err(),
            bad("R_A03B_RESPONSE_LIMIT")
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let Engine::Branch(b) = &mut c.body else {
            panic!()
        };
        std::mem::swap(&mut b.yes, &mut b.no);
        b.seal = control::seal(b);
        c.seal = c.fingerprint();
        verify_host_witness(&c).unwrap();
        let q = PairRequest {
            p: &p,
            c: &c,
            edge: &e,
            cases: &cases,
            pins: &[],
            limits: l,
            evidence: Some(&names),
        };
        preflight(&q).unwrap();
        assert_eq!(
            run_pair(&p, &c, &e, &cases, &[], l, &off).unwrap_err(),
            bad("R_IR_CONTROL_WITNESS")
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let new = HostPlan::compile(
            PlanKind::Sparse,
            "S=sparse_coo_f64(T);Y=spmv(S,X);Alias=S;\n",
            &p.specs,
        )
        .unwrap();
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 2);
        let old_p = p.control_witness;
        p.body = new.body;
        p.seal = p.fingerprint();
        assert_eq!(p.control_witness, old_p);
        assert_ne!(Some(p.seal), old_p);
        p.verify().unwrap();
        verify_host_witness(&p).unwrap();
        assert_eq!(
            execute_stage(&p, &cases[0].producer, l, &off).unwrap_err(),
            bad("R_IR_CONTROL_WITNESS")
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let err = execute_stage(
            &p,
            &cases[0].producer,
            JobLimits {
                resident_bytes: 0,
                ..l
            },
            &off,
        )
        .unwrap_err();
        assert_eq!((err.code, err.kernels_started), ("R_A02_BACKING_LIMIT", 0));
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let Engine::Branch(b) = &mut c.body else {
            panic!()
        };
        let i = b
            .yes
            .inst
            .iter_mut()
            .find(|i| matches!(i.op, Op::CowSet(..)))
            .unwrap();
        let Op::CowSet(_, edit) = &mut i.op else {
            panic!()
        };
        edit.bits = 8f64.to_bits();
        b.yes.seal = fingerprint(&b.yes);
        b.seal = control::seal(b);
        c.seal = c.fingerprint();
        let q = PairRequest {
            p: &p,
            c: &c,
            edge: &e,
            cases: &cases,
            pins: &[],
            limits: l,
            evidence: Some(&names),
        };
        preflight(&q).unwrap();
        assert_eq!(
            run_pair_probed(&q, &mut |_, _, _| false).unwrap_err(),
            bad("R_IR_COMPILER_WITNESS")
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        for (a, b) in cases.iter().zip(&saved) {
            for ((an, av), (bn, bv)) in a
                .producer
                .iter()
                .chain(&a.consumer)
                .zip(b.producer.iter().chain(&b.consumer))
            {
                assert_eq!(an, bn);
                assert!(av.same_handle(bv));
                assert_eq!(words(av), words(bv));
            }
        }
        let (p, c, e, cases, _) = fixture();
        let (issued, lowered, evals) = take_compiler_observations();
        assert_eq!((issued, evals), (5, 0));
        assert!(lowered > 0);
        assert_eq!(take_source_ownership_count(), 2);
        assert_eq!(take_control_issues(), 4);
        let r = run_pair(&p, &c, &e, &cases, &[], l, &off).unwrap();
        public_results(&r);
        assert_eq!(r.receipt.total_kernels, 10);
        assert_compiler_replay(8);
        assert_eq!(take_control_issues(), 0);
    }

    #[test]
    fn runtime_a03e0b2a_pair_consumer_witness_before_producer_and_old_priority() {
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        take_compiler_observations();
        take_source_ownership_count();
        let (p, mut c, e, cases, names) = fixture();
        let (issues, lowers, evals) = take_compiler_observations();
        assert_eq!((issues, evals), (5, 0));
        assert!(lowers > 0);
        assert_eq!(take_source_ownership_count(), 2);
        let saved = cases.clone();
        let Engine::Branch(b) = &mut c.body else {
            panic!()
        };
        let issued = b.yes.compiler_witness;
        let ins = b
            .yes
            .inst
            .iter_mut()
            .find(|i| matches!(i.op, Op::CowSet(..)))
            .unwrap();
        let Op::CowSet(_, edit) = &mut ins.op else {
            panic!()
        };
        edit.bits = 0f64.to_bits();
        b.yes.seal = fingerprint(&b.yes);
        b.seal = control::seal(b);
        assert_eq!(b.yes.compiler_witness, issued);
        assert_ne!(Some(b.yes.seal), issued);
        c.seal = c.fingerprint();
        let q = PairRequest {
            p: &p,
            c: &c,
            edge: &e,
            cases: &cases,
            pins: &[],
            limits: l,
            evidence: Some(&names),
        };
        preflight(&q).unwrap();
        let err = run_pair_probed(&q, &mut |_, _, _| false).unwrap_err();
        assert_eq!(err, bad("R_IR_COMPILER_WITNESS"));
        assert_compiler_replay(0);
        let req = EvidenceRequest {
            names: names.clone(),
            limits: l,
        };
        assert_eq!(
            run_pair_evidence(&p, &c, &e, &cases, &[], &req, &off).unwrap_err(),
            bad("R_IR_COMPILER_WITNESS")
        );
        assert_compiler_replay(0);
        let mut duplicate = cases.clone();
        let dup = duplicate[1].producer[0].clone();
        duplicate[1].producer.push(dup);
        let err = run_pair(&p, &c, &e, &duplicate, &[], l, &off).unwrap_err();
        assert_eq!(
            (err.code, err.stage, err.case, err.kernels_started),
            ("R_A03B_NAME", "preflight", 2, 0)
        );
        assert_compiler_replay(0);
        let err = run_pair(&p, &c, &e, &cases, &[], JobLimits { work: 0, ..l }, &off).unwrap_err();
        assert_eq!(err, bad("R_A03B_WORK_LIMIT"));
        assert_compiler_replay(0);
        let req = EvidenceRequest {
            names: names.clone(),
            limits: JobLimits {
                response_bytes: 0,
                ..l
            },
        };
        assert_eq!(
            run_pair_evidence(&p, &c, &e, &cases, &[], &req, &off).unwrap_err(),
            bad("R_A03B_RESPONSE_LIMIT")
        );
        assert_compiler_replay(0);
        let mut invalid_names = names.clone();
        invalid_names.cow = "B".into();
        let req = EvidenceRequest {
            names: invalid_names,
            limits: l,
        };
        assert_eq!(
            run_pair_evidence(&p, &c, &e, &cases, &[], &req, &off).unwrap_err(),
            bad("R_A03B_EDGE")
        );
        assert_compiler_replay(0);
        let wrong_edge = Edge {
            from: "X".into(),
            to: "B".into(),
        };
        assert_eq!(
            run_pair(&p, &c, &wrong_edge, &cases, &[], l, &off).unwrap_err(),
            bad("R_A03B_EDGE")
        );
        assert_compiler_replay(0);
        assert_eq!(
            run_pair(&p, &c, &e, &cases, &[], l, &AtomicBool::new(true))
                .unwrap_err()
                .code,
            "R_CANCELLED"
        );
        assert_compiler_replay(0);
        let standalone = vec![
            ("B".into(), Handle::dense([3, 1], vec![1., 2., 3.]).unwrap()),
            ("P".into(), Handle::dense([1, 1], vec![2.]).unwrap()),
        ];
        assert_eq!(
            execute_stage(&c, &standalone, l, &off).unwrap_err(),
            bad("R_IR_COMPILER_WITNESS")
        );
        assert_compiler_replay(0);
        assert_eq!(
            execute_stage(&c, &standalone[1..].to_vec(), l, &off)
                .unwrap_err()
                .code,
            "R_A03B_BINDINGS"
        );
        assert_compiler_replay(0);
        for (a, b) in cases.iter().zip(&saved) {
            for ((an, av), (bn, bv)) in a
                .producer
                .iter()
                .chain(&a.consumer)
                .zip(b.producer.iter().chain(&b.consumer))
            {
                assert_eq!(an, bn);
                assert!(av.same_handle(bv));
                assert_eq!(words(av), words(bv));
            }
        }
        let (_, good, _, _, _) = fixture();
        let (issues, lowers, evals) = take_compiler_observations();
        assert_eq!((issues, evals), (5, 0));
        assert!(lowers > 0);
        assert_eq!(take_source_ownership_count(), 2);
        let r = run_pair(&p, &good, &e, &cases, &[], l, &off).unwrap();
        public_results(&r);
        assert_eq!(r.receipt.total_kernels, 10);
        assert_compiler_replay(8);
    }

    const P: &str = "S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n";
    const C: &str = "Alias=B;\nif lt(P,0)\nC=cow_set_f64(B,1,1,-0);\nelse\nC=cow_set_f64(B,2,1,7);\nend\nD=gemm_f64(C,P);\n";
    fn make_case(t: Vec<[u64; 3]>, x: Vec<f64>, p: f64) -> PairCase {
        let xp = x.as_ptr();
        let tp = t.as_ptr();
        let x = Handle::dense([3, 1], x).unwrap();
        let t = Handle::coo([3, 3], t).unwrap();
        assert_eq!(xp, x.as_f64().unwrap().as_ptr());
        assert_eq!(tp, t.as_coo().unwrap().as_ptr());
        PairCase {
            producer: vec![("T".into(), t), ("X".into(), x)],
            consumer: vec![("P".into(), Handle::dense([1, 1], vec![p]).unwrap())],
        }
    }
    fn fixture() -> (HostPlan, HostPlan, Edge, [PairCase; 2], EvidenceNames) {
        let p = HostPlan::compile(
            PlanKind::Sparse,
            P,
            &[
                InputSpec::coo("T", [3, 3], 5),
                InputSpec::dense("X", [3, 1], 24, false),
            ],
        )
        .unwrap();
        let c = HostPlan::compile(
            PlanKind::Branch,
            C,
            &[
                InputSpec::dense("B", [3, 1], 24, false),
                InputSpec::dense("P", [1, 1], 8, false),
            ],
        )
        .unwrap();
        let cases = [
            make_case(
                vec![
                    [1, 1, 2f64.to_bits()],
                    [1, 2, (-1f64).to_bits()],
                    [2, 3, 4f64.to_bits()],
                    [3, 1, 1f64.to_bits()],
                    [3, 1, (-1f64).to_bits()],
                ],
                vec![3., 5., 7.],
                -2.,
            ),
            make_case(
                vec![
                    [1, 3, 3f64.to_bits()],
                    [2, 1, (-2f64).to_bits()],
                    [3, 2, 5f64.to_bits()],
                    [3, 2, (-1f64).to_bits()],
                    [1, 1, 1f64.to_bits()],
                ],
                vec![2., -1., 4.],
                3.,
            ),
        ];
        (
            p,
            c,
            Edge {
                from: "Y".into(),
                to: "B".into(),
            },
            cases,
            EvidenceNames {
                sparse: "S".into(),
                scalar: "P".into(),
                alias: "Alias".into(),
                cow: "C".into(),
                gemm: "D".into(),
            },
        )
    }
    fn words(h: &Handle) -> Vec<u64> {
        if let Ok(x) = h.as_f64() {
            x.iter().map(|v| v.to_bits()).collect()
        } else if let Ok(t) = h.as_coo() {
            t.iter().flatten().copied().collect()
        } else {
            let (p, r, v) = h.as_csc().unwrap();
            p.iter()
                .chain(r)
                .copied()
                .chain(v.as_chunks::<8>().0.iter().map(|x| u64::from_le_bytes(*x)))
                .collect()
        }
    }
    fn public_results(r: &PairResult) {
        for (i, case) in r.cases.iter().enumerate() {
            let y = get(&case.producer, "Y").unwrap();
            let b = get(&case.consumer, "B").unwrap();
            let a = get(&case.consumer, "Alias").unwrap();
            let c = get(&case.consumer, "C").unwrap();
            let d = get(&case.consumer, "D").unwrap();
            assert!(
                case.handoff_arc_shared
                    && case.handoff_span_shared
                    && y.same_handle(b)
                    && y.same_handle(a)
            );
            assert_eq!(y.as_f64().unwrap().as_ptr(), b.as_f64().unwrap().as_ptr());
            assert!(
                get(&case.producer, "S")
                    .unwrap()
                    .same_handle(get(&case.producer, "Alias").unwrap())
            );
            assert!(!c.shares_backing(y) && !d.shares_backing(c));
            let (ye, ce, de) = if i == 0 {
                ([1., 28., 0.], [-0., 28., 0.], [0., -56., 0.])
            } else {
                ([14., -4., -4.], [14., 7., -4.], [42., 21., -12.])
            };
            for (h, e) in [(y, ye), (c, ce), (d, de)] {
                assert_eq!(words(h), e.map(f64::to_bits));
            }
        }
    }
    #[test]
    fn runtime_a03b_exact_ledger_and_cancellation() {
        let (p, c, e, cases, n) = fixture();
        let id = (p.identity(), c.identity());
        let off = AtomicBool::new(false);
        let exact = JobLimits {
            resident_bytes: 816,
            work: 1005546,
            payload_bytes: 19849,
            response_bytes: 0,
        };
        let r = run_pair(&p, &c, &e, &cases, &[], exact, &off).unwrap();
        public_results(&r);
        assert_eq!(r.receipt.backing_checkpoints, [312, 448, 496, 632, 680]);
        assert_eq!(r.receipt.accounted_numeric_backing_peak_bytes, 680);
        assert_eq!(r.receipt.total_kernels, 10);
        assert_eq!(r.receipt.combined_work_bound, 1005546);
        assert_eq!(r.receipt.combined_payload_bound, 19849);
        let old: Vec<_> = r
            .cases
            .iter()
            .flat_map(|case| case.producer.bindings().chain(case.consumer.bindings()))
            .map(|(n, h)| (n.to_owned(), h.clone(), words(h)))
            .collect();
        let ingress: Vec<_> = cases
            .iter()
            .flat_map(|case| case.producer.iter().chain(&case.consumer))
            .map(|(n, h)| (n.clone(), h.clone(), words(h)))
            .collect();
        for (limits, code) in [
            (
                JobLimits {
                    resident_bytes: 815,
                    ..exact
                },
                "R_A03B_BACKING_LIMIT",
            ),
            (
                JobLimits {
                    work: 1005545,
                    ..exact
                },
                "R_A03B_WORK_LIMIT",
            ),
            (
                JobLimits {
                    payload_bytes: 19848,
                    ..exact
                },
                "R_A03B_PAYLOAD_LIMIT",
            ),
        ] {
            let err = run_pair(&p, &c, &e, &cases, &[], limits, &off).unwrap_err();
            assert_eq!((err.code, err.kernels_started), (code, 0));
        }
        let q = PairRequest {
            p: &p,
            c: &c,
            edge: &e,
            cases: &cases,
            pins: &[],
            limits: exact,
            evidence: None,
        };
        for (phase, case, k) in [
            (Phase::Entry, 0, 0),
            (Phase::Kernel, 1, 1),
            (Phase::Handoff, 1, 2),
            (Phase::AfterPredicate, 1, 3),
            (Phase::Kernel, 1, 4),
            (Phase::StageCommit, 1, 5),
            (Phase::BetweenCases, 1, 5),
            (Phase::Kernel, 2, 6),
            (Phase::Handoff, 2, 7),
            (Phase::AfterPredicate, 2, 8),
            (Phase::Kernel, 2, 9),
            (Phase::PairCommit, 0, 10),
        ] {
            let err =
                run_pair_probed(&q, &mut |a, b, d| a == phase && b == case && d == k).unwrap_err();
            assert_eq!((err.code, err.kernels_started), ("R_CANCELLED", k));
        }
        let mut broken = cases.clone();
        broken[1].consumer[0].1 = Handle::dense([1, 1], vec![1e308]).unwrap();
        let err = run_pair(&p, &c, &e, &broken, &[], exact, &off).unwrap_err();
        assert_eq!(
            (err.code, err.stage, err.case, err.kernels_started),
            ("R4_GEMM_NONFINITE_OUTPUT", "consumer", 2, 10)
        );
        for ((name, h, v), (current_name, current)) in old.iter().zip(
            r.cases
                .iter()
                .flat_map(|case| case.producer.bindings().chain(case.consumer.bindings())),
        ) {
            assert_eq!(name, current_name);
            assert!(h.same_handle(current));
            assert_eq!(v, &words(current));
        }
        for ((name, h, v), (current_name, current)) in ingress.iter().zip(
            cases
                .iter()
                .flat_map(|case| case.producer.iter().chain(&case.consumer)),
        ) {
            assert_eq!(name, current_name);
            assert!(h.same_handle(current));
            assert_eq!(v, &words(current));
        }
        assert_eq!((p.identity(), c.identity()), id);
        public_results(&run_pair(&p, &c, &e, &cases, &[], exact, &off).unwrap());
        let parent = Handle::dense([2, 3], vec![1., 4., -0., 5., 3., 6.]).unwrap();
        let col = parent.column(2).unwrap();
        assert!(parent.shares_backing(&col));
        let pins = [parent, col];
        let tight = JobLimits {
            resident_bytes: 864,
            work: 1005602,
            payload_bytes: 19897,
            response_bytes: 0,
        };
        let r = run_pair(&p, &c, &e, &cases, &pins, tight, &off).unwrap();
        assert_eq!(r.receipt.accounted_numeric_backing_peak_bytes, 728);
        assert_eq!(r.receipt.combined_backing_bound, 864);
        assert_eq!(r.receipt.combined_work_bound, 1005602);
        assert_eq!(
            run_pair(
                &p,
                &c,
                &e,
                &cases,
                &pins,
                JobLimits {
                    resident_bytes: 863,
                    ..tight
                },
                &off
            )
            .unwrap_err()
            .kernels_started,
            0
        );
        let limits = JobLimits {
            resident_bytes: 816,
            work: 1005546,
            payload_bytes: 28649,
            response_bytes: 8800,
        };
        let req = EvidenceRequest {
            names: n.clone(),
            limits,
        };
        let record = run_pair_evidence(&p, &c, &e, &cases, &[], &req, &off).unwrap();
        assert!(record.len() <= 8800);
        let q = PairRequest {
            p: &p,
            c: &c,
            edge: &e,
            cases: &cases,
            pins: &[],
            limits,
            evidence: Some(&n),
        };
        let r = run_pair_probed(&q, &mut |_, _, _| false).unwrap();
        let mut count = 0;
        let err = serialize_pair(&q, &r, &mut |phase, _, _| {
            if phase == Phase::Serialize {
                count += 1;
            }
            count >= 3
        })
        .unwrap_err();
        assert_eq!((err.code, err.kernels_started), ("R_CANCELLED", 10));
        for lim in [
            JobLimits {
                payload_bytes: 28648,
                ..limits
            },
            JobLimits {
                response_bytes: 8799,
                ..limits
            },
        ] {
            let request = EvidenceRequest {
                names: n.clone(),
                limits: lim,
            };
            assert_eq!(
                run_pair_evidence(&p, &c, &e, &cases, &[], &request, &off)
                    .unwrap_err()
                    .kernels_started,
                0
            );
        }
    }
    #[test]
    fn runtime_a03b_declared_guards_bad_second_and_renamed_edge() {
        let (p, mut c, e, cases, _) = fixture();
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        let mut wrong = cases.clone();
        let dup = wrong[0].producer[0].clone();
        wrong[1].producer.push(dup);
        let err = run_pair(&p, &c, &e, &wrong, &[], l, &off).unwrap_err();
        assert_eq!(
            (err.code, err.case, err.kernels_started),
            ("R_A03B_NAME", 2, 0)
        );
        assert_eq!(
            run_pair(
                &p,
                &c,
                &Edge {
                    from: "X".into(),
                    to: "B".into()
                },
                &cases,
                &[],
                l,
                &off
            )
            .unwrap_err()
            .code,
            "R_A03B_EDGE"
        );
        let saved = c.specs[0].clone();
        c.specs[0].kind = InputKind::Dense {
            max_backing_bytes: 8,
            allow_column: false,
        };
        c.seal = c.fingerprint();
        assert_eq!(
            run_pair(&p, &c, &e, &cases, &[], l, &off)
                .unwrap_err()
                .kernels_started,
            0
        );
        c.specs[0] = saved;
        c.seal = c.fingerprint();
        let mut spare = Vec::with_capacity(2);
        spare.push(1.);
        assert_eq!(
            Handle::dense([1, 1], spare).unwrap_err().code,
            "R_A03B_LAYOUT"
        );
        assert_eq!(
            Handle::dense([1, 1], vec![f64::NAN]).unwrap_err().code,
            "R_A03B_NONFINITE"
        );
        assert_eq!(
            Handle::coo([3, 3], vec![[0, 1, 1f64.to_bits()]])
                .unwrap_err()
                .code,
            "R_A03B_STRUCTURE"
        );
        let ren = HostPlan::compile(
            PlanKind::Branch,
            &C.replace("B", "Q").replace("P", "K"),
            &[
                InputSpec::dense("Q", [3, 1], 24, false),
                InputSpec::dense("K", [1, 1], 8, false),
            ],
        )
        .unwrap();
        let mut renamed = cases.clone();
        for case in &mut renamed {
            case.consumer[0].0 = "K".into();
        }
        let r = run_pair(
            &p,
            &ren,
            &Edge {
                from: "Y".into(),
                to: "Q".into(),
            },
            &renamed,
            &[],
            l,
            &off,
        )
        .unwrap();
        assert!(
            r.cases[0]
                .producer
                .get("Y")
                .unwrap()
                .same_handle(r.cases[0].consumer.get("Q").unwrap())
        );
        assert_eq!(
            r.cases[1].consumer.get("D").unwrap().as_f64().unwrap(),
            &[42., 21., -12.]
        );
    }
    #[test]
    fn runtime_a03b_evidence_roles_refuse_unrelated_dense() {
        let (p, c, e, cases, n) = fixture();
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        for wrong in [
            EvidenceNames {
                scalar: "B".into(),
                ..n.clone()
            },
            EvidenceNames {
                gemm: "B".into(),
                ..n.clone()
            },
            EvidenceNames {
                cow: "Alias".into(),
                ..n.clone()
            },
        ] {
            let err = run_pair_evidence(
                &p,
                &c,
                &e,
                &cases,
                &[],
                &EvidenceRequest {
                    names: wrong,
                    limits: l,
                },
                &off,
            )
            .unwrap_err();
            assert_eq!((err.code, err.kernels_started), ("R_A03B_EDGE", 0));
        }
        let wrong_source = "Alias=B; if lt(P,0); C=cow_set_f64(B,1,1,-0); else; C=cow_set_f64(B,2,1,7); end; Spare=gemm_f64(C,P); D=[1;2;3];";
        let wrong = HostPlan::compile(
            PlanKind::Branch,
            wrong_source,
            &[
                InputSpec::dense("B", [3, 1], 24, false),
                InputSpec::dense("P", [1, 1], 8, false),
            ],
        )
        .unwrap();
        assert!(run_pair(&p, &wrong, &e, &cases, &[], l, &off).is_ok());
        let err = run_pair_evidence(
            &p,
            &wrong,
            &e,
            &cases,
            &[],
            &EvidenceRequest {
                names: n,
                limits: l,
            },
            &off,
        )
        .unwrap_err();
        assert_eq!((err.code, err.kernels_started), ("R_A03B_EDGE", 0));
    }
    #[test]
    fn runtime_a03b_standalone_host_validation_work() {
        let (_, c, _, cases, _) = fixture();
        let input = vec![
            ("B".into(), Handle::dense([3, 1], vec![1., 2., 3.]).unwrap()),
            cases[0].consumer[0].clone(),
        ];
        let Engine::Branch(plan) = &c.body else {
            panic!("branch plan")
        };
        let a = native_branch::admit_declared(
            plan,
            &sig(&c.guards),
            &caps(&c.guards),
            ViewLimits::default(),
        )
        .unwrap();
        let binder = c
            .guards
            .values()
            .try_fold(0u64, |acc, g| add(acc, binding_cost(g.d)?))
            .unwrap();
        let w = a.estimate.work + binder;
        let off = AtomicBool::new(false);
        let l = JobLimits {
            work: w,
            ..JobLimits::default()
        };
        let r = execute_stage(&c, &input, l, &off).unwrap();
        assert_eq!(r.get("D").unwrap().as_f64().unwrap(), &[0., -4., -6.]);
        assert!(r.retained.is_empty());
        assert_eq!(
            execute_stage(&c, &input, JobLimits { work: w - 1, ..l }, &off)
                .unwrap_err()
                .kernels_started,
            0
        );
        assert_eq!(
            execute_stage(
                &c,
                &input,
                JobLimits {
                    work: binder - 1,
                    ..l
                },
                &off
            )
            .unwrap_err()
            .code,
            "R_A03B_WORK_LIMIT"
        );
    }
}

mod repeat;
pub use repeat::{RepeatError, RepeatPlan, RepeatReceipt, RepeatResult, execute_repeat};

mod functions;
pub use functions::{
    FunctionError, FunctionPlan, FunctionReceipt, FunctionResult, execute_functions,
};

#[cfg(any(
    all(test, feature = "runtime-foundation-experimental"),
    feature = "runtime-mixed-host-experimental"
))]
mod mixed;

#[cfg(feature = "runtime-mixed-host-experimental")]
pub mod mixed_v1 {
    pub use super::mixed::api::*;
}

#[cfg(feature = "runtime-mixed-csc-experimental")]
mod canonical_csc;

#[cfg(feature = "runtime-mixed-csc-experimental")]
pub mod mixed_csc_v1 {
    pub use super::canonical_csc::MixedCscInputSpecV1;
    pub use super::mixed::api::csc::*;
    pub use super::mixed::api::{
        MixedCompileQuoteV1, MixedDefinitionV1, MixedDiagnosticV1, MixedJobLimitsV1,
        MixedJobQuoteV1, MixedPhaseV1, MixedPieceV1, MixedPriceV1, MixedProgressV1, MixedReceiptV1,
        MixedSequenceV1, MixedSourceLocationV1, MixedStageV1, MixedStorageV1,
    };
}

#[cfg(feature = "runtime-mixed-array-experimental")]
mod array_value;
#[cfg(feature = "runtime-mixed-array-experimental")]
pub mod mixed_array_v1 {
    pub use super::array_value::{DenseArrayDescriptorV1, MixedValueSpecV1};
    pub use super::mixed::api::array::*;
    pub use super::mixed::api::{
        MixedCompileQuoteV1, MixedDefinitionV1, MixedDiagnosticV1, MixedJobLimitsV1,
        MixedJobQuoteV1, MixedPhaseV1, MixedPieceV1, MixedPriceV1, MixedProgressV1, MixedReceiptV1,
        MixedSequenceV1, MixedSourceLocationV1, MixedStageV1, MixedStorageV1,
    };
}

#[cfg(feature = "runtime-factor-experimental")]
pub mod factor_v1;

#[cfg(feature = "runtime-qr-experimental")]
mod factor_native;
#[cfg(feature = "runtime-qr-experimental")]
pub mod qr_v1;

#[cfg(feature = "runtime-cholesky-experimental")]
pub mod chol_v1;

#[cfg(feature = "runtime-condition-experimental")]
pub mod condition_v1;
#[cfg(feature = "runtime-factor-dispatch-experimental")]
pub mod decomposition_v1;

#[cfg(feature = "runtime-sparse-symbolic-experimental")]
pub mod sparse_symbolic_v1;

#[cfg(feature = "runtime-sparse-llt-experimental")]
pub mod sparse_llt_v1;

#[cfg(feature = "runtime-scalable-value-experimental")]
#[path = "host/native_dense.rs"]
pub mod native_dense_v1;

#[cfg(feature = "runtime-scalable-value-experimental")]
#[path = "host/native_array.rs"]
pub mod native_array_v1;
