//! Invocation-local immutable CSC proof and direct native-apply counters.
use super::*;
use std::cell::Cell;

pub(in crate::runtime_foundation) const ROOT_SLOTS: usize = 16;
const BACKING_CAP: u64 = 8 * 1024 * 1024;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CscProofReceiptV1 {
    pub ingress_scans: u64,
    pub ingress_visible_bytes: u64,
    pub unique_roots: u64,
    pub membership_checks: u64,
    pub membership_comparisons: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeSpmvReceiptV1 {
    pub calls: u64,
    pub terms: u64,
    pub borrowed_csc_bytes: u64,
    pub borrowed_rhs_bytes: u64,
    pub input_copy_bytes: u64,
    pub output_copy_bytes: u64,
    pub scratch_heap_peak: u64,
    pub output_bytes: u64,
    pub adopted_buffers: u64,
    pub dense_square_bytes: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::runtime_foundation) struct CscIngress {
    pub(in crate::runtime_foundation) scans: u64,
    visible_bytes: u64,
}
fn provenance(s: Span) -> Failure {
    err("C8_CSC_PROVENANCE", s)
}
fn add(a: u64, b: u64, s: Span) -> R<u64> {
    a.checked_add(b).ok_or_else(|| provenance(s))
}
fn mul(a: u64, b: u64, s: Span) -> R<u64> {
    a.checked_mul(b).ok_or_else(|| provenance(s))
}
fn visible(c: &Csc, s: Span) -> R<u64> {
    let (p, r, v) = c.native_buffers();
    add(
        add(mul(p.len() as u64, 8, s)?, mul(r.len() as u64, 8, s)?, s)?,
        v.len() as u64,
        s,
    )
}
pub(in crate::runtime_foundation) fn full_capacity(c: &Csc, s: Span) -> R<u64> {
    c.native_capacities()
        .into_iter()
        .try_fold(0, |a, x| add(a, x, s))
}
impl CscIngress {
    /// Record only a successful actual full canonical ingress validation.
    pub(in crate::runtime_foundation) fn validated(&mut self, c: &Csc) -> R<()> {
        self.scans = add(self.scans, 1, ROOT)?;
        self.visible_bytes = add(self.visible_bytes, visible(c, ROOT)?, ROOT)?;
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::runtime_foundation) struct CscLayout {
    pub(in crate::runtime_foundation) rows: u64,
    pub(in crate::runtime_foundation) cols: u64,
    pub(in crate::runtime_foundation) nnz: u64,
    pub(in crate::runtime_foundation) full_cap: u64,
}
impl CscLayout {
    pub(in crate::runtime_foundation) fn visible_bytes(self, s: Span) -> R<u64> {
        add(mul(add(self.cols, 1, s)?, 8, s)?, mul(self.nnz, 16, s)?, s)
    }
}
// O(1) metadata only. The full pointer, index and raw word scan belongs solely
// to actual external ingress (or the original independent v6 legacy path).
fn layout(v: &Value, s: Span) -> R<CscLayout> {
    let Value::SparseCsc(c) = v else {
        return Err(provenance(s));
    };
    let shape = c.shape();
    let [rows, cols] = shape.axes() else {
        return Err(provenance(s));
    };
    let nnz = c.stored_entries() as u64;
    let (p, r, raw) = c.native_buffers();
    let full_cap = full_capacity(c, s)?;
    let d = CscLayout {
        rows: *rows,
        cols: *cols,
        nnz,
        full_cap,
    };
    if *rows == 0
        || *cols == 0
        || csc_quote(shape, nnz, Policy::default()).map_err(|_| provenance(s))? != c.quote()
        || !c.finite_policy()
        || p.len() as u64 != add(*cols, 1, s)?
        || r.len() as u64 != nnz
        || raw.len() as u64 != mul(nnz, 8, s)?
        || visible(c, s)? != d.visible_bytes(s)?
        || full_cap < d.visible_bytes(s)?
        || full_cap > BACKING_CAP
    {
        return Err(provenance(s));
    }
    Ok(d)
}
#[derive(Clone, Copy)]
struct RootRecord<'a> {
    owner: &'a Arc<Value>,
    metadata: CscLayout,
}
pub(in crate::runtime_foundation) struct CscExecution<'a> {
    roots: [Option<RootRecord<'a>>; ROOT_SLOTS],
    len: usize,
    ingress: CscIngress,
    checks: Cell<u64>,
    comparisons: Cell<u64>,
    max_checks: u64,
    native: Cell<NativeSpmvReceiptV1>,
    max_native: [u64; 3], // completed calls, arithmetic terms, adopted output bytes
}
impl<'a> CscExecution<'a> {
    pub(in crate::runtime_foundation) fn new(
        fixed: impl IntoIterator<Item = &'a Arc<Value>>,
        ingress: CscIngress,
        guard_work: u64,
        max_native: [u64; 3],
    ) -> R<Self> {
        if ingress.scans > ROOT_SLOTS as u64 {
            return Err(provenance(ROOT));
        }
        let per = add(32, mul(4, ingress.scans, ROOT)?, ROOT)?;
        if !guard_work.is_multiple_of(per) {
            return Err(err("C7_PRICE_IDENTITY", ROOT));
        }
        let mut roots = [None; ROOT_SLOTS];
        let mut len = 0;
        // Fixed Ledger already deduplicated real physical roots and strongly
        // retains them. Preserve its order, borrow exactly once; no rescan.
        for owner in fixed {
            if matches!(&**owner, Value::SparseCsc(_)) {
                if len as u64 >= ingress.scans {
                    return Err(provenance(ROOT));
                }
                let metadata = layout(owner, ROOT)?;
                *roots.get_mut(len).ok_or_else(|| provenance(ROOT))? =
                    Some(RootRecord { owner, metadata });
                len += 1;
            }
        }
        if ingress.scans > 0 && len == 0 {
            return Err(provenance(ROOT));
        }
        Ok(Self {
            roots,
            len,
            ingress,
            checks: Cell::new(0),
            comparisons: Cell::new(0),
            max_checks: guard_work / per,
            native: Cell::new(NativeSpmvReceiptV1::default()),
            max_native,
        })
    }
    pub(in crate::runtime_foundation) fn check(
        &self,
        value: &Arc<Value>,
        expected: Option<(Desc, u64)>,
        s: Span,
    ) -> R<CscLayout> {
        #[cfg(test)]
        observer::update(|x| x.membership_checks += 1);
        let checks = add(self.checks.get(), 1, s)?;
        self.checks.set(checks);
        if checks > self.max_checks {
            return Err(provenance(s));
        }
        let current = layout(value, s)?;
        // One actual comparison per candidate, in fixed ledger order. No
        // content-equivalence checks, no hash or second ownership scan.
        for root in self.roots[..self.len].iter().flatten() {
            let comparisons = add(self.comparisons.get(), 1, s)?;
            self.comparisons.set(comparisons);
            #[cfg(test)]
            observer::update(|x| x.membership_comparisons += 1);
            if Arc::ptr_eq(root.owner, value) {
                if root.metadata != current {
                    return Err(provenance(s));
                }
                if let Some((d, cap)) = expected {
                    if d.kind != Kind::CscF64 {
                        return Err(err("R_A03B_TYPE", s));
                    }
                    if d.shape.axes() != [current.rows, current.cols] || current.nnz > d.nnz {
                        return Err(err("R_A03B_SHAPE", s));
                    }
                    if current.full_cap > cap {
                        return Err(err("R_A03B_LAYOUT", s));
                    }
                }
                return Ok(current);
            }
        }
        Err(provenance(s))
    }
    pub(in crate::runtime_foundation) fn complete_native(
        &self,
        layout: CscLayout,
        terms: u64,
        rhs_bytes: u64,
        output_bytes: u64,
        s: Span,
    ) -> R<()> {
        if terms != layout.nnz
            || rhs_bytes != mul(layout.cols, 8, s)?
            || output_bytes != mul(layout.rows, 8, s)?
        {
            return Err(provenance(s));
        }
        let mut v = self.native.get();
        v.calls = add(v.calls, 1, s)?;
        v.terms = add(v.terms, terms, s)?;
        v.borrowed_csc_bytes = add(v.borrowed_csc_bytes, layout.visible_bytes(s)?, s)?;
        v.borrowed_rhs_bytes = add(v.borrowed_rhs_bytes, rhs_bytes, s)?;
        v.output_bytes = add(v.output_bytes, output_bytes, s)?;
        v.adopted_buffers = add(v.adopted_buffers, 1, s)?;
        if v.calls > self.max_native[0]
            || v.terms > self.max_native[1]
            || v.output_bytes > self.max_native[2]
        {
            return Err(err("C8_CSC_PROVENANCE", s));
        }
        self.native.set(v);
        #[cfg(test)]
        observer::update(|x| x.native_completions += 1);
        Ok(())
    }
    pub(in crate::runtime_foundation) fn receipts(
        &self,
    ) -> R<(CscProofReceiptV1, NativeSpmvReceiptV1)> {
        let checks = self.checks.get();
        let comparisons = self.comparisons.get();
        let v = self.native.get();
        if checks > self.max_checks
            || comparisons < checks
            || comparisons > mul(checks, self.len as u64, ROOT)?
            || v.calls != v.adopted_buffers
            || v.calls > self.max_native[0]
            || v.terms > self.max_native[1]
            || v.output_bytes > self.max_native[2]
        {
            return Err(provenance(ROOT));
        }
        Ok((
            CscProofReceiptV1 {
                ingress_scans: self.ingress.scans,
                ingress_visible_bytes: self.ingress.visible_bytes,
                unique_roots: self.len as u64,
                membership_checks: checks,
                membership_comparisons: comparisons,
            },
            v,
        ))
    }
}
#[cfg(test)]
pub(in crate::runtime_foundation) mod observer {
    use std::cell::Cell;
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(in crate::runtime_foundation) struct Counts {
        pub(in crate::runtime_foundation) ingress_scans: u64,
        pub(in crate::runtime_foundation) membership_checks: u64,
        pub(in crate::runtime_foundation) membership_comparisons: u64,
        pub(in crate::runtime_foundation) native_attempts: u64,
        pub(in crate::runtime_foundation) native_traversals: u64,
        pub(in crate::runtime_foundation) native_terms: u64,
        pub(in crate::runtime_foundation) native_completions: u64,
    }
    thread_local! {static COUNTS:Cell<Counts>=const{Cell::new(Counts{ingress_scans:0,membership_checks:0,membership_comparisons:0,native_attempts:0,native_traversals:0,native_terms:0,native_completions:0})};}
    pub(in crate::runtime_foundation) fn update(f: impl FnOnce(&mut Counts)) {
        COUNTS.with(|c| {
            let mut v = c.get();
            f(&mut v);
            c.set(v);
        });
    }
    pub(in crate::runtime_foundation) fn take() -> Counts {
        COUNTS.with(Cell::take)
    }
}
