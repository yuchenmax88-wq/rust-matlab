//! Explicit schema7 profile; represented proof consistency, not numerical certification.
use super::*;
record!(
    enum NativePhysicsOpenTimedPlanRecordedRankProofV1 {
        Singleton,
        WeaklyChainedDominant,
    }
);
use NativePhysicsOpenTimedPlanRecordedRankProofV1 as OpenRankProof;
record!(
    struct NativePhysicsOpenTimedPlanRecordedProofV1 {
        pub ground_root: u64,
        pub open_devices: u64,
        pub gauge_authorized: u128,
        pub csc_nnz: u64,
        pub csc_ptr_owner: Owner,
        pub csc_row_owner: Owner,
        pub csc_value_owner: Owner,
        pub canonical_prepaid: u128,
        pub rank: OpenRankProof,
        pub rank_authorized: u128,
    }
);
use NativePhysicsOpenTimedPlanRecordedProofV1 as OpenProof;
record!(
    struct NativePhysicsOpenTimedPlanRecordedPointV1 {
        pub point: Point,
        pub proof: OpenProof,
    }
);
use NativePhysicsOpenTimedPlanRecordedPointV1 as OpenPoint;
record!(
    enum NativePhysicsOpenTimedPlanRecordedFailureCauseV1 {
        Legacy(FailureCause),
        OpenDiagnostic,
    }
);
use NativePhysicsOpenTimedPlanRecordedFailureCauseV1 as OpenFailureCause;
record!(
    enum NativePhysicsOpenTimedPlanRecordedFailureCodeV1 {
        Legacy(FailureCode),
        NegativeConductance,
        OpenAdmissionRequired,
    }
);
use NativePhysicsOpenTimedPlanRecordedFailureCodeV1 as OpenFailureCode;
record!(
    enum NativePhysicsOpenTimedPlanRecordedLowerStageV1 {
        Legacy(LowerStage),
        Gauge,
        Canonical,
        Rank,
        Invariant,
    }
);
use NativePhysicsOpenTimedPlanRecordedLowerStageV1 as OpenLowerStage;
record!(
    struct NativePhysicsOpenTimedPlanRecordedFailureV1 {
        pub attempted_ordinal: Option<u64>,
        pub current_step_index: u64,
        pub class: FailureClass,
        pub cause: OpenFailureCause,
        pub code: Option<OpenFailureCode>,
        pub lower_stage: Option<OpenLowerStage>,
        pub schedule_selection: Option<ScheduleSelection>,
        pub roster_selection: Option<RosterSelection>,
        pub lookup_active_work: Option<Work>,
        pub schedule_error: Option<ScheduleError>,
        pub open_diagnostic: Option<OpenDiagnostic>,
    }
);
use NativePhysicsOpenTimedPlanRecordedFailureV1 as OpenFailure;
record!(
    enum NativePhysicsOpenTimedPlanRecordedDiagnosticCauseV1 {
        Floating,
        SingularWitness,
        Unproven,
        GaugeError,
        CanonicalError,
        RankError,
        Invariant,
        Lower,
    }
);
use NativePhysicsOpenTimedPlanRecordedDiagnosticCauseV1 as OpenDiagnosticCause;
record!(
    struct NativePhysicsOpenTimedPlanRecordedDiagnosticV1 {
        pub cause: OpenDiagnosticCause,
        pub gauge: Option<OpenGauge>,
        pub canonical: Option<OpenCanonical>,
        pub rank: Option<OpenRank>,
        pub active: Option<OpenActiveDiagnostic>,
    }
);
use NativePhysicsOpenTimedPlanRecordedDiagnosticV1 as OpenDiagnostic;
record!(
    enum NativePhysicsOpenTimedPlanRecordedGaugeOutcomeV1 {
        Referenced {
            ground_root: u64,
        },
        Floating {
            node: u64,
            component_root: u64,
            ground_root: u64,
        },
    }
);
use NativePhysicsOpenTimedPlanRecordedGaugeOutcomeV1 as OpenGaugeOutcome;
record!(
    struct NativePhysicsOpenTimedPlanRecordedGaugeV1 {
        pub outcome: OpenGaugeOutcome,
        pub open_devices: u64,
        pub authorized: u128,
    }
);
use NativePhysicsOpenTimedPlanRecordedGaugeV1 as OpenGauge;
record!(
    struct NativePhysicsOpenTimedPlanRecordedCanonicalV1 {
        pub nnz: u64,
        pub prepaid: u128,
        pub ptr_owner: Owner,
        pub row_owner: Owner,
        pub value_owner: Owner,
    }
);
use NativePhysicsOpenTimedPlanRecordedCanonicalV1 as OpenCanonical;
record!(
    enum NativePhysicsOpenTimedPlanRecordedRankOutcomeV1 {
        Proven {
            proof: OpenRankProof,
        },
        SingularWitness {
            code: OpenSingularCode,
            site: OpenRankSite,
        },
        Unproven {
            code: OpenUnprovenCode,
            site: OpenRankSite,
        },
    }
);
use NativePhysicsOpenTimedPlanRecordedRankOutcomeV1 as OpenRankOutcome;
record!(
    struct NativePhysicsOpenTimedPlanRecordedRankV1 {
        pub outcome: OpenRankOutcome,
        pub authorized: u128,
    }
);
use NativePhysicsOpenTimedPlanRecordedRankV1 as OpenRank;
record!(
    struct NativePhysicsOpenTimedPlanRecordedRankSiteV1 {
        pub row: Option<u64>,
        pub column: Option<u64>,
        pub slot: Option<u64>,
        pub index: Option<u64>,
    }
);
use NativePhysicsOpenTimedPlanRecordedRankSiteV1 as OpenRankSite;
record!(
    enum NativePhysicsOpenTimedPlanRecordedSingularCodeV1 {
        EmptyColumn,
        EmptyRow,
        ReducedEmptyRow,
    }
);
use NativePhysicsOpenTimedPlanRecordedSingularCodeV1 as OpenSingularCode;
labels!(singular_code,OpenSingularCode,b"EmptyColumn"=>EmptyColumn,b"EmptyRow"=>EmptyRow,b"ReducedEmptyRow"=>ReducedEmptyRow);
record!(
    enum NativePhysicsOpenTimedPlanRecordedUnprovenCodeV1 {
        ActiveSetMismatch,
        MissingDiagonal,
        DominanceBoundOverflow,
        NotWeaklyDominant,
        UnreachableStrictRow,
    }
);
use NativePhysicsOpenTimedPlanRecordedUnprovenCodeV1 as OpenUnprovenCode;
labels!(unproven_code,OpenUnprovenCode,b"ActiveSetMismatch"=>ActiveSetMismatch,b"MissingDiagonal"=>MissingDiagonal,b"DominanceBoundOverflow"=>DominanceBoundOverflow,b"NotWeaklyDominant"=>NotWeaklyDominant,b"UnreachableStrictRow"=>UnreachableStrictRow);
record!(
    enum NativePhysicsOpenTimedPlanRecordedGaugeStageV1 {
        Entry,
        Bind,
        Validate,
        Metadata,
        Admit,
        Allocate,
        Initialize,
        Device,
        Drive,
        Union,
        Ground,
        Verify,
        ScratchRelease,
        Seal,
    }
);
use NativePhysicsOpenTimedPlanRecordedGaugeStageV1 as OpenGaugeStage;
labels!(gauge_stage,OpenGaugeStage,b"Entry"=>Entry,b"Bind"=>Bind,b"Validate"=>Validate,b"Metadata"=>Metadata,b"Admit"=>Admit,b"Allocate"=>Allocate,b"Initialize"=>Initialize,b"Device"=>Device,b"Drive"=>Drive,b"Union"=>Union,b"Ground"=>Ground,b"Verify"=>Verify,b"ScratchRelease"=>ScratchRelease,b"Seal"=>Seal);
record!(
    enum NativePhysicsOpenTimedPlanRecordedRankStageV1 {
        Entry,
        Bind,
        Validate,
        Metadata,
        Admit,
        Allocate,
        Initialize,
        Count,
        Seed,
        Peel,
        ActiveSet,
        DominanceInit,
        DominanceScan,
        DominanceCheck,
        Reach,
        Verify,
        ScratchRelease,
        Seal,
    }
);
use NativePhysicsOpenTimedPlanRecordedRankStageV1 as OpenRankStage;
labels!(rank_stage,OpenRankStage,b"Entry"=>Entry,b"Bind"=>Bind,b"Validate"=>Validate,b"Metadata"=>Metadata,b"Admit"=>Admit,b"Allocate"=>Allocate,b"Initialize"=>Initialize,b"Count"=>Count,b"Seed"=>Seed,b"Peel"=>Peel,b"ActiveSet"=>ActiveSet,b"DominanceInit"=>DominanceInit,b"DominanceScan"=>DominanceScan,b"DominanceCheck"=>DominanceCheck,b"Reach"=>Reach,b"Verify"=>Verify,b"ScratchRelease"=>ScratchRelease,b"Seal"=>Seal);
record!(
    enum NativePhysicsOpenTimedPlanRecordedActiveCodeV1 {
        Policy,
        Cancelled,
        Unavailable,
        ForeignOwner,
        StaleToken,
        Closed,
        InvalidRequest,
        Representation,
        Overflow,
        MetadataLimit,
        ResidentLimit,
        HeadroomLimit,
        PayloadLimit,
        WorkLimit,
        DiskLimit,
        WorkerLimit,
        Alloc,
        Capacity,
        ForeignContext,
        WrongJob,
        WrongSource,
        Shape,
        InvalidTolerance,
        UnsupportedMode,
        InvalidDamping,
        InvalidMeritScale,
        MeritNotDecreased,
        MeritUncertain,
        InconsistentZeroRow,
        NormalizationArithmetic,
        ResidualArithmetic,
        ToleranceExceeded,
        Invariant,
        InvalidShape,
        CountOverflow,
        Length,
        StoredExceedsLogical,
        PointerStart,
        PointerEnd,
        PointerOrder,
        PointerRange,
        RowRange,
        RowOrder,
        NonFinite,
        ExplicitZero,
        GaugeRepresentation,
        GaugeInvariant,
    }
);
use NativePhysicsOpenTimedPlanRecordedActiveCodeV1 as OpenActiveCode;
labels!(active_code,OpenActiveCode,b"Policy"=>Policy,b"Cancelled"=>Cancelled,b"Unavailable"=>Unavailable,b"ForeignOwner"=>ForeignOwner,b"StaleToken"=>StaleToken,b"Closed"=>Closed,b"InvalidRequest"=>InvalidRequest,b"Representation"=>Representation,b"Overflow"=>Overflow,b"MetadataLimit"=>MetadataLimit,b"ResidentLimit"=>ResidentLimit,b"HeadroomLimit"=>HeadroomLimit,b"PayloadLimit"=>PayloadLimit,b"WorkLimit"=>WorkLimit,b"DiskLimit"=>DiskLimit,b"WorkerLimit"=>WorkerLimit,b"Alloc"=>Alloc,b"Capacity"=>Capacity,b"ForeignContext"=>ForeignContext,b"WrongJob"=>WrongJob,b"WrongSource"=>WrongSource,b"Shape"=>Shape,b"InvalidTolerance"=>InvalidTolerance,b"UnsupportedMode"=>UnsupportedMode,b"InvalidDamping"=>InvalidDamping,b"InvalidMeritScale"=>InvalidMeritScale,b"MeritNotDecreased"=>MeritNotDecreased,b"MeritUncertain"=>MeritUncertain,b"InconsistentZeroRow"=>InconsistentZeroRow,b"NormalizationArithmetic"=>NormalizationArithmetic,b"ResidualArithmetic"=>ResidualArithmetic,b"ToleranceExceeded"=>ToleranceExceeded,b"Invariant"=>Invariant,b"InvalidShape"=>InvalidShape,b"CountOverflow"=>CountOverflow,b"Length"=>Length,b"StoredExceedsLogical"=>StoredExceedsLogical,b"PointerStart"=>PointerStart,b"PointerEnd"=>PointerEnd,b"PointerOrder"=>PointerOrder,b"PointerRange"=>PointerRange,b"RowRange"=>RowRange,b"RowOrder"=>RowOrder,b"NonFinite"=>NonFinite,b"ExplicitZero"=>ExplicitZero,b"representation"=>GaugeRepresentation,b"invariant"=>GaugeInvariant);
fn gauge_code_allowed(c: OpenActiveCode) -> bool {
    matches!(
        c,
        OpenActiveCode::Policy
            | OpenActiveCode::Cancelled
            | OpenActiveCode::Unavailable
            | OpenActiveCode::ForeignOwner
            | OpenActiveCode::StaleToken
            | OpenActiveCode::Closed
            | OpenActiveCode::InvalidRequest
            | OpenActiveCode::Representation
            | OpenActiveCode::Overflow
            | OpenActiveCode::MetadataLimit
            | OpenActiveCode::ResidentLimit
            | OpenActiveCode::HeadroomLimit
            | OpenActiveCode::PayloadLimit
            | OpenActiveCode::WorkLimit
            | OpenActiveCode::DiskLimit
            | OpenActiveCode::WorkerLimit
            | OpenActiveCode::Alloc
            | OpenActiveCode::Capacity
            | OpenActiveCode::ForeignContext
            | OpenActiveCode::WrongJob
            | OpenActiveCode::WrongSource
            | OpenActiveCode::Shape
            | OpenActiveCode::InvalidTolerance
            | OpenActiveCode::UnsupportedMode
            | OpenActiveCode::InvalidDamping
            | OpenActiveCode::InvalidMeritScale
            | OpenActiveCode::MeritNotDecreased
            | OpenActiveCode::MeritUncertain
            | OpenActiveCode::InconsistentZeroRow
            | OpenActiveCode::NormalizationArithmetic
            | OpenActiveCode::ResidualArithmetic
            | OpenActiveCode::ToleranceExceeded
            | OpenActiveCode::Invariant
            | OpenActiveCode::GaugeRepresentation
            | OpenActiveCode::GaugeInvariant
    )
}
fn rank_code_allowed(c: OpenActiveCode) -> bool {
    matches!(
        c,
        OpenActiveCode::Policy
            | OpenActiveCode::Cancelled
            | OpenActiveCode::Unavailable
            | OpenActiveCode::ForeignOwner
            | OpenActiveCode::StaleToken
            | OpenActiveCode::Closed
            | OpenActiveCode::InvalidRequest
            | OpenActiveCode::Representation
            | OpenActiveCode::Overflow
            | OpenActiveCode::MetadataLimit
            | OpenActiveCode::ResidentLimit
            | OpenActiveCode::HeadroomLimit
            | OpenActiveCode::PayloadLimit
            | OpenActiveCode::WorkLimit
            | OpenActiveCode::DiskLimit
            | OpenActiveCode::WorkerLimit
            | OpenActiveCode::Alloc
            | OpenActiveCode::Capacity
            | OpenActiveCode::ForeignContext
            | OpenActiveCode::WrongJob
            | OpenActiveCode::WrongSource
            | OpenActiveCode::InvalidShape
            | OpenActiveCode::Invariant
    )
}
fn canonical_code_allowed(c: OpenActiveCode) -> bool {
    matches!(
        c,
        OpenActiveCode::Policy
            | OpenActiveCode::Cancelled
            | OpenActiveCode::Unavailable
            | OpenActiveCode::ForeignOwner
            | OpenActiveCode::StaleToken
            | OpenActiveCode::Closed
            | OpenActiveCode::InvalidRequest
            | OpenActiveCode::Representation
            | OpenActiveCode::Overflow
            | OpenActiveCode::MetadataLimit
            | OpenActiveCode::ResidentLimit
            | OpenActiveCode::HeadroomLimit
            | OpenActiveCode::PayloadLimit
            | OpenActiveCode::WorkLimit
            | OpenActiveCode::DiskLimit
            | OpenActiveCode::WorkerLimit
            | OpenActiveCode::Alloc
            | OpenActiveCode::Capacity
            | OpenActiveCode::ForeignContext
            | OpenActiveCode::WrongJob
            | OpenActiveCode::CountOverflow
            | OpenActiveCode::Length
            | OpenActiveCode::StoredExceedsLogical
            | OpenActiveCode::PointerStart
            | OpenActiveCode::PointerEnd
            | OpenActiveCode::PointerOrder
            | OpenActiveCode::PointerRange
            | OpenActiveCode::RowRange
            | OpenActiveCode::RowOrder
            | OpenActiveCode::NonFinite
            | OpenActiveCode::ExplicitZero
    )
}
record!(
    enum NativePhysicsOpenTimedPlanRecordedActiveDiagnosticV1 {
        Gauge {
            stage: OpenGaugeStage,
            record: Option<u64>,
            node: Option<u64>,
            index: Option<u64>,
            cause: OpenActiveCode,
            open_devices: u64,
            authorized: u128,
        },
        Canonical {
            prepaid: u128,
            cause: OpenActiveCode,
        },
        Rank {
            stage: OpenRankStage,
            site: OpenRankSite,
            cause: OpenActiveCode,
            authorized: u128,
        },
    }
);
use NativePhysicsOpenTimedPlanRecordedActiveDiagnosticV1 as OpenActiveDiagnostic;

#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsOpenTimedPlanRecordedEventV1<'a> {
    Header(Header),
    StateBegin {
        state: State,
        nonlinear_json: &'a str,
        physical_json: &'a str,
        proof: OpenProof,
    },
    Point(OpenPoint),
    Failure(OpenFailure),
    End(End),
}
use NativePhysicsOpenTimedPlanRecordedEventV1 as OpenEvent;
pub trait NativePhysicsOpenTimedPlanRecordedConsumerV1 {
    fn consume(&mut self, event: OpenEvent<'_>) -> Result<(), ConsumerStop>;
}
use NativePhysicsOpenTimedPlanRecordedConsumerV1 as OpenConsumer;

#[derive(Clone, Copy)]
struct Open;
impl Open {
    fn fields(f: OpenFailure) -> FailureFields<Self> {
        FailureFields {
            attempted_ordinal: f.attempted_ordinal,
            current_step_index: f.current_step_index,
            class: f.class,
            cause: f.cause,
            code: f.code,
            lower_stage: f.lower_stage,
            schedule_selection: f.schedule_selection,
            roster_selection: f.roster_selection,
            lookup_active_work: f.lookup_active_work,
            schedule_error: f.schedule_error,
        }
    }
}
fn rank_proof(p: &mut Parser<'_>) -> Parsed<OpenRankProof> {
    match p.string()? {
        b"singleton" => Ok(OpenRankProof::Singleton),
        b"weakly_chained_dominant" => Ok(OpenRankProof::WeaklyChainedDominant),
        _ => Err(Code::Protocol),
    }
}
pub(super) fn gauge_bounds(h: &Header, count: u64) -> Parsed<(u128, u128)> {
    let m = inc(h.nodes)?;
    let depth = u128::from(1 + m.ilog2());
    let m = u128::from(m);
    let k = u128::from(h.devices);
    let base = 64 + 2 * m + 24 * k;
    Ok((
        base + u128::from(count),
        base + 2 * k * (2 * depth + 1) + m * depth + u128::from(h.nodes),
    ))
}
fn rank_bounds(h: &Header, z: u64) -> (u128, u128) {
    let n = u128::from(h.unknowns);
    let z = u128::from(z);
    (64 + 16 * n + 4 * z, 64 + 50 * n + 24 * z)
}
fn canonical_fee(h: &Header, z: u64) -> u128 {
    let n = u128::from(h.unknowns);
    2 * (n + 1) + n + 4 * u128::from(z)
}
pub(super) fn live_owner(
    h: &Header,
    owner: Owner,
    next: Option<State>,
    current: Option<State>,
    older: Option<State>,
    right: Option<[Owner; 3]>,
) -> bool {
    static_owners(h)
        .iter()
        .flatten()
        .chain(h.initial_drive_owner_ids.iter())
        .any(|v| v.slot == owner.slot)
        || [next, current, older].iter().flatten().any(|s| {
            s.x_owner_id.slot == owner.slot
                || s.drive_owner_ids.iter().any(|v| v.slot == owner.slot)
        })
        || right.is_some_and(|ids| ids.iter().any(|v| v.slot == owner.slot))
}
pub(super) fn check_canonical(
    c: OpenCanonical,
    h: &Header,
    next: Option<State>,
    current: Option<State>,
    older: Option<State>,
    right: Option<[Owner; 3]>,
    last: Option<OpenProof>,
) -> Parsed<()> {
    let ids = [c.ptr_owner, c.row_owner, c.value_owner];
    unique(&ids.map(Some))?;
    protocol(
        u128::from(c.nnz) <= u128::from(h.unknowns) * u128::from(h.unknowns)
            && c.prepaid == canonical_fee(h, c.nnz),
    )?;
    for (i, owner) in ids.into_iter().enumerate() {
        if i < 2 && [c.ptr_owner, c.row_owner] == h.structure_owner_ids {
            continue;
        }
        protocol(!live_owner(h, owner, next, current, older, right))?;
        if let Some(p) = last {
            for prior in [p.csc_ptr_owner, p.csc_row_owner, p.csc_value_owner] {
                protocol(prior.slot != owner.slot || owner.generation > prior.generation)?;
            }
        }
    }
    Ok(())
}
pub(super) fn key_owner(p: &mut Parser<'_>, k: &[u8]) -> Parsed<Owner> {
    p.lit(k)?;
    recorded_owner(p)
}
fn parse_proof(p: &mut Parser<'_>) -> Parsed<OpenProof> {
    p.lit(b",\"open_proof\":{\"gauge\":")?;
    p.label(b"referenced")?;
    let ground_root = key_u(p, b",\"ground_root\":")?;
    let open_devices = key_u(p, b",\"open_devices\":")?;
    let gauge_authorized = key_u128(p, b",\"gauge_authorized\":")?;
    let csc_nnz = key_u(p, b",\"csc_nnz\":")?;
    let csc_ptr_owner = key_owner(p, b",\"csc_ptr_owner\":")?;
    let csc_row_owner = key_owner(p, b",\"csc_row_owner\":")?;
    let csc_value_owner = key_owner(p, b",\"csc_value_owner\":")?;
    let canonical_prepaid = key_u128(p, b",\"canonical_prepaid\":")?;
    p.lit(b",\"rank\":")?;
    let rank = rank_proof(p)?;
    let rank_authorized = key_u128(p, b",\"rank_authorized\":")?;
    p.lit(b"}")?;
    Ok(OpenProof {
        ground_root,
        open_devices,
        gauge_authorized,
        csc_nnz,
        csc_ptr_owner,
        csc_row_owner,
        csc_value_owner,
        canonical_prepaid,
        rank,
        rank_authorized,
    })
}
fn proof_canonical(p: OpenProof) -> OpenCanonical {
    OpenCanonical {
        nnz: p.csc_nnz,
        prepaid: p.canonical_prepaid,
        ptr_owner: p.csc_ptr_owner,
        row_owner: p.csc_row_owner,
        value_owner: p.csc_value_owner,
    }
}
pub(super) fn gauge_prefix(p: &mut Parser<'_>) -> Parsed<OpenGauge> {
    p.lit(b"{\"outcome\":")?;
    let outcome = match p.string()? {
        b"referenced" => OpenGaugeOutcome::Referenced {
            ground_root: key_u(p, b",\"ground_root\":")?,
        },
        b"floating" => OpenGaugeOutcome::Floating {
            node: key_u(p, b",\"node\":")?,
            component_root: key_u(p, b",\"component_root\":")?,
            ground_root: key_u(p, b",\"ground_root\":")?,
        },
        _ => return Err(Code::Protocol),
    };
    let open_devices = key_u(p, b",\"open_devices\":")?;
    let authorized = key_u128(p, b",\"authorized\":")?;
    p.lit(b"}")?;
    Ok(OpenGauge {
        outcome,
        open_devices,
        authorized,
    })
}
pub(super) fn canonical_prefix(p: &mut Parser<'_>) -> Parsed<OpenCanonical> {
    let nnz = key_u(p, b"{\"nnz\":")?;
    let prepaid = key_u128(p, b",\"prepaid\":")?;
    let ptr_owner = key_owner(p, b",\"ptr_owner\":")?;
    let row_owner = key_owner(p, b",\"row_owner\":")?;
    let value_owner = key_owner(p, b",\"value_owner\":")?;
    p.lit(b"}")?;
    Ok(OpenCanonical {
        nnz,
        prepaid,
        ptr_owner,
        row_owner,
        value_owner,
    })
}
fn rank_site(p: &mut Parser<'_>) -> Parsed<OpenRankSite> {
    let row = key_opt(p, b"{\"row\":")?;
    let column = key_opt(p, b",\"column\":")?;
    let slot = key_opt(p, b",\"slot\":")?;
    let index = key_opt(p, b",\"index\":")?;
    p.lit(b"}")?;
    Ok(OpenRankSite {
        row,
        column,
        slot,
        index,
    })
}
fn rank_prefix(p: &mut Parser<'_>) -> Parsed<OpenRank> {
    p.lit(b"{\"outcome\":")?;
    let outcome = match p.string()? {
        b"proven" => {
            p.lit(b",\"proof\":")?;
            OpenRankOutcome::Proven {
                proof: rank_proof(p)?,
            }
        }
        b"singular_witness" => {
            p.lit(b",\"code\":")?;
            let code = singular_code(p.string()?)?;
            p.lit(b",\"site\":")?;
            OpenRankOutcome::SingularWitness {
                code,
                site: rank_site(p)?,
            }
        }
        b"unproven" => {
            p.lit(b",\"code\":")?;
            let code = unproven_code(p.string()?)?;
            p.lit(b",\"site\":")?;
            OpenRankOutcome::Unproven {
                code,
                site: rank_site(p)?,
            }
        }
        _ => return Err(Code::Protocol),
    };
    let authorized = key_u128(p, b",\"authorized\":")?;
    p.lit(b"}")?;
    Ok(OpenRank {
        outcome,
        authorized,
    })
}
fn active_diagnostic(p: &mut Parser<'_>, dc: OpenDiagnosticCause) -> Parsed<OpenActiveDiagnostic> {
    let a = match dc {
        OpenDiagnosticCause::GaugeError => {
            p.lit(b"{\"stage\":")?;
            let stage = gauge_stage(p.string()?)?;
            let record = key_opt(p, b",\"record\":")?;
            let node = key_opt(p, b",\"node\":")?;
            let index = key_opt(p, b",\"index\":")?;
            p.lit(b",\"cause\":")?;
            let cause = active_code(p.string()?)?;
            let open_devices = key_u(p, b",\"open_devices\":")?;
            let authorized = key_u128(p, b",\"authorized\":")?;
            OpenActiveDiagnostic::Gauge {
                stage,
                record,
                node,
                index,
                cause,
                open_devices,
                authorized,
            }
        }
        OpenDiagnosticCause::CanonicalError => {
            let prepaid = key_u128(p, b"{\"prepaid\":")?;
            p.lit(b",\"cause\":")?;
            let cause = active_code(p.string()?)?;
            OpenActiveDiagnostic::Canonical { prepaid, cause }
        }
        OpenDiagnosticCause::RankError => {
            p.lit(b"{\"stage\":")?;
            let stage = rank_stage(p.string()?)?;
            p.lit(b",\"site\":")?;
            let site = rank_site(p)?;
            p.lit(b",\"cause\":")?;
            let cause = active_code(p.string()?)?;
            let authorized = key_u128(p, b",\"authorized\":")?;
            OpenActiveDiagnostic::Rank {
                stage,
                site,
                cause,
                authorized,
            }
        }
        _ => return Err(Code::Protocol),
    };
    p.lit(b"}")?;
    Ok(a)
}
fn parse_diagnostic(p: &mut Parser<'_>) -> Parsed<OpenDiagnostic> {
    p.lit(b"{\"cause\":")?;
    use OpenDiagnosticCause as D;
    let cause = match p.string()? {
        b"floating" => D::Floating,
        b"singular_witness" => D::SingularWitness,
        b"unproven" => D::Unproven,
        b"gauge_error" => D::GaugeError,
        b"canonical_error" => D::CanonicalError,
        b"rank_error" => D::RankError,
        b"invariant" => D::Invariant,
        b"lower" => D::Lower,
        _ => return Err(Code::Protocol),
    };
    p.lit(b",\"gauge\":")?;
    let gauge = opt(p, gauge_prefix)?;
    p.lit(b",\"canonical\":")?;
    let canonical = opt(p, canonical_prefix)?;
    p.lit(b",\"rank\":")?;
    let rank = opt(p, rank_prefix)?;
    p.lit(b",\"active\":")?;
    let active = opt(p, |p| active_diagnostic(p, cause))?;
    p.lit(b"}")?;
    Ok(OpenDiagnostic {
        cause,
        gauge,
        canonical,
        rank,
        active,
    })
}
fn check_rank_site(s: OpenRankSite, h: &Header, z: u64) -> Parsed<()> {
    protocol(
        s.row.is_none_or(|v| v < h.unknowns)
            && s.column.is_none_or(|v| v < h.unknowns)
            && s.slot.is_none_or(|v| v < z)
            && s.index.is_none_or(|v| v <= h.unknowns.max(z)),
    )
}
fn check_diagnostic(
    f: OpenFailure,
    d: OpenDiagnostic,
    h: &Header,
    current: State,
    older: Option<State>,
    last: Option<OpenProof>,
) -> Parsed<()> {
    use OpenDiagnosticCause as D;
    use OpenLowerStage as L;
    use OpenRankOutcome as Q;
    let referenced = d
        .gauge
        .is_some_and(|g| matches!(g.outcome, OpenGaugeOutcome::Referenced { .. }));
    let floating = d
        .gauge
        .is_some_and(|g| matches!(g.outcome, OpenGaugeOutcome::Floating { .. }));
    let proven = d
        .rank
        .is_some_and(|r| matches!(r.outcome, Q::Proven { .. }));
    let singular = d
        .rank
        .is_some_and(|r| matches!(r.outcome, Q::SingularWitness { .. }));
    let unproven = d
        .rank
        .is_some_and(|r| matches!(r.outcome, Q::Unproven { .. }));
    protocol(d.canonical.is_none() || referenced)?;
    protocol(d.rank.is_none() || d.canonical.is_some())?;
    let stage = match d.cause {
        D::Floating | D::GaugeError => L::Gauge,
        D::CanonicalError => L::Canonical,
        D::RankError | D::SingularWitness | D::Unproven => L::Rank,
        D::Invariant => L::Invariant,
        D::Lower => f.lower_stage.ok_or(Code::Protocol)?,
    };
    protocol(f.lower_stage == Some(stage))?;
    protocol(match d.cause {
        D::Floating => floating && d.active.is_none(),
        D::SingularWitness => referenced && singular && d.active.is_none(),
        D::Unproven => referenced && unproven && d.active.is_none(),
        D::GaugeError => {
            d.gauge.is_none() && matches!(d.active, Some(OpenActiveDiagnostic::Gauge { .. }))
        }
        D::CanonicalError => {
            referenced
                && d.canonical.is_none()
                && matches!(d.active, Some(OpenActiveDiagnostic::Canonical { .. }))
        }
        D::RankError => {
            referenced
                && d.canonical.is_some()
                && d.rank.is_none()
                && matches!(d.active, Some(OpenActiveDiagnostic::Rank { .. }))
        }
        D::Invariant => d.active.is_none(),
        D::Lower => {
            referenced
                && proven
                && d.active.is_none()
                && f.cause == OpenFailureCause::Legacy(FailureCause::Acceptance)
                && matches!(
                    stage,
                    L::Legacy(LowerStage::Physical | LowerStage::Repin | LowerStage::Publish)
                )
        }
    })?;
    protocol((d.cause == D::Lower) == (f.cause != OpenFailureCause::OpenDiagnostic))?;
    if let Some(g) = d.gauge {
        let count = match g.outcome {
            OpenGaugeOutcome::Referenced { ground_root } => {
                protocol(ground_root <= h.nodes)?;
                h.nodes
            }
            OpenGaugeOutcome::Floating {
                node,
                component_root,
                ground_root,
            } => {
                protocol(
                    node < h.nodes
                        && component_root <= h.nodes
                        && ground_root <= h.nodes
                        && component_root != ground_root,
                )?;
                inc(node)?
            }
        };
        let (lo, hi) = gauge_bounds(h, count)?;
        protocol(g.open_devices <= h.devices && (lo..=hi).contains(&g.authorized))?;
    }
    if let Some(c) = d.canonical {
        check_canonical(
            c,
            h,
            None,
            Some(current),
            older,
            f.roster_selection.map(|r| r.right_drive_owner_ids),
            last,
        )?;
        if let Some(r) = d.rank {
            let (lo, hi) = rank_bounds(h, c.nnz);
            let lo = match r.outcome {
                Q::Proven { .. } => {
                    protocol(c.nnz >= h.unknowns)?;
                    lo
                }
                Q::SingularWitness { site, .. } => {
                    check_rank_site(site, h, c.nnz)?;
                    64 + 8 * u128::from(h.unknowns)
                }
                Q::Unproven { site, .. } => {
                    check_rank_site(site, h, c.nnz)?;
                    lo
                }
            };
            protocol((lo..=hi).contains(&r.authorized))?;
        }
    }
    if let Some(a) = d.active {
        match a {
            OpenActiveDiagnostic::Gauge {
                record,
                node,
                index,
                cause,
                open_devices,
                authorized,
                ..
            } => {
                protocol(
                    gauge_code_allowed(cause)
                        && record.is_none_or(|v| v < h.devices)
                        && node.is_none_or(|v| v <= h.nodes)
                        && index.is_none_or(|v| v <= h.nodes)
                        && open_devices <= h.devices
                        && authorized <= gauge_bounds(h, 0)?.1,
                )?;
            }
            OpenActiveDiagnostic::Canonical { prepaid, cause } => {
                let max_z = h.unknowns.saturating_mul(h.unknowns);
                protocol(canonical_code_allowed(cause) && prepaid <= canonical_fee(h, max_z))?;
            }
            OpenActiveDiagnostic::Rank {
                site,
                cause,
                authorized,
                ..
            } => {
                let z = d.canonical.ok_or(Code::Protocol)?.nnz;
                check_rank_site(site, h, z)?;
                protocol(rank_code_allowed(cause) && authorized <= rank_bounds(h, z).1)?;
            }
        }
    }
    Ok(())
}
pub(super) fn sum_work(values: &[u128]) -> Parsed<u128> {
    values
        .iter()
        .try_fold(0u128, |a, b| a.checked_add(*b).ok_or(Code::Protocol))
}
impl Wire for Open {
    type Extra = ();
    type Cause = OpenFailureCause;
    type Code = OpenFailureCode;
    type Stage = OpenLowerStage;
    type Failure = OpenFailure;
    type Proof = OpenProof;
    type LastProof = Option<OpenProof>;
    type Event<'a> = OpenEvent<'a>;
    type Consumer<'a> = dyn OpenConsumer + 'a;
    const SCHEMA: u64 = 7;
    const PROGRAM_SCHEMA: u64 = 3;
    const SCOPE: &'static [u8] = b"timed-plan-open-discrete";
    const FORMAT: &'static [u8] = b"NVMNATEXT5";
    const STATE_TARIFF: u128 = 384;
    const FAILURE_TARIFF: u128 = 384;
    fn failure_cause(raw: &[u8]) -> Parsed<OpenFailureCause> {
        if raw == b"open_diagnostic" {
            Ok(OpenFailureCause::OpenDiagnostic)
        } else {
            failure_cause(raw).map(OpenFailureCause::Legacy)
        }
    }
    fn failure_code(raw: &[u8]) -> Parsed<OpenFailureCode> {
        match raw {
            b"NegativeConductance" => Ok(OpenFailureCode::NegativeConductance),
            b"OpenAdmissionRequired" => Ok(OpenFailureCode::OpenAdmissionRequired),
            _ => failure_code(raw).map(OpenFailureCode::Legacy),
        }
    }
    fn lower_stage(raw: &[u8]) -> Parsed<OpenLowerStage> {
        match raw {
            b"gauge" => Ok(OpenLowerStage::Gauge),
            b"canonical" => Ok(OpenLowerStage::Canonical),
            b"rank" => Ok(OpenLowerStage::Rank),
            b"invariant" => Ok(OpenLowerStage::Invariant),
            _ => lower_stage(raw).map(OpenLowerStage::Legacy),
        }
    }
    fn failure(p: &mut Parser<'_>, f: FailureFields<Self>) -> Parsed<OpenFailure> {
        p.lit(b",\"open_diagnostic\":")?;
        let open_diagnostic = opt(p, parse_diagnostic)?;
        Ok(OpenFailure {
            attempted_ordinal: f.attempted_ordinal,
            current_step_index: f.current_step_index,
            class: f.class,
            cause: f.cause,
            code: f.code,
            lower_stage: f.lower_stage,
            schedule_selection: f.schedule_selection,
            roster_selection: f.roster_selection,
            lookup_active_work: f.lookup_active_work,
            schedule_error: f.schedule_error,
            open_diagnostic,
        })
    }
    fn validate_failure(
        f: OpenFailure,
        h: &Header,
        current: State,
        older: Option<State>,
        last: Option<OpenProof>,
        events: u64,
    ) -> Parsed<()> {
        match f.cause {
            OpenFailureCause::Legacy(cause) => {
                let code = f.code.map(|code| match code {
                    OpenFailureCode::Legacy(c) => FailureCodeDomain::Legacy(c),
                    OpenFailureCode::NegativeConductance
                    | OpenFailureCode::OpenAdmissionRequired => FailureCodeDomain::OpenDrive,
                });
                let lower_stage = match f.lower_stage {
                    Some(OpenLowerStage::Legacy(s)) => Some(s),
                    None => None,
                    _ => return Err(Code::Protocol),
                };
                validate_failure(
                    Self::fields(f),
                    cause,
                    lower_stage,
                    code,
                    h,
                    current,
                    events,
                )?;
            }
            OpenFailureCause::OpenDiagnostic => {
                protocol(
                    matches!(f.class, FailureClass::Advance | FailureClass::Event)
                        && f.code.is_none()
                        && f.schedule_error.is_none()
                        && f.lookup_active_work.is_none()
                        && f.open_diagnostic.is_some(),
                )?;
                validate_failure_selection(Self::fields(f), h, current, events)?;
            }
        }
        if let Some(d) = f.open_diagnostic {
            check_diagnostic(f, d, h, current, older, last)?;
        }
        Ok(())
    }
    fn proof(
        p: &mut Parser<'_>,
        h: &Header,
        state: State,
        current: Option<State>,
        older: Option<State>,
        last: Option<OpenProof>,
    ) -> Parsed<OpenProof> {
        let q = parse_proof(p)?;
        let (lo, hi) = gauge_bounds(h, h.nodes)?;
        protocol(
            q.ground_root <= h.nodes
                && q.open_devices <= h.devices
                && (lo..=hi).contains(&q.gauge_authorized)
                && q.csc_nnz >= h.unknowns,
        )?;
        check_canonical(
            proof_canonical(q),
            h,
            Some(state),
            current,
            older,
            None,
            last,
        )?;
        let (lo, hi) = rank_bounds(h, q.csc_nnz);
        protocol((lo..=hi).contains(&q.rank_authorized))?;
        Ok(q)
    }
    fn proof_work(q: OpenProof) -> Parsed<u128> {
        sum_work(&[q.gauge_authorized, q.canonical_prepaid, q.rank_authorized])
    }
    fn failure_work(f: OpenFailure) -> Parsed<u128> {
        let Some(d) = f.open_diagnostic else {
            return Ok(0);
        };
        let active = match d.active {
            None => 0,
            Some(
                OpenActiveDiagnostic::Gauge { authorized, .. }
                | OpenActiveDiagnostic::Rank { authorized, .. },
            ) => authorized,
            Some(OpenActiveDiagnostic::Canonical { prepaid, .. }) => prepaid,
        };
        sum_work(&[
            d.gauge.map_or(0, |g| g.authorized),
            d.canonical.map_or(0, |c| c.prepaid),
            d.rank.map_or(0, |r| r.authorized),
            active,
        ])
    }
    fn last(q: OpenProof) -> Option<OpenProof> {
        Some(q)
    }
    fn header<'a>(h: Header, _: &()) -> OpenEvent<'a> {
        OpenEvent::Header(h)
    }
    fn state_begin<'a>(
        state: State,
        nonlinear_json: &'a str,
        physical_json: &'a str,
        proof: OpenProof,
    ) -> OpenEvent<'a> {
        OpenEvent::StateBegin {
            state,
            nonlinear_json,
            physical_json,
            proof,
        }
    }
    fn point<'a>(point: Point, proof: OpenProof) -> OpenEvent<'a> {
        OpenEvent::Point(OpenPoint { point, proof })
    }
    fn failure_event<'a>(f: OpenFailure) -> OpenEvent<'a> {
        OpenEvent::Failure(f)
    }
    fn end<'a>(e: End) -> OpenEvent<'a> {
        OpenEvent::End(e)
    }
    fn is_point(e: &OpenEvent<'_>) -> bool {
        matches!(e, OpenEvent::Point(_))
    }
    fn consume(c: &mut Self::Consumer<'_>, e: OpenEvent<'_>) -> Result<(), ConsumerStop> {
        c.consume(e)
    }
}
wrappers!(
    NativePhysicsOpenTimedPlanRecordedFrameDecoderV1,
    NativePhysicsOpenTimedPlanRecordedDecoderV1,
    Open,
    OpenFailure,
    OpenEvent,
    OpenConsumer
);
use NativePhysicsOpenTimedPlanRecordedDecoderV1 as OpenStream;
use NativePhysicsOpenTimedPlanRecordedFrameDecoderV1 as OpenFrame;
impl OpenFrame {
    pub fn last_proof(&self) -> Option<OpenProof> {
        self.0.last_proof
    }
}
impl OpenStream {
    pub fn last_proof(&self) -> Option<OpenProof> {
        self.0.core.last_proof
    }
}
pub const NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_FRAME_BYTES_V1: usize =
    NATIVE_PHYSICS_TIMED_PLAN_RECORDED_FRAME_BYTES_V1;
pub const NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_FRAME_DECODER_INLINE_BYTES_V1: usize =
    size_of::<OpenFrame>();
pub const NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_DECODER_INLINE_BYTES_V1: usize =
    size_of::<OpenStream>();
const OPEN_PARSE_DATA: usize = PARSE_DATA
    + 2 * size_of::<OpenFailure>()
    + size_of::<FailureFields<Open>>()
    + 2 * size_of::<OpenDiagnostic>()
    + 2 * size_of::<OpenProof>()
    + size_of::<OpenCanonical>()
    + size_of::<OpenRank>()
    + size_of::<OpenGauge>()
    + size_of::<OpenActiveDiagnostic>()
    + size_of::<OpenRankSite>()
    + 3 * size_of::<Option<State>>()
    + size_of::<Option<[Owner; 3]>>()
    + size_of::<[Owner; 3]>()
    + size_of::<[u128; 4]>();
pub const NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_ROLES_V1: [usize; 3] = [
    2 * size_of::<OpenFrame>()
        + size_of::<Option<OpenEvent>>()
        + size_of::<Parser>()
        + size_of::<&mut OpenFrame>()
        + size_of::<&[u8]>()
        + size_of::<Error>()
        + 2 * size_of::<u64>()
        + OPEN_PARSE_DATA,
    size_of::<OpenStream>()
        + size_of::<OpenFrame>()
        + size_of::<Option<OpenEvent>>()
        + size_of::<Parser>()
        + size_of::<&mut OpenStream>()
        + size_of::<&mut OpenFrame>()
        + 2 * size_of::<&[u8]>()
        + size_of::<&mut dyn OpenConsumer>()
        + size_of::<&AtomicBool>()
        + size_of::<StreamProgress>()
        + size_of::<Error>()
        + 4 * size_of::<u64>()
        + OPEN_PARSE_DATA,
    size_of::<OpenStream>()
        + size_of::<OpenEvent>()
        + size_of::<&mut OpenStream>()
        + size_of::<&mut dyn OpenConsumer>()
        + size_of::<&AtomicBool>()
        + size_of::<&[u8]>()
        + size_of::<Result<(), ConsumerStop>>()
        + size_of::<Error>()
        + 2 * size_of::<u64>(),
];
pub const NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_BYTES_V1: u64 = {
    let r = NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    let m = max_role(max_role(r[0], r[1]), r[2]);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
