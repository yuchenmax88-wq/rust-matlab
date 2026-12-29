//! Native storage-only predictor/corrector indicator on one audited trial.
#![allow(clippy::result_large_err)]
use super::*;

enumeration!(NativeRlcIndicatorPhaseV1 {
    ToleranceBind,
    Trial
});
enumeration!(NativeRlcIndicatorStageV1 {
    Entry,
    Bind,
    Validate,
    Header,
    Record,
    Lane,
    Finalize,
    Seal
});
enumeration!(NativeRlcIndicatorOperandV1 {
    Source,
    Tolerances,
    StorageCount,
    OldestState
});
enumeration!(NativeRlcIndicatorInputCodeV1 {
    ForeignContext,
    WrongJob,
    WrongSource,
    Representation,
    Shape,
    NoStorage,
    InvalidAbsoluteTolerance,
    InvalidRelativeTolerance,
    MissingOldest,
    UnexpectedOldest,
    WrongHistory
});
enumeration!(NativeRlcIndicatorArithmeticOperationV1 {
    Header,
    HistoryDelta,
    PriorDerivative,
    Predictor,
    Weight,
    Normalize,
    Square,
    Accumulate,
    Finalize,
    Invariant
});
enumeration!(NativeRlcStorageIndicatorDecisionV1 {
    Accept,
    RejectThreshold,
    Uncertain
});
receipt!(NativeRlcStorageToleranceDescriptorV1,source_owner_ids:[Key;3],nodes:u64,unknowns:u64,devices:u64,storage_count:u64,tolerance_owner_id:Key,tolerance_capacity_bytes:u64,work:WorkPrepayReceiptV1);
pub struct NativeRlcStorageToleranceV1<'j> {
    pub(super) values: &'j PinnedF64V1<'j>,
    descriptor: NativeRlcStorageToleranceDescriptorV1,
}
impl NativeRlcStorageToleranceV1<'_> {
    pub fn descriptor(&self) -> NativeRlcStorageToleranceDescriptorV1 {
        self.descriptor
    }
}
receipt!(NativeRlcStorageIndicatorInputsV1,method:NativeRlcMethodV1,storage_count:u64,source_owner_ids:[Key;3],tolerance_owner_id:Key,tolerance_capacity_bytes:u64,history_owner_ids:[Option<Key>;3],distinct_history_bytes:u128,distinct_indicator_input_bytes:u128);
receipt!(NativeRlcStorageIndicatorReceiptV1,inputs:NativeRlcStorageIndicatorInputsV1,squared_lower_bits:u64,squared_upper_bits:u64,decision:NativeRlcStorageIndicatorDecisionV1,work:WorkPrepayReceiptV1);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcIndicatorErrorV1 {
    Input {
        phase: NativeRlcIndicatorPhaseV1,
        stage: NativeRlcIndicatorStageV1,
        operand: NativeRlcIndicatorOperandV1,
        code: NativeRlcIndicatorInputCodeV1,
        index: Option<u64>,
        field: Option<u8>,
        raw_word: Option<u64>,
        work: WorkPrepayReceiptV1,
    },
    Ledger {
        phase: NativeRlcIndicatorPhaseV1,
        stage: NativeRlcIndicatorStageV1,
        index: Option<u64>,
        error: ResourceLedgerErrorV1,
        completed_lanes: u64,
        work: WorkPrepayReceiptV1,
    },
    IndicatorArithmetic {
        stage: NativeRlcIndicatorStageV1,
        operation: NativeRlcIndicatorArithmeticOperationV1,
        index: Option<u64>,
        completed_lanes: u64,
        work: WorkPrepayReceiptV1,
    },
}
receipt!(NativeRlcStorageIndicatorPartialV1,inputs:NativeRlcStorageIndicatorInputsV1,error:NativeRlcIndicatorErrorV1);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcStorageIndicatorEvidenceV1 {
    Completed(NativeRlcStorageIndicatorReceiptV1),
    Partial(NativeRlcStorageIndicatorPartialV1),
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeRlcIndicatorTrialFailureV1 {
    Input(NativeRlcIndicatorErrorV1),
    Core(NativeRlcErrorV1),
    RejectThreshold {
        trial: NativeRlcAuditedTrialPrefixV1,
        indicator: NativeRlcStorageIndicatorReceiptV1,
    },
    Uncertain {
        trial: NativeRlcAuditedTrialPrefixV1,
        indicator: NativeRlcStorageIndicatorReceiptV1,
    },
    IndicatorFailed {
        trial: NativeRlcAuditedTrialPrefixV1,
        indicator: NativeRlcStorageIndicatorPartialV1,
    },
    TrialCheckLedger {
        when: GmresTrialCheckBoundaryV1,
        error: ResourceLedgerErrorV1,
        trial: NativeRlcAuditedTrialPrefixV1,
        indicator: Option<NativeRlcStorageIndicatorEvidenceV1>,
    },
}
use NativeRlcIndicatorArithmeticOperationV1 as AO;
use NativeRlcIndicatorErrorV1 as IE;
use NativeRlcIndicatorInputCodeV1 as IC;
use NativeRlcIndicatorOperandV1 as IO;
use NativeRlcIndicatorPhaseV1 as IP;
use NativeRlcIndicatorStageV1 as IS;
type IA<T> = Result<T, IE>;
fn input(phase: IP, stage: IS, operand: IO, code: IC) -> IE {
    IE::Input {
        phase,
        stage,
        operand,
        code,
        index: None,
        field: None,
        raw_word: None,
        work: WorkPrepayReceiptV1::default(),
    }
}
fn bind_error(phase: IP, operand: IO, error: SourceBindingError) -> IE {
    match error {
        SourceBindingError::ForeignContext => input(phase, IS::Bind, operand, IC::ForeignContext),
        SourceBindingError::WrongJob => input(phase, IS::Bind, operand, IC::WrongJob),
        SourceBindingError::Ledger(error) => IE::Ledger {
            phase,
            stage: IS::Bind,
            index: None,
            error,
            completed_lanes: 0,
            work: WorkPrepayReceiptV1::default(),
        },
    }
}
fn empty_ledger(phase: IP, stage: IS, error: E) -> IE {
    IE::Ledger {
        phase,
        stage,
        index: None,
        error,
        completed_lanes: 0,
        work: WorkPrepayReceiptV1::default(),
    }
}
struct IndicatorMeter<'j, 'c> {
    phase: IP,
    stage: IS,
    completed: u64,
    work: WorkPrepayV1<'j, 'c>,
}
impl<'j, 'c> IndicatorMeter<'j, 'c> {
    fn new(
        job: &'j JobBudgetV1,
        cancel: &'c AtomicBool,
        phase: IP,
        stage: IS,
        total: u128,
    ) -> Self {
        Self {
            phase,
            stage,
            completed: 0,
            work: WorkPrepayV1::with_ceiling(job, cancel, total),
        }
    }
    fn ledger(&self, index: Option<u64>, error: E) -> IE {
        IE::Ledger {
            phase: self.phase,
            stage: self.stage,
            index,
            error,
            completed_lanes: self.completed,
            work: self.work.receipt(),
        }
    }
    fn arithmetic(&self, index: Option<u64>, operation: AO) -> IE {
        IE::IndicatorArithmetic {
            stage: self.stage,
            operation,
            index,
            completed_lanes: self.completed,
            work: self.work.receipt(),
        }
    }
    fn floor(&mut self, total: u128) -> IA<()> {
        self.work.barrier(total).map_err(|e| self.ledger(None, e))
    }
    fn pay(&mut self, index: Option<u64>, cost: u64) -> IA<()> {
        #[cfg(test)]
        checkpoint(TestPoint::RlcIndicatorBeforeAction {
            phase: self.phase,
            stage: self.stage,
            index,
            cost,
            authorized: self.work.receipt().authorized,
            prepaid: self.work.receipt().prepaid,
        });
        self.work.charge(cost).map_err(|e| self.ledger(index, e))?;
        #[cfg(test)]
        checkpoint(TestPoint::RlcIndicatorAfterAction {
            phase: self.phase,
            stage: self.stage,
            index,
            cost,
            authorized: self.work.receipt().authorized,
            prepaid: self.work.receipt().prepaid,
        });
        Ok(())
    }
    fn seal(mut self) -> IA<WorkPrepayReceiptV1> {
        self.stage = IS::Seal;
        let before = self.work.receipt();
        self.work.seal().map_err(|error| IE::Ledger {
            phase: self.phase,
            stage: IS::Seal,
            index: None,
            error,
            completed_lanes: self.completed,
            work: before,
        })
    }
}
impl JobBudgetV1 {
    pub fn bind_native_rlc_storage_tolerances<'j>(
        &'j self,
        source: &NativeRlcSourceV1<'j>,
        values: &'j PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> IA<NativeRlcStorageToleranceV1<'j>> {
        let phase = IP::ToleranceBind;
        let mut lock = self
            .ctx
            .admission(cancel)
            .map_err(|e| empty_ledger(phase, IS::Entry, e))?;
        lock.job(self.key)
            .map_err(|e| empty_ledger(phase, IS::Entry, e))?;
        let pins = &source.source;
        self.bind_source(
            &mut lock,
            pins.records.job,
            pins.records.key,
            &pins.records.owner.inner,
        )
        .map_err(|e| bind_error(phase, IO::Source, e))?;
        self.bind_source(
            &mut lock,
            pins.parameters.job,
            pins.parameters.key,
            &pins.parameters.owner.inner,
        )
        .map_err(|e| bind_error(phase, IO::Source, e))?;
        self.bind_source(
            &mut lock,
            pins.initials.job,
            pins.initials.key,
            &pins.initials.owner.inner,
        )
        .map_err(|e| bind_error(phase, IO::Source, e))?;
        let words = self
            .bind_source(&mut lock, values.job, values.key, &values.owner.inner)
            .map_err(|e| bind_error(phase, IO::Tolerances, e))?;
        drop(lock);
        let sr = pins.receipt;
        let n = sr
            .capacitors
            .checked_add(sr.inductors)
            .ok_or_else(|| input(phase, IS::Validate, IO::StorageCount, IC::Representation))?;
        if n == 0 {
            return Err(input(phase, IS::Validate, IO::StorageCount, IC::NoStorage));
        }
        let len = n
            .checked_mul(2)
            .ok_or_else(|| input(phase, IS::Validate, IO::Tolerances, IC::Representation))?;
        if words.len() as u64 != len {
            return Err(input(phase, IS::Validate, IO::Tolerances, IC::Shape));
        }
        let total = 8 * u128::from(n);
        let mut m = IndicatorMeter::new(self, cancel, phase, IS::Validate, total);
        m.floor(total)?;
        for i in 0..n as usize {
            m.pay(Some(i as u64), 8)?;
            let a = words[2 * i];
            let r = words[2 * i + 1];
            let bad = if !a.is_finite() || a <= 0. {
                Some((0, a, IC::InvalidAbsoluteTolerance))
            } else if !r.is_finite() || r < 0. {
                Some((1, r, IC::InvalidRelativeTolerance))
            } else {
                None
            };
            if let Some((field, raw, code)) = bad {
                return Err(IE::Input {
                    phase,
                    stage: IS::Validate,
                    operand: IO::Tolerances,
                    code,
                    index: Some(i as u64),
                    field: Some(field),
                    raw_word: Some(raw.to_bits()),
                    work: m.work.receipt(),
                });
            }
            m.completed += 1;
        }
        let work = m.seal()?;
        Ok(NativeRlcStorageToleranceV1 {
            values,
            descriptor: NativeRlcStorageToleranceDescriptorV1 {
                source_owner_ids: sr.source_owner_ids,
                nodes: sr.nodes,
                unknowns: sr.unknowns,
                devices: sr.devices,
                storage_count: n,
                tolerance_owner_id: values.owner_id(),
                tolerance_capacity_bytes: values.capacity_bytes(),
                work,
            },
        })
    }
}
#[derive(Clone, Copy)]
pub(super) struct IndicatorTrialInputs<'a, 'j> {
    pub oldest: Option<&'a NativeRlcStateV1<'j>>,
    pub tolerance: &'a NativeRlcStorageToleranceV1<'j>,
}
pub(super) fn bind_indicator(
    job: &JobBudgetV1,
    lock: &mut LedgerState,
    inputs: IndicatorTrialInputs<'_, '_>,
) -> IA<()> {
    let phase = IP::Trial;
    if let Some(oldest) = inputs.oldest {
        let p = &oldest.values;
        job.bind_source(lock, p.job, p.key, &p.owner.inner)
            .map_err(|e| bind_error(phase, IO::OldestState, e))?;
    }
    let p = inputs.tolerance.values;
    job.bind_source(lock, p.job, p.key, &p.owner.inner)
        .map_err(|e| bind_error(phase, IO::Tolerances, e))?;
    Ok(())
}
pub(super) fn validate_indicator(
    plan: &NativeRlcStepPlanV1<'_>,
    history: NativeRlcHistoryV1<'_, '_>,
    inputs: IndicatorTrialInputs<'_, '_>,
) -> IA<()> {
    let phase = IP::Trial;
    let stage = IS::Validate;
    match (plan.receipt.descriptor.discretization.method, inputs.oldest) {
        (NativeRlcMethodV1::BackwardEuler, Some(_)) => {
            return Err(input(phase, stage, IO::OldestState, IC::UnexpectedOldest));
        }
        (NativeRlcMethodV1::Bdf2, None) => {
            return Err(input(phase, stage, IO::OldestState, IC::MissingOldest));
        }
        (NativeRlcMethodV1::Bdf2, Some(q)) => {
            if !plan.source.same_source(&q.source) {
                return Err(input(phase, stage, IO::OldestState, IC::WrongSource));
            }
            let o = history.older.expect("authenticated BDF2 history");
            if !state_invariant(q)
                || o.descriptor.phase == NativeRlcStatePhaseV1::Initial
                || o.descriptor.predecessor_owner_id != Some(q.values.owner_id())
                || q.descriptor.step_index.checked_add(1) != Some(o.descriptor.step_index)
                || !o.descriptor.h_bits.is_some_and(|h| {
                    let x = f64::from_bits(h);
                    x.is_finite() && x > 0.
                })
            {
                return Err(input(phase, stage, IO::OldestState, IC::WrongHistory));
            }
        }
        _ => {}
    }
    let sr = plan.source.receipt;
    let t = inputs.tolerance.descriptor;
    if t.source_owner_ids != sr.source_owner_ids
        || t.nodes != sr.nodes
        || t.unknowns != sr.unknowns
        || t.devices != sr.devices
    {
        return Err(input(phase, stage, IO::Tolerances, IC::WrongSource));
    }
    let n = sr
        .capacitors
        .checked_add(sr.inductors)
        .ok_or_else(|| input(phase, stage, IO::StorageCount, IC::Representation))?;
    if n == 0 {
        return Err(input(phase, stage, IO::StorageCount, IC::NoStorage));
    }
    let len = n
        .checked_mul(2)
        .ok_or_else(|| input(phase, stage, IO::Tolerances, IC::Representation))?;
    if t.storage_count != n
        || inputs.tolerance.values.len() != len
        || t.tolerance_owner_id != inputs.tolerance.values.owner_id()
        || t.tolerance_capacity_bytes != inputs.tolerance.values.capacity_bytes()
    {
        return Err(input(phase, stage, IO::Tolerances, IC::Shape));
    }
    Ok(())
}
// The same outward interval primitives already used by the physical
// audit. Point quotients evaluate one corner, otherwise all four corners.
fn indicator_div(num: Interval, den: Interval, op: AO) -> Result<Interval, AO> {
    if !num.lo.is_finite()
        || !num.hi.is_finite()
        || !den.lo.is_finite()
        || !den.hi.is_finite()
        || num.lo > num.hi
        || den.lo > den.hi
        || den.lo <= 0.
    {
        return Err(op);
    }
    if num.zero() {
        return Ok(Interval::point(0.));
    }
    let corner = |a: f64, b: f64| -> Result<Interval, AO> {
        let q = a / b;
        if !q.is_finite() {
            return Err(op);
        }
        if super::super::context_gmres::exact_product_equal(q, b, a) {
            return Ok(Interval::point(q));
        }
        let lo = q.next_down();
        let hi = q.next_up();
        if !lo.is_finite() || !hi.is_finite() {
            return Err(op);
        }
        Ok(Interval { lo, hi })
    };
    if num.exact() && den.exact() {
        return corner(num.lo, den.lo);
    }
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for a in [num.lo, num.hi] {
        for b in [den.lo, den.hi] {
            let q = corner(a, b)?;
            lo = lo.min(q.lo);
            hi = hi.max(q.hi);
        }
    }
    Ok(Interval { lo, hi })
}
fn ip_add(a: Interval, b: Interval, op: AO) -> Result<Interval, AO> {
    a.plus(b, F::Invariant).map_err(|_| op)
}
fn ip_sub(a: Interval, b: Interval, op: AO) -> Result<Interval, AO> {
    a.minus(b, F::Invariant).map_err(|_| op)
}
fn ip_mul(a: Interval, b: Interval, op: AO) -> Result<Interval, AO> {
    a.times(b, F::Invariant).map_err(|_| op)
}
fn ip_abs(a: Interval) -> Interval {
    let lo = if a.lo <= 0. && a.hi >= 0. {
        0.
    } else {
        a.lo.abs().min(a.hi.abs())
    };
    Interval {
        lo,
        hi: a.lo.abs().max(a.hi.abs()),
    }
}
fn ip_nonnegative(a: Interval) -> Interval {
    Interval {
        lo: if a.lo <= 0. { 0. } else { a.lo },
        hi: if a.hi == 0. { 0. } else { a.hi },
    }
}
pub(super) struct StorageIndicatorHeaderV1 {
    method: NativeRlcMethodV1,
    h: f64,
    r: Interval,
    s: Interval,
    b: Interval,
    den: Interval,
}
pub(super) fn storage_indicator_header(
    method: NativeRlcMethodV1,
    h: f64,
    k: Option<f64>,
    l: Option<f64>,
    a0: f64,
) -> Result<StorageIndicatorHeaderV1, AO> {
    let p = Interval::point;
    if !h.is_finite() || h <= 0. || !a0.is_finite() || a0 <= 0. {
        return Err(AO::Header);
    }
    if method == NativeRlcMethodV1::BackwardEuler {
        if k.is_some() || l.is_some() {
            return Err(AO::Header);
        }
        return Ok(StorageIndicatorHeaderV1 {
            method,
            h,
            r: p(0.),
            s: p(0.),
            b: p(0.),
            den: p(1.),
        });
    }
    let (Some(k), Some(l)) = (k, l) else {
        return Err(AO::Header);
    };
    if !k.is_finite() || k <= 0. || !l.is_finite() || l <= 0. {
        return Err(AO::Header);
    }
    let op = AO::Header;
    let r = indicator_div(p(h), p(k), op)?;
    let s = indicator_div(p(k), p(l), op)?;
    let u = indicator_div(p(l), p(k), op)?;
    let b = indicator_div(
        ip_mul(r, ip_add(p(1.), r, op)?, op)?,
        ip_add(p(1.), u, op)?,
        op,
    )?;
    let big_s = ip_add(
        ip_add(p(1.), indicator_div(p(k), p(h), op)?, op)?,
        indicator_div(p(l), p(h), op)?,
        op,
    )?;
    let den = ip_add(p(1.), ip_mul(ip_mul(p(a0), p(h), op)?, big_s, op)?, op)?;
    if den.lo <= 0. {
        return Err(op);
    }
    Ok(StorageIndicatorHeaderV1 {
        method,
        h,
        r,
        s,
        b,
        den,
    })
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NativeRlcIndicatorRawLaneV1 {
    pub kind: u64,
    pub mass: f64,
    pub trial: [f64; 2],
    pub previous: [f64; 2],
    pub older: Option<[f64; 2]>,
    pub oldest: Option<[f64; 2]>,
    pub prior_effort: [f64; 2],
    pub atol: f64,
    pub rtol: f64,
}
fn indicator_sample(kind: u64, v: [f64; 2]) -> Result<Interval, AO> {
    if !v[0].is_finite() || !v[1].is_finite() {
        return Err(AO::HistoryDelta);
    }
    if kind == 4 {
        ip_sub(
            Interval::point(v[0]),
            Interval::point(v[1]),
            AO::HistoryDelta,
        )
    } else if kind == 5 {
        Ok(Interval::point(v[0]))
    } else {
        Err(AO::Invariant)
    }
}
fn indicator_delta(
    kind: u64,
    a: [f64; 2],
    b: [f64; 2],
    ai: Interval,
    bi: Interval,
) -> Result<Interval, AO> {
    if a == b {
        return Ok(Interval::point(0.));
    }
    let old = ip_sub(ai, bi, AO::HistoryDelta)?;
    if kind == 4 {
        tighten_voltage_delta(old, [a[0], -a[1], -b[0], b[1]]).map_err(|_| AO::HistoryDelta)
    } else {
        Ok(old)
    }
}
pub(super) fn storage_indicator_lane(
    header: &StorageIndicatorHeaderV1,
    lane: &NativeRlcIndicatorRawLaneV1,
    sum: Interval,
) -> Result<(Interval, Interval), AO> {
    let p = Interval::point;
    if !lane.mass.is_finite() || lane.mass <= 0. {
        return Err(AO::Invariant);
    }
    if !lane.atol.is_finite() || lane.atol <= 0. || !lane.rtol.is_finite() || lane.rtol < 0. {
        return Err(AO::Weight);
    }
    let y = indicator_sample(lane.kind, lane.trial)?;
    let prev = indicator_sample(lane.kind, lane.previous)?;
    let d0 = indicator_delta(lane.kind, lane.trial, lane.previous, y, prev)?;
    let e = if header.method == NativeRlcMethodV1::BackwardEuler {
        if lane.older.is_some() || lane.oldest.is_some() {
            return Err(AO::Invariant);
        }
        let effort = if lane.kind == 4 {
            p(lane.prior_effort[0])
        } else {
            ip_sub(
                p(lane.prior_effort[0]),
                p(lane.prior_effort[1]),
                AO::PriorDerivative,
            )?
        };
        let derivative = indicator_div(effort, p(lane.mass), AO::PriorDerivative)?;
        ip_mul(
            p(0.5),
            ip_sub(
                d0,
                ip_mul(p(header.h), derivative, AO::Predictor)?,
                AO::Predictor,
            )?,
            AO::Predictor,
        )?
    } else {
        let (Some(o), Some(q)) = (lane.older, lane.oldest) else {
            return Err(AO::Invariant);
        };
        let oi = indicator_sample(lane.kind, o)?;
        let qi = indicator_sample(lane.kind, q)?;
        let d1 = indicator_delta(lane.kind, lane.previous, o, prev, oi)?;
        let d2 = indicator_delta(lane.kind, o, q, oi, qi)?;
        let left = ip_sub(d0, ip_mul(header.r, d1, AO::Predictor)?, AO::Predictor)?;
        let right = ip_sub(d1, ip_mul(header.s, d2, AO::Predictor)?, AO::Predictor)?;
        indicator_div(
            ip_sub(left, ip_mul(header.b, right, AO::Predictor)?, AO::Predictor)?,
            header.den,
            AO::Predictor,
        )?
    };
    let (ay, ap) = (ip_abs(y), ip_abs(prev));
    let maxabs = Interval {
        lo: ay.lo.max(ap.lo),
        hi: ay.hi.max(ap.hi),
    };
    let mut weight = ip_add(
        p(lane.atol),
        ip_mul(p(lane.rtol), maxabs, AO::Weight)?,
        AO::Weight,
    )?;
    weight.lo = weight.lo.max(lane.atol);
    if weight.lo > weight.hi || weight.lo <= 0. {
        return Err(AO::Weight);
    }
    let q = ip_nonnegative(indicator_div(ip_abs(e), weight, AO::Normalize)?);
    let component = ip_nonnegative(ip_mul(q, q, AO::Square)?);
    let sum = ip_nonnegative(ip_add(sum, component, AO::Accumulate)?);
    Ok((component, sum))
}
pub(super) fn compare_count(x: f64, n: u64) -> Result<std::cmp::Ordering, AO> {
    use std::cmp::Ordering;
    if !x.is_finite() || x < 0. {
        return Err(AO::Finalize);
    }
    if x >= 18_446_744_073_709_551_616.0 {
        return Ok(Ordering::Greater);
    }
    let i = x as u64;
    Ok(match i.cmp(&n) {
        Ordering::Equal if x.fract() != 0. => Ordering::Greater,
        v => v,
    })
}
pub(super) fn storage_indicator_decision(
    sum: Interval,
    n: u64,
) -> Result<NativeRlcStorageIndicatorDecisionV1, AO> {
    use NativeRlcStorageIndicatorDecisionV1 as D;
    use std::cmp::Ordering;
    if n == 0 || sum.lo > sum.hi {
        return Err(AO::Finalize);
    }
    if compare_count(sum.hi, n)? != Ordering::Greater {
        Ok(D::Accept)
    } else if compare_count(sum.lo, n)? == Ordering::Greater {
        Ok(D::RejectThreshold)
    } else {
        Ok(D::Uncertain)
    }
}
#[cfg(test)]
pub(crate) struct NativeRlcStorageIndicatorLaneObservationV1<'a> {
    pub phase: P,
    pub device_index: u64,
    pub storage_ordinal: u64,
    pub raw: &'a NativeRlcIndicatorRawLaneV1,
    pub squared_component_bits: [u64; 2],
    pub squared_sum_bits: [u64; 2],
}
#[cfg(test)]
type IndicatorObserver =
    Option<Box<dyn for<'a> FnMut(NativeRlcStorageIndicatorLaneObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {pub(crate) static TEST_RLC_STORAGE_INDICATOR_PROBE:std::cell::RefCell<IndicatorObserver>=const{std::cell::RefCell::new(None)};}
fn id_cap(p: &PinnedF64V1<'_>) -> (Key, u64) {
    (p.owner_id(), p.capacity_bytes())
}
fn distinct<const N: usize>(roles: [Option<(Key, u64)>; N]) -> u128 {
    let mut total = 0;
    for (i, r) in roles.iter().enumerate() {
        if let Some((key, cap)) = r
            && !roles[..i].iter().flatten().any(|(k, _)| k == key)
        {
            total += u128::from(*cap);
        }
    }
    total
}
fn indicator_input_layout(
    plan: &NativeRlcStepPlanV1<'_>,
    history: NativeRlcHistoryV1<'_, '_>,
    inputs: IndicatorTrialInputs<'_, '_>,
) -> NativeRlcStorageIndicatorInputsV1 {
    let roles = [
        Some(id_cap(&history.previous.values)),
        history.older.map(|o| id_cap(&o.values)),
        inputs.oldest.map(|q| id_cap(&q.values)),
    ];
    let source = &plan.source;
    let tol = id_cap(inputs.tolerance.values);
    NativeRlcStorageIndicatorInputsV1 {
        method: plan.receipt.descriptor.discretization.method,
        storage_count: inputs.tolerance.descriptor.storage_count,
        source_owner_ids: source.receipt.source_owner_ids,
        tolerance_owner_id: tol.0,
        tolerance_capacity_bytes: tol.1,
        history_owner_ids: roles.map(|o| o.map(|v| v.0)),
        distinct_history_bytes: distinct(roles),
        distinct_indicator_input_bytes: distinct([
            Some((source.records.owner_id(), source.records.capacity_bytes())),
            Some(id_cap(source.parameters)),
            Some(tol),
            roles[0],
            roles[1],
            roles[2],
        ]),
    }
}
fn read_pair(x: &[f64], f: usize, t: usize, ground: usize) -> [f64; 2] {
    let v = |k: usize| if k == ground { 0. } else { x[k] };
    [v(f), v(t)]
}
fn raw_sample(kind: u64, x: &[f64], f: usize, t: usize, branch: usize, ground: usize) -> [f64; 2] {
    if kind == 4 {
        read_pair(x, f, t, ground)
    } else {
        [x[branch], 0.]
    }
}
#[allow(clippy::too_many_arguments)]
fn run_indicator(
    job: &JobBudgetV1,
    plan: &NativeRlcStepPlanV1<'_>,
    history: NativeRlcHistoryV1<'_, '_>,
    inputs: IndicatorTrialInputs<'_, '_>,
    layout: &NativeRlcStorageIndicatorInputsV1,
    x: &[f64],
    cancel: &AtomicBool,
) -> IA<NativeRlcStorageIndicatorReceiptV1> {
    let phase = step_phase(layout.method);
    #[cfg(test)]
    checkpoint(TestPoint::RlcBeforeIndicator {
        phase,
        candidate_ptr: x.as_ptr() as usize,
        len: x.len() as u64,
        tolerance_ptr: inputs.tolerance.values.as_slice().as_ptr() as usize,
        oldest_ptr: inputs.oldest.map(|o| o.as_slice().as_ptr() as usize),
        inputs: *layout,
    });
    #[cfg(not(test))]
    let _ = phase;
    let bdf = layout.method == NativeRlcMethodV1::Bdf2;
    let (header_cost, lane_cost) = (if bdf { 3072 } else { 32 }, if bdf { 3072 } else { 2048 });
    let sr = &plan.source.receipt;
    let total = u128::from(header_cost)
        + 16 * u128::from(sr.devices)
        + u128::from(lane_cost) * u128::from(layout.storage_count)
        + 32;
    let mut m = IndicatorMeter::new(job, cancel, IP::Trial, IS::Header, total);
    m.floor(total)?;
    m.pay(None, header_cost)?;
    let disc = plan.receipt.descriptor.discretization;
    let header = storage_indicator_header(
        layout.method,
        f64::from_bits(disc.h_bits),
        if bdf {
            history.previous.descriptor.h_bits.map(f64::from_bits)
        } else {
            None
        },
        if bdf {
            history
                .older
                .and_then(|s| s.descriptor.h_bits)
                .map(f64::from_bits)
        } else {
            None
        },
        f64::from_bits(disc.a0_bits),
    )
    .map_err(|op| m.arithmetic(None, op))?;
    let records = plan.source.records.as_slice();
    let params = plan.source.parameters.as_slice();
    let tol = inputs.tolerance.values.as_slice();
    let prev = history.previous.as_slice();
    let older = history.older.map(|o| o.as_slice());
    let oldest = inputs.oldest.map(|o| o.as_slice());
    let n = sr.nodes as usize;
    let mut branch = n;
    let mut sum = Interval::point(0.);
    for i in 0..sr.devices as usize {
        m.stage = IS::Record;
        m.pay(Some(i as u64), 16)?;
        let record = &records[5 * i..5 * i + 5];
        let (kind, f, t) = (record[0], record[1] as usize, record[2] as usize);
        let col = if matches!(kind, 1 | 4 | 5) {
            let col = branch;
            branch += 1;
            Some(col)
        } else {
            None
        };
        if !matches!(kind, 4 | 5) {
            continue;
        }
        let col = col.expect("authenticated storage ordinal");
        let ordinal = m.completed;
        m.stage = IS::Lane;
        m.pay(Some(ordinal), lane_cost)?;
        let i_tol = 2 * (ordinal as usize);
        let raw = NativeRlcIndicatorRawLaneV1 {
            kind,
            mass: params[i],
            trial: raw_sample(kind, x, f, t, col, n),
            previous: raw_sample(kind, prev, f, t, col, n),
            older: older.map(|o| raw_sample(kind, o, f, t, col, n)),
            oldest: oldest.map(|q| raw_sample(kind, q, f, t, col, n)),
            prior_effort: if kind == 4 {
                [prev[col], 0.]
            } else {
                read_pair(prev, f, t, n)
            },
            atol: tol[i_tol],
            rtol: tol[i_tol + 1],
        };
        let (component, next) = storage_indicator_lane(&header, &raw, sum)
            .map_err(|op| m.arithmetic(Some(ordinal), op))?;
        sum = next;
        m.completed += 1;
        #[cfg(test)]
        TEST_RLC_STORAGE_INDICATOR_PROBE.with(|p| {
            if let Some(f) = p.borrow_mut().as_mut() {
                f(NativeRlcStorageIndicatorLaneObservationV1 {
                    phase,
                    device_index: i as u64,
                    storage_ordinal: ordinal,
                    raw: &raw,
                    squared_component_bits: [component.lo.to_bits(), component.hi.to_bits()],
                    squared_sum_bits: [sum.lo.to_bits(), sum.hi.to_bits()],
                });
            }
        });
        #[cfg(not(test))]
        let _ = component;
    }
    m.stage = IS::Finalize;
    m.pay(None, 32)?;
    if branch != sr.unknowns as usize || m.completed != layout.storage_count {
        return Err(m.arithmetic(None, AO::Invariant));
    }
    let decision = storage_indicator_decision(sum, layout.storage_count)
        .map_err(|op| m.arithmetic(None, op))?;
    let work = m.seal()?;
    let receipt = NativeRlcStorageIndicatorReceiptV1 {
        inputs: *layout,
        squared_lower_bits: sum.lo.to_bits(),
        squared_upper_bits: sum.hi.to_bits(),
        decision,
        work,
    };
    #[cfg(test)]
    checkpoint(TestPoint::RlcAfterIndicator { receipt });
    Ok(receipt)
}
pub(super) fn indicator_check(
    job: &JobBudgetV1,
    plan: &NativeRlcStepPlanV1<'_>,
    history: NativeRlcHistoryV1<'_, '_>,
    inputs: IndicatorTrialInputs<'_, '_>,
    x: &[f64],
    cancel: &AtomicBool,
) -> NativeRlcTrialDecisionV1 {
    let layout = indicator_input_layout(plan, history, inputs);
    match run_indicator(job, plan, history, inputs, &layout, x, cancel) {
        Ok(r) if r.decision == NativeRlcStorageIndicatorDecisionV1::Accept => {
            NativeRlcTrialDecisionV1::Accepted(NativeRlcTrialAcceptanceV1::Indicator(r))
        }
        Ok(r) => {
            NativeRlcTrialDecisionV1::Rejected(NativeRlcTrialRejectReasonV1::IndicatorCompleted(r))
        }
        Err(error) => NativeRlcTrialDecisionV1::Rejected(
            NativeRlcTrialRejectReasonV1::IndicatorFailed(NativeRlcStorageIndicatorPartialV1 {
                inputs: layout,
                error,
            }),
        ),
    }
}

// The tolerance binder has no allocation. The single source and tolerance
// references remain live; the admission guard is gone before any paid
// numeric pair scan. Bound each actual phase, not their sum.
const TOLERANCE_OUTER: usize = size_of::<&JobBudgetV1>()
    + size_of::<&NativeRlcSourceV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&AtomicBool>()
    + size_of::<NativeRlcIndicatorPhaseV1>();
const TOLERANCE_BIND: usize = TOLERANCE_OUTER
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<&SourcePins>()
    + size_of::<&[f64]>()
    + size_of::<SourceBindingError>()
    + size_of::<NativeRlcIndicatorErrorV1>()
    + size_of::<PinEntry>()
    + size_of::<OwnerEntry>()
    + size_of::<JobEntry>()
    + size_of::<[usize; 16]>();
const TOLERANCE_SCAN: usize = TOLERANCE_OUTER
    + size_of::<NativeRlcSourceReceiptV1>()
    + size_of::<&[f64]>()
    + size_of::<IndicatorMeter>()
    + size_of::<Option<(u8, f64, NativeRlcIndicatorInputCodeV1)>>()
    + size_of::<NativeRlcIndicatorErrorV1>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + size_of::<E>()
    + size_of::<[usize; 16]>();
const TOLERANCE_PUBLISH: usize = TOLERANCE_OUTER
    + size_of::<NativeRlcSourceReceiptV1>()
    + max_role(
        size_of::<NativeRlcStorageToleranceV1>(),
        size_of::<NativeRlcStorageToleranceDescriptorV1>(),
    )
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<[usize; 8]>();
pub(super) const RLC_TOLERANCE_METADATA_BYTES_V1: usize = size_of::<ContextInner>()
    + max_role(TOLERANCE_BIND, max_role(TOLERANCE_SCAN, TOLERANCE_PUBLISH));
// The pre-meter layout actually evaluates three history roles and six
// deduplicated input roles. Both arrays may coexist with the destination
// layout and scalar iteration frame; they are gone before the meter.
pub(super) const RLC_INDICATOR_LAYOUT_BYTES_V1: usize = size_of::<[Option<(Key, u64)>; 3]>()
    + size_of::<[Option<(Key, u64)>; 6]>()
    + size_of::<NativeRlcStorageIndicatorInputsV1>()
    + size_of::<IndicatorTrialInputs>()
    + size_of::<NativeRlcHistoryV1>()
    + size_of::<&NativeRlcStepPlanV1>()
    + size_of::<(Key, u64)>()
    + size_of::<[usize; 16]>();
// The indicator callback begins after real audit and first trial barrier.
// These are separate actual paid/math/seal roles within that callback.
// The actual owned layout remains in indicator_check for the possible
// partial receipt. The runner borrows it, rather than keeping a second
// by-value layout. Source receipt is likewise borrowed. The explicit
// seven slices and per-record borrowed slice are counted separately
// from ordinary scalar cursor, cost and loop metadata.
const INDICATOR_LOCAL: usize = size_of::<IndicatorMeter>()
    + size_of::<NativeRlcStorageIndicatorInputsV1>()
    + size_of::<&NativeRlcStorageIndicatorInputsV1>()
    + size_of::<&NativeRlcSourceReceiptV1>()
    + size_of::<(
        &[u64],
        &[f64],
        &[f64],
        &[f64],
        Option<&[f64]>,
        Option<&[f64]>,
        &[f64],
    )>()
    + size_of::<&[u64]>()
    + size_of::<StorageIndicatorHeaderV1>()
    + size_of::<Interval>()
    + size_of::<[usize; 24]>();
pub(super) const RLC_INDICATOR_PAID_BYTES_V1: usize = INDICATOR_LOCAL
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + size_of::<E>();
pub(super) const RLC_INDICATOR_MATH_BYTES_V1: usize = INDICATOR_LOCAL
    + size_of::<NativeRlcIndicatorRawLaneV1>()
    + size_of::<[Interval; 24]>()
    + RLC_RAW_VOLTAGE_DELTA_BYTES
    + size_of::<[usize; 24]>();
pub(super) const RLC_INDICATOR_SEAL_BYTES_V1: usize = INDICATOR_LOCAL
    + size_of::<NativeRlcStorageIndicatorReceiptV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<E>();
