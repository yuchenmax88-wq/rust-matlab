//! Schema8 recorded wire consistency. No numerical execution or retained JSON.
use super::open::{
    canonical_prefix, check_canonical, gauge_bounds, gauge_prefix, key_owner, live_owner, sum_work,
};
use super::*;
type Canonical = NativePhysicsOpenTimedPlanRecordedCanonicalV1;
type Gauge = NativePhysicsOpenTimedPlanRecordedGaugeV1;
type GaugeOutcome = NativePhysicsOpenTimedPlanRecordedGaugeOutcomeV1;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedProfileV1 {
        OrdinaryF64,
        CertifiedPivots,
    }
);
type Profile = NativePhysicsGeneralTimedPlanRecordedProfileV1;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedScalingV1 {
        None,
        ExactPowerOfTwoRows,
    }
);
type Scaling = NativePhysicsGeneralTimedPlanRecordedScalingV1;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedAuditV1 {
        RoundedComponentwise,
        ExactComponentwise,
    }
);
type Audit = NativePhysicsGeneralTimedPlanRecordedAuditV1;
record!(
    struct NativePhysicsGeneralTimedPlanRecordedFactorPolicyV1 {
        pub profile: Profile,
        pub scaling: Scaling,
        pub fill_slots: u64,
    }
);
type FactorPolicy = NativePhysicsGeneralTimedPlanRecordedFactorPolicyV1;
record!(
    struct NativePhysicsGeneralTimedPlanRecordedPolicyV1 {
        pub correction: FactorPolicy,
        pub audit: Audit,
        pub relative_tolerance_bits: u64,
        pub terminal: FactorPolicy,
    }
);
type Policy = NativePhysicsGeneralTimedPlanRecordedPolicyV1;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedRankV1 {
        NumericalOnly,
        ProvenNonSingular,
    }
);
type Rank = NativePhysicsGeneralTimedPlanRecordedRankV1;
record!(
    struct NativePhysicsGeneralTimedPlanRecordedProofV1 {
        pub gauge: Gauge,
        pub canonical: Canonical,
        pub rank: Rank,
        pub factor_owner_ids: [Owner; 2],
        pub factor_prepaid: u128,
        pub factor_authorized: u128,
        pub direction_factor_prepaid: u128,
        pub direction_solve_prepaid: u128,
        pub solver_prepaid: u128,
        pub last_direction_present: bool,
    }
);
type GeneralProof = NativePhysicsGeneralTimedPlanRecordedProofV1;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedFailureCauseV1 {
        Legacy(FailureCause),
        GeneralPolicy,
        GeneralDirection,
        GeneralDiagnostic,
    }
);
type GeneralCause = NativePhysicsGeneralTimedPlanRecordedFailureCauseV1;
type GeneralCode = NativePhysicsOpenTimedPlanRecordedFailureCodeV1;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedLowerStageV1 {
        Legacy(LowerStage),
        Policy,
        Direction,
        Gauge,
        Canonical,
        Factor,
        Invariant,
    }
);
type GeneralStage = NativePhysicsGeneralTimedPlanRecordedLowerStageV1;
record!(
    struct NativePhysicsGeneralTimedPlanRecordedFailureV1 {
        pub attempted_ordinal: Option<u64>,
        pub current_step_index: u64,
        pub class: FailureClass,
        pub cause: GeneralCause,
        pub code: Option<GeneralCode>,
        pub lower_stage: Option<GeneralStage>,
        pub schedule_selection: Option<ScheduleSelection>,
        pub roster_selection: Option<RosterSelection>,
        pub lookup_active_work: Option<Work>,
        pub schedule_error: Option<ScheduleError>,
    }
);
type GeneralFailure = NativePhysicsGeneralTimedPlanRecordedFailureV1;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedLaneV1 {
        None,
        Lower,
        Policy,
        Direction,
        Diagnostic,
    }
);
type Lane = NativePhysicsGeneralTimedPlanRecordedLaneV1;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedDetailCauseV1 {
        Policy,
        Canonical,
        NegativeRhs,
        Factor,
        Solve,
        OriginalAudit,
        Ledger,
        Invariant,
        Gauge,
        Floating,
    }
);
type DetailCause = NativePhysicsGeneralTimedPlanRecordedDetailCauseV1;
record!(
    struct NativePhysicsGeneralTimedPlanRecordedFailurePrefixV1 {
        pub gauge: Option<Gauge>,
        pub canonical: Option<Canonical>,
        pub terminal_rank: Option<Rank>,
        pub directions_present: bool,
        pub direction_factor_prepaid: u128,
        pub direction_solve_prepaid: u128,
        pub solver_prepaid: Option<u128>,
        pub last_direction_present: bool,
    }
);
type Prefix = NativePhysicsGeneralTimedPlanRecordedFailurePrefixV1;
record!(
    struct NativePhysicsGeneralTimedPlanRecordedFailureActiveV1 {
        pub lane: Lane,
        pub cause: Option<DetailCause>,
        pub active_direction_present: bool,
    }
);
type ActiveSummary = NativePhysicsGeneralTimedPlanRecordedFailureActiveV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedEventV1<'a> {
    Header {
        header: Header,
        policy: Policy,
    },
    StateBegin {
        state: State,
        nonlinear_json: &'a str,
        physical_json: &'a str,
    },
    LinearProof {
        ordinal: u64,
        proof: GeneralProof,
        proof_json: &'a str,
    },
    Point {
        point: Point,
        proof: GeneralProof,
    },
    LinearFailurePrefix {
        attempted_ordinal: Option<u64>,
        prefix: Prefix,
        prefix_json: &'a str,
    },
    LinearFailureActive {
        attempted_ordinal: Option<u64>,
        active: ActiveSummary,
        active_json: &'a str,
    },
    Failure(GeneralFailure),
    End(End),
}
type GeneralEvent<'a> = NativePhysicsGeneralTimedPlanRecordedEventV1<'a>;
pub trait NativePhysicsGeneralTimedPlanRecordedConsumerV1 {
    fn consume(&mut self, event: GeneralEvent<'_>) -> Result<(), ConsumerStop>;
}
use NativePhysicsGeneralTimedPlanRecordedConsumerV1 as GeneralConsumer;
record!(
    struct NativePhysicsGeneralTimedPlanRecordedProgressV1 {
        pub common: Progress,
        pub proof_frames: u64,
        pub failure_prefix_seen: bool,
        pub failure_active_seen: bool,
    }
);
type GeneralProgress = NativePhysicsGeneralTimedPlanRecordedProgressV1;
record!(
    struct NativePhysicsGeneralTimedPlanRecordedStreamProgressV1 {
        pub common: StreamProgress,
        pub proof_frames: u64,
        pub failure_prefix_seen: bool,
        pub failure_active_seen: bool,
    }
);
type GeneralStreamProgress = NativePhysicsGeneralTimedPlanRecordedStreamProgressV1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FactorFields {
    rank: Rank,
    owners: [Owner; 2],
    prepaid: u128,
    authorized: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsGeneralTimedPlanRecordedRatioV1 {
    pub row: u64,
    pub num: u64,
    pub den: u64,
    pub ne: i32,
    pub de: i32,
}
use NativePhysicsGeneralTimedPlanRecordedRatioV1 as Ratio;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedAuditFieldsV1 {
    Rounded(u64, u64),
    Exact(Ratio, Ratio),
}
use NativePhysicsGeneralTimedPlanRecordedAuditFieldsV1 as AuditFields;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SolveFields {
    owner: Owner,
    prepaid: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OriginalAuditFields {
    prepaid: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DirectionFields {
    input: Owner,
    c: Option<Canonical>,
    rhs: Option<Owner>,
    f: Option<FactorFields>,
    s: Option<SolveFields>,
    a: Option<OriginalAuditFields>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Directions {
    factor: u128,
    solve: u128,
    solver: Option<u128>,
    last: Option<DirectionFields>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pending {
    attempted: Option<u64>,
    prefix: Prefix,
    active: Option<ActiveSummary>,
    detail: Option<Detail>,
    slots: [u32; 21],
    len: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct GeneralExtra {
    policy: Option<Policy>,
    completed: u64,
    proof_frames: u64,
    pending: Option<Pending>,
    base: bool,
}
#[derive(Clone, Copy)]
struct General;
mod detail;
pub use detail::*;
use detail::{
    CscCause, DefectCause, F64Cause, GaugeCause, LuCause,
    NativePhysicsGeneralTimedPlanRecordedDetailV1 as Detail, OriginalCause, Paid,
};
fn profile(p: &mut Parser<'_>) -> Parsed<Profile> {
    match p.string()? {
        b"ordinary_f64" => Ok(Profile::OrdinaryF64),
        b"certified_pivots" => Ok(Profile::CertifiedPivots),
        _ => Err(Code::Protocol),
    }
}
fn scale(p: &mut Parser<'_>) -> Parsed<Scaling> {
    match p.string()? {
        b"none" => Ok(Scaling::None),
        b"exact_power_of_two_rows" => Ok(Scaling::ExactPowerOfTwoRows),
        _ => Err(Code::Protocol),
    }
}
fn factor_policy(p: &mut Parser<'_>) -> Parsed<FactorPolicy> {
    p.lit(b"{\"profile\":")?;
    let profile = profile(p)?;
    p.lit(b",\"scaling\":")?;
    let scaling = scale(p)?;
    let fill_slots = key_u(p, b",\"fill_slots\":")?;
    p.lit(b"}")?;
    Ok(FactorPolicy {
        profile,
        scaling,
        fill_slots,
    })
}
fn policy(p: &mut Parser<'_>) -> Parsed<Policy> {
    p.lit(b",\"linear_policy\":{\"backend\":")?;
    p.label(b"native_row_pivot_v1")?;
    p.lit(b",\"correction\":")?;
    let correction = factor_policy(p)?;
    p.lit(b",\"solve\":{\"audit\":")?;
    let audit = match p.string()? {
        b"rounded_componentwise" => Audit::RoundedComponentwise,
        b"exact_componentwise" => Audit::ExactComponentwise,
        _ => return Err(Code::Protocol),
    };
    let relative_tolerance_bits = key_bits(p, b",\"relative_tolerance_bits\":")?;
    protocol((0.0..=1.0).contains(&recorded_finite(relative_tolerance_bits)?))?;
    p.lit(b"},\"terminal\":")?;
    let terminal = factor_policy(p)?;
    protocol(terminal.profile == Profile::CertifiedPivots)?;
    p.lit(b"}")?;
    Ok(Policy {
        correction,
        audit,
        relative_tolerance_bits,
        terminal,
    })
}
fn gauge_check(g: Gauge, h: &Header) -> Parsed<()> {
    let count = match g.outcome {
        GaugeOutcome::Referenced { ground_root } => {
            protocol(ground_root <= h.nodes)?;
            h.nodes
        }
        GaugeOutcome::Floating {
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
    protocol(g.open_devices <= h.devices && (lo..=hi).contains(&g.authorized))
}
fn c_ids(c: Canonical) -> [Owner; 3] {
    [c.ptr_owner, c.row_owner, c.value_owner]
}
fn later(old: Owner, new: Owner) -> Parsed<()> {
    protocol(old.slot != new.slot || old.generation < new.generation)
}
fn distinct(a: Owner, b: Owner) -> Parsed<()> {
    protocol(a.slot != b.slot)
}
fn factor(
    p: &mut Parser<'_>,
    h: &Header,
    c: Canonical,
    expected: FactorPolicy,
) -> Parsed<FactorFields> {
    protocol(key_u(p, b"{\"source_nnz\":")? == c.nnz)?;
    protocol(read_owners::<3>(p, b",\"source_owners\":")? == c_ids(c))?;
    p.lit(b",\"profile\":")?;
    let profile = profile(p)?;
    p.lit(b",\"scaling\":")?;
    let scaling = scale(p)?;
    let fill_slots = key_u(p, b",\"fill_slots\":")?;
    let policy = FactorPolicy {
        profile,
        scaling,
        fill_slots,
    };
    let placements = key_u(p, b",\"placements\":")?;
    let insertions = key_u(p, b",\"fill_insertions\":")?;
    let n = h.unknowns;
    protocol(
        policy == expected
            && c.nnz >= n
            && fill_slots >= c.nnz
            && u128::from(fill_slots) <= u128::from(n) * u128::from(n)
            && placements == add(c.nnz, insertions)?
            && placements <= fill_slots
            && key_u(p, b",\"pivots\":")? == n,
    )?;
    p.lit(b",\"rank\":")?;
    let rank = match p.string()? {
        b"numerical_only" => Rank::NumericalOnly,
        b"proven_non_singular" => Rank::ProvenNonSingular,
        _ => return Err(Code::Protocol),
    };
    protocol(
        (rank == Rank::ProvenNonSingular) == (profile == Profile::CertifiedPivots)
            && key_u(p, b",\"rank_pivots\":")? == n,
    )?;
    let ids = read_owners::<2>(p, b",\"factor_owner_ids\":")?;
    distinct(ids[0], ids[1])?;
    for i in ids {
        for j in c_ids(c) {
            distinct(i, j)?;
        }
    }
    let a = key_u(p, b",\"factor_capacity_bytes\":[")?;
    let b = key_u(p, b",")?;
    p.lit(b"]")?;
    protocol(
        a % 8 == 0
            && b % 8 == 0
            && u128::from(a) >= 32 * (u128::from(n) + u128::from(fill_slots))
            && u128::from(b) >= 8 * u128::from(fill_slots)
            && a.checked_add(b).is_some(),
    )?;
    let prepaid = key_u128(p, b",\"prepaid\":")?;
    let authorized = key_u128(p, b",\"authorized\":")?;
    p.lit(b"}")?;
    protocol(prepaid >= authorized && authorized >= 24 * u128::from(n) + 128)?;
    Ok(FactorFields {
        rank,
        owners: ids,
        prepaid,
        authorized,
    })
}
fn signed(p: &mut Parser<'_>) -> Parsed<i32> {
    let neg = p.peek() == Some(b'-');
    if neg {
        p.lit(b"-")?;
    }
    let n = p.u64()?;
    protocol(!neg || n != 0)?;
    let v = i64::try_from(n).map_err(|_| Code::Protocol)?;
    i32::try_from(if neg { -v } else { v }).map_err(|_| Code::Protocol)
}
fn ratio(p: &mut Parser<'_>, h: &Header) -> Parsed<Ratio> {
    let row = key_u(p, b"[")?;
    let num = key_u(p, b",")?;
    let den = key_u(p, b",")?;
    p.lit(b",")?;
    let ne = signed(p)?;
    p.lit(b",")?;
    let de = signed(p)?;
    p.lit(b"]")?;
    let norm = |m, e| {
        if m == 0 {
            e == 0
        } else {
            ((1u64 << 52)..(1u64 << 53)).contains(&m)
        }
    };
    protocol(row < h.unknowns && norm(num, ne) && norm(den, de) && (num == 0 || den != 0))?;
    Ok(Ratio {
        row,
        num,
        den,
        ne,
        de,
    })
}
fn compare(a: Ratio, b: Ratio) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    if a.num == 0 {
        return if b.num == 0 { Equal } else { Less };
    }
    if b.num == 0 {
        return Greater;
    }
    let x = u128::from(a.num) * u128::from(b.den);
    let y = u128::from(b.num) * u128::from(a.den);
    let xe = i64::from(a.ne) - i64::from(a.de);
    let ye = i64::from(b.ne) - i64::from(b.de);
    let xl = 128 - x.leading_zeros();
    let yl = 128 - y.leading_zeros();
    match (xe + i64::from(xl)).cmp(&(ye + i64::from(yl))) {
        Equal => {
            if xl < yl {
                (x << (yl - xl)).cmp(&y)
            } else {
                x.cmp(&(y << (xl - yl)))
            }
        }
        ord => ord,
    }
}
fn tolerance(bits: u64) -> Ratio {
    let exp = ((bits >> 52) & 2047) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (num, ne) = if exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1u64 << 52), exp - 1075)
    };
    Ratio {
        row: 0,
        num,
        den: 1,
        ne,
        de: 0,
    }
}
fn audit(
    p: &mut Parser<'_>,
    h: &Header,
    policy: Policy,
    failed: Option<u64>,
) -> Parsed<AuditFields> {
    p.lit(b"{\"kind\":")?;
    let q = match p.string()? {
        b"rounded" => {
            protocol(policy.audit == Audit::RoundedComponentwise)?;
            let row = key_u(p, b",\"row\":")?;
            let bits = key_bits(p, b",\"ratio_bits\":")?;
            let value = recorded_finite(bits)?;
            let t = f64::from_bits(policy.relative_tolerance_bits);
            protocol(
                row < h.unknowns
                    && value >= 0.
                    && if let Some(r) = failed {
                        r == row && value > t
                    } else {
                        value <= t
                    },
            )?;
            AuditFields::Rounded(row, bits)
        }
        b"exact" => {
            protocol(policy.audit == Audit::ExactComponentwise)?;
            p.lit(b",\"lower\":")?;
            let lo = ratio(p, h)?;
            p.lit(b",\"upper\":")?;
            let hi = ratio(p, h)?;
            // Exact normalized dyadic endpoints cannot underflow: zero maximum iff both bounds zero.
            protocol(
                (lo.num == 0) == (hi.num == 0)
                    && !compare(lo, hi).is_gt()
                    && if let Some(r) = failed {
                        lo.row == r
                            && hi.row == r
                            && compare(hi, tolerance(policy.relative_tolerance_bits)).is_gt()
                    } else {
                        !compare(hi, tolerance(policy.relative_tolerance_bits)).is_gt()
                    },
            )?;
            AuditFields::Exact(lo, hi)
        }
        _ => return Err(Code::Protocol),
    };
    p.lit(b"}")?;
    Ok(q)
}
fn solve(p: &mut Parser<'_>, h: &Header, pol: Policy, rhs: Owner) -> Parsed<SolveFields> {
    protocol(key_owner(p, b"{\"rhs_owner\":")? == rhs)?;
    let owner = key_owner(p, b",\"output_owner\":")?;
    let bytes = key_u(p, b",\"output_capacity_bytes\":")?;
    protocol(bytes % 8 == 0 && u128::from(bytes) >= 8 * u128::from(h.unknowns))?;
    p.lit(b",\"audit\":")?;
    audit(p, h, pol, None)?;
    let prepaid = key_u128(p, b",\"prepaid\":")?;
    let authorized = key_u128(p, b",\"authorized\":")?;
    p.lit(b"}")?;
    protocol(prepaid >= authorized)?;
    Ok(SolveFields { owner, prepaid })
}
fn original(p: &mut Parser<'_>, h: &Header, c: Canonical) -> Parsed<OriginalAuditFields> {
    protocol(key_u(p, b"{\"checked_rows\":")? == h.unknowns)?;
    let prepaid = key_u128(p, b",\"prepaid\":")?;
    let auth = key_u128(p, b",\"authorized\":")?;
    p.lit(b"}")?;
    protocol(prepaid >= auth && auth == 40 * u128::from(h.unknowns) + 256 * u128::from(c.nnz))?;
    Ok(OriginalAuditFields { prepaid })
}
fn direction(
    p: &mut Parser<'_>,
    h: &Header,
    pol: Policy,
    complete: bool,
) -> Parsed<DirectionFields> {
    let input = key_owner(p, b"{\"input_x_owner\":")?;
    p.lit(b",\"canonical\":")?;
    let c = opt(p, canonical_prefix)?;
    p.lit(b",\"rhs_owner\":")?;
    let rhs = opt(p, recorded_owner)?;
    p.lit(b",\"factor\":")?;
    let f = opt(p, |p| {
        factor(p, h, c.ok_or(Code::Protocol)?, pol.correction)
    })?;
    p.lit(b",\"solve\":")?;
    let s = opt(p, |p| solve(p, h, pol, rhs.ok_or(Code::Protocol)?))?;
    p.lit(b",\"original_audit\":")?;
    let a = opt(p, |p| original(p, h, c.ok_or(Code::Protocol)?))?;
    p.lit(b"}")?;
    protocol(
        (rhs.is_none() || c.is_some())
            && (f.is_none() || rhs.is_some())
            && (s.is_none() || f.is_some())
            && (a.is_none() || s.is_some())
            && (!complete || a.is_some()),
    )?;
    Ok(DirectionFields {
        input,
        c,
        rhs,
        f,
        s,
        a,
    })
}
fn directions(p: &mut Parser<'_>, h: &Header, pol: Policy) -> Parsed<Directions> {
    let factor = key_u128(p, b"{\"factor_prepaid\":")?;
    let solve = key_u128(p, b",\"solve_prepaid\":")?;
    p.lit(b",\"solver_prepaid\":")?;
    let solver = opt(p, |p| p.uint())?;
    p.lit(b",\"last_completed\":")?;
    let last = opt(p, |p| direction(p, h, pol, true))?;
    p.lit(b"}")?;
    if let Some(l) = last {
        protocol(
            factor >= l.f.ok_or(Code::Protocol)?.prepaid
                && solve >= l.s.ok_or(Code::Protocol)?.prepaid,
        )?;
    } else {
        protocol(factor == 0 && solve == 0)?;
    }
    Ok(Directions {
        factor,
        solve,
        solver,
        last,
    })
}
fn owner_scope(
    h: &Header,
    owner: Owner,
    next: Option<State>,
    current: Option<State>,
    older: Option<State>,
    last: Option<GeneralProof>,
) -> Parsed<()> {
    protocol(!live_owner(h, owner, next, current, older, None))?;
    if let Some(q) = last {
        for v in [
            q.canonical.ptr_owner,
            q.canonical.row_owner,
            q.canonical.value_owner,
            q.factor_owner_ids[0],
            q.factor_owner_ids[1],
        ] {
            if !h.structure_owner_ids.contains(&v) {
                later(v, owner)?;
            }
        }
    }
    Ok(())
}
fn canonical_scope(
    c: Canonical,
    h: &Header,
    next: Option<State>,
    current: Option<State>,
    older: Option<State>,
    last: Option<GeneralProof>,
) -> Parsed<()> {
    let ids = c_ids(c);
    check_canonical(c, h, next, current, older, None, None)?;
    for (i, v) in ids.into_iter().enumerate() {
        if i < 2 && [c.ptr_owner, c.row_owner] == h.structure_owner_ids {
            continue;
        }
        owner_scope(h, v, next, current, older, last)?;
    }
    Ok(())
}
fn direction_ids(d: DirectionFields) -> [Option<Owner>; 8] {
    [
        Some(d.input),
        d.c.map(|c| c.ptr_owner),
        d.c.map(|c| c.row_owner),
        d.c.map(|c| c.value_owner),
        d.rhs,
        d.f.map(|f| f.owners[0]),
        d.f.map(|f| f.owners[1]),
        d.s.map(|s| s.owner),
    ]
}
fn direction_scope(
    d: DirectionFields,
    h: &Header,
    next: Option<State>,
    current: Option<State>,
    older: Option<State>,
    last: Option<GeneralProof>,
) -> Parsed<()> {
    let ids = direction_ids(d);
    unique(&ids)?;
    let mut allowed_input = false;
    for s in [current, older].iter().flatten() {
        if d.input.slot == s.x_owner_id.slot {
            protocol(d.input == s.x_owner_id)?;
            allowed_input = true;
        }
    }
    if !allowed_input {
        owner_scope(h, d.input, None, current, older, last)?;
    }
    if let Some(c) = d.c {
        canonical_scope(c, h, None, current, older, last)?;
    }
    for v in ids[4..].iter().flatten() {
        owner_scope(h, *v, None, current, older, last)?;
    }
    for v in ids.iter().flatten() {
        if let Some(s) = next {
            protocol(!s.drive_owner_ids.iter().any(|i| i.slot == v.slot))?;
            if h.structure_owner_ids.contains(v)
                || (*v == d.input
                    && *v == s.x_owner_id
                    && s.disposition == Disposition::RepinnedAdequate)
            {
                continue;
            }
            later(*v, s.x_owner_id)?;
        }
    }
    Ok(())
}
fn terminal_scope(
    c: Canonical,
    f: FactorFields,
    h: &Header,
    next: Option<State>,
    current: Option<State>,
    older: Option<State>,
    last: Option<GeneralProof>,
) -> Parsed<()> {
    canonical_scope(c, h, next, current, older, last)?;
    for o in f.owners {
        owner_scope(h, o, next, current, older, last)?;
    }
    Ok(())
}
fn after_direction(
    d: DirectionFields,
    c: Canonical,
    f: Option<FactorFields>,
    h: &Header,
) -> Parsed<()> {
    for o in direction_ids(d).iter().flatten() {
        for v in c_ids(c)
            .into_iter()
            .chain(f.into_iter().flat_map(|f| f.owners))
        {
            if h.structure_owner_ids.contains(o) && *o == v {
                continue;
            }
            later(*o, v)?;
        }
    }
    Ok(())
}
fn prefix_summary(
    g: Option<Gauge>,
    c: Option<Canonical>,
    f: Option<FactorFields>,
    d: Option<Directions>,
) -> Prefix {
    Prefix {
        gauge: g,
        canonical: c,
        terminal_rank: f.map(|v| v.rank),
        directions_present: d.is_some(),
        direction_factor_prepaid: d.map_or(0, |x| x.factor),
        direction_solve_prepaid: d.map_or(0, |x| x.solve),
        solver_prepaid: d.and_then(|x| x.solver),
        last_direction_present: d.is_some_and(|x| x.last.is_some()),
    }
}
fn slots(p: &mut Pending, ids: impl Iterator<Item = Owner>) -> Parsed<()> {
    for i in ids {
        let v = p.slots.get_mut(usize::from(p.len)).ok_or(Code::Protocol)?;
        *v = i.slot;
        p.len += 1;
    }
    Ok(())
}
fn attempt(core: &FrameCore<General>) -> Parsed<Option<u64>> {
    let h = core.header.ok_or(Code::Protocol)?;
    let c = core.current.ok_or(Code::Protocol)?;
    protocol(
        core.active.is_none()
            && core.progress.complete_prefix == core.progress.reported_accepted_prefix
            && core.progress.complete_event_prefix == core.progress.reported_event_prefix,
    )?;
    let i = inc(c.step_index)?;
    Ok((i < h.schedule_count).then_some(i))
}
fn proof_frame<'a>(p: &mut Parser<'a>, core: &mut FrameCore<General>) -> Parsed<GeneralEvent<'a>> {
    let h = core.header.ok_or(Code::Protocol)?;
    let pol = core.extra.policy.ok_or(Code::Protocol)?;
    let a = core.active.ok_or(Code::Protocol)?;
    let ordinal = key_u(p, b",\"ordinal\":")?;
    protocol(a.proof.is_none() && ordinal == a.state.ordinal)?;
    p.lit(b",\"gauge\":")?;
    let g = gauge_prefix(p)?;
    gauge_check(g, &h)?;
    protocol(matches!(g.outcome, GaugeOutcome::Referenced { .. }))?;
    p.lit(b",\"canonical\":")?;
    let c = canonical_prefix(p)?;
    p.lit(b",\"terminal_factor\":")?;
    let f = factor(p, &h, c, pol.terminal)?;
    p.lit(b",\"directions\":")?;
    let d = directions(p, &h, pol)?;
    protocol(
        d.solver == Some(sum_work(&[d.factor, d.solve])?)
            && d.last.is_some() == (core.extra.completed != 0),
    )?;
    terminal_scope(
        c,
        f,
        &h,
        Some(a.state),
        core.current,
        core.older,
        core.last_proof,
    )?;
    if let Some(l) = d.last {
        direction_scope(
            l,
            &h,
            Some(a.state),
            core.current,
            core.older,
            core.last_proof,
        )?;
        after_direction(l, c, Some(f), &h)?;
    }
    let proof = GeneralProof {
        gauge: g,
        canonical: c,
        rank: f.rank,
        factor_owner_ids: f.owners,
        factor_prepaid: f.prepaid,
        factor_authorized: f.authorized,
        direction_factor_prepaid: d.factor,
        direction_solve_prepaid: d.solve,
        solver_prepaid: d.solver.ok_or(Code::Protocol)?,
        last_direction_present: d.last.is_some(),
    };
    core.active.as_mut().ok_or(Code::Protocol)?.proof = Some(proof);
    core.extra.proof_frames = inc(core.extra.proof_frames)?;
    core.charge_output(sum_work(&[
        640,
        g.authorized,
        c.prepaid,
        f.prepaid,
        d.factor,
        d.solve,
    ])?)?;
    Ok(GeneralEvent::LinearProof {
        ordinal,
        proof,
        proof_json: std::str::from_utf8(p.raw).map_err(|_| Code::FrameSyntax)?,
    })
}
fn prefix_frame<'a>(p: &mut Parser<'a>, core: &mut FrameCore<General>) -> Parsed<GeneralEvent<'a>> {
    let h = core.header.ok_or(Code::Protocol)?;
    let pol = core.extra.policy.ok_or(Code::Protocol)?;
    let attempted = key_opt(p, b",\"attempted_ordinal\":")?;
    protocol(attempted == attempt(core)? && core.extra.pending.is_none())?;
    p.lit(b",\"gauge\":")?;
    let g = opt(p, gauge_prefix)?;
    if let Some(g) = g {
        gauge_check(g, &h)?;
    }
    p.lit(b",\"canonical\":")?;
    let c = opt(p, canonical_prefix)?;
    p.lit(b",\"terminal_factor\":")?;
    let f = opt(p, |p| factor(p, &h, c.ok_or(Code::Protocol)?, pol.terminal))?;
    p.lit(b",\"directions\":")?;
    let d = opt(p, |p| directions(p, &h, pol))?;
    protocol(
        c.is_none() || g.is_some_and(|g| matches!(g.outcome, GaugeOutcome::Referenced { .. })),
    )?;
    if let Some(c) = c {
        canonical_scope(c, &h, None, core.current, core.older, core.last_proof)?;
        if let Some(f) = f {
            terminal_scope(c, f, &h, None, core.current, core.older, core.last_proof)?;
        }
    }
    let prefix = prefix_summary(g, c, f, d);
    let mut pending = Pending {
        attempted,
        prefix,
        active: None,
        detail: None,
        slots: [0; 21],
        len: 0,
    };
    if let Some(c) = c {
        slots(&mut pending, c_ids(c).into_iter())?;
    }
    if let Some(f) = f {
        slots(&mut pending, f.owners.into_iter())?;
    }
    if let Some(l) = d.and_then(|d| d.last) {
        direction_scope(l, &h, None, core.current, core.older, core.last_proof)?;
        if let Some(c) = c {
            after_direction(l, c, f, &h)?;
        }
        slots(&mut pending, direction_ids(l).into_iter().flatten())?;
    }
    core.extra.pending = Some(pending);
    core.charge_output(sum_work(&[
        640,
        g.map_or(0, |g| g.authorized),
        c.map_or(0, |c| c.prepaid),
        f.map_or(0, |f| f.prepaid),
        d.map_or(0, |d| d.factor),
        d.map_or(0, |d| d.solve),
    ])?)?;
    Ok(GeneralEvent::LinearFailurePrefix {
        attempted_ordinal: attempted,
        prefix,
        prefix_json: std::str::from_utf8(p.raw).map_err(|_| Code::FrameSyntax)?,
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedLedgerCodeV1 {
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
}
use NativePhysicsGeneralTimedPlanRecordedLedgerCodeV1 as LedgerCode;
impl LedgerCode {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Policy" => Ok(Self::Policy),
            b"Cancelled" => Ok(Self::Cancelled),
            b"Unavailable" => Ok(Self::Unavailable),
            b"ForeignOwner" => Ok(Self::ForeignOwner),
            b"StaleToken" => Ok(Self::StaleToken),
            b"Closed" => Ok(Self::Closed),
            b"InvalidRequest" => Ok(Self::InvalidRequest),
            b"Representation" => Ok(Self::Representation),
            b"Overflow" => Ok(Self::Overflow),
            b"MetadataLimit" => Ok(Self::MetadataLimit),
            b"ResidentLimit" => Ok(Self::ResidentLimit),
            b"HeadroomLimit" => Ok(Self::HeadroomLimit),
            b"PayloadLimit" => Ok(Self::PayloadLimit),
            b"WorkLimit" => Ok(Self::WorkLimit),
            b"DiskLimit" => Ok(Self::DiskLimit),
            b"WorkerLimit" => Ok(Self::WorkerLimit),
            b"Alloc" => Ok(Self::Alloc),
            b"Capacity" => Ok(Self::Capacity),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedPhaseV1 {
    Entry,
    Admission,
    Native,
    Actual,
    Initialize,
    ReleaseScratch,
    PrepareShell,
    Commit,
}
use NativePhysicsGeneralTimedPlanRecordedPhaseV1 as Phase;
impl Phase {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Entry" => Ok(Self::Entry),
            b"Admission" => Ok(Self::Admission),
            b"Native" => Ok(Self::Native),
            b"Actual" => Ok(Self::Actual),
            b"Initialize" => Ok(Self::Initialize),
            b"ReleaseScratch" => Ok(Self::ReleaseScratch),
            b"PrepareShell" => Ok(Self::PrepareShell),
            b"Commit" => Ok(Self::Commit),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedCscCodeV1 {
    ForeignContext,
    WrongJob,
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
}
use NativePhysicsGeneralTimedPlanRecordedCscCodeV1 as CscCode;
impl CscCode {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"ForeignContext" => Ok(Self::ForeignContext),
            b"WrongJob" => Ok(Self::WrongJob),
            b"CountOverflow" => Ok(Self::CountOverflow),
            b"Length" => Ok(Self::Length),
            b"StoredExceedsLogical" => Ok(Self::StoredExceedsLogical),
            b"PointerStart" => Ok(Self::PointerStart),
            b"PointerEnd" => Ok(Self::PointerEnd),
            b"PointerOrder" => Ok(Self::PointerOrder),
            b"PointerRange" => Ok(Self::PointerRange),
            b"RowRange" => Ok(Self::RowRange),
            b"RowOrder" => Ok(Self::RowOrder),
            b"NonFinite" => Ok(Self::NonFinite),
            b"ExplicitZero" => Ok(Self::ExplicitZero),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedCscOperandV1 {
    Pointer,
    RowIndex,
    Values,
    Shape,
}
use NativePhysicsGeneralTimedPlanRecordedCscOperandV1 as CscOperand;
impl CscOperand {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Pointer" => Ok(Self::Pointer),
            b"RowIndex" => Ok(Self::RowIndex),
            b"Values" => Ok(Self::Values),
            b"Shape" => Ok(Self::Shape),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedF64CodeV1 {
    ForeignContext,
    WrongJob,
    Range,
    NonFinite,
}
use NativePhysicsGeneralTimedPlanRecordedF64CodeV1 as F64Code;
impl F64Code {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"ForeignContext" => Ok(Self::ForeignContext),
            b"WrongJob" => Ok(Self::WrongJob),
            b"Range" => Ok(Self::Range),
            b"NonFinite" => Ok(Self::NonFinite),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedF64OperandV1 {
    Source,
    Destination,
    Scalar,
    Result,
}
use NativePhysicsGeneralTimedPlanRecordedF64OperandV1 as F64Operand;
impl F64Operand {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Source" => Ok(Self::Source),
            b"Destination" => Ok(Self::Destination),
            b"Scalar" => Ok(Self::Scalar),
            b"Result" => Ok(Self::Result),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedLuStageV1 {
    Bind,
    Validate,
    Metadata,
    Admit,
    Allocate,
    Initialize,
    ScaleScan,
    ScaleRow,
    Ingest,
    PivotStart,
    PivotScan,
    PivotRecord,
    EliminateScan,
    Multiplier,
    MapRow,
    UpdateVisit,
    UpdateValue,
    InsertFill,
    Finalize,
    Forward,
    Backward,
    AuditPlan,
    AuditRows,
    ScratchRelease,
    Seal,
    Prepare,
    Commit,
}
use NativePhysicsGeneralTimedPlanRecordedLuStageV1 as LuStage;
impl LuStage {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Bind" => Ok(Self::Bind),
            b"Validate" => Ok(Self::Validate),
            b"Metadata" => Ok(Self::Metadata),
            b"Admit" => Ok(Self::Admit),
            b"Allocate" => Ok(Self::Allocate),
            b"Initialize" => Ok(Self::Initialize),
            b"ScaleScan" => Ok(Self::ScaleScan),
            b"ScaleRow" => Ok(Self::ScaleRow),
            b"Ingest" => Ok(Self::Ingest),
            b"PivotStart" => Ok(Self::PivotStart),
            b"PivotScan" => Ok(Self::PivotScan),
            b"PivotRecord" => Ok(Self::PivotRecord),
            b"EliminateScan" => Ok(Self::EliminateScan),
            b"Multiplier" => Ok(Self::Multiplier),
            b"MapRow" => Ok(Self::MapRow),
            b"UpdateVisit" => Ok(Self::UpdateVisit),
            b"UpdateValue" => Ok(Self::UpdateValue),
            b"InsertFill" => Ok(Self::InsertFill),
            b"Finalize" => Ok(Self::Finalize),
            b"Forward" => Ok(Self::Forward),
            b"Backward" => Ok(Self::Backward),
            b"AuditPlan" => Ok(Self::AuditPlan),
            b"AuditRows" => Ok(Self::AuditRows),
            b"ScratchRelease" => Ok(Self::ScratchRelease),
            b"Seal" => Ok(Self::Seal),
            b"Prepare" => Ok(Self::Prepare),
            b"Commit" => Ok(Self::Commit),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedLuCodeV1 {
    ForeignContext,
    WrongJob,
    WrongSource,
    Shape,
    Capacity,
    Overflow,
    InvalidTolerance,
    NonFinite,
    NumericalPivotUnavailable,
    SingularZeroColumn,
    UnprovenPivot,
    NumericArithmetic,
    ScaleArithmetic,
    FillLimit,
    AuditArithmetic,
    ResidualRejected,
    Invariant,
}
use NativePhysicsGeneralTimedPlanRecordedLuCodeV1 as LuCode;
impl LuCode {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"ForeignContext" => Ok(Self::ForeignContext),
            b"WrongJob" => Ok(Self::WrongJob),
            b"WrongSource" => Ok(Self::WrongSource),
            b"Shape" => Ok(Self::Shape),
            b"Capacity" => Ok(Self::Capacity),
            b"Overflow" => Ok(Self::Overflow),
            b"InvalidTolerance" => Ok(Self::InvalidTolerance),
            b"NonFinite" => Ok(Self::NonFinite),
            b"NumericalPivotUnavailable" => Ok(Self::NumericalPivotUnavailable),
            b"SingularZeroColumn" => Ok(Self::SingularZeroColumn),
            b"UnprovenPivot" => Ok(Self::UnprovenPivot),
            b"NumericArithmetic" => Ok(Self::NumericArithmetic),
            b"ScaleArithmetic" => Ok(Self::ScaleArithmetic),
            b"FillLimit" => Ok(Self::FillLimit),
            b"AuditArithmetic" => Ok(Self::AuditArithmetic),
            b"ResidualRejected" => Ok(Self::ResidualRejected),
            b"Invariant" => Ok(Self::Invariant),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedLuRoleV1 {
    FactorIndex,
    FactorValue,
    EliminateIndex,
    IntervalValues,
    Output,
    RowPlan,
}
use NativePhysicsGeneralTimedPlanRecordedLuRoleV1 as LuRole;
impl LuRole {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"FactorIndex" => Ok(Self::FactorIndex),
            b"FactorValue" => Ok(Self::FactorValue),
            b"EliminateIndex" => Ok(Self::EliminateIndex),
            b"IntervalValues" => Ok(Self::IntervalValues),
            b"Output" => Ok(Self::Output),
            b"RowPlan" => Ok(Self::RowPlan),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedDefectStageV1 {
    Bind,
    Validate,
    Layout,
    Admit,
    Allocate,
    PlanInit,
    PlanCount,
    PlanPrefix,
    PlanEmit,
    PlanVerify,
    RowInit,
    RowTerm,
    RowFinalize,
    RowEmit,
    Seal,
    ScratchRelease,
    OutputPrepare,
    Commit,
}
use NativePhysicsGeneralTimedPlanRecordedDefectStageV1 as DefectStage;
impl DefectStage {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Bind" => Ok(Self::Bind),
            b"Validate" => Ok(Self::Validate),
            b"Layout" => Ok(Self::Layout),
            b"Admit" => Ok(Self::Admit),
            b"Allocate" => Ok(Self::Allocate),
            b"PlanInit" => Ok(Self::PlanInit),
            b"PlanCount" => Ok(Self::PlanCount),
            b"PlanPrefix" => Ok(Self::PlanPrefix),
            b"PlanEmit" => Ok(Self::PlanEmit),
            b"PlanVerify" => Ok(Self::PlanVerify),
            b"RowInit" => Ok(Self::RowInit),
            b"RowTerm" => Ok(Self::RowTerm),
            b"RowFinalize" => Ok(Self::RowFinalize),
            b"RowEmit" => Ok(Self::RowEmit),
            b"Seal" => Ok(Self::Seal),
            b"ScratchRelease" => Ok(Self::ScratchRelease),
            b"OutputPrepare" => Ok(Self::OutputPrepare),
            b"Commit" => Ok(Self::Commit),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedDefectCodeV1 {
    ForeignContext,
    WrongJob,
    Shape,
    Representation,
    NonFinite,
    Invariant,
}
use NativePhysicsGeneralTimedPlanRecordedDefectCodeV1 as DefectCode;
impl DefectCode {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"ForeignContext" => Ok(Self::ForeignContext),
            b"WrongJob" => Ok(Self::WrongJob),
            b"Shape" => Ok(Self::Shape),
            b"Representation" => Ok(Self::Representation),
            b"NonFinite" => Ok(Self::NonFinite),
            b"Invariant" => Ok(Self::Invariant),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedDefectNumericV1 {
    DefectBelowRange,
    DefectAboveRange,
    Invariant,
}
use NativePhysicsGeneralTimedPlanRecordedDefectNumericV1 as DefectNumeric;
impl DefectNumeric {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"DefectBelowRange" => Ok(Self::DefectBelowRange),
            b"DefectAboveRange" => Ok(Self::DefectAboveRange),
            b"Invariant" => Ok(Self::Invariant),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedDefectOperandV1 {
    Pointer,
    RowIndex,
    Values,
    B,
    X,
    Plan,
    Output,
}
use NativePhysicsGeneralTimedPlanRecordedDefectOperandV1 as DefectOperand;
impl DefectOperand {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Pointer" => Ok(Self::Pointer),
            b"RowIndex" => Ok(Self::RowIndex),
            b"Values" => Ok(Self::Values),
            b"B" => Ok(Self::B),
            b"X" => Ok(Self::X),
            b"Plan" => Ok(Self::Plan),
            b"Output" => Ok(Self::Output),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedDefectRoleV1 {
    RowPlan,
    PackedRows,
}
use NativePhysicsGeneralTimedPlanRecordedDefectRoleV1 as DefectRole;
impl DefectRole {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"RowPlan" => Ok(Self::RowPlan),
            b"PackedRows" => Ok(Self::PackedRows),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedPolicyCodeV1 {
    TerminalMustCertified,
    UnsupportedDirectionProfile,
    InvalidSolveTolerance,
}
use NativePhysicsGeneralTimedPlanRecordedPolicyCodeV1 as PolicyCode;
impl PolicyCode {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"TerminalMustCertified" => Ok(Self::TerminalMustCertified),
            b"UnsupportedDirectionProfile" => Ok(Self::UnsupportedDirectionProfile),
            b"InvalidSolveTolerance" => Ok(Self::InvalidSolveTolerance),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedGaugeStageV1 {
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
use NativePhysicsGeneralTimedPlanRecordedGaugeStageV1 as GaugeStage;
impl GaugeStage {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Entry" => Ok(Self::Entry),
            b"Bind" => Ok(Self::Bind),
            b"Validate" => Ok(Self::Validate),
            b"Metadata" => Ok(Self::Metadata),
            b"Admit" => Ok(Self::Admit),
            b"Allocate" => Ok(Self::Allocate),
            b"Initialize" => Ok(Self::Initialize),
            b"Device" => Ok(Self::Device),
            b"Drive" => Ok(Self::Drive),
            b"Union" => Ok(Self::Union),
            b"Ground" => Ok(Self::Ground),
            b"Verify" => Ok(Self::Verify),
            b"ScratchRelease" => Ok(Self::ScratchRelease),
            b"Seal" => Ok(Self::Seal),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedGaugeRoleV1 {
    Parent,
    Rank,
}
use NativePhysicsGeneralTimedPlanRecordedGaugeRoleV1 as GaugeRole;
impl GaugeRole {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Parent" => Ok(Self::Parent),
            b"Rank" => Ok(Self::Rank),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedCorrectionCodeV1 {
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
}
use NativePhysicsGeneralTimedPlanRecordedCorrectionCodeV1 as CorrectionCode;
impl CorrectionCode {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"ForeignContext" => Ok(Self::ForeignContext),
            b"WrongJob" => Ok(Self::WrongJob),
            b"WrongSource" => Ok(Self::WrongSource),
            b"Shape" => Ok(Self::Shape),
            b"InvalidTolerance" => Ok(Self::InvalidTolerance),
            b"UnsupportedMode" => Ok(Self::UnsupportedMode),
            b"InvalidDamping" => Ok(Self::InvalidDamping),
            b"InvalidMeritScale" => Ok(Self::InvalidMeritScale),
            b"MeritNotDecreased" => Ok(Self::MeritNotDecreased),
            b"MeritUncertain" => Ok(Self::MeritUncertain),
            b"InconsistentZeroRow" => Ok(Self::InconsistentZeroRow),
            b"NormalizationArithmetic" => Ok(Self::NormalizationArithmetic),
            b"ResidualArithmetic" => Ok(Self::ResidualArithmetic),
            b"ToleranceExceeded" => Ok(Self::ToleranceExceeded),
            b"Invariant" => Ok(Self::Invariant),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedCorrectionOperandV1 {
    Topology,
    Parameters,
    Structure,
    Iterate,
    Residual,
    ResidualSumError,
    JacobianValue,
    NumericCoordinates,
    BranchKinds,
    Previous,
    Older,
    AmpereTolerance,
    VoltTolerance,
    Damping,
    AmpereMeritScale,
    VoltMeritScale,
    Evaluation,
}
use NativePhysicsGeneralTimedPlanRecordedCorrectionOperandV1 as CorrectionOperand;
impl CorrectionOperand {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"Topology" => Ok(Self::Topology),
            b"Parameters" => Ok(Self::Parameters),
            b"Structure" => Ok(Self::Structure),
            b"Iterate" => Ok(Self::Iterate),
            b"Residual" => Ok(Self::Residual),
            b"ResidualSumError" => Ok(Self::ResidualSumError),
            b"JacobianValue" => Ok(Self::JacobianValue),
            b"NumericCoordinates" => Ok(Self::NumericCoordinates),
            b"BranchKinds" => Ok(Self::BranchKinds),
            b"Previous" => Ok(Self::Previous),
            b"Older" => Ok(Self::Older),
            b"AmpereTolerance" => Ok(Self::AmpereTolerance),
            b"VoltTolerance" => Ok(Self::VoltTolerance),
            b"Damping" => Ok(Self::Damping),
            b"AmpereMeritScale" => Ok(Self::AmpereMeritScale),
            b"VoltMeritScale" => Ok(Self::VoltMeritScale),
            b"Evaluation" => Ok(Self::Evaluation),
            _ => Err(Code::Protocol),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsGeneralTimedPlanRecordedCorrectionRoleV1 {
    RowScale,
    NormalizedValues,
    NormalizedRhs,
    OriginalAuditRows,
}
use NativePhysicsGeneralTimedPlanRecordedCorrectionRoleV1 as CorrectionRole;
impl CorrectionRole {
    fn read(p: &mut Parser<'_>) -> Parsed<Self> {
        match p.string()? {
            b"RowScale" => Ok(Self::RowScale),
            b"NormalizedValues" => Ok(Self::NormalizedValues),
            b"NormalizedRhs" => Ok(Self::NormalizedRhs),
            b"OriginalAuditRows" => Ok(Self::OriginalAuditRows),
            _ => Err(Code::Protocol),
        }
    }
}
fn field<'a, T>(
    p: &mut Parser<'a>,
    k: &[u8],
    f: impl FnOnce(&mut Parser<'a>) -> Parsed<T>,
) -> Parsed<T> {
    p.lit(k)?;
    f(p)
}
fn option_field<T>(
    p: &mut Parser<'_>,
    k: &[u8],
    f: impl FnOnce(&mut Parser<'_>) -> Parsed<T>,
) -> Parsed<Option<T>> {
    p.lit(k)?;
    opt(p, f)
}
fn null(p: &mut Parser<'_>, k: &[u8]) -> Parsed<()> {
    p.lit(k)?;
    p.lit(b"null")
}
fn needcap(p: &mut Parser<'_>) -> Parsed<(Option<u128>, Option<u128>)> {
    Ok((
        option_field(p, b",\"need\":", |p| p.uint())?,
        option_field(p, b",\"cap\":", |p| p.uint())?,
    ))
}
fn paid(p: &mut Parser<'_>) -> Parsed<Paid> {
    let pre = key_u128(p, b",\"prepaid\":")?;
    let a = key_u128(p, b",\"authorized\":")?;
    protocol(pre >= a)?;
    Ok(Paid {
        prepaid: pre,
        authorized: a,
    })
}
record!(
    struct Site {
        pub row: Option<u64>,
        pub column: Option<u64>,
        pub slot: Option<u64>,
        pub index: Option<u64>,
    }
);
fn site(p: &mut Parser<'_>) -> Parsed<Site> {
    let row = key_opt(p, b"{\"row\":")?;
    let column = key_opt(p, b",\"column\":")?;
    let slot = key_opt(p, b",\"slot\":")?;
    let index = key_opt(p, b",\"index\":")?;
    p.lit(b"}")?;
    Ok(Site {
        row,
        column,
        slot,
        index,
    })
}
fn raw(p: &mut Parser<'_>) -> Parsed<Option<u64>> {
    key_opt_bits(p, b",\"raw_word\":", false)
}
fn defect(p: &mut Parser<'_>) -> Parsed<(DefectStage, DefectCause)> {
    let stage = field(p, b",\"stage\":", DefectStage::read)?;
    let cause = match field(p, b",\"cause\":", |p| p.string())? {
        b"input" => {
            let code = field(p, b",\"code\":", DefectCode::read)?;
            let operand = field(p, b",\"operand\":", DefectOperand::read)?;
            null(p, b",\"role\":")?;
            null(p, b",\"phase\":")?;
            let site = field(p, b",\"site\":", site)?;
            let raw_word = raw(p)?;
            let (need, cap) = needcap(p)?;
            DefectCause::Input {
                code,
                operand,
                site,
                raw_word,
                need,
                cap,
            }
        }
        b"ledger" => {
            let code = field(p, b",\"code\":", LedgerCode::read)?;
            null(p, b",\"operand\":")?;
            let role = option_field(p, b",\"role\":", DefectRole::read)?;
            let phase = option_field(p, b",\"phase\":", Phase::read)?;
            let site = field(p, b",\"site\":", site)?;
            null(p, b",\"raw_word\":")?;
            let (need, cap) = needcap(p)?;
            DefectCause::Ledger {
                code,
                role,
                phase,
                site,
                need,
                cap,
            }
        }
        b"numeric" => {
            let code = field(p, b",\"code\":", DefectNumeric::read)?;
            null(p, b",\"operand\":")?;
            null(p, b",\"role\":")?;
            null(p, b",\"phase\":")?;
            let site = field(p, b",\"site\":", site)?;
            null(p, b",\"raw_word\":")?;
            null(p, b",\"need\":")?;
            null(p, b",\"cap\":")?;
            DefectCause::Numeric { code, site }
        }
        _ => return Err(Code::Protocol),
    };
    Ok((stage, cause))
}
fn lu_error(
    p: &mut Parser<'_>,
    h: &Header,
    pol: Policy,
    solving: bool,
    cap: u64,
) -> Parsed<Detail> {
    let stage = field(p, b"{\"stage\":", LuStage::read)?;
    let s = field(p, b",\"site\":", site)?;
    p.lit(b",\"operation\":")?;
    p.label(if solving { b"solve" } else { b"factor" })?;
    p.lit(b",\"cause\":{\"kind\":")?;
    let cause = match p.string()? {
        b"input" => {
            let c = field(p, b",\"code\":", LuCode::read)?;
            let raw_word = raw(p)?;
            let (need, limit) = needcap(p)?;
            if c == LuCode::FillLimit {
                protocol(
                    !solving
                        && stage == LuStage::InsertFill
                        && raw_word.is_none()
                        && s.slot == Some(cap)
                        && limit == Some(u128::from(cap))
                        && need == Some(u128::from(cap) + 1),
                )?;
            }
            LuCause::Input {
                code: c,
                raw_word,
                need,
                cap: limit,
            }
        }
        b"numeric" => {
            let c = field(p, b",\"code\":", LuCode::read)?;
            let raw_word = raw(p)?;
            let bound = option_field(p, b",\"bound_bits\":", |p| {
                p.lit(b"[")?;
                let a = p.bits()?;
                p.lit(b",")?;
                let b = p.bits()?;
                p.lit(b"]")?;
                Ok([a, b])
            })?;
            if let Some([a, b]) = bound {
                let a = f64::from_bits(a);
                let b = f64::from_bits(b);
                protocol(!a.is_nan() && !b.is_nan() && a <= b)?;
            }
            if c == LuCode::UnprovenPivot {
                protocol(!solving && stage == LuStage::PivotScan && bound.is_some())?;
            }
            if c == LuCode::SingularZeroColumn {
                protocol(!solving && stage == LuStage::PivotScan)?;
            }
            LuCause::Numeric {
                code: c,
                raw_word,
                bound_bits: bound,
            }
        }
        b"ledger" => {
            let role = option_field(p, b",\"role\":", LuRole::read)?;
            let phase = option_field(p, b",\"phase\":", Phase::read)?;
            let code = field(p, b",\"code\":", LedgerCode::read)?;
            let (need, cap) = needcap(p)?;
            LuCause::Ledger {
                role,
                phase,
                code,
                need,
                cap,
            }
        }
        b"defect" => {
            protocol(solving)?;
            let (stage, cause) = defect(p)?;
            LuCause::Defect { stage, cause }
        }
        b"residual" => {
            protocol(solving && stage == LuStage::AuditRows)?;
            p.lit(b",\"evidence\":")?;
            let audit = audit(p, h, pol, Some(s.row.ok_or(Code::Protocol)?))?;
            let tolerance_bits = key_bits(p, b",\"tolerance_bits\":")?;
            protocol(tolerance_bits == pol.relative_tolerance_bits)?;
            LuCause::Residual {
                audit,
                tolerance_bits,
            }
        }
        _ => return Err(Code::Protocol),
    };
    p.lit(b"}")?;
    let paid = paid(p)?;
    p.lit(b"}")?;
    Ok(if solving {
        Detail::Solve {
            stage,
            site: s,
            cause,
            paid,
        }
    } else {
        Detail::Factor {
            stage,
            site: s,
            cause,
            paid,
        }
    })
}
fn csc_error(p: &mut Parser<'_>, is_csc: bool) -> Parsed<Detail> {
    let class = field(p, b",\"class\":", |p| p.string())?;
    if is_csc {
        let cause = match class {
            b"input" => {
                let code = field(p, b",\"code\":", CscCode::read)?;
                let operand = field(p, b",\"operand\":", CscOperand::read)?;
                let index = key_opt(p, b",\"index\":")?;
                let column = key_opt(p, b",\"column\":")?;
                let raw_word = raw(p)?;
                let (need, cap) = needcap(p)?;
                CscCause::Input {
                    code,
                    operand,
                    index,
                    column,
                    raw_word,
                    need,
                    cap,
                }
            }
            b"ledger" => {
                let code = field(p, b",\"code\":", LedgerCode::read)?;
                null(p, b",\"operand\":")?;
                null(p, b",\"index\":")?;
                null(p, b",\"column\":")?;
                null(p, b",\"raw_word\":")?;
                let (need, cap) = needcap(p)?;
                CscCause::Ledger { code, need, cap }
            }
            _ => return Err(Code::Protocol),
        };
        Ok(Detail::Canonical {
            cause,
            prepaid: key_u128(p, b",\"prepaid\":")?,
        })
    } else {
        let cause = match class {
            b"input" => {
                let code = field(p, b",\"code\":", F64Code::read)?;
                let operand = field(p, b",\"operand\":", F64Operand::read)?;
                let index = key_opt(p, b",\"index\":")?;
                let raw_word = raw(p)?;
                let (need, cap) = needcap(p)?;
                F64Cause::Input {
                    code,
                    operand,
                    index,
                    raw_word,
                    need,
                    cap,
                }
            }
            b"ledger" => {
                let code = field(p, b",\"code\":", LedgerCode::read)?;
                null(p, b",\"operand\":")?;
                null(p, b",\"index\":")?;
                null(p, b",\"raw_word\":")?;
                let (need, cap) = needcap(p)?;
                F64Cause::Ledger { code, need, cap }
            }
            _ => return Err(Code::Protocol),
        };
        Ok(Detail::NegativeRhs { cause })
    }
}
fn original_error(p: &mut Parser<'_>, h: &Header) -> Parsed<Detail> {
    let class = field(p, b",\"class\":", |p| p.string())?;
    let code = if matches!(class, b"ledger" | b"native") {
        Some(field(p, b",\"code\":", LedgerCode::read)?)
    } else {
        null(p, b",\"code\":")?;
        None
    };
    let row = key_opt(p, b",\"row\":")?;
    let column = key_opt(p, b",\"column\":")?;
    let slot = key_opt(p, b",\"slot\":")?;
    let index = key_opt(p, b",\"index\":")?;
    let role = option_field(p, b",\"role\":", CorrectionRole::read)?;
    let phase = option_field(p, b",\"phase\":", Phase::read)?;
    let u = option_field(p, b",\"unit\":", unit)?;
    let lo = key_opt_bits(p, b",\"lower_bits\":", true)?;
    let hi = key_opt_bits(p, b",\"upper_bits\":", true)?;
    let scale = key_opt_bits(p, b",\"scale_lower_bits\":", true)?;
    let threshold = key_opt_bits(p, b",\"threshold_bits\":", true)?;
    let requested = option_field(p, b",\"requested_bytes\":", |p| p.uint())?;
    let cap = key_opt(p, b",\"actual_capacity_bytes\":")?;
    if class == b"residual" {
        let r = row.ok_or(Code::Protocol)?;
        let u = u.ok_or(Code::Protocol)?;
        let (l, v, s, t) = (
            f64::from_bits(lo.ok_or(Code::Protocol)?),
            f64::from_bits(hi.ok_or(Code::Protocol)?),
            f64::from_bits(scale.ok_or(Code::Protocol)?),
            f64::from_bits(threshold.ok_or(Code::Protocol)?),
        );
        protocol(
            r < h.unknowns
                && (r >= h.nodes || u == Unit::Ampere)
                && l <= v
                && s >= 0.
                && t >= 0.
                && l.abs().max(v.abs()) > t
                && column.is_none()
                && slot.is_none()
                && index.is_none()
                && role.is_none()
                && phase.is_none()
                && requested.is_none()
                && cap.is_none(),
        )?;
    } else {
        protocol(
            u.is_none() && lo.is_none() && hi.is_none() && scale.is_none() && threshold.is_none(),
        )?;
        match class {
            b"ledger" => protocol(
                row.is_none()
                    && column.is_none()
                    && slot.is_none()
                    && role.is_none()
                    && phase.is_none()
                    && requested.is_none()
                    && cap.is_none(),
            )?,
            b"native" => protocol(
                row.is_none()
                    && column.is_none()
                    && slot.is_none()
                    && index.is_none()
                    && phase.is_some()
                    && requested.is_some(),
            )?,
            b"arithmetic" => protocol(
                index.is_none()
                    && role.is_none()
                    && phase.is_none()
                    && requested.is_none()
                    && cap.is_none(),
            )?,
            b"row_unit" => protocol(
                row.is_some_and(|v| v < h.unknowns)
                    && column.is_none()
                    && slot.is_none()
                    && index.is_none()
                    && role.is_none()
                    && phase.is_none()
                    && requested.is_none()
                    && cap.is_none(),
            )?,
            _ => return Err(Code::Protocol),
        }
    }
    let cause = match class {
        b"ledger" => OriginalCause::Ledger {
            code: code.ok_or(Code::Protocol)?,
            index,
        },
        b"native" => OriginalCause::Native {
            code: code.ok_or(Code::Protocol)?,
            role,
            phase: phase.ok_or(Code::Protocol)?,
            requested_bytes: requested.ok_or(Code::Protocol)?,
            actual_capacity_bytes: cap,
        },
        b"arithmetic" => OriginalCause::Arithmetic { row, column, slot },
        b"row_unit" => OriginalCause::RowUnit {
            row: row.ok_or(Code::Protocol)?,
        },
        b"residual" => OriginalCause::Residual {
            row: row.ok_or(Code::Protocol)?,
            unit: u.ok_or(Code::Protocol)?,
            lower_bits: lo.ok_or(Code::Protocol)?,
            upper_bits: hi.ok_or(Code::Protocol)?,
            scale_lower_bits: scale.ok_or(Code::Protocol)?,
            threshold_bits: threshold.ok_or(Code::Protocol)?,
        },
        _ => return Err(Code::Protocol),
    };
    Ok(Detail::OriginalAudit {
        cause,
        paid: paid(p)?,
    })
}
fn gauge_error(p: &mut Parser<'_>, h: &Header) -> Parsed<Detail> {
    let stage = field(p, b",\"error\":{\"stage\":", GaugeStage::read)?;
    let record = key_opt(p, b",\"record\":")?;
    let node = key_opt(p, b",\"node\":")?;
    let index = key_opt(p, b",\"index\":")?;
    let class = field(p, b",\"class\":", |p| p.string())?;
    let cause = match class {
        b"authentication_input" => {
            let code = field(p, b",\"code\":", CorrectionCode::read)?;
            let operand = field(p, b",\"operand\":", CorrectionOperand::read)?;
            null(p, b",\"role\":")?;
            null(p, b",\"phase\":")?;
            let raw_word = raw(p)?;
            let (need, cap) = needcap(p)?;
            GaugeCause::AuthenticationInput {
                code,
                operand,
                raw_word,
                need,
                cap,
            }
        }
        b"ledger" => {
            let code = field(p, b",\"code\":", LedgerCode::read)?;
            null(p, b",\"operand\":")?;
            null(p, b",\"role\":")?;
            null(p, b",\"phase\":")?;
            null(p, b",\"raw_word\":")?;
            let (need, cap) = needcap(p)?;
            GaugeCause::Ledger { code, need, cap }
        }
        b"native" => {
            let code = field(p, b",\"code\":", LedgerCode::read)?;
            null(p, b",\"operand\":")?;
            let role = option_field(p, b",\"role\":", GaugeRole::read)?;
            let phase = field(p, b",\"phase\":", Phase::read)?;
            null(p, b",\"raw_word\":")?;
            let (need, cap) = needcap(p)?;
            GaugeCause::Native {
                code,
                role,
                phase,
                need,
                cap,
            }
        }
        b"representation" | b"invariant" => {
            for k in [
                b",\"code\":".as_slice(),
                b",\"operand\":",
                b",\"role\":",
                b",\"phase\":",
                b",\"raw_word\":",
                b",\"need\":",
                b",\"cap\":",
            ] {
                null(p, k)?;
            }
            if class == b"representation" {
                GaugeCause::Representation
            } else {
                GaugeCause::Invariant
            }
        }
        _ => return Err(Code::Protocol),
    };
    let open_devices = key_u(p, b",\"open_devices\":")?;
    protocol(open_devices <= h.devices)?;
    let paid = paid(p)?;
    p.lit(b"}")?;
    Ok(Detail::Gauge {
        stage,
        record,
        node,
        index,
        cause,
        open_devices,
        paid,
    })
}
fn cause(p: &mut Parser<'_>, h: &Header, pol: Policy, lane: Lane) -> Parsed<Detail> {
    p.lit(b"{\"kind\":")?;
    let v = match p.string()? {
        b"policy" => Detail::Policy {
            code: field(p, b",\"code\":", PolicyCode::read)?,
            raw_word: raw(p)?,
            paid: paid(p)?,
        },
        b"canonical" => csc_error(p, true)?,
        b"negative_rhs" => csc_error(p, false)?,
        b"factor" => {
            p.lit(b",\"error\":")?;
            lu_error(
                p,
                h,
                pol,
                false,
                if lane == Lane::Direction {
                    pol.correction.fill_slots
                } else {
                    pol.terminal.fill_slots
                },
            )?
        }
        b"solve" => {
            p.lit(b",\"error\":")?;
            lu_error(p, h, pol, true, pol.correction.fill_slots)?
        }
        b"original_audit" => original_error(p, h)?,
        b"ledger" => {
            let code = field(p, b",\"code\":", LedgerCode::read)?;
            let (need, cap) = needcap(p)?;
            Detail::Ledger { code, need, cap }
        }
        b"invariant" => Detail::Invariant,
        b"gauge" => gauge_error(p, h)?,
        b"floating" => Detail::Floating,
        _ => return Err(Code::Protocol),
    };
    p.lit(b"}")?;
    Ok(v)
}
fn active_frame<'a>(p: &mut Parser<'a>, core: &mut FrameCore<General>) -> Parsed<GeneralEvent<'a>> {
    let h = core.header.ok_or(Code::Protocol)?;
    let pol = core.extra.policy.ok_or(Code::Protocol)?;
    let mut pending = core.extra.pending.ok_or(Code::Protocol)?;
    let attempted = key_opt(p, b",\"attempted_ordinal\":")?;
    protocol(attempted == pending.attempted && pending.active.is_none())?;
    p.lit(b",\"lane\":")?;
    let lane = match p.string()? {
        b"none" => Lane::None,
        b"lower" => Lane::Lower,
        b"policy" => Lane::Policy,
        b"direction" => Lane::Direction,
        b"diagnostic" => Lane::Diagnostic,
        _ => return Err(Code::Protocol),
    };
    p.lit(b",\"active_direction\":")?;
    let d = opt(p, |p| direction(p, &h, pol, false))?;
    p.lit(b",\"cause\":")?;
    let e = opt(p, |p| cause(p, &h, pol, lane))?;
    let pre = pending.prefix;
    let g = pre.gauge.is_some();
    let c = pre.canonical.is_some();
    let f = pre.terminal_rank.is_some();
    let result = e.as_ref().map(Detail::kind);
    let mut w = e.as_ref().map_or(0, Detail::prepaid);
    protocol(
        d.is_some() == (lane == Lane::Direction)
            && e.is_some() == matches!(lane, Lane::Policy | Lane::Direction | Lane::Diagnostic),
    )?;
    match lane {
        Lane::None => protocol(!g && !c && !f && !pre.directions_present)?,
        Lane::Lower => protocol(pre.directions_present)?,
        Lane::Policy => protocol(
            result == Some(DetailCause::Policy)
                && !g
                && !c
                && !f
                && pre.directions_present
                && !pre.last_direction_present
                && pre.solver_prepaid.is_none(),
        )?,
        Lane::Diagnostic => {
            protocol(pre.directions_present)?;
            match result.ok_or(Code::Protocol)? {
                DetailCause::Gauge => protocol(!g && !c && !f)?,
                DetailCause::Floating => protocol(
                    pre.gauge
                        .is_some_and(|g| matches!(g.outcome, GaugeOutcome::Floating { .. }))
                        && !c
                        && !f,
                )?,
                DetailCause::Canonical => protocol(
                    pre.gauge
                        .is_some_and(|g| matches!(g.outcome, GaugeOutcome::Referenced { .. }))
                        && !c
                        && !f,
                )?,
                DetailCause::Factor => protocol(g && c && !f)?,
                DetailCause::Invariant => {}
                _ => return Err(Code::Protocol),
            }
        }
        Lane::Direction => {
            protocol(pre.directions_present && !g && !c && !f)?;
            let d = d.ok_or(Code::Protocol)?;
            direction_scope(d, &h, None, core.current, core.older, core.last_proof)?;
            let count = [
                d.c.is_some(),
                d.rhs.is_some(),
                d.f.is_some(),
                d.s.is_some(),
                d.a.is_some(),
            ]
            .iter()
            .filter(|x| **x)
            .count();
            match result.ok_or(Code::Protocol)? {
                DetailCause::Canonical => protocol(count == 0)?,
                DetailCause::NegativeRhs => protocol(count == 1)?,
                DetailCause::Factor => protocol(count == 2)?,
                DetailCause::Solve => protocol(count == 3)?,
                DetailCause::OriginalAudit => protocol(count == 4)?,
                DetailCause::Invariant | DetailCause::Ledger => {}
                _ => return Err(Code::Protocol),
            }
            slots(&mut pending, direction_ids(d).into_iter().flatten())?;
            w = sum_work(&[
                w,
                d.c.map_or(0, |c| c.prepaid),
                d.f.map_or(0, |f| f.prepaid),
                d.s.map_or(0, |s| s.prepaid),
                d.a.map_or(0, |a| a.prepaid),
            ])?;
        }
    }
    let active = ActiveSummary {
        lane,
        cause: result,
        active_direction_present: d.is_some(),
    };
    pending.active = Some(active);
    pending.detail = e;
    core.extra.pending = Some(pending);
    core.charge_output(sum_work(&[768, w])?)?;
    Ok(GeneralEvent::LinearFailureActive {
        attempted_ordinal: attempted,
        active,
        active_json: std::str::from_utf8(p.raw).map_err(|_| Code::FrameSyntax)?,
    })
}
impl General {
    fn fields(f: GeneralFailure) -> FailureFields<Self> {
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
impl Wire for General {
    type Extra = GeneralExtra;
    type Cause = GeneralCause;
    type Code = GeneralCode;
    type Stage = GeneralStage;
    type Failure = GeneralFailure;
    type Proof = Option<GeneralProof>;
    type LastProof = Option<GeneralProof>;
    type Event<'a> = GeneralEvent<'a>;
    type Consumer<'a> = dyn GeneralConsumer + 'a;
    const SCHEMA: u64 = 8;
    const PROGRAM_SCHEMA: u64 = 3;
    const SCOPE: &'static [u8] = b"timed-plan-general-discrete";
    const FORMAT: &'static [u8] = b"NVMNATEXT6";
    const HEADER_TARIFF: u128 = 384;
    const STATE_TARIFF: u128 = 256;
    const FAILURE_TARIFF: u128 = 256;
    fn header_extra(p: &mut Parser<'_>, _: &Header, e: &mut GeneralExtra) -> Parsed<()> {
        e.policy = Some(policy(p)?);
        Ok(())
    }
    fn counts(e: &mut GeneralExtra, n: u64) -> Parsed<()> {
        e.completed = n;
        Ok(())
    }
    fn allow_kind(e: &GeneralExtra, k: &[u8]) -> Parsed<()> {
        match e.pending {
            None => protocol(k != b"linear_failure_active" && k != b"failure"),
            Some(p) => protocol(
                k == if p.active.is_none() {
                    b"linear_failure_active".as_slice()
                } else if !e.base {
                    b"failure".as_slice()
                } else {
                    b"end".as_slice()
                },
            ),
        }
    }
    fn proof_ready(p: Self::Proof) -> bool {
        p.is_some()
    }
    fn extra_frame<'a>(
        k: &[u8],
        p: &mut Parser<'a>,
        c: &mut FrameCore<Self>,
    ) -> Parsed<Option<GeneralEvent<'a>>> {
        match k {
            b"linear_proof" => proof_frame(p, c),
            b"linear_failure_prefix" => prefix_frame(p, c),
            b"linear_failure_active" => active_frame(p, c),
            _ => Err(Code::Protocol),
        }
        .map(Some)
    }
    fn before_end(c: &FrameCore<Self>) -> Parsed<()> {
        protocol(
            c.extra.proof_frames == c.progress.complete_prefix
                && (c.extra.pending.is_none() || c.extra.base),
        )
    }
    fn failure_cause(r: &[u8]) -> Parsed<GeneralCause> {
        match r {
            b"general_policy" => Ok(GeneralCause::GeneralPolicy),
            b"general_direction" => Ok(GeneralCause::GeneralDirection),
            b"general_diagnostic" => Ok(GeneralCause::GeneralDiagnostic),
            _ => failure_cause(r).map(GeneralCause::Legacy),
        }
    }
    fn failure_code(r: &[u8]) -> Parsed<GeneralCode> {
        match r {
            b"NegativeConductance" => Ok(GeneralCode::NegativeConductance),
            b"OpenAdmissionRequired" => Ok(GeneralCode::OpenAdmissionRequired),
            _ => failure_code(r).map(GeneralCode::Legacy),
        }
    }
    fn lower_stage(r: &[u8]) -> Parsed<GeneralStage> {
        match r {
            b"policy" => Ok(GeneralStage::Policy),
            b"direction" => Ok(GeneralStage::Direction),
            b"gauge" => Ok(GeneralStage::Gauge),
            b"canonical" => Ok(GeneralStage::Canonical),
            b"factor" => Ok(GeneralStage::Factor),
            b"invariant" => Ok(GeneralStage::Invariant),
            _ => lower_stage(r).map(GeneralStage::Legacy),
        }
    }
    fn failure(_: &mut Parser<'_>, f: FailureFields<Self>) -> Parsed<GeneralFailure> {
        Ok(GeneralFailure {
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
        })
    }
    fn validate_failure(
        f: GeneralFailure,
        h: &Header,
        current: State,
        _: Option<State>,
        _: Self::LastProof,
        events: u64,
    ) -> Parsed<()> {
        match f.cause {
            GeneralCause::Legacy(cause) => {
                let code = f.code.map(|v| match v {
                    GeneralCode::Legacy(c) => FailureCodeDomain::Legacy(c),
                    _ => FailureCodeDomain::OpenDrive,
                });
                let stage = match f.lower_stage {
                    Some(GeneralStage::Legacy(s)) => Some(s),
                    None => None,
                    _ => return Err(Code::Protocol),
                };
                validate_failure(Self::fields(f), cause, stage, code, h, current, events)
            }
            _ => {
                protocol(
                    matches!(f.class, FailureClass::Advance | FailureClass::Event)
                        && f.code.is_none()
                        && f.schedule_error.is_none()
                        && f.lookup_active_work.is_none(),
                )?;
                validate_failure_selection(Self::fields(f), h, current, events)
            }
        }
    }
    fn failure_extra(f: GeneralFailure, e: &mut GeneralExtra) -> Parsed<()> {
        let p = e.pending.ok_or(Code::Protocol)?;
        let a = p.active.ok_or(Code::Protocol)?;
        protocol(f.attempted_ordinal == p.attempted)?;
        if let Some(r) = f.roster_selection {
            protocol(
                !r.right_drive_owner_ids
                    .iter()
                    .any(|v| p.slots[..usize::from(p.len)].contains(&v.slot)),
            )?;
        }
        let expected = match a.lane {
            Lane::None => {
                protocol(
                    matches!(
                        f.class,
                        FailureClass::Auth
                            | FailureClass::RosterSelect
                            | FailureClass::Schedule
                            | FailureClass::Program
                            | FailureClass::Input
                    ) && matches!(f.cause, GeneralCause::Legacy(_)),
                )?;
                None
            }
            Lane::Lower => {
                protocol(
                    matches!(f.class, FailureClass::Advance | FailureClass::Event)
                        && matches!(f.cause, GeneralCause::Legacy(_)),
                )?;
                None
            }
            Lane::Policy => Some((GeneralCause::GeneralPolicy, GeneralStage::Policy)),
            Lane::Direction => Some((GeneralCause::GeneralDirection, GeneralStage::Direction)),
            Lane::Diagnostic => Some((
                GeneralCause::GeneralDiagnostic,
                match a.cause.ok_or(Code::Protocol)? {
                    DetailCause::Gauge | DetailCause::Floating => GeneralStage::Gauge,
                    DetailCause::Canonical => GeneralStage::Canonical,
                    DetailCause::Factor => GeneralStage::Factor,
                    DetailCause::Invariant => GeneralStage::Invariant,
                    _ => return Err(Code::Protocol),
                },
            )),
        };
        if let Some((c, s)) = expected {
            protocol(f.cause == c && f.lower_stage == Some(s))?;
        }
        e.base = true;
        Ok(())
    }
    fn proof(
        _: &mut Parser<'_>,
        _: &Header,
        _: State,
        _: Option<State>,
        _: Option<State>,
        _: Self::LastProof,
    ) -> Parsed<Self::Proof> {
        Ok(None)
    }
    fn proof_work(_: Self::Proof) -> Parsed<u128> {
        Ok(0)
    }
    fn failure_work(_: GeneralFailure) -> Parsed<u128> {
        Ok(0)
    }
    fn last(p: Self::Proof) -> Self::LastProof {
        p
    }
    fn header<'a>(header: Header, e: &GeneralExtra) -> GeneralEvent<'a> {
        GeneralEvent::Header {
            header,
            policy: e.policy.expect("validated header policy"),
        }
    }
    fn state_begin<'a>(
        state: State,
        nonlinear_json: &'a str,
        physical_json: &'a str,
        _: Self::Proof,
    ) -> GeneralEvent<'a> {
        GeneralEvent::StateBegin {
            state,
            nonlinear_json,
            physical_json,
        }
    }
    fn point<'a>(point: Point, p: Self::Proof) -> GeneralEvent<'a> {
        GeneralEvent::Point {
            point,
            proof: p.expect("validated proof"),
        }
    }
    fn failure_event<'a>(f: GeneralFailure) -> GeneralEvent<'a> {
        GeneralEvent::Failure(f)
    }
    fn end<'a>(e: End) -> GeneralEvent<'a> {
        GeneralEvent::End(e)
    }
    fn is_point(e: &GeneralEvent<'_>) -> bool {
        matches!(e, GeneralEvent::Point { .. })
    }
    fn consume(c: &mut Self::Consumer<'_>, e: GeneralEvent<'_>) -> Result<(), ConsumerStop> {
        c.consume(e)
    }
}
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct NativePhysicsGeneralTimedPlanRecordedFrameDecoderV1(FrameCore<General>);
type GeneralFrame = NativePhysicsGeneralTimedPlanRecordedFrameDecoderV1;
impl GeneralFrame {
    pub fn linear_policy_ref(&self) -> Option<&Policy> {
        self.0.extra.policy.as_ref()
    }
    pub fn last_proof_ref(&self) -> Option<&GeneralProof> {
        self.0.last_proof.as_ref()
    }
    pub fn active_proof_ref(&self) -> Option<(u64, &GeneralProof)> {
        let active = self.0.active.as_ref()?;
        Some((active.state.ordinal, active.proof.as_ref()?))
    }
    pub fn failure_prefix_ref(&self) -> Option<(Option<u64>, &Prefix)> {
        let pending = self.0.extra.pending.as_ref()?;
        Some((pending.attempted, &pending.prefix))
    }
    pub fn failure_active_ref(&self) -> Option<(Option<u64>, &ActiveSummary)> {
        let pending = self.0.extra.pending.as_ref()?;
        Some((pending.attempted, pending.active.as_ref()?))
    }
    pub fn failure_detail_ref(&self) -> Option<&Detail> {
        self.0.extra.pending.as_ref()?.detail.as_ref()
    }

    pub fn new(index: u64) -> Self {
        Self(FrameCore::new(index))
    }
    pub fn progress(&self) -> GeneralProgress {
        let e = &self.0.extra;
        GeneralProgress {
            common: self.0.progress(),
            proof_frames: e.proof_frames,
            failure_prefix_seen: e.pending.is_some(),
            failure_active_seen: e.pending.as_ref().is_some_and(|p| p.active.is_some()),
        }
    }
    pub fn header(&self) -> Option<Header> {
        self.0.header()
    }
    pub fn linear_policy(&self) -> Option<Policy> {
        self.0.extra.policy
    }
    pub fn last_proof(&self) -> Option<GeneralProof> {
        self.0.last_proof
    }
    pub fn end(&self) -> Option<End> {
        self.0.end()
    }
    pub fn failure(&self) -> Option<GeneralFailure> {
        self.0.failure()
    }
    pub fn finish(&self) -> R<End> {
        self.0.finish()
    }
    pub fn consume_frame<'a>(&mut self, line: &'a [u8]) -> R<Option<GeneralEvent<'a>>> {
        self.0.consume_frame(line)
    }
}
#[repr(transparent)]
pub struct NativePhysicsGeneralTimedPlanRecordedDecoderV1(StreamCore<General>);
type GeneralStream = NativePhysicsGeneralTimedPlanRecordedDecoderV1;
impl GeneralStream {
    pub fn linear_policy_ref(&self) -> Option<&Policy> {
        self.0.core.extra.policy.as_ref()
    }
    pub fn last_proof_ref(&self) -> Option<&GeneralProof> {
        self.0.core.last_proof.as_ref()
    }
    pub fn active_proof_ref(&self) -> Option<(u64, &GeneralProof)> {
        let active = self.0.core.active.as_ref()?;
        Some((active.state.ordinal, active.proof.as_ref()?))
    }
    pub fn failure_prefix_ref(&self) -> Option<(Option<u64>, &Prefix)> {
        let pending = self.0.core.extra.pending.as_ref()?;
        Some((pending.attempted, &pending.prefix))
    }
    pub fn failure_active_ref(&self) -> Option<(Option<u64>, &ActiveSummary)> {
        let pending = self.0.core.extra.pending.as_ref()?;
        Some((pending.attempted, pending.active.as_ref()?))
    }
    pub fn failure_detail_ref(&self) -> Option<&Detail> {
        self.0.core.extra.pending.as_ref()?.detail.as_ref()
    }

    pub fn new(options: Options) -> R<Self> {
        StreamCore::new(options).map(Self)
    }
    pub fn progress(&self) -> GeneralStreamProgress {
        let e = &self.0.core.extra;
        GeneralStreamProgress {
            common: self.0.progress(),
            proof_frames: e.proof_frames,
            failure_prefix_seen: e.pending.is_some(),
            failure_active_seen: e.pending.as_ref().is_some_and(|p| p.active.is_some()),
        }
    }
    pub fn header(&self) -> Option<Header> {
        self.0.header()
    }
    pub fn linear_policy(&self) -> Option<Policy> {
        self.0.core.extra.policy
    }
    pub fn last_proof(&self) -> Option<GeneralProof> {
        self.0.core.last_proof
    }
    pub fn end(&self) -> Option<End> {
        self.0.end()
    }
    pub fn failure(&self) -> Option<GeneralFailure> {
        self.0.failure()
    }
    pub fn first_error(&self) -> Option<Error> {
        self.0.first_error()
    }
    pub fn feed(
        &mut self,
        chunk: &[u8],
        consumer: &mut dyn GeneralConsumer,
        cancel: &AtomicBool,
    ) -> R<()> {
        self.0.feed(chunk, consumer, cancel)
    }
    pub fn finish(&mut self, cancel: &AtomicBool) -> R<End> {
        self.0.finish(cancel)
    }
}
pub const NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_FRAME_BYTES_V1: usize =
    NATIVE_PHYSICS_TIMED_PLAN_RECORDED_FRAME_BYTES_V1;
pub const NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_FRAME_DECODER_INLINE_BYTES_V1: usize =
    size_of::<GeneralFrame>();
pub const NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_DECODER_INLINE_BYTES_V1: usize =
    size_of::<GeneralStream>();
// Bounded semantic scratch by simultaneous parser phase; no second frame buffer.
const GENERAL_OWNER_SCOPE: usize = 3 * size_of::<Option<State>>()
    + 2 * size_of::<Option<GeneralProof>>()
    + size_of::<[Option<State>; 3]>()
    + size_of::<[Option<State>; 2]>()
    + size_of::<[Option<Owner>; 8]>()
    + size_of::<[Owner; 5]>()
    + 2 * size_of::<[Owner; 3]>()
    + size_of::<[Option<Owner>; 3]>()
    + size_of::<[Option<Owner>; 7]>();
const GENERAL_RATIO_COMPARE: usize =
    2 * size_of::<u128>() + 2 * size_of::<i64>() + 2 * size_of::<u32>();
const GENERAL_RECEIPT_PARSE: usize = size_of::<DirectionFields>()
    + 2 * size_of::<FactorFields>()
    + size_of::<SolveFields>()
    + size_of::<OriginalAuditFields>()
    + 2 * size_of::<Canonical>()
    + size_of::<Gauge>()
    + size_of::<AuditFields>()
    + 2 * size_of::<Ratio>()
    + GENERAL_RATIO_COMPARE;
const GENERAL_NEED_CAP: usize = size_of::<(Option<u128>, Option<u128>)>();
const GENERAL_LU_ERROR: usize = size_of::<Detail>()
    + size_of::<LuCause>()
    + size_of::<DefectCause>()
    + size_of::<(DefectStage, DefectCause)>()
    + size_of::<Paid>()
    + size_of::<Option<u64>>()
    + size_of::<LuStage>()
    + size_of::<Site>()
    + size_of::<LuCode>()
    + GENERAL_NEED_CAP
    + size_of::<Option<[u64; 2]>>()
    + size_of::<AuditFields>()
    + 2 * size_of::<Ratio>()
    + GENERAL_RATIO_COMPARE;
const GENERAL_ORIGINAL_ERROR: usize = size_of::<Detail>()
    + size_of::<OriginalCause>()
    + size_of::<Option<LedgerCode>>()
    + size_of::<Paid>()
    + size_of::<&[u8]>()
    + 9 * size_of::<Option<u64>>()
    + size_of::<Option<u128>>()
    + size_of::<Option<CorrectionRole>>()
    + size_of::<Option<Phase>>()
    + size_of::<Option<Unit>>()
    + 4 * size_of::<f64>();
const GENERAL_DIAGNOSTIC: usize = max_role(
    GENERAL_LU_ERROR,
    max_role(
        GENERAL_ORIGINAL_ERROR,
        size_of::<Detail>()
            + max_role(
                size_of::<GaugeCause>(),
                max_role(size_of::<CscCause>(), size_of::<F64Cause>()),
            )
            + size_of::<Paid>()
            + size_of::<Site>()
            + GENERAL_NEED_CAP
            + 7 * size_of::<&[u8]>(),
    ),
);
const GENERAL_HEADER_PHASE: usize = size_of::<Policy>()
    + 2 * size_of::<FactorPolicy>()
    + size_of::<GeneralProgress>()
    + size_of::<Pending>();
const GENERAL_PROOF_PHASE: usize = size_of::<Active<General>>()
    + 2 * size_of::<GeneralProof>()
    + size_of::<Policy>()
    + size_of::<Directions>()
    + GENERAL_RECEIPT_PARSE
    + GENERAL_OWNER_SCOPE;
const GENERAL_PREFIX_PHASE: usize = 2 * size_of::<Pending>()
    + size_of::<Prefix>()
    + size_of::<Policy>()
    + size_of::<Option<Directions>>()
    + size_of::<Option<Gauge>>()
    + size_of::<Option<Canonical>>()
    + size_of::<Option<FactorFields>>()
    + GENERAL_RECEIPT_PARSE
    + GENERAL_OWNER_SCOPE;
const GENERAL_ACTIVE_PHASE: usize = 2 * size_of::<Pending>()
    + size_of::<Prefix>()
    + size_of::<ActiveSummary>()
    + size_of::<Policy>()
    + size_of::<Option<DirectionFields>>()
    + size_of::<Option<Detail>>()
    + size_of::<Result<Detail, Code>>()
    + size_of::<Option<DetailCause>>()
    + GENERAL_RECEIPT_PARSE
    + GENERAL_OWNER_SCOPE
    + GENERAL_DIAGNOSTIC;
const GENERAL_FAILURE_PHASE: usize = 2 * size_of::<GeneralFailure>()
    + size_of::<FailureFields<General>>()
    + size_of::<Pending>()
    + size_of::<ActiveSummary>()
    + size_of::<RosterSelection>()
    + size_of::<Option<(GeneralCause, GeneralStage)>>()
    + size_of::<GeneralProgress>();
const GENERAL_POINT_PHASE: usize =
    size_of::<Option<GeneralProof>>() + size_of::<GeneralProof>() + size_of::<GeneralProgress>();
// Borrowed projection getters return only this small Option tuple; no Extra copy.
const GENERAL_GETTER_PHASE: usize = max_role(
    size_of::<Option<(u64, &GeneralProof)>>(),
    max_role(
        size_of::<Option<(Option<u64>, &Prefix)>>(),
        max_role(
            size_of::<Option<(Option<u64>, &ActiveSummary)>>(),
            max_role(
                size_of::<Option<&Detail>>(),
                max_role(
                    size_of::<Option<&Policy>>(),
                    size_of::<Option<&GeneralProof>>(),
                ),
            ),
        ),
    ),
);
const GENERAL_PARSE_DATA: usize = PARSE_DATA
    + max_role(
        GENERAL_HEADER_PHASE,
        max_role(
            GENERAL_PROOF_PHASE,
            max_role(
                GENERAL_PREFIX_PHASE,
                max_role(
                    GENERAL_ACTIVE_PHASE,
                    max_role(
                        GENERAL_FAILURE_PHASE,
                        max_role(GENERAL_POINT_PHASE, GENERAL_GETTER_PHASE),
                    ),
                ),
            ),
        ),
    );
pub const NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_METADATA_ROLES_V1: [usize; 3] = [
    2 * size_of::<GeneralFrame>()
        + size_of::<Option<GeneralEvent>>()
        + size_of::<Parser>()
        + size_of::<&mut GeneralFrame>()
        + size_of::<&[u8]>()
        + size_of::<Error>()
        + 2 * size_of::<u64>()
        + GENERAL_PARSE_DATA,
    size_of::<GeneralStream>()
        + size_of::<GeneralFrame>()
        + size_of::<Option<GeneralEvent>>()
        + size_of::<Parser>()
        + size_of::<&mut GeneralStream>()
        + size_of::<&mut GeneralFrame>()
        + 2 * size_of::<&[u8]>()
        + size_of::<&mut dyn GeneralConsumer>()
        + size_of::<&AtomicBool>()
        + size_of::<GeneralStreamProgress>()
        + size_of::<Error>()
        + 4 * size_of::<u64>()
        + GENERAL_PARSE_DATA,
    size_of::<GeneralStream>()
        + size_of::<GeneralEvent>()
        + size_of::<&mut GeneralStream>()
        + size_of::<&mut dyn GeneralConsumer>()
        + size_of::<&AtomicBool>()
        + size_of::<&[u8]>()
        + size_of::<Result<(), ConsumerStop>>()
        + size_of::<Error>()
        + 2 * size_of::<u64>(),
];
pub const NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_METADATA_BYTES_V1: u64 = {
    let r = NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    let m = max_role(max_role(r[0], r[1]), r[2]);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
#[cfg(test)]
mod n6a7c_resource;
