//! Separately opt-in typed mixed host v1. No text-language or interchange claim.
#![expect(
    clippy::result_large_err,
    reason = "bounded inline source/origin diagnostic; do not allocate on rollback"
)]
pub use super::price::{MixedCompileQuoteV1, MixedJobQuoteV1, MixedPriceV1};
use super::*;
use builder::{DraftDefinitionV1, DraftPieceV1, DraftSeqV1, DraftTapeV1, MappedSpan};
use runtime::{MixedFailure, ProbePhase, Progress};
use std::sync::atomic::{AtomicBool, Ordering};
/// Same hard B/W/P/R policy fields as existing host jobs. Mixed v1 W is
/// admission plus execution logical price; P is conservative logical payload,
/// R=0 for in-process handles. These are not process memory/time limits.
pub type MixedJobLimitsV1 = JobLimits;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixedStageV1 {
    Draft,
    Compile,
    Seal,
    Run,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixedPhaseV1 {
    Entry,
    BeforeCount,
    AfterCount,
    RegionEntry,
    KernelBefore,
    KernelAfter,
    RegionBoundary,
    Head,
    BeforePredicate,
    AfterPredicate,
    BeforeEnter,
    AfterEnter,
    BeforeReturn,
    AfterReturn,
    BeforeLatch,
    BeforeCommit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixedSourceLocationV1 {
    Raw {
        fragment: u32,
        local_start: u64,
        local_end: u64,
    },
    Synthetic {
        fragment: u32,
        position: u64,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MixedDiagnosticV1 {
    pub code: &'static str,
    pub stage: MixedStageV1,
    pub phase: Option<MixedPhaseV1>,
    pub start: u64,
    pub end: u64,
    pub location: Option<MixedSourceLocationV1>,
    pub block: Option<(u32, u32)>,
    pub instruction: Option<u64>,
    pub iteration: u64,
    pub frame_call_id: u64,
    pub frame_depth: u64,
    pub occurrence: Option<u64>,
    pub entry_prefix: u64,
    pub kernels_started: u64,
    pub calls_started: u64,
    pub calls_completed: u64,
    pub latches: u64,
    pub regions: u64,
    pub predicates: u64,
}
impl fmt::Display for MixedDiagnosticV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {:?} {:?} [{}..{}] ({} kernels)",
            self.code, self.stage, self.phase, self.start, self.end, self.kernels_started
        )
    }
}
impl std::error::Error for MixedDiagnosticV1 {}
type D<T> = Result<T, MixedDiagnosticV1>;
fn loc(s: Option<MappedSpan>) -> Option<MixedSourceLocationV1> {
    s.map(|s| match s {
        MappedSpan::Raw {
            fragment, local, ..
        } => MixedSourceLocationV1::Raw {
            fragment: fragment as u32,
            local_start: local.start as u64,
            local_end: local.end as u64,
        },
        MappedSpan::Synthetic { fragment, combined } => MixedSourceLocationV1::Synthetic {
            fragment: fragment as u32,
            position: combined.start as u64,
        },
    })
}
impl MixedDiagnosticV1 {
    fn failure(stage: MixedStageV1, f: Failure, origin: Option<MappedSpan>) -> Self {
        Self {
            code: f.kind,
            stage,
            phase: None,
            start: f.span.start as u64,
            end: f.span.end as u64,
            location: loc(origin),
            block: None,
            instruction: None,
            iteration: 0,
            frame_call_id: 0,
            frame_depth: 0,
            occurrence: None,
            entry_prefix: 0,
            kernels_started: f.kernels_started as u64,
            calls_started: 0,
            calls_completed: 0,
            latches: 0,
            regions: 0,
            predicates: 0,
        }
    }
    fn root(stage: MixedStageV1, code: &'static str) -> Self {
        Self::failure(stage, reject(code), None)
    }
    fn draft(f: builder::C7Failure) -> Self {
        Self::failure(MixedStageV1::Draft, f.failure, f.origin)
    }
    fn compile(f: builder::C7Failure) -> Self {
        Self::failure(MixedStageV1::Compile, f.failure, f.origin)
    }
    fn execution(f: MixedFailure, map: &[builder::Fragment]) -> Self {
        let o = f.origin;
        let phase = match o.phase {
            ProbePhase::Entry => MixedPhaseV1::Entry,
            ProbePhase::BeforeCount => MixedPhaseV1::BeforeCount,
            ProbePhase::AfterCount => MixedPhaseV1::AfterCount,
            ProbePhase::RegionEntry => MixedPhaseV1::RegionEntry,
            ProbePhase::KernelBefore => MixedPhaseV1::KernelBefore,
            ProbePhase::KernelAfter => MixedPhaseV1::KernelAfter,
            ProbePhase::RegionBoundary => MixedPhaseV1::RegionBoundary,
            ProbePhase::Head => MixedPhaseV1::Head,
            ProbePhase::BeforePredicate => MixedPhaseV1::BeforePredicate,
            ProbePhase::AfterPredicate => MixedPhaseV1::AfterPredicate,
            ProbePhase::BeforeEnter => MixedPhaseV1::BeforeEnter,
            ProbePhase::AfterEnter => MixedPhaseV1::AfterEnter,
            ProbePhase::BeforeReturn => MixedPhaseV1::BeforeReturn,
            ProbePhase::AfterReturn => MixedPhaseV1::AfterReturn,
            ProbePhase::BeforeLatch => MixedPhaseV1::BeforeLatch,
            ProbePhase::BeforeCommit => MixedPhaseV1::BeforeCommit,
        };
        Self {
            code: f.code,
            stage: MixedStageV1::Run,
            phase: Some(phase),
            start: f.span.start as u64,
            end: f.span.end as u64,
            location: loc(builder::map_span(map, f.span)),
            block: o.block.map(|b| (b.def as u32, b.step as u32)),
            instruction: o.instruction.map(|n| n as u64),
            iteration: o.iteration,
            frame_call_id: o.frame_call_id as u64,
            frame_depth: o.frame_depth as u64,
            occurrence: o.occurrence.map(|v| v as u64),
            entry_prefix: o.entry_prefix as u64,
            kernels_started: f.kernels_started as u64,
            calls_started: o.calls_started as u64,
            calls_completed: o.calls_completed as u64,
            latches: o.latches,
            regions: o.regions as u64,
            predicates: o.predicates as u64,
        }
    }
}
/// One consuming source registry. Each raw fragment acquires a local opaque
/// brand; exact insertion bytes including CRLF and comment endings are preserved.
pub struct MixedBuilderV1<'a>(DraftTapeV1<'a>);
impl<'a> Default for MixedBuilderV1<'a> {
    fn default() -> Self {
        Self::new()
    }
}
impl<'a> MixedBuilderV1<'a> {
    pub fn new() -> Self {
        Self(DraftTapeV1::new())
    }
    pub fn numeric(&mut self, raw: &'a str) -> D<MixedPieceV1> {
        self.0
            .numeric(raw)
            .map(MixedPieceV1)
            .map_err(MixedDiagnosticV1::draft)
    }
    pub fn compile_quote(&self) -> D<MixedCompileQuoteV1> {
        price::compile_price(self.0.tape_bytes())
            .map_err(|f| MixedDiagnosticV1::failure(MixedStageV1::Compile, f, None))
    }
    /// Cancellation before and after bounded compile; no mid-parser poll promise.
    pub fn compile(
        self,
        root: MixedSequenceV1,
        child: MixedDefinitionV1,
        specs: &[InputSpec],
        cancel: &AtomicBool,
    ) -> D<VerifiedMixedPlanV1> {
        if cancel.load(Ordering::Acquire) {
            return Err(MixedDiagnosticV1::root(
                MixedStageV1::Compile,
                "R_CANCELLED",
            ));
        }
        let compile = self.compile_quote()?;
        let issued =
            builder::finish(self.0, root.0, child.0, specs).map_err(MixedDiagnosticV1::compile)?;
        // Bounded source-map metadata, not a second copy of raw source.
        let map = issued.fragments().to_vec();
        let structural = sealed::seal(issued).map_err(|f| {
            let location = builder::map_span(&map, f.span);
            MixedDiagnosticV1::failure(MixedStageV1::Seal, f, location)
        })?;
        let plan = price::ProductionPlan::new(structural, compile)
            .map_err(|f| MixedDiagnosticV1::failure(MixedStageV1::Seal, f, None))?;
        if cancel.load(Ordering::Acquire) {
            return Err(MixedDiagnosticV1::root(
                MixedStageV1::Compile,
                "R_CANCELLED",
            ));
        }
        Ok(VerifiedMixedPlanV1(Arc::new(plan)))
    }
}
pub struct MixedSequenceV1(DraftSeqV1);
impl Default for MixedSequenceV1 {
    fn default() -> Self {
        Self::new()
    }
}
impl MixedSequenceV1 {
    pub fn new() -> Self {
        Self(DraftSeqV1::new())
    }
    pub fn push(&mut self, piece: MixedPieceV1) -> D<()> {
        self.0.push(piece.0).map_err(MixedDiagnosticV1::draft)
    }
}
pub struct MixedPieceV1(DraftPieceV1);
impl MixedPieceV1 {
    pub fn identity() -> Self {
        Self(DraftPieceV1::identity())
    }
    pub fn if_else(left: &str, right: &str, yes: MixedSequenceV1, no: MixedSequenceV1) -> D<Self> {
        DraftPieceV1::if_else(left, right, yes.0, no.0)
            .map(Self)
            .map_err(MixedDiagnosticV1::draft)
    }
    pub fn repeat(count: &str, max: u64, body: MixedSequenceV1) -> D<Self> {
        DraftPieceV1::repeat(count, max, body.0)
            .map(Self)
            .map_err(MixedDiagnosticV1::draft)
    }
    pub fn call(callee: &str, args: &[&str], target: &str) -> D<Self> {
        DraftPieceV1::call(callee, args, target)
            .map(Self)
            .map_err(MixedDiagnosticV1::draft)
    }
}
pub struct MixedDefinitionV1(DraftDefinitionV1);
impl MixedDefinitionV1 {
    pub fn new(name: &str, formals: &[&str], ret: &str, body: MixedSequenceV1) -> D<Self> {
        DraftDefinitionV1::new(name, formals, ret, body.0)
            .map(Self)
            .map_err(MixedDiagnosticV1::draft)
    }
}
/// One immutable structural seal plus a separate versioned price witness.
#[derive(Clone)]
pub struct VerifiedMixedPlanV1(Arc<price::ProductionPlan>);
impl fmt::Debug for VerifiedMixedPlanV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VerifiedMixedPlanV1")
            .field("identity", &self.identity())
            .field("price_id", &self.price_id())
            .finish_non_exhaustive()
    }
}
impl VerifiedMixedPlanV1 {
    pub fn request_id(&self) -> [u8; 32] {
        self.0.structural.request_id()
    }
    pub fn source_sha256(&self) -> [u8; 32] {
        self.0.structural.core().digest
    }
    pub fn identity(&self) -> [u8; 32] {
        self.0.structural.seal_id()
    }
    pub fn price_id(&self) -> [u8; 32] {
        self.0.price_id
    }
    pub fn price(&self) -> &MixedPriceV1 {
        &self.0.price
    }
    /// Hypothetical ingress only. Actual execute always binds and deduplicates live storage.
    pub fn quote(&self, ingress_bytes: u64) -> D<MixedJobQuoteV1> {
        self.0
            .price
            .quote(ingress_bytes)
            .map_err(|f| MixedDiagnosticV1::failure(MixedStageV1::Run, f, None))
    }
    /// Fresh transaction, current immutable plan/price proof, same real quiet
    /// driver and cooperative AtomicBool Acquire at actual cancellation polls.
    pub fn execute(
        &self,
        values: &[(String, Handle)],
        limits: MixedJobLimitsV1,
        cancel: &AtomicBool,
    ) -> D<MixedResultV1> {
        let attempted = runtime::run_priced(&self.0, values, limits, &mut |_| {
            cancel.load(Ordering::Acquire)
        });
        let r = attempted
            .result
            .map_err(|f| MixedDiagnosticV1::execution(f, self.0.structural.fragments()))?;
        let quote = attempted
            .production_quote
            .ok_or_else(|| MixedDiagnosticV1::root(MixedStageV1::Run, "C7_PRICE_IDENTITY"))?;
        // The historical private quote is only structural/actual runner evidence.
        debug_assert_eq!(
            (r.receipt.quote.ingress, r.receipt.quote.backing),
            (quote.ingress_bytes, quote.backing_bytes)
        );
        let _ = attempted.evidence;
        let receipt = MixedReceiptV1 {
            schema: 1,
            request_id: self.request_id(),
            price_id: self.price_id(),
            quote,
            progress: MixedProgressV1::from(r.receipt.progress),
            storage: MixedStorageV1::from(r.receipt.storage),
            census_cuts: r.receipt.census_cuts as u64,
            census_candidates: r.receipt.census_candidates as u64,
            census_references: attempted.scalars.references as u64,
            ingress_unique_roots: attempted.ingress_unique_roots as u64,
        };
        Ok(MixedResultV1 {
            bindings: r.bindings,
            receipt,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedProgressV1 {
    pub kernels: u64,
    pub regions: u64,
    pub started: u64,
    pub returned: u64,
    pub latches: u64,
    pub predicates: u64,
    pub peak: u64,
    pub final_live: u64,
    pub edge_pairs: u64,
    pub edges: u64,
    pub max_depth: u64,
    pub frame_copy_bytes: u64,
    pub return_copy_bytes: u64,
}
impl From<Progress> for MixedProgressV1 {
    fn from(p: Progress) -> Self {
        Self {
            kernels: p.kernels as u64,
            regions: p.regions as u64,
            started: p.started as u64,
            returned: p.returned as u64,
            latches: p.latches,
            predicates: p.predicates as u64,
            peak: p.peak,
            final_live: p.final_live,
            edge_pairs: p.edge_pairs,
            edges: p.edges as u64,
            max_depth: p.max_depth as u64,
            frame_copy_bytes: p.frame_copy_bytes,
            return_copy_bytes: p.return_copy_bytes,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedStorageV1 {
    pub cow_detaches: u64,
    pub cow_copied_bytes: u64,
    pub cow_written_bytes: u64,
    pub view_ops: u64,
    pub view_numeric_bytes_copied: u64,
    pub created_dense_buffers: u64,
    pub created_dense_capacity: u64,
    pub plan_literal_refs: u64,
    pub plan_literal_capacity: u64,
    pub view_adapter_calls: u64,
    pub view_adapter_bytes: u64,
    pub gemm_calls: u64,
    pub gemm_work: u64,
    pub gemm_borrowed_bytes: u64,
    pub gemm_input_copy_bytes: u64,
    pub gemm_scratch_heap_peak: u64,
    pub gemm_output_bytes: u64,
    pub gemm_adopted_buffers: u64,
    pub gemm_coeff_sum: u64,
}
impl From<StorageReceipt> for MixedStorageV1 {
    fn from(s: StorageReceipt) -> Self {
        Self {
            cow_detaches: s.cow_detaches,
            cow_copied_bytes: s.cow_copied_bytes,
            cow_written_bytes: s.cow_written_bytes,
            view_ops: s.view_ops as u64,
            view_numeric_bytes_copied: s.view_numeric_bytes_copied,
            created_dense_buffers: s.created_dense_buffers as u64,
            created_dense_capacity: s.created_dense_capacity,
            plan_literal_refs: s.plan_literal_refs as u64,
            plan_literal_capacity: s.plan_literal_capacity,
            view_adapter_calls: s.view_adapter_calls as u64,
            view_adapter_bytes: s.view_adapter_bytes,
            gemm_calls: s.gemm_calls as u64,
            gemm_work: s.gemm_work,
            gemm_borrowed_bytes: s.gemm_borrowed_bytes,
            gemm_input_copy_bytes: s.gemm_input_copy_bytes,
            gemm_scratch_heap_peak: s.gemm_scratch_heap_peak,
            gemm_output_bytes: s.gemm_output_bytes,
            gemm_adopted_buffers: s.gemm_adopted_buffers as u64,
            gemm_coeff_sum: s.gemm_coeff_sum,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedReceiptV1 {
    pub schema: u32,
    pub request_id: [u8; 32],
    pub price_id: [u8; 32],
    pub quote: MixedJobQuoteV1,
    pub progress: MixedProgressV1,
    pub storage: MixedStorageV1,
    pub census_cuts: u64,
    pub census_candidates: u64,
    pub census_references: u64,
    pub ingress_unique_roots: u64,
}
#[derive(Debug)]
pub struct MixedResultV1 {
    bindings: BTreeMap<String, Handle>,
    pub receipt: MixedReceiptV1,
}
impl MixedResultV1 {
    pub fn get(&self, name: &str) -> Option<&Handle> {
        self.bindings.get(name)
    }
    pub fn bindings(&self) -> impl Iterator<Item = (&str, &Handle)> {
        self.bindings.iter().map(|(n, h)| (n.as_str(), h))
    }
    pub fn into_bindings(self) -> BTreeMap<String, Handle> {
        self.bindings
    }
}

impl fmt::Debug for MixedPieceV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MixedPieceV1").finish_non_exhaustive()
    }
}

impl fmt::Debug for MixedDefinitionV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MixedDefinitionV1").finish_non_exhaustive()
    }
}

#[cfg(feature = "runtime-mixed-csc-experimental")]
pub(in super::super) mod csc;

#[cfg(feature = "runtime-mixed-array-experimental")]
pub(in super::super) mod array;
