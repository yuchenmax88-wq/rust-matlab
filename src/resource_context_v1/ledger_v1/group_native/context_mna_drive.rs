//! Immutable authored V/I drive program and exact-knot borrowed row.
//! No interpolation, solver, accepted-state mutation or numerical copy.
#![allow(clippy::result_large_err)] // inline actual partial receipts; no invisible heap
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveProgramDescriptorV1 {
    pub schema_version: u64,
    pub source: NativeMnaSourceDescriptorV1,
    pub structure_owner_ids: [ResourceOwnerIdV1; 2],
    pub branch_kind_owner_id: Option<ResourceOwnerIdV1>,
    pub drive_owner_ids: [ResourceOwnerIdV1; 3],
    pub source_count: u64,
    pub knot_count: u64,
    pub value_count: u64,
    pub drive_capacity_bytes: [u64; 3],
    pub distinct_input_bytes: u128,
}
pub struct NativeMnaDriveProgramV1<'a, 'j> {
    origin_job: &'j JobBudgetV1,
    structure: &'a NativeMnaStructureV1<'j>,
    ordinals: &'a PinnedU64V1<'j>,
    times: &'a PinnedF64V1<'j>,
    values: &'a PinnedF64V1<'j>,
    descriptor: NativeMnaDriveProgramDescriptorV1,
}
impl NativeMnaDriveProgramV1<'_, '_> {
    pub fn descriptor(&self) -> NativeMnaDriveProgramDescriptorV1 {
        self.descriptor
    }
    pub fn record_ordinals(&self) -> &[u64] {
        self.ordinals.as_slice()
    }
    pub fn times(&self) -> &[f64] {
        self.times.as_slice()
    }
    pub fn values(&self) -> &[f64] {
        self.values.as_slice()
    }
}
impl std::fmt::Debug for NativeMnaDriveProgramV1<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDriveProgramV1")
            .field("descriptor", &self.descriptor)
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveBindReceiptV1 {
    pub descriptor: NativeMnaDriveProgramDescriptorV1,
    pub metadata_work: WorkPrepayReceiptV1,
    pub scan_work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveSampleDescriptorV1 {
    pub program: NativeMnaDriveProgramDescriptorV1,
    pub target_time_bits: u64,
    pub knot_index: u64,
    pub knot_time_bits: u64,
    pub row_start: u64,
    pub row_len: u64,
}
pub struct NativeMnaDriveSampleV1<'p, 'a, 'j> {
    program: &'p NativeMnaDriveProgramV1<'a, 'j>,
    row: &'p [f64],
    descriptor: NativeMnaDriveSampleDescriptorV1,
}
impl NativeMnaDriveSampleV1<'_, '_, '_> {
    pub fn descriptor(&self) -> NativeMnaDriveSampleDescriptorV1 {
        self.descriptor
    }
    pub fn record_ordinals(&self) -> &[u64] {
        self.program.record_ordinals()
    }
    pub fn values(&self) -> &[f64] {
        self.row
    }
}
impl std::fmt::Debug for NativeMnaDriveSampleV1<'_, '_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDriveSampleV1")
            .field("descriptor", &self.descriptor)
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveSampleReceiptV1 {
    pub descriptor: NativeMnaDriveSampleDescriptorV1,
    pub time_validation: WorkPrepayReceiptV1,
    pub lookup_work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDriveStageV1 {
    Entry,
    Bind,
    Metadata,
    Ordinals,
    Times,
    Values,
    TimeValidation,
    Lookup,
    Row,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDriveOperandV1 {
    Structure,
    Topology,
    Parameters,
    BranchKinds,
    Ordinals,
    Times,
    Values,
    Program,
    TargetTime,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDriveCodeV1 {
    ForeignContext,
    WrongJob,
    WrongSource,
    Empty,
    Shape,
    Overflow,
    OutOfRange,
    NotIncreasing,
    UnsupportedDevice,
    NonFinite,
    NoKnot,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDriveCauseV1 {
    Input {
        operand: NativeMnaDriveOperandV1,
        code: NativeMnaDriveCodeV1,
        index: Option<u64>,
        raw_word: Option<u64>,
    },
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Invariant,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeMnaDriveCompletedV1 {
    pub metadata_work: Option<WorkPrepayReceiptV1>,
    pub scan_work: Option<WorkPrepayReceiptV1>,
    pub time_validation: Option<WorkPrepayReceiptV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveErrorV1 {
    pub stage: NativeMnaDriveStageV1,
    pub cause: NativeMnaDriveCauseV1,
    pub completed: NativeMnaDriveCompletedV1,
    pub active_work: Option<WorkPrepayReceiptV1>,
}
use NativeMnaDriveCauseV1 as Cause;
use NativeMnaDriveCodeV1 as Code;
use NativeMnaDriveOperandV1 as O;
use NativeMnaDriveStageV1 as S;
type A<T> = Result<T, NativeMnaDriveErrorV1>;
fn input(operand: O, code: Code, index: Option<u64>, raw_word: Option<u64>) -> Cause {
    Cause::Input {
        operand,
        code,
        index,
        raw_word,
    }
}
impl NativeMnaDriveCompletedV1 {
    fn fail(
        self,
        stage: S,
        cause: Cause,
        active_work: Option<WorkPrepayReceiptV1>,
    ) -> NativeMnaDriveErrorV1 {
        NativeMnaDriveErrorV1 {
            stage,
            cause,
            completed: self,
            active_work,
        }
    }
}
fn auth_issue(op: O, error: SourceBindingError) -> Cause {
    match error {
        SourceBindingError::ForeignContext => input(op, Code::ForeignContext, None, None),
        SourceBindingError::WrongJob => input(op, Code::WrongJob, None, None),
        SourceBindingError::Ledger(error) => Cause::Ledger { error },
    }
}
fn structure_operand(op: NativeMnaCorrectionOperandV1) -> O {
    use NativeMnaCorrectionOperandV1 as I;
    match op {
        I::Topology => O::Topology,
        I::Parameters => O::Parameters,
        I::BranchKinds => O::BranchKinds,
        _ => O::Structure,
    }
}
#[derive(Clone, Copy)]
struct DriveInputs<'a, 'j> {
    structure: &'a NativeMnaStructureV1<'j>,
    ordinals: &'a PinnedU64V1<'j>,
    times: &'a PinnedF64V1<'j>,
    values: &'a PinnedF64V1<'j>,
}
impl DriveInputs<'_, '_> {
    fn owners(self) -> [ResourceOwnerIdV1; 3] {
        [
            self.ordinals.owner_id(),
            self.times.owner_id(),
            self.values.owner_id(),
        ]
    }
    fn capacities(self) -> [u64; 3] {
        [
            self.ordinals.capacity_bytes(),
            self.times.capacity_bytes(),
            self.values.capacity_bytes(),
        ]
    }
    fn distinct_bytes(self) -> u128 {
        // Fixed actual input roles, not a copied numerical buffer or a
        // growing roster. Keys are actual global context owner generations.
        let s = self.structure;
        let ids = [
            Some((
                s.source_records().owner_id(),
                s.source_records().capacity_bytes(),
            )),
            Some((
                s.source_parameters().owner_id(),
                s.source_parameters().capacity_bytes(),
            )),
            Some((s.col_ptr().owner_id(), s.col_ptr().capacity_bytes())),
            Some((s.row_idx().owner_id(), s.row_idx().capacity_bytes())),
            s.branch_kinds().map(|p| (p.owner_id(), p.capacity_bytes())),
            Some((self.ordinals.owner_id(), self.ordinals.capacity_bytes())),
            Some((self.times.owner_id(), self.times.capacity_bytes())),
            Some((self.values.owner_id(), self.values.capacity_bytes())),
        ];
        ids.iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let (key, bytes) = (*p)?;
                (!ids[..i].iter().flatten().any(|(old, _)| *old == key))
                    .then_some(u128::from(bytes))
            })
            .sum()
    }
    fn descriptor(
        self,
        source_count: u64,
        knot_count: u64,
        value_count: u64,
    ) -> NativeMnaDriveProgramDescriptorV1 {
        let s = self.structure.receipt_ref();
        NativeMnaDriveProgramDescriptorV1 {
            schema_version: 1,
            source: s.source,
            structure_owner_ids: s.owner_ids,
            branch_kind_owner_id: s.branch_kind_owner_id,
            drive_owner_ids: self.owners(),
            source_count,
            knot_count,
            value_count,
            drive_capacity_bytes: self.capacities(),
            distinct_input_bytes: self.distinct_bytes(),
        }
    }
}
impl JobBudgetV1 {
    fn bind_drive_inputs(
        &self,
        inputs: DriveInputs<'_, '_>,
        state: &mut LedgerState,
    ) -> Result<(), Cause> {
        self.authenticate_mna_structure_pins(inputs.structure, state)
            .map_err(|(op, e)| auth_issue(structure_operand(op), e))?;
        macro_rules! auth {
            ($pin:expr,$operand:expr) => {{
                let pin = $pin;
                self.bind_source(state, pin.job, pin.key, &pin.owner.inner)
                    .map_err(|e| auth_issue($operand, e))?;
            }};
        }
        auth!(inputs.ordinals, O::Ordinals);
        auth!(inputs.times, O::Times);
        auth!(inputs.values, O::Values);
        let s = inputs.structure;
        let sr = s.receipt_ref();
        if sr.source.source_owner_ids
            != [
                s.source_records().owner_id(),
                s.source_parameters().owner_id(),
            ]
            || sr.owner_ids != [s.col_ptr().owner_id(), s.row_idx().owner_id()]
            || sr.branch_kind_owner_id != s.branch_kinds().map(PinnedU64V1::owner_id)
            || u128::from(sr.source.devices) * 5 != s.source_records().as_slice().len() as u128
        {
            return Err(input(O::Structure, Code::WrongSource, None, None));
        }
        Ok(())
    }
}
struct DriveMeter<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    cancel: &'c AtomicBool,
    stage: S,
    completed: NativeMnaDriveCompletedV1,
}
impl<'j, 'c> DriveMeter<'j, 'c> {
    fn new(
        job: &'j JobBudgetV1,
        cancel: &'c AtomicBool,
        stage: S,
        completed: NativeMnaDriveCompletedV1,
        ceiling: u128,
    ) -> Self {
        Self {
            work: WorkPrepayV1::with_ceiling(job, cancel, ceiling),
            cancel,
            stage,
            completed,
        }
    }
    fn fail(&self, cause: Cause) -> NativeMnaDriveErrorV1 {
        self.completed
            .fail(self.stage, cause, Some(self.work.receipt()))
    }
    fn pay(&mut self, index: Option<u64>, cost: u64) -> A<()> {
        #[cfg(test)]
        checkpoint(TestPoint::MnaDriveBeforeAction {
            stage: self.stage,
            index,
            cost,
            work: self.work.receipt(),
        });
        self.work
            .charge(cost)
            .map_err(|error| self.fail(Cause::Ledger { error }))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaDriveAfterAction {
            stage: self.stage,
            index,
            cost,
            work: self.work.receipt(),
        });
        check_cancel(self.cancel).map_err(|error| self.fail(Cause::Ledger { error }))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaDriveBeforeData {
            stage: self.stage,
            index,
            cost,
        });
        #[cfg(not(test))]
        let _ = index;
        Ok(())
    }
    fn scan_barrier(&mut self, ceiling: u128) -> A<()> {
        #[cfg(test)]
        checkpoint(TestPoint::MnaDriveBeforeScanBarrier);
        self.work
            .barrier(ceiling)
            .map_err(|error| self.fail(Cause::Ledger { error }))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaDriveAfterScanBarrier {
            work: self.work.receipt(),
        });
        Ok(())
    }
    fn seal(self) -> A<WorkPrepayReceiptV1> {
        let before = self.work.receipt();
        #[cfg(test)]
        checkpoint(TestPoint::MnaDriveBeforeSeal { stage: self.stage });
        let work = self.work.seal().map_err(|error| {
            self.completed
                .fail(self.stage, Cause::Ledger { error }, Some(before))
        })?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaDriveAfterSeal {
            stage: self.stage,
            work,
        });
        Ok(work)
    }
}
fn after_bind(inputs: DriveInputs<'_, '_>) {
    #[cfg(test)]
    {
        let s = inputs.structure.receipt_ref();
        checkpoint(TestPoint::MnaDriveAfterBind {
            drive_owner_ids: inputs.owners(),
            structure_owner_ids: s.owner_ids,
            branch_kind_owner_id: s.branch_kind_owner_id,
        });
    }
    #[cfg(not(test))]
    let _ = inputs;
}
fn drive_shape(inputs: DriveInputs<'_, '_>, m: &DriveMeter<'_, '_>) -> A<(u64, u64, u64)> {
    let d = inputs.ordinals.as_slice().len();
    let k = inputs.times.as_slice().len();
    let v = inputs.values.as_slice().len();
    if d == 0 {
        return Err(m.fail(input(O::Ordinals, Code::Empty, None, None)));
    }
    if k == 0 {
        return Err(m.fail(input(O::Times, Code::Empty, None, None)));
    }
    let overflow = || m.fail(input(O::Values, Code::Overflow, None, None));
    let n = (d as u128).checked_mul(k as u128).ok_or_else(overflow)?;
    let count = u64::try_from(n).map_err(|_| overflow())?;
    let expected = usize::try_from(n).map_err(|_| overflow())?;
    if expected != v {
        return Err(m.fail(input(O::Values, Code::Shape, None, None)));
    }
    Ok((
        u64::try_from(d).map_err(|_| overflow())?,
        u64::try_from(k).map_err(|_| overflow())?,
        count,
    ))
}
#[cfg(test)]
pub(crate) struct MnaDriveSampleObservationV1<'a> {
    pub descriptor: &'a NativeMnaDriveSampleDescriptorV1,
    pub records: &'a [u64],
    pub ordinals: &'a [u64],
    pub times: &'a [f64],
    pub values: &'a [f64],
    pub row: &'a [f64],
}
#[cfg(test)]
type DriveSampleProbe = Box<dyn for<'a> FnMut(MnaDriveSampleObservationV1<'a>)>;
#[cfg(test)]
std::thread_local! {
    pub(crate) static TEST_MNA_DRIVE_SAMPLE_PROBE:std::cell::RefCell<Option<DriveSampleProbe>>=std::cell::RefCell::new(None);
}
impl JobBudgetV1 {
    /// Bind genuine authored independent V/I source rows, with actual
    /// zero-copy immutable pin references and paid validation.
    pub fn bind_native_mna_drive_program_v1<'a, 'j>(
        &'j self,
        structure: &'a NativeMnaStructureV1<'j>,
        ordinals: &'a PinnedU64V1<'j>,
        times: &'a PinnedF64V1<'j>,
        values: &'a PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<(NativeMnaDriveProgramV1<'a, 'j>, NativeMnaDriveBindReceiptV1)> {
        let mut completed = NativeMnaDriveCompletedV1::default();
        let entry = |error| completed.fail(S::Entry, Cause::Ledger { error }, None);
        let mut guard = self.ctx.admission(cancel).map_err(entry)?;
        guard.job(self.key).map_err(entry)?;
        let inputs = DriveInputs {
            structure,
            ordinals,
            times,
            values,
        };
        self.bind_drive_inputs(inputs, &mut guard)
            .map_err(|cause| completed.fail(S::Bind, cause, None))?;
        drop(guard);
        after_bind(inputs);
        let mut metadata = DriveMeter::new(self, cancel, S::Metadata, completed, 64);
        metadata.pay(None, 64)?;
        let (d, k, n) = drive_shape(inputs, &metadata)?;
        let descriptor = inputs.descriptor(d, k, n);
        let metadata_work = metadata.seal()?;
        completed.metadata_work = Some(metadata_work);

        let ceiling = 16 * u128::from(d) + 8 * u128::from(k) + u128::from(n);
        let mut meter = DriveMeter::new(self, cancel, S::Ordinals, completed, ceiling);
        meter.scan_barrier(ceiling)?;
        let records = structure.source_records().as_slice();
        let mut prior = None;
        // A genuine paid check precedes each actual ordinal and tag read.
        for i in 0..d {
            meter.pay(Some(i), 16)?;
            let word = ordinals.as_slice()[i as usize];
            if word >= descriptor.source.devices {
                return Err(meter.fail(input(O::Ordinals, Code::OutOfRange, Some(i), Some(word))));
            }
            if prior.is_some_and(|p| word <= p) {
                return Err(meter.fail(input(
                    O::Ordinals,
                    Code::NotIncreasing,
                    Some(i),
                    Some(word),
                )));
            }
            let offset = usize::try_from(word)
                .ok()
                .and_then(|w| w.checked_mul(5))
                .ok_or_else(|| meter.fail(Cause::Invariant))?;
            let tag = *records
                .get(offset)
                .ok_or_else(|| meter.fail(Cause::Invariant))?;
            if !matches!(tag, 1 | 2) {
                return Err(meter.fail(input(
                    O::Ordinals,
                    Code::UnsupportedDevice,
                    Some(i),
                    Some(tag),
                )));
            }
            prior = Some(word);
        }
        meter.stage = S::Times;
        let mut prior_time = None;
        for i in 0..k {
            meter.pay(Some(i), 8)?;
            let time = times.as_slice()[i as usize];
            if !time.is_finite() {
                return Err(meter.fail(input(
                    O::Times,
                    Code::NonFinite,
                    Some(i),
                    Some(time.to_bits()),
                )));
            }
            if prior_time.is_some_and(|p| time <= p) {
                return Err(meter.fail(input(
                    O::Times,
                    Code::NotIncreasing,
                    Some(i),
                    Some(time.to_bits()),
                )));
            }
            prior_time = Some(time);
        }
        meter.stage = S::Values;
        let mut start = 0_u64;
        while start < n {
            let count = (n - start).min(256);
            meter.pay(Some(start), count)?;
            let end = start + count;
            for (offset, &v) in values.as_slice()[start as usize..end as usize]
                .iter()
                .enumerate()
            {
                if !v.is_finite() {
                    return Err(meter.fail(input(
                        O::Values,
                        Code::NonFinite,
                        Some(start + offset as u64),
                        Some(v.to_bits()),
                    )));
                }
            }
            start = end;
        }
        let scan_work = meter.seal()?;
        Ok((
            NativeMnaDriveProgramV1 {
                origin_job: self,
                structure,
                ordinals,
                times,
                values,
                descriptor,
            },
            NativeMnaDriveBindReceiptV1 {
                descriptor,
                metadata_work,
                scan_work,
            },
        ))
    }
    /// Sample an actual finite authored knot, returning its actual borrowed
    /// contiguous row. A missing knot is a typed refusal, not interpolation.
    pub fn sample_native_mna_drive_program_v1<'p, 'a, 'j>(
        &'j self,
        program: &'p NativeMnaDriveProgramV1<'a, 'j>,
        target_time: f64,
        cancel: &AtomicBool,
    ) -> A<(
        NativeMnaDriveSampleV1<'p, 'a, 'j>,
        NativeMnaDriveSampleReceiptV1,
    )> {
        let mut completed = NativeMnaDriveCompletedV1::default();
        let entry = |error| completed.fail(S::Entry, Cause::Ledger { error }, None);
        let mut guard = self.ctx.admission(cancel).map_err(entry)?;
        guard.job(self.key).map_err(entry)?;
        let wrong = |code| completed.fail(S::Bind, input(O::Program, code, None, None), None);
        if !Arc::ptr_eq(&self.ctx, &program.origin_job.ctx) {
            return Err(wrong(Code::ForeignContext));
        }
        if self.key != program.origin_job.key || !std::ptr::eq(self, program.origin_job) {
            return Err(wrong(Code::WrongJob));
        }
        let inputs = DriveInputs {
            structure: program.structure,
            ordinals: program.ordinals,
            times: program.times,
            values: program.values,
        };
        self.bind_drive_inputs(inputs, &mut guard)
            .map_err(|cause| completed.fail(S::Bind, cause, None))?;
        let d = &program.descriptor;
        // An authentic private descriptor must exactly describe the
        // same live source/structure/table generation and metadata.
        if d.source_count == 0
            || d.knot_count == 0
            || u128::from(d.source_count) != inputs.ordinals.as_slice().len() as u128
            || u128::from(d.knot_count) != inputs.times.as_slice().len() as u128
            || u128::from(d.value_count) != inputs.values.as_slice().len() as u128
            || u128::from(d.source_count) * u128::from(d.knot_count) != u128::from(d.value_count)
            || *d != inputs.descriptor(d.source_count, d.knot_count, d.value_count)
        {
            return Err(wrong(Code::WrongSource));
        }
        drop(guard);
        after_bind(inputs);
        let mut time = DriveMeter::new(self, cancel, S::TimeValidation, completed, 64);
        time.pay(None, 64)?;
        if !target_time.is_finite() {
            return Err(time.fail(input(
                O::TargetTime,
                Code::NonFinite,
                None,
                Some(target_time.to_bits()),
            )));
        }
        let time_validation = time.seal()?;
        completed.time_validation = Some(time_validation);
        let k = d.knot_count;
        let ceiling = 8 * u128::from(u64::BITS - k.leading_zeros()) + 16;
        let mut m = DriveMeter::new(self, cancel, S::Lookup, completed, ceiling);
        let mut lo = 0;
        let mut hi = k;
        let (index, knot) = loop {
            if lo >= hi {
                return Err(m.fail(input(
                    O::TargetTime,
                    Code::NoKnot,
                    None,
                    Some(target_time.to_bits()),
                )));
            }
            let mid = lo + (hi - lo) / 2;
            m.pay(Some(mid), 8)?;
            let value = program.times()[mid as usize];
            if value == target_time {
                break (mid, value);
            }
            if value < target_time {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        };
        m.stage = S::Row;
        m.pay(Some(index), 16)?;
        let row_start = index
            .checked_mul(d.source_count)
            .ok_or_else(|| m.fail(Cause::Invariant))?;
        let row_end = row_start
            .checked_add(d.source_count)
            .ok_or_else(|| m.fail(Cause::Invariant))?;
        let from = usize::try_from(row_start).map_err(|_| m.fail(Cause::Invariant))?;
        let end = usize::try_from(row_end).map_err(|_| m.fail(Cause::Invariant))?;
        let row = program
            .values()
            .get(from..end)
            .ok_or_else(|| m.fail(Cause::Invariant))?;
        let descriptor = NativeMnaDriveSampleDescriptorV1 {
            program: *d,
            target_time_bits: target_time.to_bits(),
            knot_index: index,
            knot_time_bits: knot.to_bits(),
            row_start,
            row_len: d.source_count,
        };
        #[cfg(test)]
        TEST_MNA_DRIVE_SAMPLE_PROBE.with(|probe| {
            if let Some(callback) = probe.borrow_mut().as_mut() {
                callback(MnaDriveSampleObservationV1 {
                    descriptor: &descriptor,
                    records: program.structure.source_records().as_slice(),
                    ordinals: program.record_ordinals(),
                    times: program.times(),
                    values: program.values(),
                    row,
                });
            }
        });
        let lookup_work = m.seal()?;
        Ok((
            NativeMnaDriveSampleV1 {
                program,
                row,
                descriptor,
            },
            NativeMnaDriveSampleReceiptV1 {
                descriptor,
                time_validation,
                lookup_work,
            },
        ))
    }
}

// Measured typed metadata roles, not stack/RSS assertions. All input
// owners and payloads are existing ledger objects; the operation holds
// only the actual short borrow tuple and descriptor(s). ContextInner
// is counted once, independently of the number of aliasing references.
const DRIVE_OUTER: usize = size_of::<ContextInner>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<DriveInputs>()
    + size_of::<NativeMnaDriveCompletedV1>();
const DRIVE_BIND_AUTH: usize = size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<&mut LedgerState>()
    + size_of::<&JobEntry>()
    + size_of::<&OwnerEntry>()
    + size_of::<&PinEntry>()
    + size_of::<&OwnerInner<f64>>()
    + size_of::<&OwnerInner<u64>>()
    + size_of::<&NativeMnaStructureReceiptV1>()
    + size_of::<(NativeMnaCorrectionOperandV1, SourceBindingError)>()
    + size_of::<NativeMnaDriveCauseV1>()
    + size_of::<[ResourceOwnerIdV1; 2]>();
// Eight actual source/structure/table role identities, including optional
// branch kinds. Sequential dedup iteration, no retained growing roster.
const DRIVE_IDENTITY: usize = size_of::<[Option<(ResourceOwnerIdV1, u64)>; 8]>()
    + size_of::<&NativeMnaStructureReceiptV1>()
    + size_of::<[ResourceOwnerIdV1; 3]>()
    + size_of::<[u64; 3]>()
    + size_of::<(usize, &Option<(ResourceOwnerIdV1, u64)>)>()
    + size_of::<u128>()
    + size_of::<NativeMnaDriveProgramDescriptorV1>();
const DRIVE_METER_LOCK: usize = size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 16]>();
const DRIVE_METADATA: usize = size_of::<DriveMeter>()
    + size_of::<[usize; 4]>()
    + size_of::<(u64, u64, u64)>()
    + size_of::<u128>();
const DRIVE_SCAN: usize = size_of::<NativeMnaDriveProgramDescriptorV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<DriveMeter>()
    + size_of::<&[u64]>()
    + size_of::<[u64; 6]>()
    + size_of::<Option<u64>>()
    + size_of::<Option<f64>>()
    + size_of::<core::iter::Enumerate<core::slice::Iter<'static, f64>>>();
const DRIVE_SAMPLE_OUTER: usize = DRIVE_OUTER
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&NativeMnaDriveProgramDescriptorV1>()
    + size_of::<f64>();
const DRIVE_LOOKUP: usize = size_of::<DriveMeter>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<[u64; 5]>()
    + size_of::<f64>()
    + size_of::<u128>();
const DRIVE_ROW: usize = size_of::<NativeMnaDriveSampleDescriptorV1>()
    + size_of::<&[f64]>()
    + size_of::<[usize; 2]>()
    + size_of::<[u64; 2]>();
const fn role_max(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
pub const NATIVE_MNA_DRIVE_METADATA_ROLES_V1: [usize; 7] = [
    DRIVE_OUTER + role_max(DRIVE_BIND_AUTH, size_of::<NativeMnaDriveErrorV1>()),
    DRIVE_OUTER + DRIVE_METADATA + role_max(DRIVE_IDENTITY, DRIVE_METER_LOCK),
    DRIVE_OUTER + DRIVE_SCAN + role_max(DRIVE_METER_LOCK, size_of::<NativeMnaDriveErrorV1>()),
    DRIVE_OUTER + size_of::<NativeMnaDriveProgramV1>() + size_of::<NativeMnaDriveBindReceiptV1>(),
    DRIVE_SAMPLE_OUTER
        + role_max(
            DRIVE_BIND_AUTH + DRIVE_IDENTITY,
            size_of::<NativeMnaDriveErrorV1>(),
        ),
    DRIVE_SAMPLE_OUTER
        + DRIVE_LOOKUP
        + role_max(
            DRIVE_ROW + DRIVE_METER_LOCK,
            size_of::<NativeMnaDriveErrorV1>(),
        ),
    DRIVE_SAMPLE_OUTER
        + size_of::<NativeMnaDriveSampleV1>()
        + size_of::<NativeMnaDriveSampleReceiptV1>(),
];
const _: () = {
    let mut i = 0;
    while i < NATIVE_MNA_DRIVE_METADATA_ROLES_V1.len() {
        assert!(NATIVE_MNA_DRIVE_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};
