//! Private C7b1 common scalar accounting and optional evidence sinks.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg(test)]
pub(in super::super) struct SinkObservations {
    pub(in super::super) attempts: usize,
    pub(in super::super) raw_admissions: usize,
    pub(in super::super) verified_admissions: usize,
    pub(in super::super) driver_calls: usize,
    pub(in super::super) numeric_dispatches: usize,
    pub(in super::super) probe_entries: usize,
    pub(in super::super) transition_entries: usize,
    pub(in super::super) cut_entries: usize,
    pub(in super::super) live_calls: usize,
    pub(in super::super) layout_checks: usize,
    pub(in super::super) successful_cuts: usize,
    pub(in super::super) cut_candidates: usize,
    pub(in super::super) cut_references: usize,
    pub(in super::super) record_initial: usize,
    pub(in super::super) record_reserve: usize,
    pub(in super::super) record_push: usize,
    pub(in super::super) record_probe_rows: usize,
    pub(in super::super) record_transition_rows: usize,
    pub(in super::super) record_abort_rows: usize,
    pub(in super::super) record_cuts: usize,
    pub(in super::super) reference_arrays: usize,
    pub(in super::super) alias_pair_checks: usize,
    pub(in super::super) alias_rows: usize,
    pub(in super::super) cut_headers: usize,
    pub(in super::super) cut_callbacks: usize,
    pub(in super::super) allocation_calls: usize,
    pub(in super::super) row_capacity: usize,
    pub(in super::super) cut_capacity: usize,
    pub(in super::super) alias_capacity: usize,
}
#[cfg(test)]
thread_local! {
    static OBSERVATIONS: Cell<SinkObservations> = Cell::new(SinkObservations::default());
}
#[cfg(test)]
pub(super) fn observe(f: impl FnOnce(&mut SinkObservations)) {
    OBSERVATIONS.with(|cell| {
        let mut o = cell.get();
        f(&mut o);
        cell.set(o);
    });
}
#[cfg(test)]
pub(in super::super) fn take_sink_observations() -> SinkObservations {
    OBSERVATIONS.with(Cell::take)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct ScalarCensus {
    pub(super) rows: usize,
    pub(super) probes: usize,
    pub(super) transitions: usize,
    pub(super) cuts: usize,
    pub(super) candidates: usize,
    pub(in super::super) references: usize,
}
#[derive(Clone, Copy)]
struct Bounds {
    rows: usize,
    cuts: usize,
    references: usize,
    max_h: usize,
}
pub(super) enum RowClass {
    Probe,
    Transition,
    Abort,
}
pub(super) struct ScalarAccounting {
    bounds: Cell<Bounds>,
    totals: Cell<ScalarCensus>,
}
impl ScalarAccounting {
    pub(super) fn initial() -> Self {
        Self {
            bounds: Cell::new(Bounds {
                rows: 4,
                cuts: 0,
                references: 0,
                max_h: 0,
            }),
            totals: Cell::new(ScalarCensus::default()),
        }
    }
    pub(super) fn totals(&self) -> ScalarCensus {
        self.totals.get()
    }
    pub(super) fn reserve(&self, q: &MixedQuote) -> M<()> {
        let rows = usize64(q.observer_rows)?;
        let cuts = usize64(q.census.cuts)?;
        let max_h = usize64(q.max_h)?;
        let references = cuts.checked_mul(max_h).ok_or(reject("C6_TRACE_LIMIT"))?;
        need(
            max_h <= 176 && self.totals.get().rows < rows,
            "C6_TRACE_LIMIT",
        )?;
        self.bounds.set(Bounds {
            rows,
            cuts,
            references,
            max_h,
        });
        Ok(())
    }
    pub(super) fn row(&self, class: RowClass, record: impl FnOnce() -> M<()>) -> M<()> {
        let mut next = self.totals.get();
        let limit = self
            .bounds
            .get()
            .rows
            .checked_sub(usize::from(!matches!(class, RowClass::Abort)))
            .ok_or(reject("C6_TRACE_LIMIT"))?;
        need(next.rows < limit, "C6_TRACE_LIMIT")?;
        next.rows += 1;
        match class {
            RowClass::Probe => next.probes += 1,
            RowClass::Transition => next.transitions += 1,
            RowClass::Abort => {}
        }
        record()?;
        self.totals.set(next);
        Ok(())
    }
    fn next_cut(&self, n: usize, fixed: usize) -> M<ScalarCensus> {
        let b = self.bounds.get();
        let mut next = self.totals.get();
        need(n <= b.max_h && next.cuts < b.cuts, "C6_TRACE_LIMIT")?;
        next.cuts += 1;
        next.references = next
            .references
            .checked_add(n)
            .ok_or(reject("C6_TRACE_LIMIT"))?;
        need(next.references <= b.references, "C6_TRACE_LIMIT")?;
        let candidates = n.checked_sub(fixed).ok_or(reject("C6_TRACE_LIMIT"))?;
        next.candidates = next
            .candidates
            .checked_add(candidates)
            .ok_or(reject("C6_TRACE_LIMIT"))?;
        Ok(next)
    }
}
pub(super) struct CutData<'a> {
    point: CutPoint,
    live: u64,
    n: usize,
    frames: usize,
    first_fixed: &'a Arc<Value>,
}
pub(super) struct ValidatedRef<'a> {
    reference: LiveRef<'a>,
    offset_bytes: u64,
    full_cap: u64,
    rows: u64,
    cols: u64,
}
pub(super) trait EvidenceSink {
    fn reserve(&self, _q: &MixedQuote) -> M<()> {
        Ok(())
    }
    fn probe(&self, _p: Probe) -> M<()> {
        Ok(())
    }
    fn transition(&self, _event: c2::MixedTransition, _span: Span) -> M<()> {
        Ok(())
    }
    fn abort(&self, _e: MixedFailure) -> M<()> {
        Ok(())
    }
    fn record_cut<'a>(
        &self,
        data: CutData<'a>,
        _refs: &mut impl Iterator<Item = M<ValidatedRef<'a>>>,
    ) -> M<()> {
        let _ = (
            data.point.kind,
            data.live,
            data.n,
            data.frames,
            data.first_fixed,
        );
        Ok(())
    }
    fn finalize(&self, _totals: ScalarCensus, _fixed: usize) -> M<()> {
        Ok(())
    }
}
pub(super) struct NoObservation;
impl EvidenceSink for NoObservation {}
#[cfg(test)]
pub(super) struct Recording<'r, O> {
    trace: RefCell<MixedTrace>,
    observer: RefCell<&'r mut O>,
}
#[cfg(test)]
impl<'r, O: FnMut(&CutHeader, &[LiveRef<'_>])> Recording<'r, O> {
    pub(super) fn new(observer: &'r mut O) -> Self {
        Self {
            trace: RefCell::new(MixedTrace::initial()),
            observer: RefCell::new(observer),
        }
    }
    pub(super) fn into_trace(self) -> MixedTrace {
        self.trace.into_inner()
    }
}
#[cfg(test)]
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] impl<O: FnMut(&CutHeader, &[LiveRef<'_>])> EvidenceSink for Recording<'_, O> {
    fn reserve(&self, q: &MixedQuote) -> M<()> {
        self.trace.borrow_mut().reserve(q)
    }
    fn probe(&self, p: Probe) -> M<()> {
        #[cfg(test)]
        observe(|o| o.record_probe_rows += 1);
        self.trace.borrow_mut().push(Row::Probe(p))
    }
    fn transition(&self, event: c2::MixedTransition, span: Span) -> M<()> {
        #[cfg(test)]
        observe(|o| o.record_transition_rows += 1);
        self.trace
            .borrow_mut()
            .push(Row::Transition { event, span })
    }
    fn abort(&self, e: MixedFailure) -> M<()> {
        #[cfg(test)]
        observe(|o| o.record_abort_rows += 1);
        self.trace.borrow_mut().push(Row::Abort(e))
    }
    fn record_cut<'a>(
        &self,
        data: CutData<'a>,
        entries: &mut impl Iterator<Item = M<ValidatedRef<'a>>>,
    ) -> M<()> {
        #[cfg(test)]
        observe(|o| o.record_cuts += 1);
        let CutData {
            point: CutPoint { kind, origin },
            live,
            n,
            frames,
            first_fixed,
        } = data;
        let placeholder = LiveRef {
            scope: Scope::Fixed,
            frame_call_id: 0,
            slot: 0,
            value: first_fixed, #[cfg(all(test, feature = "runtime-mixed-array-experimental"))] array_layout: None,
        };
        #[cfg(test)]
        observe(|o| o.reference_arrays += 1);
        let mut refs = [placeholder; 176];
        let mut t = self.trace.borrow_mut();
        need(
            n <= t.max_h
                && t.cuts.len() < t.cut_limit
                && t.aliases
                    .len()
                    .checked_add(n)
                    .is_some_and(|x| x <= t.alias_limit),
            "C6_TRACE_LIMIT",
        )?;
        let start = t.aliases.len();
        let mut count = 0;
        for entry in entries {
            let ValidatedRef {
                reference: r,
                offset_bytes,
                full_cap,
                rows,
                cols,
            } = entry?;
            let i = count;
            *refs.get_mut(i).ok_or(reject("C6_TRACE_LIMIT"))? = r;
            let mut handle = None;
            let mut backing = None;
            for (j, prev) in refs[..i].iter().enumerate() {
                #[cfg(test)]
                observe(|o| o.alias_pair_checks += 1);
                if handle.is_none() && Arc::ptr_eq(r.value, prev.value) {
                    handle = Some(t.aliases[start + j].handle_class);
                }
                if backing.is_none()
                    && (r.value.shares_dense_backing(prev.value)
                        || cfg!(feature = "runtime-mixed-csc-experimental")
                            && matches!(r.value.as_ref(), Value::SparseCsc(_))
                            && Arc::ptr_eq(r.value, prev.value))
                {
                    backing = Some(t.aliases[start + j].backing_class);
                }
                if handle.is_some() && backing.is_some() {
                    break;
                }
            }
            t.aliases.push(AliasRow {
                scope: r.scope,
                frame_call_id: r.frame_call_id,
                slot: r.slot,
                handle_class: handle.unwrap_or(i),
                backing_class: backing.unwrap_or(i),
                offset_bytes,
                full_cap,
                rows,
                cols,
            });
            #[cfg(test)]
            observe(|o| o.alias_rows += 1);
            count += 1;
        }
        need(count == n, "C6_TRACE_LIMIT")?;
        let id = origin.block.ok_or(reject("C6_GRAPH"))?;
        let header = CutHeader {
            live_bytes: live,
            trace_index: small(t.rows.len())?,
            first: small(start)?,
            count: small(n)?,
            kernels: small(origin.kernels)?,
            kind,
            def: tiny(id.def)?,
            step: tiny(id.step)?,
            iteration: tiny(usize64(origin.iteration)?)?,
            frames: tiny(frames)?,
            started: tiny(origin.calls_started)?,
            returned: tiny(origin.calls_completed)?,
            latches: tiny(usize64(origin.latches)?)?,
        };
        t.cuts.push(header);
        #[cfg(test)]
        observe(|o| o.cut_headers += 1);
        drop(t);
        #[cfg(test)]
        observe(|o| o.cut_callbacks += 1);
        (**self.observer.borrow_mut())(&header, &refs[..n]);
        Ok(())
    }
    fn finalize(&self, totals: ScalarCensus, fixed: usize) -> M<()> {
        let t = self.trace.borrow();
        let candidates = t.cuts.iter().try_fold(0usize, |n, c| {
            usize::try_from(c.count)
                .ok()
                .and_then(|x| x.checked_sub(fixed))
                .and_then(|m| n.checked_add(m))
                .ok_or(reject("C6_TRACE_LIMIT"))
        })?;
        need(
            t.rows.len() == totals.rows
                && t.cuts.len() == totals.cuts
                && t.aliases.len() == totals.references
                && candidates == totals.candidates,
            "C6_TRACE_LIMIT",
        )
    }
}
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] fn validate_ref<'a>(
    r: LiveRef<'a>,
    #[cfg(feature = "runtime-mixed-csc-experimental")] csc: Option<&csc_proof::CscExecution<'_>>, #[cfg(feature = "runtime-mixed-array-experimental")] array: Option< &array_proof::ArrayExecution, >,
) -> M<ValidatedRef<'a>> {
    #[cfg(test)]
    observe(|o| o.layout_checks += 1); #[cfg(feature = "runtime-mixed-array-experimental")] if let Some(array) = array { let (_, info) = array.check(r.value, None, array_proof::MetaSite::Census, ROOT)?; /* Legacy rank-two alias rows are only an internal evidence format. */ /* The new test callback carries the actual full rank-aware metadata. */ let (rows, cols) = match info.shape.axes() { [r, c] => (*r, *c), _ => (0, 0), }; return Ok(ValidatedRef { reference: LiveRef { #[cfg(all(test, feature = "runtime-mixed-array-experimental"))] array_layout: Some(info), ..r }, offset_bytes: times(info.offset, 8)?, full_cap: info.capacity, rows, cols, }); }
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    if matches!(r.value.as_ref(), Value::SparseCsc(_)) {
        let meta = csc
            .ok_or_else(|| reject("C8_CSC_PROVENANCE"))?
            .check(r.value, None, ROOT)?;
        return Ok(ValidatedRef {
            reference: r,
            offset_bytes: 0,
            full_cap: meta.full_cap,
            rows: meta.rows,
            cols: meta.cols,
        });
    }
    let info = r
        .value
        .dense_backing_info(Policy::default())
        .map_err(|_| reject("C6_ALIAS"))?;
    let [rows, cols] = info.shape.axes() else {
        return Err(reject("C6_ALIAS"));
    };
    Ok(ValidatedRef {
        reference: r,
        offset_bytes: times(info.offset, 8)?,
        full_cap: info.capacity,
        rows: *rows,
        cols: *cols,
    })
}
// Ordered ephemeral references: no collection, allocation, payload ownership or
// alias class scan. The recording sink consumes them; quiet drains them below.
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] fn live_refs<'a>(
    fixed: &'a Ledger,
    active: &'a [Session],
    regs: &'a [Arc<Value>],
    child: Option<usize>,
) -> impl Iterator<Item = LiveRef<'a>> {
    fixed
        .values
        .iter()
        .enumerate()
        .map(|(slot, h)| LiveRef {
            scope: Scope::Fixed,
            frame_call_id: 0,
            slot,
            value: &h.0, #[cfg(all(test, feature = "runtime-mixed-array-experimental"))] array_layout: None,
        })
        .chain(active.iter().enumerate().flat_map(move |(frame, f)| {
            let id = if frame == 0 { 0 } else { child.unwrap_or(0) };
            f.bindings
                .values()
                .enumerate()
                .map(move |(slot, value)| LiveRef {
                    scope: Scope::Frame,
                    frame_call_id: id,
                    slot,
                    value, #[cfg(all(test, feature = "runtime-mixed-array-experimental"))] array_layout: None,
                })
        }))
        .chain(regs.iter().enumerate().map(move |(slot, value)| LiveRef {
            scope: Scope::Register,
            frame_call_id: child.unwrap_or(0),
            slot,
            value, #[cfg(all(test, feature = "runtime-mixed-array-experimental"))] array_layout: None,
        }))
}
#[cfg_attr(
    feature = "runtime-mixed-csc-experimental",
    expect(
        clippy::too_many_arguments,
        reason = "one optional ingress provenance travels through the original common live cut"
    )
)]
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] pub(super) fn cut(
    accounting: &ScalarAccounting,
    sink: &impl EvidenceSink,
    fixed: &Ledger,
    active: &[Session],
    regs: &[Arc<Value>],
    child: Option<usize>,
    point: CutPoint,
    #[cfg(feature = "runtime-mixed-csc-experimental")] csc: Option<&csc_proof::CscExecution<'_>>, #[cfg(feature = "runtime-mixed-array-experimental")] array: Option< &array_proof::ArrayExecution, >,
) -> M<u64> {
    #[cfg(test)]
    observe(|o| o.cut_entries += 1);
    let first_fixed = &fixed.values.first().ok_or(reject("C6_ALIAS"))?.0;
    let add_count = |a: usize, b: usize| {
        a.checked_add(b)
            .filter(|&n| n <= 176)
            .ok_or(reject("C6_TRACE_LIMIT"))
    };
    let mut n = add_count(0, fixed.values.len())?;
    for (i, f) in active.iter().enumerate() {
        if i != 0 {
            child.ok_or(reject("C6_FRAME"))?;
        }
        n = add_count(n, f.bindings.len())?;
    }
    n = add_count(n, regs.len())?;
    // The original real numerical backing union is always executed exactly once.
    #[cfg(test)]
    observe(|o| o.live_calls += 1);
    let live = live_numeric_backing( fixed, active, regs, #[cfg(feature = "runtime-mixed-array-experimental")] array, ) .map_err(host)?;
    let next = accounting.next_cut(n, fixed.values.len())?;
    #[cfg(not(feature = "runtime-mixed-csc-experimental"))]
    let mut entries = live_refs(fixed, active, regs, child).map(validate_ref);
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    let mut entries = live_refs(fixed, active, regs, child).map(|r| validate_ref(r, csc, #[cfg(feature = "runtime-mixed-array-experimental")] array));
    sink.record_cut(
        CutData {
            point,
            live,
            n,
            frames: active.len(),
            first_fixed,
        },
        &mut entries,
    )?;
    // Unobserved references still undergo every original checked layout/offset.
    // Recording has consumed all entries; quiet has consumed none.
    for entry in entries {
        let v = entry?;
        let _ = (
            v.reference.scope,
            v.reference.frame_call_id,
            v.reference.slot,
            v.offset_bytes,
            v.full_cap,
            v.rows,
            v.cols,
        );
    }
    point.origin.block.ok_or(reject("C6_GRAPH"))?;
    accounting.totals.set(next);
    #[cfg(test)]
    observe(|o| {
        o.successful_cuts += 1;
        o.cut_candidates += n - fixed.values.len();
        o.cut_references += n;
    });
    Ok(live)
}
