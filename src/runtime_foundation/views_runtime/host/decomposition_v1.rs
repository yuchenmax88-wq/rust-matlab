//! Explicit once-only tagged delegation to native LU, CPQR and Cholesky.
//! No automatic selection, fallback, pricing reconstruction or numerical work.
#![allow(clippy::result_large_err)] // fixed concrete snapshots retained by value
use super::{
    Handle, array_value::DenseArrayDescriptorV1, chol_v1 as chol, factor_v1 as lu, qr_v1 as qr,
};
use crate::matrix::factor_v1::{MAX_PAYLOAD, MAX_RESIDENT, MAX_RESPONSE, MAX_WORK};
pub use lu::LuLimitsV1 as AggregateLimitsV1;
use std::{fmt, sync::atomic::AtomicBool};

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlgorithmV1 {
    DenseLuPpSuffixV1,
    DenseQrCpHouseholderV1,
    DenseCholLltV1,
}
impl AlgorithmV1 {
    pub const fn name(self) -> &'static str {
        match self {
            Self::DenseLuPpSuffixV1 => "dense-lu-pp-suffix-v1",
            Self::DenseQrCpHouseholderV1 => "dense-qr-cp-householder-v1",
            Self::DenseCholLltV1 => "dense-chol-llt-v1",
        }
    }
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileV1 {
    OrdinaryF64V1,
}
impl ProfileV1 {
    pub const fn name(self) -> &'static str {
        match self {
            Self::OrdinaryF64V1 => "ordinary-f64-v1",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispatchStageV1 {
    Selection,
    FactorQuote,
    Factor,
    SolveQuote,
    Solve,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispatchPhaseV1 {
    Selection,
    Admission,
    Receipt,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKindV1 {
    Resident,
    Work,
    Payload,
    Response,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameReasonV1 {
    TooLong,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DispatchWrapperErrorV1 {
    pub code: &'static str,
    pub stage: DispatchStageV1,
    pub phase: DispatchPhaseV1,
    pub algorithm: Option<AlgorithmV1>,
    pub resource: Option<ResourceKindV1>,
    pub need: Option<u64>,
    pub cap: Option<u64>,
    pub name_reason: Option<NameReasonV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispatchErrorV1 {
    Wrapper(DispatchWrapperErrorV1),
    Lu(lu::LuErrorV1),
    Qr(qr::QrErrorV1),
    Chol(chol::CholErrorV1),
}
impl DispatchErrorV1 {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Wrapper(e) => e.code,
            Self::Lu(e) => e.code,
            Self::Qr(e) => e.code,
            Self::Chol(e) => e.code,
        }
    }
}
impl fmt::Display for DispatchWrapperErrorV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl std::error::Error for DispatchWrapperErrorV1 {}
impl fmt::Display for DispatchErrorV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wrapper(e) => fmt::Display::fmt(e, f),
            Self::Lu(e) => fmt::Display::fmt(e, f),
            Self::Qr(e) => fmt::Display::fmt(e, f),
            Self::Chol(e) => fmt::Display::fmt(e, f),
        }
    }
}
impl std::error::Error for DispatchErrorV1 {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Wrapper(e) => e,
            Self::Lu(e) => e,
            Self::Qr(e) => e,
            Self::Chol(e) => e,
        })
    }
}
type R<T> = Result<T, DispatchErrorV1>;
fn name_error(
    code: &'static str,
    algorithm: Option<AlgorithmV1>,
    reason: NameReasonV1,
) -> DispatchErrorV1 {
    DispatchErrorV1::Wrapper(DispatchWrapperErrorV1 {
        code,
        stage: DispatchStageV1::Selection,
        phase: DispatchPhaseV1::Selection,
        algorithm,
        resource: None,
        need: None,
        cap: None,
        name_reason: Some(reason),
    })
}
fn resource_error(
    code: &'static str,
    stage: DispatchStageV1,
    phase: DispatchPhaseV1,
    algorithm: AlgorithmV1,
    resource: ResourceKindV1,
    amounts: (Option<u64>, Option<u64>),
) -> DispatchErrorV1 {
    let (need, cap) = amounts;
    DispatchErrorV1::Wrapper(DispatchWrapperErrorV1 {
        code,
        stage,
        phase,
        algorithm: Some(algorithm),
        resource: Some(resource),
        need,
        cap,
        name_reason: None,
    })
}

/// Only explicit typed selections. No default or AUTO selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionV1 {
    algorithm: AlgorithmV1,
    profile: ProfileV1,
}
impl SelectionV1 {
    pub fn new(algorithm: AlgorithmV1, profile: ProfileV1) -> R<Self> {
        match (algorithm, profile) {
            (
                AlgorithmV1::DenseLuPpSuffixV1
                | AlgorithmV1::DenseQrCpHouseholderV1
                | AlgorithmV1::DenseCholLltV1,
                ProfileV1::OrdinaryF64V1,
            ) => Ok(Self { algorithm, profile }),
        }
    }
    pub fn try_from_names(algorithm: &str, profile: &str) -> R<Self> {
        if algorithm.len() > 32 {
            return Err(name_error(
                "R_A04_DISPATCH_ALGORITHM",
                None,
                NameReasonV1::TooLong,
            ));
        }
        let algo = match algorithm {
            "dense-lu-pp-suffix-v1" => AlgorithmV1::DenseLuPpSuffixV1,
            "dense-qr-cp-householder-v1" => AlgorithmV1::DenseQrCpHouseholderV1,
            "dense-chol-llt-v1" => AlgorithmV1::DenseCholLltV1,
            _ => {
                return Err(name_error(
                    "R_A04_DISPATCH_ALGORITHM",
                    None,
                    NameReasonV1::Unknown,
                ));
            }
        };
        if profile.len() > 16 {
            return Err(name_error(
                "R_A04_DISPATCH_PROFILE",
                Some(algo),
                NameReasonV1::TooLong,
            ));
        }
        let prof = match profile {
            "ordinary-f64-v1" => ProfileV1::OrdinaryF64V1,
            _ => {
                return Err(name_error(
                    "R_A04_DISPATCH_PROFILE",
                    Some(algo),
                    NameReasonV1::Unknown,
                ));
            }
        };
        Self::new(algo, prof)
    }
    pub const fn algorithm(self) -> AlgorithmV1 {
        self.algorithm
    }
    pub const fn profile(self) -> ProfileV1 {
        self.profile
    }
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierV1 {
    DenseFiniteF64AffineRank2,
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceShapeV1 {
    Square,
    Tall,
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RhsShapeV1 {
    SourceRows,
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutcomeV1 {
    Square,
    LeastSquares,
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionStatusV1 {
    NotEstimated,
}
impl ConditionStatusV1 {
    pub const fn name(self) -> &'static str {
        match self {
            Self::NotEstimated => "not_estimated",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapabilityV1 {
    pub selection: SelectionV1,
    pub carrier: CarrierV1,
    pub source_shape: SourceShapeV1,
    pub rhs_shape: RhsShapeV1,
    pub outcome: OutcomeV1,
    pub condition_status: ConditionStatusV1,
}
const fn known(algorithm: AlgorithmV1) -> SelectionV1 {
    SelectionV1 {
        algorithm,
        profile: ProfileV1::OrdinaryF64V1,
    }
}
const fn capability(
    algorithm: AlgorithmV1,
    source_shape: SourceShapeV1,
    outcome: OutcomeV1,
) -> CapabilityV1 {
    CapabilityV1 {
        selection: known(algorithm),
        carrier: CarrierV1::DenseFiniteF64AffineRank2,
        source_shape,
        rhs_shape: RhsShapeV1::SourceRows,
        outcome,
        condition_status: ConditionStatusV1::NotEstimated,
    }
}
static CAPABILITIES: [CapabilityV1; 3] = [
    capability(
        AlgorithmV1::DenseLuPpSuffixV1,
        SourceShapeV1::Square,
        OutcomeV1::Square,
    ),
    capability(
        AlgorithmV1::DenseQrCpHouseholderV1,
        SourceShapeV1::Tall,
        OutcomeV1::LeastSquares,
    ),
    capability(
        AlgorithmV1::DenseCholLltV1,
        SourceShapeV1::Square,
        OutcomeV1::Square,
    ),
];
/// Static scope of three explicit algorithms, not a promise of admission.
pub fn capabilities() -> &'static [CapabilityV1; 3] {
    &CAPABILITIES
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AggregateTotalsV1 {
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DispatchChargeV1 {
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
}
const CHARGE: DispatchChargeV1 = DispatchChargeV1 {
    resident_bytes: 0,
    work: 256,
    payload_bytes: 2048,
    response_bytes: 0,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactorQuoteDetailV1 {
    Lu(lu::LuFactorQuoteV1),
    Qr(qr::QrFactorQuoteV1),
    Chol(chol::CholFactorQuoteV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolveQuoteDetailV1 {
    Lu(lu::LuSolveQuoteV1),
    Qr(qr::QrSolveQuoteV1),
    Chol(chol::CholSolveQuoteV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactorReceiptDetailV1 {
    Lu(lu::LuFactorReceiptV1),
    Qr(qr::QrFactorReceiptV1),
    Chol(chol::CholFactorReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolveReceiptDetailV1 {
    Lu(lu::LuSolveReceiptV1),
    Qr(qr::QrSolveReceiptV1),
    Chol(chol::CholSolveReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaggedFactorQuoteV1 {
    pub selection: SelectionV1,
    pub detail: FactorQuoteDetailV1,
    pub totals: AggregateTotalsV1,
    pub charge: DispatchChargeV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaggedSolveQuoteV1 {
    pub selection: SelectionV1,
    pub detail: SolveQuoteDetailV1,
    pub totals: AggregateTotalsV1,
    pub charge: DispatchChargeV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaggedFactorReceiptV1 {
    pub selection: SelectionV1,
    pub detail: FactorReceiptDetailV1,
    pub charge: DispatchChargeV1,
    pub reserved_work_total: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaggedSolveReceiptV1 {
    pub selection: SelectionV1,
    pub detail: SolveReceiptDetailV1,
    pub charge: DispatchChargeV1,
    pub reserved_work_total: u64,
}
macro_rules! detail_value {
    ($value:expr,$member:ident) => {
        match $value {
            Self::Lu(q) => q.$member,
            Self::Qr(q) => q.$member,
            Self::Chol(q) => q.$member,
        }
    };
}
impl FactorReceiptDetailV1 {
    fn work(&self) -> u64 {
        detail_value!(self, reserved_work)
    }
    fn resident(&self) -> u64 {
        detail_value!(self, factor_numeric_resident_bytes)
    }
}
impl SolveReceiptDetailV1 {
    fn work(&self) -> u64 {
        detail_value!(self, reserved_work)
    }
    fn resident(&self) -> u64 {
        detail_value!(self, solve_numeric_resident_bytes)
    }
}
impl TaggedFactorReceiptV1 {
    pub fn numeric_resident_bytes(&self) -> u64 {
        self.detail.resident()
    }
}
impl TaggedSolveReceiptV1 {
    pub fn numeric_resident_bytes(&self) -> u64 {
        self.detail.resident()
    }
}
macro_rules! quote_totals {
    ($q:expr) => {
        AggregateTotalsV1 {
            resident_bytes: $q.resident_bytes,
            work: $q.work,
            payload_bytes: $q.payload_bytes,
            response_bytes: $q.response_bytes,
        }
    };
}
impl FactorQuoteDetailV1 {
    fn totals(&self) -> AggregateTotalsV1 {
        match self {
            Self::Lu(q) => quote_totals!(q),
            Self::Qr(q) => quote_totals!(q),
            Self::Chol(q) => quote_totals!(q),
        }
    }
}
impl SolveQuoteDetailV1 {
    fn totals(&self) -> AggregateTotalsV1 {
        match self {
            Self::Lu(q) => quote_totals!(q),
            Self::Qr(q) => quote_totals!(q),
            Self::Chol(q) => quote_totals!(q),
        }
    }
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceDescriptorV1 {
    Dense(DenseArrayDescriptorV1),
}
/// The enum owns exactly one existing direct factor by value, not a new Arc.
#[derive(Clone, Debug)]
enum ConcreteFactor {
    Lu(lu::DenseLuFactorV1),
    Qr(qr::DenseQrFactorV1),
    Chol(chol::DenseCholeskyFactorV1),
}
#[derive(Clone, Debug)]
pub struct FactorHandleV1(ConcreteFactor);
impl From<lu::DenseLuFactorV1> for FactorHandleV1 {
    fn from(f: lu::DenseLuFactorV1) -> Self {
        Self(ConcreteFactor::Lu(f))
    }
}
impl From<qr::DenseQrFactorV1> for FactorHandleV1 {
    fn from(f: qr::DenseQrFactorV1) -> Self {
        Self(ConcreteFactor::Qr(f))
    }
}
impl From<chol::DenseCholeskyFactorV1> for FactorHandleV1 {
    fn from(f: chol::DenseCholeskyFactorV1) -> Self {
        Self(ConcreteFactor::Chol(f))
    }
}
#[derive(Clone, Debug)]
pub enum SolveOutputV1 {
    Square {
        solution: Handle,
    },
    LeastSquares {
        solution: Handle,
        transformed_residual_norm: Handle,
    },
}
macro_rules! delegate {($h:expr,$method:ident $(,$arg:expr)*)=>{
    match &$h.0{ConcreteFactor::Lu(f)=>f.$method($($arg),*),ConcreteFactor::Qr(f)=>f.$method($($arg),*),ConcreteFactor::Chol(f)=>f.$method($($arg),*)}
}}
impl FactorHandleV1 {
    pub fn selection(&self) -> SelectionV1 {
        known(match &self.0 {
            ConcreteFactor::Lu(_) => AlgorithmV1::DenseLuPpSuffixV1,
            ConcreteFactor::Qr(_) => AlgorithmV1::DenseQrCpHouseholderV1,
            ConcreteFactor::Chol(_) => AlgorithmV1::DenseCholLltV1,
        })
    }
    pub fn shape(&self) -> [u64; 2] {
        delegate!(self, shape)
    }
    pub fn scale(&self) -> f64 {
        delegate!(self, scale)
    }
    /// The selected ordinary factor has no condition-number certificate.
    pub fn condition_status(&self) -> ConditionStatusV1 {
        ConditionStatusV1::NotEstimated
    }
    pub fn source_descriptor(&self) -> SourceDescriptorV1 {
        SourceDescriptorV1::Dense(delegate!(self, source_descriptor))
    }
    pub fn source_digest(&self) -> [u8; 32] {
        delegate!(self, source_digest)
    }
    pub fn factor_digest(&self) -> [u8; 32] {
        delegate!(self, factor_digest)
    }
    pub fn source_handle(&self) -> Handle {
        delegate!(self, source_handle)
    }
    pub fn source_same_handle(&self, h: &Handle) -> bool {
        delegate!(self, source_same_handle, h)
    }
    pub fn source_shares_backing(&self, h: &Handle) -> bool {
        delegate!(self, source_shares_backing, h)
    }
    pub fn as_lu(&self) -> Option<&lu::DenseLuFactorV1> {
        match &self.0 {
            ConcreteFactor::Lu(f) => Some(f),
            _ => None,
        }
    }
    pub fn as_qr(&self) -> Option<&qr::DenseQrFactorV1> {
        match &self.0 {
            ConcreteFactor::Qr(f) => Some(f),
            _ => None,
        }
    }
    pub fn as_cholesky(&self) -> Option<&chol::DenseCholeskyFactorV1> {
        match &self.0 {
            ConcreteFactor::Chol(f) => Some(f),
            _ => None,
        }
    }
}
// Resource validation is solely wrapper metadata. Direct quotes/executions
// remain the sole numeric pricing, admission and cancellation authority.
fn caps(v: AggregateTotalsV1) -> [(ResourceKindV1, u64, u64); 4] {
    [
        (ResourceKindV1::Resident, v.resident_bytes, MAX_RESIDENT),
        (ResourceKindV1::Work, v.work, MAX_WORK),
        (ResourceKindV1::Payload, v.payload_bytes, MAX_PAYLOAD),
        (ResourceKindV1::Response, v.response_bytes, MAX_RESPONSE),
    ]
}
fn aggregate_quote(
    sel: SelectionV1,
    stage: DispatchStageV1,
    base: AggregateTotalsV1,
) -> R<AggregateTotalsV1> {
    use DispatchPhaseV1::Admission;
    let overflow = |resource| {
        resource_error(
            "R_A04_DISPATCH_RESOURCE_OVERFLOW",
            stage,
            Admission,
            sel.algorithm(),
            resource,
            (None, None),
        )
    };
    // The first checked addition is W, then P; B/R are untouched (charge=0).
    let work = base
        .work
        .checked_add(CHARGE.work)
        .ok_or_else(|| overflow(ResourceKindV1::Work))?;
    let payload_bytes = base
        .payload_bytes
        .checked_add(CHARGE.payload_bytes)
        .ok_or_else(|| overflow(ResourceKindV1::Payload))?;
    let total = AggregateTotalsV1 {
        work,
        payload_bytes,
        ..base
    };
    for (resource, need, cap) in caps(total) {
        if need > cap {
            let code = match resource {
                ResourceKindV1::Resident => "R_A04_DISPATCH_AGGREGATE_BACKING_LIMIT",
                ResourceKindV1::Work => "R_A04_DISPATCH_AGGREGATE_WORK_LIMIT",
                ResourceKindV1::Payload => "R_A04_DISPATCH_AGGREGATE_PAYLOAD_LIMIT",
                ResourceKindV1::Response => "R_A04_DISPATCH_AGGREGATE_RESPONSE_LIMIT",
            };
            return Err(resource_error(
                code,
                stage,
                Admission,
                sel.algorithm(),
                resource,
                (Some(need), Some(cap)),
            ));
        }
    }
    Ok(total)
}
fn effective_limits(
    sel: SelectionV1,
    stage: DispatchStageV1,
    l: AggregateLimitsV1,
) -> R<AggregateLimitsV1> {
    use DispatchPhaseV1::Admission;
    let algorithm = sel.algorithm();
    for (resource, need, cap) in caps(AggregateTotalsV1 {
        resident_bytes: l.resident_bytes,
        work: l.work,
        payload_bytes: l.payload_bytes,
        response_bytes: l.response_bytes,
    }) {
        if need > cap {
            return Err(resource_error(
                "R_A04_DISPATCH_CAPABILITY",
                stage,
                Admission,
                algorithm,
                resource,
                (Some(need), Some(cap)),
            ));
        }
    }
    // Check BOTH wrapper lower thresholds before invoking the backend,
    // including when its caller's AtomicBool is already true.
    if l.work < CHARGE.work {
        return Err(resource_error(
            "R_A04_DISPATCH_WRAPPER_WORK_LIMIT",
            stage,
            Admission,
            algorithm,
            ResourceKindV1::Work,
            (Some(CHARGE.work), Some(l.work)),
        ));
    }
    if l.payload_bytes < CHARGE.payload_bytes {
        return Err(resource_error(
            "R_A04_DISPATCH_WRAPPER_PAYLOAD_LIMIT",
            stage,
            Admission,
            algorithm,
            ResourceKindV1::Payload,
            (Some(CHARGE.payload_bytes), Some(l.payload_bytes)),
        ));
    }
    let overflow = |resource| {
        resource_error(
            "R_A04_DISPATCH_RESOURCE_OVERFLOW",
            stage,
            Admission,
            algorithm,
            resource,
            (None, None),
        )
    };
    let work = l
        .work
        .checked_sub(CHARGE.work)
        .ok_or_else(|| overflow(ResourceKindV1::Work))?;
    let payload_bytes = l
        .payload_bytes
        .checked_sub(CHARGE.payload_bytes)
        .ok_or_else(|| overflow(ResourceKindV1::Payload))?;
    Ok(AggregateLimitsV1 {
        work,
        payload_bytes,
        ..l
    })
}
fn receipt_work(
    sel: SelectionV1,
    stage: DispatchStageV1,
    l: AggregateLimitsV1,
    base_work: u64,
    resident: u64,
) -> R<u64> {
    use DispatchPhaseV1::Receipt;
    let algorithm = sel.algorithm();
    let work = base_work.checked_add(CHARGE.work).ok_or_else(|| {
        resource_error(
            "R_A04_DISPATCH_RESOURCE_OVERFLOW",
            stage,
            Receipt,
            algorithm,
            ResourceKindV1::Work,
            (None, None),
        )
    })?;
    // Defensive concrete-success summary only. No payload reconstruction,
    // numeric inspection, extra cancellation or re-quote.
    for (resource, need, cap) in [
        (ResourceKindV1::Resident, resident, l.resident_bytes),
        (ResourceKindV1::Work, work, l.work),
    ] {
        if need > cap {
            return Err(resource_error(
                "R_A04_DISPATCH_INVARIANT",
                stage,
                Receipt,
                algorithm,
                resource,
                (Some(need), Some(cap)),
            ));
        }
    }
    Ok(work)
}

/// Informational aggregate quote; delegates exactly once to the named backend.
pub fn factor_quote(sel: SelectionV1, a: &Handle) -> R<TaggedFactorQuoteV1> {
    let detail = match sel.algorithm() {
        AlgorithmV1::DenseLuPpSuffixV1 => {
            FactorQuoteDetailV1::Lu(lu::factor_quote(a).map_err(DispatchErrorV1::Lu)?)
        }
        AlgorithmV1::DenseQrCpHouseholderV1 => {
            FactorQuoteDetailV1::Qr(qr::factor_quote(a).map_err(DispatchErrorV1::Qr)?)
        }
        AlgorithmV1::DenseCholLltV1 => {
            FactorQuoteDetailV1::Chol(chol::factor_quote(a).map_err(DispatchErrorV1::Chol)?)
        }
    };
    let totals = aggregate_quote(sel, DispatchStageV1::FactorQuote, detail.totals())?;
    Ok(TaggedFactorQuoteV1 {
        selection: sel,
        detail,
        totals,
        charge: CHARGE,
    })
}
/// One chosen direct factor with reduced effective caps. Never quote first or
/// retry another algorithm. The same AtomicBool governs concrete execution.
pub fn factor(
    sel: SelectionV1,
    a: &Handle,
    l: AggregateLimitsV1,
    cancel: &AtomicBool,
) -> R<(FactorHandleV1, TaggedFactorReceiptV1)> {
    let reduced = effective_limits(sel, DispatchStageV1::Factor, l)?;
    let (handle, detail) = match sel.algorithm() {
        AlgorithmV1::DenseLuPpSuffixV1 => {
            let (f, r) = lu::factor(a, reduced, cancel).map_err(DispatchErrorV1::Lu)?;
            (FactorHandleV1::from(f), FactorReceiptDetailV1::Lu(r))
        }
        AlgorithmV1::DenseQrCpHouseholderV1 => {
            let (f, r) = qr::factor(a, reduced, cancel).map_err(DispatchErrorV1::Qr)?;
            (FactorHandleV1::from(f), FactorReceiptDetailV1::Qr(r))
        }
        AlgorithmV1::DenseCholLltV1 => {
            let (f, r) = chol::factor(a, reduced, cancel).map_err(DispatchErrorV1::Chol)?;
            (FactorHandleV1::from(f), FactorReceiptDetailV1::Chol(r))
        }
    };
    let reserved_work_total = receipt_work(
        sel,
        DispatchStageV1::Factor,
        l,
        detail.work(),
        detail.resident(),
    )?;
    Ok((
        handle,
        TaggedFactorReceiptV1 {
            selection: sel,
            detail,
            charge: CHARGE,
            reserved_work_total,
        },
    ))
}
impl FactorHandleV1 {
    /// Informational quote for this already-selected retained direct factor.
    pub fn solve_quote(&self, b: &Handle) -> R<TaggedSolveQuoteV1> {
        let sel = self.selection();
        let detail = match &self.0 {
            ConcreteFactor::Lu(f) => {
                SolveQuoteDetailV1::Lu(f.solve_quote(b).map_err(DispatchErrorV1::Lu)?)
            }
            ConcreteFactor::Qr(f) => {
                SolveQuoteDetailV1::Qr(f.solve_quote(b).map_err(DispatchErrorV1::Qr)?)
            }
            ConcreteFactor::Chol(f) => {
                SolveQuoteDetailV1::Chol(f.solve_quote(b).map_err(DispatchErrorV1::Chol)?)
            }
        };
        let totals = aggregate_quote(sel, DispatchStageV1::SolveQuote, detail.totals())?;
        Ok(TaggedSolveQuoteV1 {
            selection: sel,
            detail,
            totals,
            charge: CHARGE,
        })
    }
    /// Never override the stored factor's algorithm or discard CPQR residuals.
    pub fn solve(
        &self,
        b: &Handle,
        l: AggregateLimitsV1,
        cancel: &AtomicBool,
    ) -> R<(SolveOutputV1, TaggedSolveReceiptV1)> {
        let sel = self.selection();
        let reduced = effective_limits(sel, DispatchStageV1::Solve, l)?;
        let (output, detail) = match &self.0 {
            ConcreteFactor::Lu(f) => {
                let (solution, r) = f.solve(b, reduced, cancel).map_err(DispatchErrorV1::Lu)?;
                (
                    SolveOutputV1::Square { solution },
                    SolveReceiptDetailV1::Lu(r),
                )
            }
            ConcreteFactor::Qr(f) => {
                let ((solution, transformed_residual_norm), r) =
                    f.solve(b, reduced, cancel).map_err(DispatchErrorV1::Qr)?;
                (
                    SolveOutputV1::LeastSquares {
                        solution,
                        transformed_residual_norm,
                    },
                    SolveReceiptDetailV1::Qr(r),
                )
            }
            ConcreteFactor::Chol(f) => {
                let (solution, r) = f.solve(b, reduced, cancel).map_err(DispatchErrorV1::Chol)?;
                (
                    SolveOutputV1::Square { solution },
                    SolveReceiptDetailV1::Chol(r),
                )
            }
        };
        let reserved_work_total = receipt_work(
            sel,
            DispatchStageV1::Solve,
            l,
            detail.work(),
            detail.resident(),
        )?;
        Ok((
            output,
            TaggedSolveReceiptV1 {
                selection: sel,
                detail,
                charge: CHARGE,
                reserved_work_total,
            },
        ))
    }
}
// Bounded logical metadata; not actual stack frame, allocator or process RSS.
const _: () = {
    use std::mem::size_of;
    const fn max(a: usize, b: usize) -> usize {
        if a > b { a } else { b }
    }
    const META: usize = size_of::<SelectionV1>()
        + 2 * size_of::<AggregateLimitsV1>()
        + size_of::<DispatchChargeV1>()
        + size_of::<AggregateTotalsV1>()
        + size_of::<FactorHandleV1>()
        + size_of::<SolveOutputV1>();
    assert!(META <= 256);
    assert!(size_of::<TaggedFactorQuoteV1>() <= 768);
    assert!(size_of::<TaggedSolveQuoteV1>() <= 768);
    assert!(size_of::<TaggedFactorReceiptV1>() + size_of::<FactorHandleV1>() <= 768);
    assert!(size_of::<TaggedSolveReceiptV1>() + size_of::<SolveOutputV1>() <= 768);
    assert!(size_of::<DispatchErrorV1>() <= 768);
    const ENVELOPE: usize = max(
        max(
            size_of::<R<TaggedFactorQuoteV1>>(),
            size_of::<R<TaggedSolveQuoteV1>>(),
        ),
        max(
            size_of::<R<(FactorHandleV1, TaggedFactorReceiptV1)>>(),
            size_of::<R<(SolveOutputV1, TaggedSolveReceiptV1)>>(),
        ),
    );
    assert!(ENVELOPE <= 1024);
    const DIRECT: usize = max(
        max(
            size_of::<FactorQuoteDetailV1>(),
            size_of::<SolveQuoteDetailV1>(),
        ),
        max(
            size_of::<FactorReceiptDetailV1>(),
            size_of::<SolveReceiptDetailV1>(),
        ),
    );
    // Conservatively include a direct by-value snapshot and envelope alongside
    // caller/effective limits, static wrapper metadata and remaining scalars.
    assert!(META + ENVELOPE + DIRECT + 256 <= 2048);
};
