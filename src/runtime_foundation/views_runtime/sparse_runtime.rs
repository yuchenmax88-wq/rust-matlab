//! Version-6 typed native sparse replay, integrated into the shared verified VM.
use super::*;
use crate::value_foundation::Coo;
pub(super) const CAP: u64 = 8 * 1024 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Budget {
    pub backing: u64,
    pub work: u64,
    pub payload: u64,
    pub(super) response: u64,
    m: u64,
    n: u64,
    k: u64,
    u: u64,
    len: u64,
    comparisons: u64,
}
impl Budget {
    pub fn new(d: Desc, source_len: usize, l: Limits, cap: u64) -> R<Self> {
        if d.kind != Kind::CooF64 || d.shape.axes().len() != 2 {
            return Err(err("R_A02_INPUT_TYPE", ROOT));
        }
        let (m, n) = d.dims();
        let k = d.nnz;
        let u = k.min(d.shape.logical());
        if m == 0 || n == 0 || m > 100000 || n > 100000 || k > 100000 {
            return Err(err("R_A02_INPUT_TYPE", ROOT));
        }
        let add = |a, b| checked_add(a, b, ROOT);
        let mul = |a, b| checked_mul(a, b, ROOT);
        let len = add(40, add(mul(24, k)?, mul(8, n)?)?)?;
        let backing = add(
            add(len - 40, mul(8, n + 1)?)?,
            add(mul(16, u)?, add(mul(4, k)?, mul(16, m)?)?)?,
        )?;
        let lg = u64::from(64 - k.leading_zeros());
        let comparisons = mul(4, mul(k + 1, lg + 1)?)?;
        let one = add(
            add(mul(8, comparisons)?, mul(32, k + 1)?)?,
            add(mul(24, m + n + 1)?, mul(64, u + 1)?)?,
        )?;
        let work = add(
            add(1_000_000, mul(32, source_len as u64)?)?,
            add(mul(2, one)?, mul(4, len)?)?,
        )?;
        let response = add(
            add(mul(19, m)?, 16384)?,
            if m <= 32 && n <= 32 {
                mul(128, n + 1 + u)?
            } else {
                0
            },
        )?;
        let payload = add(backing, response)?;
        if backing > cap.min(CAP) {
            return Err(err("R_A02_BACKING_LIMIT", ROOT));
        }
        if work > l.work {
            return Err(err("R_A02_WORK_LIMIT", ROOT));
        }
        if response > 2 * 1024 * 1024 {
            return Err(err("R5_RESPONSE_RESOURCE", ROOT));
        }
        if payload > l.payload {
            return Err(err("R_A02_PAYLOAD_LIMIT", ROOT));
        }
        d.quote(l.value, ROOT)?;
        csc_quote(d.shape, u, l.value).map_err(|_| err("R_A02_PAYLOAD_LIMIT", ROOT))?;
        dense_desc(n, 1, l.value, ROOT)?;
        dense_desc(m, 1, l.value, ROOT)?;
        Ok(Self {
            backing,
            work,
            payload,
            response,
            m,
            n,
            k,
            u,
            len,
            comparisons,
        })
    }
}
pub(in crate::runtime_foundation) fn pair_estimate(
    d: Desc,
    source_len: usize,
    l: Limits,
) -> R<Estimate> {
    let b = Budget::new(d, source_len, l, CAP)?;
    Ok(Estimate {
        work: b.work,
        payload: b.payload,
    })
}
fn guard_pair(t: Desc, x: Desc) -> Vec<InputGuard> {
    vec![
        InputGuard {
            name: "T".into(),
            desc: t,
            backing: None,
        },
        InputGuard {
            name: "X".into(),
            desc: x,
            backing: None,
        },
    ]
}
pub(super) fn actual_guards(base: &Session, l: Limits) -> R<Vec<InputGuard>> {
    let bad = || err("R_A02_REBIND_SIGNATURE", ROOT);
    let t = base.bindings.get("T").ok_or_else(bad)?;
    let x = base.bindings.get("X").ok_or_else(bad)?;
    let Value::SparseCoo(c) = t.as_ref() else {
        return Err(bad());
    };
    let td = desc(t, ROOT)?;
    let xd = desc(x, ROOT)?;
    if c.triples.len() != c.triples.capacity()
        || xd.kind != Kind::DenseF64
        || x.dense_backing_info(l.value).map_err(|_| bad())?.capacity != 8 * xd.shape.logical()
    {
        return Err(bad());
    }
    let [m, n] = td.shape.axes() else {
        return Err(bad());
    };
    if c.triples.iter().any(|t| {
        t[0] == 0 || t[0] > *m || t[1] == 0 || t[1] > *n || !f64::from_bits(t[2]).is_finite()
    }) {
        return Err(bad());
    }
    Ok(guard_pair(td, xd))
}
pub(super) fn compile_pair(source: &str, t: Desc, l: ViewLimits) -> R<ViewPlan> {
    let x = dense_desc(t.dims().1, 1, l.legacy.value, ROOT)?;
    let guards = guard_pair(t, x);
    let linear = compile_signature_version(source, signatures(&guards), l.legacy, 6)?;
    Ok(finish_view_plan(6, linear, guards))
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Event {
    reserve: bool,
    buffer: usize,
    bytes: u64,
    live: u64,
}
#[cfg(feature = "runtime-foundation-experimental")]
const NAMES: [&str; 7] = ["coo", "x", "csc_ptr", "csc_row", "csc_values", "order", "y"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Trace {
    caps: [u64; 7],
    events: [Event; 14],
    used: usize,
    live: u64,
    pub(super) peak: u64,
    held: u64,
    bound: u64,
    comparisons: u64,
    comparison_bound: u64,
    terms: u64,
    triplets: u64,
    ptr_words: u64,
    row_words: u64,
    value_words: u64,
    x_words: u64,
    ctor: usize,
    apply: usize,
    dense_square_allocations: usize,
    largest_dense_request_elements: u64,
}
impl Trace {
    fn new(held: u64, bound: u64) -> Self {
        Self {
            caps: [0; 7],
            events: [Event::default(); 14],
            used: 0,
            live: held,
            peak: held,
            held,
            bound,
            comparisons: 0,
            comparison_bound: 0,
            terms: 0,
            triplets: 0,
            ptr_words: 0,
            row_words: 0,
            value_words: 0,
            x_words: 0,
            ctor: 0,
            apply: 0,
            dense_square_allocations: 0,
            largest_dense_request_elements: 0,
        }
    }
    fn event(&mut self, reserve: bool, buffer: usize, bytes: u64) -> R<()> {
        let s = ROOT;
        if reserve {
            self.caps[buffer] = bytes;
            self.live = checked_add(self.live, bytes, s)?;
            if self.live > self.bound {
                return Err(err("R_A02_BACKING_LIMIT", s));
            }
            self.peak = self.peak.max(self.live);
        } else {
            self.live = self
                .live
                .checked_sub(bytes)
                .ok_or(err("R_A02_BACKING_LIMIT", s))?;
        }
        *self
            .events
            .get_mut(self.used)
            .ok_or(err("R_A02_BACKING_LIMIT", s))? = Event {
            reserve,
            buffer,
            bytes,
            live: self.live,
        };
        self.used += 1;
        Ok(())
    }
    fn release(&mut self, buffer: usize) -> R<()> {
        self.event(false, buffer, self.caps[buffer])
    }
    fn reserve<T>(&mut self, buffer: usize, n: usize) -> R<Vec<T>> {
        let bytes = (n as u64)
            .checked_mul(std::mem::size_of::<T>() as u64)
            .ok_or(err("R_RESOURCE_OVERFLOW", ROOT))?;
        if checked_add(self.live, bytes, ROOT)? > self.bound {
            return Err(err("R_A02_BACKING_LIMIT", ROOT));
        }
        let v = exact_vec(n)?;
        self.event(
            true,
            buffer,
            (v.capacity() * std::mem::size_of::<T>()) as u64,
        )?;
        Ok(v)
    }
}
fn exact_vec<T>(n: usize) -> R<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(n)
        .map_err(|_| err("R_A02_ALLOCATION", ROOT))?;
    if v.capacity() != n {
        return Err(err("R_A02_BACKING_LIMIT", ROOT));
    }
    Ok(v)
}
/// Unique numeric backing retained by other session bindings. T and X are
/// already charged by the normal input trace; aliases and dense views share.
pub(super) fn retained_prior_capacity(base: &Session, l: Limits) -> R<u64> {
    if base.bindings.len() > 128 {
        return Err(err("R_BINDINGS", ROOT));
    }
    let t = base
        .bindings
        .get("T")
        .ok_or(err("R_A02_REBIND_SIGNATURE", ROOT))?;
    let x = base
        .bindings
        .get("X")
        .ok_or(err("R_A02_REBIND_SIGNATURE", ROOT))?;
    let mut seen = vec![t, x];
    let mut total = 0_u64;
    for value in base.bindings.values() {
        if seen
            .iter()
            .any(|v| Arc::ptr_eq(v, value) || v.shares_dense_backing(value))
        {
            continue;
        }
        let bytes = match value.as_ref() {
            Value::Dense(_) | Value::DenseView(_) => {
                value
                    .dense_backing_info(l.value)
                    .map_err(|_| err("R_A02_BACKING_LIMIT", ROOT))?
                    .capacity
            }
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Value::TrackedCsc(..)
            | Value::TrackedLu(..)
            | Value::TrackedDenseLu(..)
            | Value::TrackedDenseChol(..)
            | Value::TrackedDenseQr(..)
            | Value::TrackedDenseQrRanked(..)
            | Value::TrackedDenseQrCod(..)
            | Value::TrackedQrResult(..) => {
                return Err(err("R_A02_INPUT_TYPE", ROOT));
            }
            Value::SparseCoo(v) => checked_mul(v.triples.capacity() as u64, 24, ROOT)?,
            Value::SparseCsc(v) => v
                .native_capacities()
                .into_iter()
                .try_fold(0_u64, |a, b| checked_add(a, b, ROOT))?,
        };
        total = checked_add(total, bytes, ROOT)?;
        seen.push(value);
    }
    Ok(total)
}
pub(super) fn trace_inputs(base: &Session, held: u64, bound: u64, l: Limits) -> R<Trace> {
    let mut tr = Trace::new(held, bound);
    let Value::SparseCoo(t) = base.bindings["T"].as_ref() else {
        return Err(err("R_A02_INPUT_TYPE", ROOT));
    };
    tr.event(true, 0, (t.triples.capacity() * 24) as u64)?;
    tr.event(
        true,
        1,
        base.bindings["X"]
            .dense_backing_info(l.value)
            .map_err(|_| err("R_A02_INPUT_TYPE", ROOT))?
            .capacity,
    )?;
    tr.triplets = t.triples.len() as u64;
    tr.x_words = base.bindings["X"].shape().logical();
    let k = tr.triplets;
    tr.comparison_bound = 4 * (k + 1) * (u64::from(64 - k.leading_zeros()) + 1);
    Ok(tr)
}
pub(super) fn observe_sparse(
    tr: &mut Trace,
    ins: &Inst,
    value: &Value,
    l: Limits,
    s: Span,
) -> R<()> {
    if matches!(ins.op, Op::Input(1) | Op::NativeSpmv(..)) {
        let shape = value.shape();
        let [m, n] = shape.axes() else {
            return Err(err("R_A02_BACKING_LIMIT", s));
        };
        tr.largest_dense_request_elements = tr.largest_dense_request_elements.max(shape.logical());
        if *m == *n && *m > 1 {
            tr.dense_square_allocations += 1;
        }
    }
    match (&ins.op, value) {
        (Op::Input(0), Value::SparseCoo(t)) if (t.triples.capacity() * 24) as u64 == tr.caps[0] => {
            Ok(())
        }
        (Op::Input(1), Value::Dense(_))
            if value
                .dense_backing_info(l.value)
                .is_ok_and(|b| b.capacity == tr.caps[1]) =>
        {
            Ok(())
        }
        (Op::NativeCoo(_), Value::SparseCsc(c)) if c.native_capacities() == tr.caps[2..5] => Ok(()),
        (Op::NativeSpmv(..), Value::Dense(_))
            if value
                .dense_backing_info(l.value)
                .is_ok_and(|b| b.capacity == tr.caps[6]) =>
        {
            Ok(())
        }
        _ => Err(err("R_A02_BACKING_LIMIT", s)),
    }
}
fn sift(order: &mut [u32], mut p: usize, end: usize, t: &[[u64; 3]], tr: &mut Trace) -> R<()> {
    let mut less = |a: u32, b: u32| -> R<bool> {
        tr.comparisons += 1;
        if tr.comparisons > tr.comparison_bound {
            return Err(err("R_A02_WORK_LIMIT", ROOT));
        }
        let key = |i: u32| {
            let v = t[i as usize];
            (v[1], v[0], i)
        };
        Ok(key(a) < key(b))
    };
    while p < end / 2 {
        let mut child = p * 2 + 1;
        if child + 1 < end && less(order[child], order[child + 1])? {
            child += 1;
        }
        if !less(order[p], order[child])? {
            break;
        }
        order.swap(p, child);
        p = child;
    }
    Ok(())
}
impl EvalState {
    pub(in crate::runtime_foundation) fn native_coo(
        &mut self,
        t: &Value,
        l: Limits,
        s: Span,
    ) -> R<Value> {
        let tr = self.sparse.as_mut().ok_or(err("R_PLAN_PROFILE", s))?;
        let Value::SparseCoo(t) = t else {
            return Err(err("R_A02_INPUT_TYPE", s));
        };
        tr.ctor += 1;
        let [_, cols] = t.shape.axes() else {
            return Err(err("R_A02_INPUT_TYPE", s));
        };
        let n = *cols as usize;
        let k = t.triples.len();
        let u = k.min(t.shape.logical() as usize);
        let mut order = tr.reserve::<u32>(5, k)?;
        order.extend(0..k as u32);
        for p in (0..k / 2).rev() {
            sift(&mut order, p, k, &t.triples, tr)?;
        }
        for e in (1..k).rev() {
            order.swap(0, e);
            sift(&mut order, 0, e, &t.triples, tr)?;
        }
        let mut ptr = tr.reserve::<u64>(2, n + 1)?;
        let mut row = tr.reserve::<u64>(3, u)?;
        let mut raw = tr.reserve::<u8>(4, 8 * u)?;
        ptr.push(0);
        let mut i = 0;
        for col in 1..=n as u64 {
            while i < k && t.triples[order[i] as usize][1] == col {
                let r = t.triples[order[i] as usize][0];
                let mut sum = 0.0;
                while i < k {
                    let v = t.triples[order[i] as usize];
                    if v[0] != r || v[1] != col {
                        break;
                    }
                    sum += f64::from_bits(v[2]);
                    if !sum.is_finite() {
                        return Err(err("R_A02_DUPLICATE_OVERFLOW", s));
                    }
                    i += 1;
                }
                if sum != 0.0 {
                    if row.len() >= u {
                        return Err(err("R_A02_CSC_STRUCTURE", s));
                    }
                    row.push(r - 1);
                    raw.extend_from_slice(&sum.to_le_bytes());
                }
            }
            ptr.push(row.len() as u64);
        }
        if i != k {
            return Err(err("R_A02_CSC_STRUCTURE", s));
        }
        drop(order);
        tr.release(5)?;
        let c = Csc::from_owned_sum_drop(t.shape, ptr, row, raw, l.value)
            .map_err(|_| err("R_A02_CSC_STRUCTURE", s))?;
        let (p, r, v) = c.native_buffers();
        tr.ptr_words = p.len() as u64;
        tr.row_words = r.len() as u64;
        tr.value_words = (v.len() / 8) as u64;
        Ok(Value::SparseCsc(c))
    }
    #[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)]    pub(in crate::runtime_foundation) fn native_spmv(
        &mut self,
        a: &Value,
        x: &Value,
        l: Limits,
        s: Span, #[cfg(feature = "runtime-mixed-csc-experimental")] proof:Option<ProvenSpmv<'_>>,
    ) -> R<Value> { #[cfg(feature = "runtime-mixed-csc-experimental")] let mut route=SpmvRoute::begin(a,self.sparse.as_mut(),proof,s)?; #[cfg(not(feature = "runtime-mixed-csc-experimental"))]
        let tr = self.sparse.as_mut().ok_or(err("R_PLAN_PROFILE", s))?;
        let Value::SparseCsc(a) = a else {
            return Err(err("R_A02_SPMV_SHAPE", s));
        }; #[cfg(not(feature = "runtime-mixed-csc-experimental"))] {
        tr.apply += 1;
        a.validate_sum_drop(l.value)
            .map_err(|_| err("R_A02_CSC_STRUCTURE", s))?; } #[cfg(feature = "runtime-mixed-csc-experimental")] route.validate(a,l,s)?;
        let shape = a.shape();
        let [m, n] = shape.axes() else {
            return Err(err("R_A02_SPMV_SHAPE", s));
        }; #[cfg(not(feature = "runtime-mixed-csc-experimental"))]
        let x = x
            .dense_canonical_f64(l.value, tr.caps[1])
            .map_err(|_| err("R_A02_SPMV_SHAPE", s))?; #[cfg(feature = "runtime-mixed-csc-experimental")] let x=route.rhs(x,l,s)?;
        if x.len() != *n as usize {
            return Err(err("R_A02_SPMV_SHAPE", s));
        } #[cfg(not(feature = "runtime-mixed-csc-experimental"))]
        let mut y = tr.reserve::<f64>(6, *m as usize)?; #[cfg(feature = "runtime-mixed-csc-experimental")] let mut y=route.reserve(*m as usize,s)?;
        y.resize(*m as usize, 0.); #[cfg(feature = "runtime-mixed-csc-experimental")] route.traversal_started();
        let (p, r, v) = a.native_buffers();
        for (j, &xj) in x.iter().enumerate() {
            for i in p[j] as usize..p[j + 1] as usize {
                let prod = f64::from_le_bytes(v[8 * i..8 * i + 8].try_into().unwrap()) * xj;
                if !prod.is_finite() {
                    return Err(err("R_A02_SPMV_OVERFLOW", s));
                }
                let w = &mut y[r[i] as usize];
                *w += prod;
                if !w.is_finite() {
                    return Err(err("R_A02_SPMV_OVERFLOW", s));
                } #[cfg(not(feature = "runtime-mixed-csc-experimental"))] {
                tr.terms += 1;
                if tr.terms > tr.row_words {
                    return Err(err("R_A02_WORK_LIMIT", s));
                } } #[cfg(feature = "runtime-mixed-csc-experimental")] route.term(s)?;
            }
        } #[cfg(not(feature = "runtime-mixed-csc-experimental"))] {
        Value::from_owned_dense_f64(
            Shape::new(&[*m, 1], l.value).map_err(|_| err("R_A02_SPMV_SHAPE", s))?,
            y,
            l.value,
        )
        .map_err(|_| err("R_A02_ALLOCATION", s)) } #[cfg(feature = "runtime-mixed-csc-experimental")] { route.adopt(*m,y,x,l,s) }
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
mod api {
    use super::*;
    use crate::content_digest::{StreamSha, sha256_direct, sha256_f64_le};
    use crate::runtime_experimental::SparseDiagnostic as D;
    use std::{
        fmt::{self, Write},
        fs::{self, File},
        io::{Read, Seek, SeekFrom},
        path::Path,
        time::SystemTime,
    };
    type O<T> = Result<T, D>;
    fn fail(
        code: &'static str,
        stage: &'static str,
        case: usize,
        offset: Option<u64>,
        prior: usize,
    ) -> D {
        D {
            code,
            stage,
            case,
            input_offset: offset,
            start: 0,
            end: 0,
            kernels_started: prior,
            case_kernels_started: 0,
        }
    }
    fn mapped(f: Failure, stage: &'static str, case: usize, prior: usize) -> D {
        D {
            code: f.kind,
            stage: match f.kind {
                "R_CANCELLED" => "cancel",
                "R_A02_DUPLICATE_OVERFLOW" | "R_A02_CSC_STRUCTURE" => "assemble",
                "R_A02_SPMV_OVERFLOW" => "apply",
                "R_A02_ALLOCATION"
                | "R_A02_BACKING_LIMIT"
                | "R_A02_WORK_LIMIT"
                | "R_A02_PAYLOAD_LIMIT"
                | "R_RESOURCE_OVERFLOW" => "resource",
                _ => stage,
            },
            case,
            input_offset: None,
            start: f.span.start,
            end: f.span.end,
            kernels_started: prior + f.kernels_started,
            case_kernels_started: f.kernels_started,
        }
    }
    #[derive(PartialEq, Eq, Clone, Copy)]
    struct Header {
        raw: [u8; 40],
        m: u64,
        n: u64,
        k: u64,
        len: u64,
    }
    fn word(b: &[u8]) -> u64 {
        u64::from_le_bytes(b.try_into().unwrap())
    }
    impl Header {
        fn parse(raw: [u8; 40], case: usize) -> O<Self> {
            let bad = |code, at| fail(code, "header", case, Some(at), 0);
            if &raw[..8] != b"NVCOO1\0\0" {
                return Err(bad("R_A02_INPUT_MAGIC", 0));
            }
            let m = word(&raw[8..16]);
            let n = word(&raw[16..24]);
            let k = word(&raw[24..32]);
            let nx = word(&raw[32..]);
            if !(1..=100000).contains(&m) {
                return Err(bad("R_A02_INPUT_SHAPE", 8));
            }
            if !(1..=100000).contains(&n) {
                return Err(bad("R_A02_INPUT_SHAPE", 16));
            }
            if k > 100000 {
                return Err(bad("R_A02_INPUT_COUNT", 24));
            }
            if nx != n {
                return Err(bad("R_A02_INPUT_SHAPE", 32));
            }
            let len = 40 + 24 * k + 8 * n;
            Ok(Self { raw, m, n, k, len })
        }
    }
    struct Carrier {
        file: File,
        head: Header,
        modified: Option<SystemTime>,
        digest: [u8; 32],
        case: usize,
    }
    impl Carrier {
        fn open(path: &Path, case: usize) -> O<Self> {
            let io = || fail("R_A02_INPUT_IO", "header", case, None, 0);
            if !fs::symlink_metadata(path).map_err(|_| io())?.is_file() {
                return Err(io());
            }
            let mut file = File::open(path).map_err(|_| io())?;
            let meta = file.metadata().map_err(|_| io())?;
            if !meta.is_file() {
                return Err(io());
            }
            let mut raw = [0; 40];
            read(&mut file, &mut raw, case, 0, "header")?;
            let head = Header::parse(raw, case)?;
            if meta.len() != head.len {
                return Err(fail("R_A02_INPUT_LENGTH", "length", case, None, 0));
            }
            Ok(Self {
                file,
                head,
                modified: meta.modified().ok(),
                digest: [0; 32],
                case,
            })
        }
        fn metadata(&self, prior: usize, stage: &'static str) -> O<()> {
            let m = self
                .file
                .metadata()
                .map_err(|_| fail("R_A02_INPUT_IO", stage, self.case, None, prior))?;
            if m.len() != self.head.len {
                return Err(fail("R_A02_INPUT_LENGTH", "length", self.case, None, prior));
            }
            if !m.is_file() || m.modified().ok() != self.modified {
                return Err(fail(
                    "R_A02_INPUT_CHANGED",
                    "validation",
                    self.case,
                    None,
                    prior,
                ));
            }
            Ok(())
        }
        fn rewind_header(&mut self, prior: usize, stage: &'static str) -> O<StreamSha> {
            self.metadata(prior, stage)?;
            self.file
                .seek(SeekFrom::Start(0))
                .map_err(|_| fail("R_A02_INPUT_IO", stage, self.case, None, prior))?;
            let mut raw = [0; 40];
            read(&mut self.file, &mut raw, self.case, prior, stage)?;
            if raw != self.head.raw {
                return Err(fail(
                    "R_A02_INPUT_CHANGED",
                    "validation",
                    self.case,
                    None,
                    prior,
                ));
            }
            let mut h = StreamSha::new();
            h.update(&raw).expect("bounded header");
            Ok(h)
        }
        fn eof(&mut self, prior: usize, stage: &'static str) -> O<()> {
            let mut extra = [0; 1];
            if self
                .file
                .read(&mut extra)
                .map_err(|_| fail("R_A02_INPUT_IO", stage, self.case, None, prior))?
                != 0
            {
                return Err(fail("R_A02_INPUT_LENGTH", "length", self.case, None, prior));
            }
            self.metadata(prior, stage)
        }
        fn hash_preflight(&mut self) -> O<()> {
            let mut h = self.rewind_header(0, "header")?;
            let mut buf = [0u8; 4096];
            let mut remain = self.head.len - 40;
            while remain > 0 {
                let n = remain.min(buf.len() as u64) as usize;
                read(&mut self.file, &mut buf[..n], self.case, 0, "header")?;
                h.update(&buf[..n]).expect("bounded input");
                remain -= n as u64;
            }
            self.eof(0, "header")?;
            self.digest = h.finish();
            Ok(())
        }
        fn load(&mut self, b: Budget, l: Limits, prior: usize) -> O<Session> {
            let mut hash = self.rewind_header(prior, "validation")?;
            let mut coo = exact_vec::<[u64; 3]>(b.k as usize)
                .map_err(|f| mapped(f, "resource", self.case, prior))?;
            let mut x = exact_vec::<f64>(b.n as usize)
                .map_err(|f| mapped(f, "resource", self.case, prior))?;
            let mut invalid = None;
            let mut flag = |code, offset| {
                if invalid.is_none() {
                    invalid = Some(fail(code, "validation", self.case, Some(offset), prior))
                }
            };
            let mut raw = [0; 24];
            for i in 0..b.k {
                read(&mut self.file, &mut raw, self.case, prior, "validation")?;
                hash.update(&raw).expect("bounded input");
                let row = word(&raw[..8]);
                let col = word(&raw[8..16]);
                let v = word(&raw[16..]);
                let off = 40 + 24 * i;
                if row == 0 || row > b.m {
                    flag("R_A02_TRIPLET_INDEX", off)
                } else if col == 0 || col > b.n {
                    flag("R_A02_TRIPLET_INDEX", off + 8)
                } else if !f64::from_bits(v).is_finite() {
                    flag("R_A02_NONFINITE_INPUT", off + 16)
                }
                coo.push([row, col, v]);
            }
            for i in 0..b.n {
                let mut w = [0; 8];
                read(&mut self.file, &mut w, self.case, prior, "validation")?;
                hash.update(&w).expect("bounded input");
                let v = f64::from_le_bytes(w);
                if !v.is_finite() {
                    flag("R_A02_NONFINITE_INPUT", 40 + 24 * b.k + 8 * i)
                }
                x.push(v);
            }
            self.eof(prior, "validation")?;
            if hash.finish() != self.digest {
                return Err(fail(
                    "R_A02_INPUT_CHANGED",
                    "validation",
                    self.case,
                    None,
                    prior,
                ));
            }
            if let Some(f) = invalid {
                return Err(f);
            }
            let invalid = || fail("R_A02_INPUT_TYPE", "validation", self.case, None, prior);
            let t = Coo::from_owned(
                Shape::new(&[b.m, b.n], l.value).map_err(|_| invalid())?,
                coo,
                l.value,
            )
            .map_err(|_| invalid())?;
            let x = Value::from_owned_dense_f64(
                Shape::new(&[b.n, 1], l.value).map_err(|_| invalid())?,
                x,
                l.value,
            )
            .map_err(|_| invalid())?;
            Ok(Session {
                bindings: BTreeMap::from([
                    ("T".into(), Arc::new(Value::SparseCoo(t))),
                    ("X".into(), Arc::new(x)),
                ]),
            })
        }
    }
    fn read(f: &mut File, buf: &mut [u8], case: usize, prior: usize, stage: &'static str) -> O<()> {
        f.read_exact(buf).map_err(|e| {
            if e.kind() == std::io::ErrorKind::UnexpectedEof {
                fail("R_A02_INPUT_LENGTH", "length", case, None, prior)
            } else {
                fail("R_A02_INPUT_IO", stage, case, None, prior)
            }
        })
    }
    #[derive(Clone, Copy)]
    struct Case {
        digest: [u8; 32],
        ptr_hash: [u8; 32],
        row_hash: [u8; 32],
        values_hash: [u8; 32],
        y_hash: [u8; 32],
        nnz: usize,
        ptr: [u64; 33],
        row: [u64; 1024],
        values: [u64; 1024],
        trace: Trace,
        kernels: usize,
        csr_adapter_builds: usize,
        case: usize,
    }
    fn sha_u64(xs: &[u64]) -> [u8; 32] {
        let mut h = StreamSha::new();
        for x in xs {
            h.update(&x.to_le_bytes()).expect("bounded words");
        }
        h.finish()
    }
    fn collect_case(
        base: Session,
        p: &ViewPlan,
        result: &str,
        c: &Carrier,
        r: ViewReceipt,
        b: Budget,
        keep: bool,
    ) -> O<(Case, Option<Arc<Value>>)> {
        let prior = 2 * (c.case - 1);
        let bad = || {
            fail(
                "R5_RESULT_ENCODING",
                "serialize",
                0,
                None,
                prior + r.legacy.kernels,
            )
        };
        let output = base.bindings.get(result).ok_or_else(bad)?.clone();
        let lanes = output
            .dense_canonical_f64(Policy::default(), 8 * b.m)
            .map_err(|_| bad())?;
        let sparse = base
            .bindings
            .values()
            .find_map(|v| {
                if let Value::SparseCsc(c) = v.as_ref() {
                    Some(c)
                } else {
                    None
                }
            })
            .ok_or_else(bad)?;
        let (ptr, row, values) = sparse.native_buffers();
        let mut trace = r.sparse.ok_or_else(bad)?;
        let mut info = Case {
            digest: c.digest,
            ptr_hash: sha_u64(ptr),
            row_hash: sha_u64(row),
            values_hash: sha256_direct(values),
            y_hash: sha256_f64_le(lanes).ok_or_else(bad)?,
            nnz: row.len(),
            ptr: [0; 33],
            row: [0; 1024],
            values: [0; 1024],
            trace,
            kernels: r.legacy.kernels,
            csr_adapter_builds: r.legacy.csr_adapter_builds,
            case: c.case,
        };
        if b.m <= 32 && b.n <= 32 {
            info.ptr[..ptr.len()].copy_from_slice(ptr);
            info.row[..row.len()].copy_from_slice(row);
            for (i, v) in values.as_chunks::<8>().0.iter().enumerate() {
                info.values[i] = u64::from_le_bytes(*v);
            }
        }
        for (name, i) in &p.linear.binds {
            if matches!(p.linear.inst[*i].op, Op::NativeSpmv(..))
                && !Arc::ptr_eq(&output, &base.bindings[name])
            {
                return Err(bad());
            }
        }
        drop(base);
        for id in [0, 1, 2, 3, 4] {
            trace.release(id).map_err(|_| bad())?;
        }
        let selected = if keep {
            Some(output)
        } else {
            drop(output);
            trace.release(6).map_err(|_| bad())?;
            None
        };
        info.trace = trace;
        Ok((info, selected))
    }
    struct Json {
        out: String,
        limit: usize,
    }
    impl Write for Json {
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
    fn hex(j: &mut Json, h: [u8; 32]) -> fmt::Result {
        for b in h {
            write!(j, "{b:02x}")?;
        }
        Ok(())
    }
    fn list(j: &mut Json, xs: &[u64], words: bool) -> fmt::Result {
        j.write_char('[')?;
        for (i, x) in xs.iter().enumerate() {
            if i != 0 {
                j.write_char(',')?;
            }
            if words {
                write!(j, "\"{x:016x}\"")?;
            } else {
                write!(j, "{x}")?;
            }
        }
        j.write_char(']')
    }
    fn case_json(j: &mut Json, c: &Case, b: Budget, seal: [u8; 32]) -> fmt::Result {
        write!(j, r#"{{"case":{},"plan_id":""#, c.case)?;
        hex(j, seal)?;
        for (name, hash) in [
            ("input_sha256", c.digest),
            ("col_ptr_le64_sha256", c.ptr_hash),
            ("row_idx_le64_sha256", c.row_hash),
            ("value_le64_sha256", c.values_hash),
            ("y_le64_sha256", c.y_hash),
        ] {
            write!(j, r#"","{name}":""#)?;
            hex(j, hash)?;
        }
        write!(
            j,
            r#"","input_bytes":{},"shape":[{},{}],"raw_count":{},"nnz":{},"output_shape":[{},1],"output_words":{}"#,
            b.len, b.m, b.n, b.k, c.nnz, b.m, b.m
        )?;
        if b.m <= 32 && b.n <= 32 {
            j.write_str(",\"col_ptr\":")?;
            list(j, &c.ptr[..b.n as usize + 1], false)?;
            j.write_str(",\"row_idx\":")?;
            list(j, &c.row[..c.nnz], false)?;
            j.write_str(",\"value_bits\":")?;
            list(j, &c.values[..c.nnz], true)?;
        }
        let tr = c.trace;
        write!(
            j,
            r#","receipt":{{"kernels_started":{},"constructor_calls":{},"apply_calls":{},"csr_adapter_builds":{},"dense_square_allocations":{},"product_terms":{}"#,
            c.kernels,
            tr.ctor,
            tr.apply,
            c.csr_adapter_builds,
            tr.dense_square_allocations,
            tr.terms
        )?;
        for (id, name) in NAMES.iter().enumerate() {
            let key = if id == 5 { "order" } else { *name };
            write!(j, r#","{key}_capacity_bytes":{}"#, tr.caps[id])?;
        }
        write!(
            j,
            r#","retained_selected_input_bytes":{},"sort_comparisons":{},"validated_triplets":{},"validated_ptr_words":{},"validated_row_words":{},"validated_value_words":{},"validated_x_words":{},"largest_individual_numeric_capacity_bytes":{},"largest_dense_request_elements":{},"actual_numeric_backing_peak_bytes":{},"allocation_trace":["#,
            tr.held,
            tr.comparisons,
            tr.triplets,
            tr.ptr_words,
            tr.row_words,
            tr.value_words,
            tr.x_words,
            tr.caps.iter().max().unwrap_or(&0),
            tr.largest_dense_request_elements,
            tr.peak
        )?;
        for (i, e) in tr.events[..tr.used].iter().enumerate() {
            if i != 0 {
                j.write_char(',')?
            }
            write!(
                j,
                r#"{{"event":"{}","buffer":"{}","capacity_bytes":{},"live_after_bytes":{}}}"#,
                if e.reserve { "reserve" } else { "release" },
                NAMES[e.buffer],
                e.bytes,
                e.live
            )?;
        }
        j.write_str("]}}")
    }
    fn serialize(
        p: &ViewPlan,
        b: Budget,
        limit: u64,
        (name, emit): (&str, usize),
        cases: [Case; 2],
        selected: &Value,
        (counts, mut probe): ((usize, usize), impl FnMut(usize) -> bool),
    ) -> O<String> {
        let bad = || fail("R5_RESPONSE_RESOURCE", "serialize", 0, None, 4);
        let canceled = || fail("R_CANCELLED", "cancel", 0, None, 4);
        if probe(0) {
            return Err(canceled());
        }
        let mut out = String::new();
        out.try_reserve_exact(b.response as usize)
            .map_err(|_| bad())?;
        if out.capacity() != b.response as usize {
            return Err(bad());
        }
        let capacity = out.capacity();
        let mut j = Json {
            out,
            limit: capacity,
        };
        let mut canceled_during = false;
        let mut write_record = || -> fmt::Result {
            j.write_str(r#"{"schema":1,"status":"computed","scope":"sparse-runtime-experimental","profile":"ordinary-f64-v1","plan_version":6,"plan":"sparse-replay-v1","source_sha256":""#)?;
            hex(&mut j, p.linear.source_digest)?;
            j.write_str(r#"","plan_id":""#)?;
            hex(&mut j, p.seal)?;
            write!(
                j,
                r#"","compile_count":{},"execute_count":{},"emit_case":{emit},"receipt":{{"sparse_bytes_limit":{limit},"sparse_backing_bound":{},"estimated_work":{},"estimated_payload":{},"response_bound_bytes":{},"actual_numeric_backing_peak_bytes":{},"response_capacity_bytes":{capacity},"kernels_started":{}}},"cases":["#,
                counts.0,
                counts.1,
                b.backing,
                b.work,
                b.payload,
                b.response,
                cases[0].trace.peak.max(cases[1].trace.peak),
                cases[0].kernels + cases[1].kernels
            )?;
            case_json(&mut j, &cases[0], b, p.seal)?;
            j.write_char(',')?;
            case_json(&mut j, &cases[1], b, p.seal)?;
            write!(
                j,
                r#"],"result":{{"case":{emit},"name":"{name}","dtype":"f64","shape":[{},1],"order":"column-major","encoding":"ieee754-binary64-hex-word","raw_le_sha256":""#,
                b.m
            )?;
            hex(&mut j, cases[emit - 1].y_hash)?;
            j.write_str(r#"","bits":["#)?;
            let y = selected
                .dense_canonical_f64(Policy::default(), 8 * b.m)
                .map_err(|_| fmt::Error)?;
            if y.len() != b.m as usize {
                return Err(fmt::Error);
            }
            for (i, x) in y.iter().enumerate() {
                if i.is_multiple_of(1024) && probe(i) {
                    canceled_during = true;
                    return Err(fmt::Error);
                }
                if i != 0 {
                    j.write_char(',')?
                }
                write!(j, "\"{:016x}\"", x.to_bits())?;
            }
            j.write_str("]}}")
        };
        let outcome = write_record();
        if canceled_during || probe(b.m as usize) {
            return Err(canceled());
        }
        outcome.map_err(|_| bad())?;
        Ok(j.out)
    }
    /// Primary one-case path: no dummy replay, parser duplication, or CSR fallback.
    pub(in crate::runtime_foundation::views_runtime) fn run_primary_sparse(
        source: &str,
        result: Option<&str>,
        path: &Path,
        l: ViewLimits,
        cancel: &AtomicBool,
    ) -> O<(Session, ViewReceipt, [u8; 32])> {
        if cancel.load(Ordering::Acquire) {
            return Err(fail("R_CANCELLED", "cancel", 0, None, 0));
        }
        let mut carrier = Carrier::open(path, 1)?;
        let t = Desc {
            kind: Kind::CooF64,
            shape: Shape::new(&[carrier.head.m, carrier.head.n], l.legacy.value)
                .map_err(|_| fail("R_A02_INPUT_SHAPE", "header", 1, Some(8), 0))?,
            nnz: carrier.head.k,
        };
        // Existing conservative bounded native sparse quote; one actual execution.
        let budget = Budget::new(t, source.len(), l.legacy, l.resident)
            .map_err(|f| mapped(f, "resource", 0, 0))?;
        let p = compile_pair(source, t, l).map_err(|f| mapped(f, "compile", 0, 0))?;
        if result.is_some_and(|name| {
            name != "T" && name != "X" && !p.linear.binds.iter().any(|(n, _)| n == name)
        }) {
            return Err(fail("R5_RESULT_NAME", "compile", 0, None, 0));
        }
        carrier.hash_preflight()?;
        if cancel.load(Ordering::Acquire) {
            return Err(fail("R_CANCELLED", "cancel", 0, None, 0));
        }
        let mut base = carrier.load(budget, l.legacy, 0)?;
        let receipt =
            execute_views(&p, &mut base, l, cancel).map_err(|f| mapped(f, "execute", 1, 0))?;
        Ok((base, receipt, p.linear.source_digest))
    }
    pub(crate) fn run_sparse(
        source: &str,
        result: &str,
        paths: [&Path; 2],
        emit: usize,
        limit: u64,
        cancel: &AtomicBool,
    ) -> O<String> {
        run_sparse_probed(
            source,
            result,
            paths,
            emit,
            limit,
            (cancel, |_| cancel.load(Ordering::Acquire)),
        )
    }
    fn run_sparse_probed(
        source: &str,
        result: &str,
        paths: [&Path; 2],
        emit: usize,
        limit: u64,
        (cancel, probe): (&AtomicBool, impl FnMut(usize) -> bool),
    ) -> O<String> {
        if limit > CAP || !(1..=2).contains(&emit) {
            return Err(fail("R_CLI_USAGE", "cli", 0, None, 0));
        }
        if !crate::identifier(result) {
            return Err(fail("R5_RESULT_NAME", "compile", 0, None, 0));
        }
        if cancel.load(Ordering::Acquire) {
            return Err(fail("R_CANCELLED", "cancel", 0, None, 0));
        }
        let mut a = Carrier::open(paths[0], 1)?;
        let mut c = Carrier::open(paths[1], 2)?;
        if a.head != c.head {
            return Err(fail("R_A02_REBIND_SIGNATURE", "rebind", 2, None, 0));
        }
        let l = ViewLimits {
            resident: limit,
            ..ViewLimits::default()
        };
        let t = Desc {
            kind: Kind::CooF64,
            shape: Shape::new(&[a.head.m, a.head.n], l.legacy.value)
                .map_err(|_| fail("R_A02_INPUT_SHAPE", "header", 1, Some(8), 0))?,
            nnz: a.head.k,
        };
        let b = Budget::new(t, source.len(), l.legacy, limit)
            .map_err(|f| mapped(f, "resource", 0, 0))?;
        let mut compile_count = 0;
        let p = compile_pair(source, t, l).map_err(|f| mapped(f, "compile", 0, 0))?;
        compile_count += 1;
        if matches!(result, "T" | "X") {
            return Err(fail("R5_RESULT_TYPE", "compile", 0, None, 0));
        }
        let r = p
            .linear
            .binds
            .iter()
            .rev()
            .find(|(name, _)| name == result)
            .map(|(_, r)| *r)
            .ok_or_else(|| fail("R5_RESULT_NAME", "compile", 0, None, 0))?;
        if !matches!(p.linear.inst[r].op, Op::NativeSpmv(..)) {
            return Err(fail("R5_RESULT_TYPE", "compile", 0, None, 0));
        }
        a.hash_preflight()?;
        c.hash_preflight()?;
        let mut selected: Option<Arc<Value>> = None;
        let mut execute_count = 0;
        let mut cases = [None, None];
        let identity = &p as *const ViewPlan;
        for (idx, carrier) in [&mut a, &mut c].into_iter().enumerate() {
            let prior = 2 * idx;
            let mut base = carrier.load(b, l.legacy, prior)?;
            let held = selected.as_ref().map_or(Ok(0), |v| {
                v.dense_backing_info(l.legacy.value)
                    .map(|info| info.capacity)
                    .map_err(|_| fail("R_A02_BACKING_LIMIT", "resource", idx + 1, None, prior))
            })?;
            let plan = &p;
            assert_eq!(identity, plan as *const ViewPlan);
            let r = execute_views_with_probe_retained(plan, &mut base, l, held, &mut |_, _| {
                cancel.load(Ordering::Acquire)
            })
            .map_err(|f| mapped(f, "rebind", idx + 1, prior))?;
            execute_count += 1;
            let (case, y) = collect_case(base, plan, result, carrier, r, b, idx + 1 == emit)?;
            cases[idx] = Some(case);
            if y.is_some() {
                selected = y;
            }
        }
        if cancel.load(Ordering::Acquire) {
            return Err(fail("R_CANCELLED", "cancel", 0, None, 4));
        }
        serialize(
            &p,
            b,
            limit,
            (result, emit),
            cases.map(|c| c.expect("two successful executions")),
            selected.as_deref().expect("selected output"),
            ((compile_count, execute_count), probe),
        )
    }
    #[test]
    fn runtime_a02_cancellation_during_serialization_refuses_whole_record() {
        let dir = std::env::temp_dir().join(format!(
            "ruat-a02-serialize-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir(&dir).unwrap();
        let mut bytes = Vec::from(b"NVCOO1\0\0".as_slice());
        for w in [2048_u64, 2048, 1, 2048, 1, 1, 1.0_f64.to_bits()] {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
        for _ in 0..2048 {
            bytes.extend_from_slice(&1.0_f64.to_le_bytes());
        }
        let a = dir.join("a");
        let b = dir.join("b");
        fs::write(&a, &bytes).unwrap();
        fs::write(&b, &bytes).unwrap();
        let token = AtomicBool::new(false);
        let e = run_sparse_probed(
            "S=sparse_coo_f64(T);Y=spmv(S,X);",
            "Y",
            [&a, &b],
            1,
            CAP,
            (&token, |i| i == 1024),
        )
        .unwrap_err();
        assert_eq!(
            (e.code, e.stage, e.kernels_started, e.case),
            ("R_CANCELLED", "cancel", 4, 0)
        );
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn runtime_a02_same_handle_same_length_mutation() {
        let path = std::env::temp_dir().join(format!(
            "ruat-a02-mutation-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let mut bytes = Vec::from(b"NVCOO1\0\0".as_slice());
        for x in [1, 1, 1, 1, 1, 1, 1.0_f64.to_bits(), 1.0_f64.to_bits()] {
            bytes.extend_from_slice(&x.to_le_bytes());
        }
        fs::write(&path, &bytes).unwrap();
        let mut carrier = Carrier::open(&path, 1).unwrap_or_else(|e| panic!("{e:?}"));
        carrier.hash_preflight().unwrap();
        let mut edit = fs::OpenOptions::new().write(true).open(&path).unwrap();
        edit.seek(SeekFrom::Start(56)).unwrap();
        std::io::Write::write_all(&mut edit, &2.0_f64.to_le_bytes()).unwrap();
        drop(edit);
        // Ignore timestamp mismatch deliberately to test exact content guard.
        carrier.modified = carrier.file.metadata().unwrap().modified().ok();
        let l = Limits::default();
        let t = Desc {
            kind: Kind::CooF64,
            shape: Shape::new(&[1, 1], l.value).unwrap(),
            nnz: 1,
        };
        let b = Budget::new(t, 45, l, CAP).unwrap();
        let e = carrier.load(b, l, 0).err().expect("mutation refused");
        assert_eq!(
            (e.code, e.stage, e.kernels_started),
            ("R_A02_INPUT_CHANGED", "validation", 0)
        );
        drop(carrier);
        fs::remove_file(path).unwrap();
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) use api::run_primary_sparse;
#[cfg(feature = "runtime-foundation-experimental")]
pub(crate) use api::run_sparse;
#[cfg(test)]
#[cfg_attr(
    feature = "runtime-mixed-csc-experimental",
    expect(
        clippy::items_after_test_module,
        reason = "append feature-only implementation without relocating legacy source spans"
    )
)]
mod tests {
    use super::*;

    #[test]
    fn runtime_a03e0b2b2_trusted_sparse_alias_binding() {
        use crate::runtime_foundation::trusted_compare::{MismatchKind, mismatch};
        let l = ViewLimits::default();
        let mut base = seed();
        let td = desc(&base.bindings["T"], ROOT).unwrap();
        let source = "S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);";
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let p = compile_pair(source, td, l).unwrap();
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        let mut bad = p.clone();
        let y = bad.linear.binds.iter().find(|(n, _)| n == "Y").unwrap().1;
        let index = bad
            .linear
            .binds
            .iter()
            .position(|(n, _)| n == "Alias")
            .unwrap();
        bad.linear.binds[index].1 = y;
        bad.linear.seal = fingerprint(&bad.linear);
        bad.linear.compiler_witness = Some(bad.linear.seal);
        bad.seal = seal(&bad);
        bad.control_witness = Some(bad.seal);
        verify_views(&bad, &base, l).unwrap();
        verify_compiler_witness(&bad.linear).unwrap();
        verify_control_witness(bad.control_witness, bad.seal).unwrap();
        compare_trusted_view(&p, source, &base, l, 6).unwrap();
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        assert_eq!(
            compare_trusted_view(&bad, source, &base, l, 6).unwrap_err(),
            mismatch(MismatchKind::Bindings, "view.linear", Some(index))
        );
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        execute_views(&bad, &mut base, l, &AtomicBool::new(false)).unwrap();
        assert!(Arc::ptr_eq(&base.bindings["Alias"], &base.bindings["Y"]));
        assert_compiler_replay(1);
        assert_eq!(take_control_issues(), 0);
    }

    #[test]
    fn runtime_a03e0b2b1_sparse_view_outer_and_prior_held() {
        let l = ViewLimits::default();
        let off = AtomicBool::new(false);
        let mut base = seed();
        let prior = base.bindings.clone();
        let td = desc(&base.bindings["T"], ROOT).unwrap();
        take_control_issues();
        take_compiler_observations();
        take_source_ownership_count();
        let p = compile_pair("S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);", td, l).unwrap();
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 1);
        let q = compile_pair("S=sparse_coo_f64(T);Y=spmv(S,X);Alias=Y;", td, l).unwrap();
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
        assert!(prior.iter().all(|(n, v)| Arc::ptr_eq(v, &base.bindings[n])));
        assert!(base.bindings.keys().eq(prior.keys()));
        execute_views(&p, &mut base, l, &off).unwrap();
        assert_compiler_replay(1);
        assert_eq!(take_control_issues(), 0);
        let saved = base.bindings.clone();
        let retained = retained_prior_capacity(&base, l.legacy).unwrap();
        let b = Budget::new(td, bad.linear.source.len(), l.legacy, CAP).unwrap();
        let tight = ViewLimits {
            resident: b.backing + retained - 1,
            ..l
        };
        verify_views(&bad, &base, tight).unwrap();
        assert_eq!(
            execute_views(&bad, &mut base, tight, &off).unwrap_err(),
            err("R_A02_BACKING_LIMIT", ROOT)
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        assert_eq!(
            execute_views(&bad, &mut base, l, &off).unwrap_err(),
            err("R_IR_CONTROL_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        assert!(saved.iter().all(|(n, v)| Arc::ptr_eq(v, &base.bindings[n])));
        assert!(Arc::ptr_eq(&base.bindings["S"], &base.bindings["Alias"]));
        let mut alternate = seed();
        let r = execute_views(&q, &mut alternate, l, &off).unwrap();
        assert_eq!(r.legacy.kernels, 2);
        assert_compiler_replay(1);
        assert_eq!(take_control_issues(), 0);
        assert!(Arc::ptr_eq(
            &alternate.bindings["Y"],
            &alternate.bindings["Alias"]
        ));
        assert_eq!(
            alternate.bindings["Y"]
                .dense_canonical_f64(l.legacy.value, 24)
                .unwrap(),
            [3., 28., 0.]
        );
    }

    #[test]
    fn runtime_a03e0b2a_sparse_alias_and_prior_held_preflight() {
        let l = ViewLimits::default();
        let mut base = seed();
        let prior = base.bindings.clone();
        let td = desc(&base.bindings["T"], ROOT).unwrap();
        take_compiler_observations();
        take_source_ownership_count();
        let p = compile_pair("S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);", td, l).unwrap();
        assert_compiler_issued(1);
        let mut bad = p.clone();
        let y = bad.linear.binds.iter().find(|(n, _)| n == "Y").unwrap().1;
        bad.linear
            .binds
            .iter_mut()
            .find(|(n, _)| n == "Alias")
            .unwrap()
            .1 = y;
        bad.linear.seal = fingerprint(&bad.linear);
        bad.seal = seal(&bad);
        assert_ne!(bad.linear.seal, p.linear.seal);
        verify_views(&bad, &base, l).unwrap();
        assert_eq!(
            execute_views(&bad, &mut base, l, &AtomicBool::new(false)).unwrap_err(),
            err("R_IR_COMPILER_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        assert!(
            base.bindings.keys().eq(prior.keys())
                && prior.iter().all(|(n, v)| Arc::ptr_eq(v, &base.bindings[n]))
        );
        let r = execute_views(&p, &mut base, l, &AtomicBool::new(false)).unwrap();
        assert_eq!(r.legacy.kernels, 2);
        assert_compiler_replay(1);
        let prior = base.bindings.clone();
        let retained = retained_prior_capacity(&base, l.legacy).unwrap();
        let budget = Budget::new(td, p.linear.source.len(), l.legacy, CAP).unwrap();
        assert!(retained > 0);
        let tight = ViewLimits {
            resident: budget.backing + retained - 1,
            ..l
        };
        verify_views(&bad, &base, tight).unwrap();
        assert_eq!(
            execute_views(&bad, &mut base, tight, &AtomicBool::new(false)).unwrap_err(),
            err("R_A02_BACKING_LIMIT", ROOT)
        );
        assert_compiler_replay(0);
        assert_eq!(
            execute_views(&bad, &mut base, l, &AtomicBool::new(false)).unwrap_err(),
            err("R_IR_COMPILER_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        assert!(prior.iter().all(|(n, v)| Arc::ptr_eq(v, &base.bindings[n])));
    }

    fn seed() -> Session {
        let l = Limits::default();
        let t = Coo::from_owned(
            Shape::new(&[3, 3], l.value).unwrap(),
            vec![[1, 1, 1.0f64.to_bits()], [2, 3, 4.0f64.to_bits()]],
            l.value,
        )
        .unwrap();
        let x = Value::from_owned_dense_f64(
            Shape::new(&[3, 1], l.value).unwrap(),
            vec![3., 0., 7.],
            l.value,
        )
        .unwrap();
        Session {
            bindings: BTreeMap::from([
                ("T".into(), Arc::new(Value::SparseCoo(t))),
                ("X".into(), Arc::new(x)),
            ]),
        }
    }
    #[test]
    fn runtime_a02_shared_vm_rollback_same_plan_rebind_and_reseal() {
        let l = ViewLimits::default();
        let mut base = seed();
        let t = desc(&base.bindings["T"], ROOT).unwrap();
        let p = compile_pair("S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);", t, l).unwrap();
        let first = execute_views(&p, &mut base, l, &AtomicBool::new(false)).unwrap();
        assert_eq!(first.legacy.kernels, 2);
        assert!(Arc::ptr_eq(&base.bindings["S"], &base.bindings["Alias"]));
        let y = base.bindings["Y"].clone();
        let expected = [3., 28., 0.];
        assert_eq!(y.dense_canonical_f64(l.legacy.value, 24).unwrap(), expected);
        let other = seed();
        base.bindings
            .insert("T".into(), other.bindings["T"].clone());
        base.bindings.insert(
            "X".into(),
            Arc::new(
                Value::from_owned_dense_f64(
                    Shape::new(&[3, 1], l.legacy.value).unwrap(),
                    vec![1., 0., 3.],
                    l.legacy.value,
                )
                .unwrap(),
            ),
        );
        let before = base.bindings.clone();
        let prior = retained_prior_capacity(&base, l.legacy).unwrap();
        // First CSC capacity: 4 pointers, 2 rows, 2 words (64 bytes); Y 24 bytes.
        assert_eq!(prior, 88);
        let budget = Budget::new(t, p.linear.source.len(), l.legacy, CAP).unwrap();
        let too_small = ViewLimits {
            resident: budget.backing + prior - 1,
            ..l
        };
        let e = execute_views(&p, &mut base, too_small, &AtomicBool::new(false)).unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_A02_BACKING_LIMIT", 0));
        assert_eq!(base.bindings, before);
        for (point, k) in [
            (Point::Entry, 0),
            (Point::Kernel, 1),
            (Point::BeforeCommit, 2),
        ] {
            let e = execute_views_with_probe(&p, &mut base, l, &mut |p, n| p == point && n == k)
                .unwrap_err();
            assert_eq!((e.kind, e.kernels_started), ("R_CANCELLED", k));
            assert_eq!(base.bindings, before);
            for (n, v) in &before {
                assert!(Arc::ptr_eq(v, &base.bindings[n]));
            }
        }
        let mut bad = p.clone();
        bad.linear.inst.last_mut().unwrap().op = Op::NativeSpmv(usize::MAX, 1);
        bad.linear.seal = fingerprint(&bad.linear);
        bad.seal = seal(&bad);
        let e = execute_views(&bad, &mut base, l, &AtomicBool::new(false)).unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_IR_REGISTER", 0));
        let exact = ViewLimits {
            resident: budget.backing + prior,
            ..l
        };
        let out = execute_views(&p, &mut base, exact, &AtomicBool::new(false)).unwrap();
        assert_eq!(out.legacy.kernels, 2);
        assert_eq!(out.estimate.retained_dense_bound, budget.backing + prior);
        assert_eq!(out.sparse.unwrap().held, prior);
        assert_eq!(
            base.bindings["Y"]
                .dense_canonical_f64(l.legacy.value, 24)
                .unwrap(),
            [1., 12., 0.]
        );
        assert_eq!(y.dense_canonical_f64(l.legacy.value, 24).unwrap(), expected);
    }
    #[test]
    fn runtime_a02_scope_requires_bound_sparse_result_and_distinct_names() {
        let l = ViewLimits::default();
        let base = seed();
        let t = desc(&base.bindings["T"], ROOT).unwrap();
        for source in [
            "Y=spmv(sparse_coo_f64(T),X);",
            "S=sparse_coo_f64(T);S=spmv(S,X);",
            "S=sparse_coo_f64(T);Y=gemm_f64(S,X);",
            "S=sparse_coo_f64(T);Y=spmv(S,X,X);",
        ] {
            let e = compile_pair(source, t, l).unwrap_err();
            assert_eq!((e.kind, e.kernels_started), ("R_A02_SCOPE", 0));
        }
    }
    #[test]
    fn runtime_a02_private_rebind_union_and_absolute_resident_limit() {
        let l = ViewLimits::default();
        let mut base = seed();
        let t = desc(&base.bindings["T"], ROOT).unwrap();
        let p = compile_pair("S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);", t, l).unwrap();
        // 125 names + 3 new names reaches, but does not exceed, the frozen 128.
        let x = base.bindings["X"].clone();
        for i in 0..123 {
            base.bindings.insert(format!("old{i}"), x.clone());
        }
        let mut overflow = Session {
            bindings: base.bindings.clone(),
        };
        overflow.bindings.insert("extra".to_owned(), x.clone());
        let before = overflow.bindings.clone();
        let err = execute_views(&p, &mut overflow, l, &AtomicBool::new(false)).unwrap_err();
        assert_eq!((err.kind, err.kernels_started), ("R_BINDINGS", 0));
        assert_eq!(overflow.bindings, before);
        execute_views(&p, &mut base, l, &AtomicBool::new(false)).unwrap();
        assert_eq!(base.bindings.len(), 128);
        // Eleven distinct old 100k-element dense backing objects exceed the absolute cap;
        // refuse before executing the sparse product even if a private caller requests 16 MiB.
        let mut tiny = seed();
        let shape = Shape::new(&[100000, 1], l.legacy.value).unwrap();
        for i in 0..11 {
            let v = Value::from_owned_dense_f64(shape, vec![f64::from(i); 100000], l.legacy.value)
                .unwrap();
            tiny.bindings.insert(format!("big{i}"), Arc::new(v));
        }
        let before = tiny.bindings.clone();
        assert!(retained_prior_capacity(&tiny, l.legacy).unwrap() > CAP);
        let oversized = ViewLimits {
            resident: 16 * 1024 * 1024,
            ..l
        };
        let err = execute_views(&p, &mut tiny, oversized, &AtomicBool::new(false)).unwrap_err();
        assert_eq!((err.kind, err.kernels_started), ("R_A02_BACKING_LIMIT", 0));
        assert_eq!(tiny.bindings, before);
    }
    #[test]
    fn runtime_a02_owned_csc_corrupt_structure_refusal() {
        let l = Limits::default();
        let sh = Shape::new(&[2, 2], l.value).unwrap();
        let ones = || {
            vec![1.0_f64.to_le_bytes(); 2]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
        };
        for (p, r, v) in [
            (vec![1, 1, 2], vec![0, 1], ones()),
            (vec![0, 2, 1], vec![0, 1], ones()),
            (vec![0, 3, 2], vec![0, 1], ones()),
            (vec![0, 2, 2], vec![0, 0], ones()),
            (vec![0, 2, 2], vec![1, 0], ones()),
            (vec![0, 2, 2], vec![1, 2], ones()),
            (vec![0, 2, 2], vec![0, 1], vec![0; 16]),
            (vec![0, 2, 2], vec![0, 1], vec![0; 8]),
        ] {
            assert!(Csc::from_owned_sum_drop(sh, p, r, v, l.value).is_err());
        }
    }
}

#[cfg(feature = "runtime-mixed-csc-experimental")]
pub(in crate::runtime_foundation) struct ProvenSpmv<'a> {
    pub(in crate::runtime_foundation) execution: &'a super::csc_proof::CscExecution<'a>,
    pub(in crate::runtime_foundation) matrix: &'a Arc<Value>,
    pub(in crate::runtime_foundation) matrix_desc: Desc,
    pub(in crate::runtime_foundation) matrix_cap: u64,
    pub(in crate::runtime_foundation) rhs_cap: u64,
    pub(in crate::runtime_foundation) output_cap: u64,
}
#[cfg(feature = "runtime-mixed-csc-experimental")]
enum SpmvRoute<'a, 't> {
    Legacy(&'t mut Trace),
    Proven {
        proof: ProvenSpmv<'a>,
        layout: super::csc_proof::CscLayout,
        terms: u64,
    },
}
#[cfg(feature = "runtime-mixed-csc-experimental")]
impl<'a, 't> SpmvRoute<'a, 't> {
    fn begin(
        a: &Value,
        trace: Option<&'t mut Trace>,
        proof: Option<ProvenSpmv<'a>>,
        s: Span,
    ) -> R<Self> {
        if let Some(proof) = proof {
            #[cfg(test)]
            super::csc_proof::observer::update(|o| o.native_attempts += 1);
            if trace.is_some() || !std::ptr::eq(a, proof.matrix.as_ref()) {
                return Err(err("C8_CSC_PROVENANCE", s));
            }
            let layout = proof.execution.check(
                proof.matrix,
                Some((proof.matrix_desc, proof.matrix_cap)),
                s,
            )?;
            Ok(Self::Proven {
                proof,
                layout,
                terms: 0,
            })
        } else {
            Ok(Self::Legacy(trace.ok_or(err("R_PLAN_PROFILE", s))?))
        }
    }
    fn validate(&mut self, a: &Csc, l: Limits, s: Span) -> R<()> {
        if let Self::Legacy(t) = self {
            t.apply += 1;
            a.validate_sum_drop(l.value)
                .map_err(|_| err("R_A02_CSC_STRUCTURE", s))?;
        }
        Ok(())
    }
    fn rhs<'v>(&self, x: &'v Value, l: Limits, s: Span) -> R<&'v [f64]> {
        let cap = match self {
            Self::Legacy(t) => t.caps[1],
            Self::Proven { proof, .. } => proof.rhs_cap,
        };
        let lanes = x
            .dense_canonical_f64(l.value, cap)
            .map_err(|_| err("R_A02_SPMV_SHAPE", s))?;
        if let Self::Proven { layout, .. } = self
            && (x.shape().axes() != [layout.cols, 1]
                || lanes.len() as u64 != layout.cols
                || !std::ptr::eq(
                    lanes.as_ptr(),
                    x.dense_f64_at(&[0, 0])
                        .map_err(|_| err("R_A02_SPMV_SHAPE", s))?,
                ))
        {
            return Err(err("R_A02_SPMV_SHAPE", s));
        }
        Ok(lanes)
    }
    fn reserve(&mut self, m: usize, s: Span) -> R<Vec<f64>> {
        match self {
            Self::Legacy(t) => t.reserve::<f64>(6, m),
            Self::Proven { proof, layout, .. } => {
                if m as u64 != layout.rows || checked_mul(m as u64, 8, s)? != proof.output_cap {
                    return Err(err("C8_CSC_PROVENANCE", s));
                }
                exact_vec::<f64>(m)
            }
        }
    }
    fn traversal_started(&self) {
        #[cfg(test)]
        if matches!(self, Self::Proven { .. }) {
            super::csc_proof::observer::update(|o| o.native_traversals += 1);
        }
    }
    fn term(&mut self, s: Span) -> R<()> {
        match self {
            Self::Legacy(t) => {
                t.terms += 1;
                if t.terms > t.row_words {
                    return Err(err("R_A02_WORK_LIMIT", s));
                }
            }
            Self::Proven { layout, terms, .. } => {
                *terms = checked_add(*terms, 1, s)?;
                if *terms > layout.nnz {
                    return Err(err("C8_CSC_PROVENANCE", s));
                }
                #[cfg(test)]
                super::csc_proof::observer::update(|o| o.native_terms += 1);
            }
        }
        Ok(())
    }
    fn adopt(self, rows: u64, y: Vec<f64>, rhs: &[f64], l: Limits, s: Span) -> R<Value> {
        let adopt = |y| {
            Value::from_owned_dense_f64(
                Shape::new(&[rows, 1], l.value).map_err(|_| err("R_A02_SPMV_SHAPE", s))?,
                y,
                l.value,
            )
            .map_err(|_| err("R_A02_ALLOCATION", s))
        };
        match self {
            Self::Legacy(_) => adopt(y),
            Self::Proven {
                proof,
                layout,
                terms,
            } => {
                let ptr = y.as_ptr();
                let bytes = checked_mul(y.capacity() as u64, 8, s)?;
                if bytes != proof.output_cap || y.len() as u64 != layout.rows || rows != layout.rows
                {
                    return Err(err("C8_CSC_PROVENANCE", s));
                }
                let result = adopt(y)?;
                let got = result
                    .dense_canonical_f64(l.value, proof.output_cap)
                    .map_err(|_| err("C8_CSC_PROVENANCE", s))?;
                if got.as_ptr() != ptr || got.len() as u64 != rows {
                    return Err(err("C8_CSC_PROVENANCE", s));
                }
                proof.execution.complete_native(
                    layout,
                    terms,
                    checked_mul(rhs.len() as u64, 8, s)?,
                    bytes,
                    s,
                )?;
                Ok(result)
            }
        }
    }
}

#[cfg(feature = "runtime-mixed-csc-experimental")]
impl EvalState {
    pub(in crate::runtime_foundation) fn proven_spmv(
        &mut self,
        (at, a, b): (usize, usize, usize),
        (matrix, rhs): (&Arc<Value>, &Arc<Value>),
        matrix_desc: Desc,
        execution: &super::csc_proof::CscExecution<'_>,
        l: Limits,
        s: Span,
    ) -> R<Value> {
        let cap = |i| {
            self.bounds
                .get(i)
                .copied()
                .ok_or(err("C8_CSC_PROVENANCE", s))
        };
        let proof = ProvenSpmv {
            execution,
            matrix,
            matrix_desc,
            matrix_cap: cap(a)?,
            rhs_cap: cap(b)?,
            output_cap: cap(at)?,
        };
        self.native_spmv(matrix, rhs, l, s, Some(proof))
    }
}
