//! Actual profile3 native immutable array validation and bounded receipts.
use super::*;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArrayReceiptV1 {
    pub ingress_declared_names: u64,
    pub ingress_full_scans: u64,
    pub ingress_full_scanned_words: u64,
    pub metadata_transform_calls: u64,
    pub materialize_calls: u64,
    pub materialize_words: u64,
    pub materialize_copy_bytes: u64,
    pub materialize_output_bytes: u64,
    pub materialize_adopted_buffers: u64,
    pub materialize_scratch_heap_peak: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::runtime_foundation) struct ArrayIngress {
    receipt: ArrayReceiptV1,
    count_reads: u64,
}
impl ArrayIngress {
    pub(in crate::runtime_foundation) fn bind(
        &mut self,
        v: &Value,
        d: Desc,
        cap: u64,
        allow_view: bool,
        s: Span,
    ) -> R<()> {
        // Type and raw logical shape before layout; no whole owner scan on
        // invalid type/shape/layout/cap. Once per declared name, even aliases.
        let (lanes, _) = metadata(v, Some((d, cap)), s)?;
        if !allow_view && matches!(v, Value::DenseView(_)) {
            return Err(err("R_A03B_LAYOUT", s));
        }
        #[cfg(test)]
        observer::update(|o| o.ingress_scans += 1);
        for lane in lanes {
            #[cfg(test)]
            observer::update(|o| o.ingress_words += 1);
            if !lane.is_finite() {
                return Err(err("R_A03B_NONFINITE", s));
            }
        }
        let r = &mut self.receipt;
        r.ingress_declared_names = checked_add(r.ingress_declared_names, 1, s)?;
        r.ingress_full_scans = checked_add(r.ingress_full_scans, 1, s)?;
        r.ingress_full_scanned_words =
            checked_add(r.ingress_full_scanned_words, lanes.len() as u64, s)?;
        Ok(())
    }
    pub(in crate::runtime_foundation) fn count(&mut self, v: &Value, s: Span) -> R<f64> {
        self.count_reads = checked_add(self.count_reads, 1, s)?;
        if self.count_reads != 1 {
            return Err(err("C8_ARRAY_PROVENANCE", s));
        }
        #[cfg(test)]
        observer::update(|o| o.count_checks += 1);
        let (_, info) = metadata(v, None, s)?;
        scalar_word(v, info, s)
    }
    #[cfg(test)]
    pub(in crate::runtime_foundation) fn receipt(&self) -> ArrayReceiptV1 {
        self.receipt
    }
}
/// Checked physical native owner borrow plus affine metadata. No payload
/// scan/copy, no old rank2 descriptor, no unchecked shape use.
pub(in crate::runtime_foundation) fn metadata(
    v: &Value,
    expected: Option<(Desc, u64)>,
    s: Span,
) -> R<(&[f64], DenseBacking)> {
    let native = match v {
        Value::Dense(d) => d.dtype() == DType::F64 && d.finite_policy(),
        Value::DenseView(v) => v.dtype() == DType::F64 && v.finite_policy(),
        _ => false,
    };
    if !native {
        return Err(err("R_A03B_TYPE", s));
    }
    let shape = v.shape();
    shape
        .checked_array(Policy::default())
        .map_err(|_| err("R_A03B_SHAPE", s))?;
    if let Some((d, _)) = expected {
        if d.kind != Kind::DenseF64 || d.nnz != 0 {
            return Err(err("R_A03B_TYPE", s));
        }
        if d.shape != shape {
            return Err(err("R_A03B_SHAPE", s));
        }
    }
    let (lanes, b) = v
        .array_backing(Policy::default())
        .map_err(|_| err("R_A03B_LAYOUT", s))?;
    if b.shape != shape
        || b.capacity > 8 * 1024 * 1024
        || lanes.len() as u64 != b.backing_shape.logical()
    {
        return Err(err("R_A03B_LAYOUT", s));
    }
    if let Some((_, cap)) = expected
        && b.capacity > cap
    {
        return Err(err("R_A03B_LAYOUT", s));
    }
    Ok((lanes, b))
}
pub(in crate::runtime_foundation) fn scalar_word(v: &Value, b: DenseBacking, s: Span) -> R<f64> {
    if b.shape.axes() != [1, 1] {
        return Err(err("R2_PREDICATE_TYPE", s));
    }
    let x = *v
        .dense_f64_at(&[0, 0])
        .map_err(|_| err("R2_PREDICATE_TYPE", s))?;
    if !x.is_finite() {
        return Err(err("R2_PREDICATE_TYPE", s));
    }
    Ok(x)
}
#[derive(Clone, Copy)]
pub(in crate::runtime_foundation) enum MetaSite {
    Boundary,
    VmOutput,
    TransformSource,
    GemmOperand,
    Predicate,
    Census,
}
pub(in crate::runtime_foundation) struct ArrayExecution {
    receipt: Cell<ArrayReceiptV1>,
    g: Cell<u64>,
    t: Cell<u64>,
    max_g: u64,
    max_t: u64,
    max_alias: u64,
    max_mat: [u64; 3],
}
impl ArrayExecution {
    pub(in crate::runtime_foundation) fn new(
        ingress: ArrayIngress,
        initial_checks: u64,
        declared: u64,
        layout_work: u64,
        layout_extra: u64,
        max_alias: u64,
        max_mat: [u64; 3],
    ) -> R<Self> {
        let r = ingress.receipt;
        if r.ingress_declared_names != declared
            || r.ingress_full_scans != declared
            || ingress.count_reads != 1
            || initial_checks > declared
            || !layout_work.is_multiple_of(128)
        {
            return Err(err("C7_PRICE_IDENTITY", ROOT));
        }
        let t = layout_work / 128;
        let g = layout_extra
            .checked_sub(checked_mul(256, t, ROOT)?)
            .ok_or(err("C7_PRICE_IDENTITY", ROOT))?;
        if g % 384 != 0 {
            return Err(err("C7_PRICE_IDENTITY", ROOT));
        }
        Ok(Self {
            receipt: Cell::new(r),
            g: Cell::new(0),
            t: Cell::new(0),
            max_g: g / 384,
            max_t: t,
            max_alias,
            max_mat,
        })
    }
    fn charge(cell: &Cell<u64>, n: u64, max: u64, s: Span) -> R<()> {
        let v = checked_add(cell.get(), n, s)?;
        if v > max {
            return Err(err("C8_ARRAY_PROVENANCE", s));
        }
        cell.set(v);
        Ok(())
    }
    pub(in crate::runtime_foundation) fn check<'a>(
        &self,
        v: &'a Value,
        expected: Option<(Desc, u64)>,
        site: MetaSite,
        s: Span,
    ) -> R<(&'a [f64], DenseBacking)> {
        if matches!(site, MetaSite::Census) {
            Self::charge(&self.t, 1, self.max_t, s)?;
        } else {
            Self::charge(&self.g, 1, self.max_g, s)?;
        }
        #[cfg(test)]
        observer::update(|o| match site {
            MetaSite::Boundary => o.boundary_checks += 1,
            MetaSite::VmOutput => o.vm_output_checks += 1,
            MetaSite::TransformSource => o.transform_source_checks += 1,
            MetaSite::GemmOperand => o.gemm_operand_checks += 1,
            MetaSite::Predicate => o.predicate_checks += 1,
            MetaSite::Census => o.census_checks += 1,
        });
        metadata(v, expected, s)
    }
    pub(in crate::runtime_foundation) fn ledger(&self, actual: u64, s: Span) -> R<()> {
        Self::charge(&self.g, actual, self.max_g, s)
    }
    pub(in crate::runtime_foundation) fn scalar(&self, v: &Value, s: Span) -> R<f64> {
        let (_, b) = self.check(v, None, MetaSite::Predicate, s)?;
        scalar_word(v, b, s)
    }
    pub(in crate::runtime_foundation) fn alias_complete(&self, s: Span) -> R<()> {
        let mut r = self.receipt.get();
        r.metadata_transform_calls = checked_add(r.metadata_transform_calls, 1, s)?;
        if r.metadata_transform_calls > self.max_alias {
            return Err(err("C8_ARRAY_PROVENANCE", s));
        }
        self.receipt.set(r);
        #[cfg(test)]
        observer::update(|o| o.metadata_completions += 1);
        Ok(())
    }
    pub(in crate::runtime_foundation) fn materialize_complete(
        &self,
        words: u64,
        copy: u64,
        output: u64,
        s: Span,
    ) -> R<()> {
        if copy != checked_mul(words, 8, s)? || output != copy {
            return Err(err("C8_ARRAY_PROVENANCE", s));
        }
        let mut r = self.receipt.get();
        r.materialize_calls = checked_add(r.materialize_calls, 1, s)?;
        r.materialize_words = checked_add(r.materialize_words, words, s)?;
        r.materialize_copy_bytes = checked_add(r.materialize_copy_bytes, copy, s)?;
        r.materialize_output_bytes = checked_add(r.materialize_output_bytes, output, s)?;
        r.materialize_adopted_buffers = checked_add(r.materialize_adopted_buffers, 1, s)?;
        if r.materialize_calls > self.max_mat[0]
            || r.materialize_words > self.max_mat[1]
            || r.materialize_copy_bytes > self.max_mat[2]
        {
            return Err(err("C8_ARRAY_PROVENANCE", s));
        }
        self.receipt.set(r);
        #[cfg(test)]
        observer::update(|o| o.materialize_adoptions += 1);
        Ok(())
    }
    pub(in crate::runtime_foundation) fn receipt(&self) -> R<ArrayReceiptV1> {
        let r = self.receipt.get();
        if self.g.get() > self.max_g
            || self.t.get() > self.max_t
            || r.metadata_transform_calls > self.max_alias
            || r.materialize_calls > self.max_mat[0]
            || r.materialize_words > self.max_mat[1]
            || r.materialize_copy_bytes > self.max_mat[2]
            || r.materialize_adopted_buffers != r.materialize_calls
            || r.materialize_copy_bytes != r.materialize_output_bytes
        {
            return Err(err("C8_ARRAY_PROVENANCE", ROOT));
        }
        Ok(r)
    }
}
#[cfg(test)]
pub(in crate::runtime_foundation) mod observer {
    use std::cell::Cell;
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(in crate::runtime_foundation) struct Counts {
        pub(in crate::runtime_foundation) ingress_scans: u64,
        pub(in crate::runtime_foundation) ingress_words: u64,
        pub(in crate::runtime_foundation) count_checks: u64,
        pub(in crate::runtime_foundation) ledger_capacity_checks: u64,
        pub(in crate::runtime_foundation) boundary_checks: u64,
        pub(in crate::runtime_foundation) vm_output_checks: u64,
        pub(in crate::runtime_foundation) transform_source_checks: u64,
        pub(in crate::runtime_foundation) gemm_operand_checks: u64,
        pub(in crate::runtime_foundation) predicate_checks: u64,
        pub(in crate::runtime_foundation) census_checks: u64,
        pub(in crate::runtime_foundation) materialize_attempts: u64,
        pub(in crate::runtime_foundation) materialize_words: u64,
        pub(in crate::runtime_foundation) materialize_buffers: u64,
        pub(in crate::runtime_foundation) materialize_adoptions: u64,
        pub(in crate::runtime_foundation) metadata_completions: u64,
        pub(in crate::runtime_foundation) gemm_native_entries: u64,
    }
    thread_local! {static COUNTS:Cell<Counts>=Cell::new(Counts::default());}
    pub(in crate::runtime_foundation) fn update(f: impl FnOnce(&mut Counts)) {
        COUNTS.with(|c| {
            let mut x = c.get();
            f(&mut x);
            c.set(x);
        });
    }
    pub(in crate::runtime_foundation) fn take() -> Counts {
        COUNTS.with(Cell::take)
    }
}
