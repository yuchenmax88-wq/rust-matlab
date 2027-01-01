//! Immutable authored V/I program, exact-knot borrow and explicitly scoped
//! exact piecewise-linear sampling. No solver or accepted-state mutation.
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
    pub(super) fn descriptor_ref(&self) -> &NativeMnaDriveProgramDescriptorV1 {
        &self.descriptor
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
    Bracket,
    NextKnot,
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
    NonPositiveConductance,
    NegativeConductance,
    OpenAdmissionRequired,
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
    fn descriptor<const SCHEMA: u64>(
        self,
        source_count: u64,
        knot_count: u64,
        value_count: u64,
    ) -> NativeMnaDriveProgramDescriptorV1 {
        let s = self.structure.receipt_ref();
        NativeMnaDriveProgramDescriptorV1 {
            schema_version: SCHEMA,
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
        check_cancel(self.cancel).map_err(|error| self.fail(Cause::Ledger { error }))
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
        check_cancel(self.cancel).map_err(|error| {
            self.completed
                .fail(self.stage, Cause::Ledger { error }, Some(work))
        })?;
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
        self.bind_native_mna_drive_program_profile::<false, false>(
            structure, ordinals, times, values, cancel,
        )
    }

    /// Bind an immutable typed V/I/G drive table. G is the existing direct
    /// conductance (native tag 10), whose every authored value must be finite
    /// and strictly positive. All other source, sampling, and ownership
    /// rules are shared with V1; this does not admit zero or topology changes.
    pub fn bind_native_mna_drive_program_v2<'a, 'j>(
        &'j self,
        structure: &'a NativeMnaStructureV1<'j>,
        ordinals: &'a PinnedU64V1<'j>,
        times: &'a PinnedF64V1<'j>,
        values: &'a PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<(NativeMnaDriveProgramV1<'a, 'j>, NativeMnaDriveBindReceiptV1)> {
        self.bind_native_mna_drive_program_profile::<true, false>(
            structure, ordinals, times, values, cancel,
        )
    }

    /// An immutable authored V/I/nonnegative-G program. Either signed zero
    /// is admissible for G, including exact and genuine convex PWL samples.
    /// Legacy acceptance authority does not admit this diagnostic schema.
    pub fn bind_native_mna_drive_program_v3<'a, 'j>(
        &'j self,
        structure: &'a NativeMnaStructureV1<'j>,
        ordinals: &'a PinnedU64V1<'j>,
        times: &'a PinnedF64V1<'j>,
        values: &'a PinnedF64V1<'j>,
        cancel: &AtomicBool,
    ) -> A<(NativeMnaDriveProgramV1<'a, 'j>, NativeMnaDriveBindReceiptV1)> {
        self.bind_native_mna_drive_program_profile::<true, true>(
            structure, ordinals, times, values, cancel,
        )
    }

    fn bind_native_mna_drive_program_profile<
        'a,
        'j,
        const ALLOW_G: bool,
        const ALLOW_OPEN: bool,
    >(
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
        let descriptor = if ALLOW_OPEN {
            inputs.descriptor::<3>(d, k, n)
        } else if ALLOW_G {
            inputs.descriptor::<2>(d, k, n)
        } else {
            inputs.descriptor::<1>(d, k, n)
        };
        let metadata_work = metadata.seal()?;
        completed.metadata_work = Some(metadata_work);

        let ceiling =
            16 * u128::from(d) + 8 * u128::from(k) + u128::from(n) * if ALLOW_G { 9 } else { 1 };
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
            if !(matches!(tag, 1 | 2) || ALLOW_G && tag == 10) {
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
            // One genuine whole-chunk authorization, not a per-cell charge.
            // V2/V3 pay the existing scalar read plus the typed identity lane
            // (actual ordinal and record tag) for every cell in the chunk.
            meter.pay(Some(start), count * if ALLOW_G { 9 } else { 1 })?;
            let end = start + count;
            if ALLOW_G {
                for index in start..end {
                    #[cfg(test)]
                    checkpoint(TestPoint::MnaDriveV2BeforeCellData { index });
                    check_cancel(cancel).map_err(|error| meter.fail(Cause::Ledger { error }))?;
                    let v = *values
                        .as_slice()
                        .get(index as usize)
                        .ok_or_else(|| meter.fail(Cause::Invariant))?;
                    #[cfg(test)]
                    checkpoint(TestPoint::MnaDriveV2AfterCellValue {
                        index,
                        raw_word: v.to_bits(),
                    });
                    check_cancel(cancel).map_err(|error| meter.fail(Cause::Ledger { error }))?;
                    if !v.is_finite() {
                        return Err(meter.fail(input(
                            O::Values,
                            Code::NonFinite,
                            Some(index),
                            Some(v.to_bits()),
                        )));
                    }
                    let column = index % d;
                    let ordinal = *ordinals
                        .as_slice()
                        .get(column as usize)
                        .ok_or_else(|| meter.fail(Cause::Invariant))?;
                    let offset = usize::try_from(ordinal)
                        .ok()
                        .and_then(|word| word.checked_mul(5))
                        .ok_or_else(|| meter.fail(Cause::Invariant))?;
                    let tag = *records
                        .get(offset)
                        .ok_or_else(|| meter.fail(Cause::Invariant))?;
                    #[cfg(test)]
                    checkpoint(TestPoint::MnaDriveV2AfterCellIdentity {
                        index,
                        ordinal,
                        tag,
                    });
                    check_cancel(cancel).map_err(|error| meter.fail(Cause::Ledger { error }))?;
                    if !matches!(tag, 1 | 2 | 10) {
                        return Err(meter.fail(Cause::Invariant));
                    }
                    if tag == 10 && if ALLOW_OPEN { v < 0. } else { v <= 0. } {
                        return Err(meter.fail(input(
                            O::Values,
                            if ALLOW_OPEN {
                                Code::NegativeConductance
                            } else {
                                Code::NonPositiveConductance
                            },
                            Some(index),
                            Some(v.to_bits()),
                        )));
                    }
                }
            } else {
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
        let lookup = self
            .drive_sample_lookup(None, program, target_time, cancel)
            .map_err(|e| match e {
                NativeMnaDrivePwlErrorV1::Drive(e) => e,
                _ => unreachable!("ordinary lookup has no PWL permit or interpolation"),
            })?;
        match lookup.position {
            LookupPosition::Hit { index, knot, .. } => finish_drive_exact_row(
                program,
                target_time,
                index,
                knot,
                lookup.time_validation,
                lookup.meter,
            ),
            LookupPosition::Miss { .. } => Err(lookup.meter.fail(input(
                O::TargetTime,
                Code::NoKnot,
                None,
                Some(target_time.to_bits()),
            ))),
        }
    }

    fn authenticate_drive_origin(&self, program: &NativeMnaDriveProgramV1<'_, '_>) -> A<()> {
        let completed = NativeMnaDriveCompletedV1::default();
        let wrong = |code| completed.fail(S::Bind, input(O::Program, code, None, None), None);
        if !Arc::ptr_eq(&self.ctx, &program.origin_job.ctx) {
            return Err(wrong(Code::ForeignContext));
        }
        if self.key != program.origin_job.key || !std::ptr::eq(self, program.origin_job) {
            return Err(wrong(Code::WrongJob));
        }
        Ok(())
    }
    fn authenticate_drive_program_bound(
        &self,
        program: &NativeMnaDriveProgramV1<'_, '_>,
        guard: &mut LedgerState,
    ) -> A<()> {
        let completed = NativeMnaDriveCompletedV1::default();
        let wrong = |code| completed.fail(S::Bind, input(O::Program, code, None, None), None);
        let inputs = DriveInputs {
            structure: program.structure,
            ordinals: program.ordinals,
            times: program.times,
            values: program.values,
        };
        self.bind_drive_inputs(inputs, guard)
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
            || match d.schema_version {
                1 => *d != inputs.descriptor::<1>(d.source_count, d.knot_count, d.value_count),
                2 => *d != inputs.descriptor::<2>(d.source_count, d.knot_count, d.value_count),
                3 => *d != inputs.descriptor::<3>(d.source_count, d.knot_count, d.value_count),
                _ => true,
            }
        {
            return Err(wrong(Code::WrongSource));
        }
        Ok(())
    }

    // Existing accepted-state, trajectory, timed and guarded callers use
    // this strict lane. Even an all-positive schema3 program requires an
    // explicit future open-aware driven acceptance authority.
    pub(super) fn authenticate_driven_program(
        &self,
        structure: &NativeMnaStructureV1<'_>,
        program: &NativeMnaDriveProgramV1<'_, '_>,
        guard: &mut LedgerState,
    ) -> A<()> {
        self.authenticate_driven_program_profile::<false>(structure, program, guard)
    }
    // Numeric diagnostic endpoint authentication is not acceptance authority.
    pub(super) fn authenticate_driven_program_open(
        &self,
        structure: &NativeMnaStructureV1<'_>,
        program: &NativeMnaDriveProgramV1<'_, '_>,
        guard: &mut LedgerState,
    ) -> A<()> {
        self.authenticate_driven_program_profile::<true>(structure, program, guard)
    }
    // One actual carrier identity and pin-authentication body. Both wrappers
    // move their short borrows directly into this call; they retain no second
    // descriptor or error while the genuine bind runs.
    fn authenticate_driven_program_profile<const ALLOW_OPEN: bool>(
        &self,
        structure: &NativeMnaStructureV1<'_>,
        program: &NativeMnaDriveProgramV1<'_, '_>,
        guard: &mut LedgerState,
    ) -> A<()> {
        self.authenticate_drive_origin(program)?;
        let d = program.descriptor;
        let sr = structure.receipt_ref();
        if d.source != sr.source
            || d.structure_owner_ids != sr.owner_ids
            || d.branch_kind_owner_id != sr.branch_kind_owner_id
        {
            return Err(NativeMnaDriveCompletedV1::default().fail(
                S::Bind,
                input(O::Program, Code::WrongSource, None, None),
                None,
            ));
        }
        self.authenticate_drive_program_bound(program, guard)?;
        // Only after the actual private program and all pins have been
        // authenticated, distinguish legacy acceptance from diagnosis.
        if !ALLOW_OPEN && program.descriptor.schema_version == 3 {
            return Err(NativeMnaDriveCompletedV1::default().fail(
                S::Bind,
                input(
                    O::Program,
                    Code::OpenAdmissionRequired,
                    None,
                    Some(program.descriptor.schema_version),
                ),
                None,
            ));
        }
        Ok(())
    }

    fn drive_sample_lookup<'j, 'c>(
        &'j self,
        permit: Option<&NativeMnaDrivePwlPermitV1>,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        target_time: f64,
        cancel: &'c AtomicBool,
    ) -> Result<DriveLookup<'j, 'c>, NativeMnaDrivePwlErrorV1> {
        let mut completed = NativeMnaDriveCompletedV1::default();
        let entry = |error| completed.fail(S::Entry, Cause::Ledger { error }, None);
        let mut guard = self.ctx.admission(cancel).map_err(entry)?;
        guard.job(self.key).map_err(entry)?;
        if permit.is_some_and(|p| !Arc::ptr_eq(&self.ctx, &p.context)) {
            return Err(NativeMnaDrivePwlErrorV1::WrongPermitContext);
        }
        self.authenticate_drive_origin(program)?;
        self.authenticate_drive_program_bound(program, &mut guard)?;
        let inputs = DriveInputs {
            structure: program.structure,
            ordinals: program.ordinals,
            times: program.times,
            values: program.values,
        };
        let d = &program.descriptor;
        drop(guard);
        after_bind(inputs);
        let mut time = DriveMeter::new(self, cancel, S::TimeValidation, completed, 64);
        time.pay(None, 64)?;
        if !target_time.is_finite() {
            return Err(time
                .fail(input(
                    O::TargetTime,
                    Code::NonFinite,
                    None,
                    Some(target_time.to_bits()),
                ))
                .into());
        }
        let time_validation = time.seal()?;
        completed.time_validation = Some(time_validation);
        let k = d.knot_count;
        let ceiling = 8 * u128::from(u64::BITS - k.leading_zeros()) + 16;
        let mut m = DriveMeter::new(self, cancel, S::Lookup, completed, ceiling);
        let mut lo = 0;
        let mut hi = k;
        let mut lower = None;
        let mut upper = None;
        let position = loop {
            if lo >= hi {
                break LookupPosition::Miss {
                    insertion: lo,
                    lower,
                    upper,
                };
            }
            let mid = lo + (hi - lo) / 2;
            m.pay(Some(mid), 8)?;
            let value = program.times()[mid as usize];
            if value == target_time {
                break LookupPosition::Hit {
                    index: mid,
                    knot: value,
                    // Only an actually read immediate upper neighbor is
                    // retained. No successor read by ordinary sampling.
                    upper: upper.filter(|(i, _)| mid.checked_add(1) == Some(*i)),
                };
            }
            if value < target_time {
                lower = Some((mid, value));
                lo = mid + 1;
            } else {
                upper = Some((mid, value));
                hi = mid;
            }
        };
        Ok(DriveLookup {
            position,
            time_validation,
            meter: m,
        })
    }
}
enum LookupPosition {
    Hit {
        index: u64,
        knot: f64,
        upper: Option<(u64, f64)>,
    },
    Miss {
        insertion: u64,
        lower: Option<(u64, f64)>,
        upper: Option<(u64, f64)>,
    },
}
struct DriveLookup<'j, 'c> {
    position: LookupPosition,
    time_validation: WorkPrepayReceiptV1,
    meter: DriveMeter<'j, 'c>,
}

/// One actual authored time word. A query never reads the amplitude row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveKnotV1 {
    pub index: u64,
    pub time_bits: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDriveNextKnotRelationV1 {
    Exact,
    Interior,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveNextKnotReceiptV1 {
    pub program: NativeMnaDriveProgramDescriptorV1,
    pub query_time_bits: u64,
    pub relation: NativeMnaDriveNextKnotRelationV1,
    pub lower: NativeMnaDriveKnotV1,
    pub next: Option<NativeMnaDriveKnotV1>,
    pub search_visits: u64,
    /// True only if the immediate successor was not already read by the
    /// shared binary search and its actual time word was separately read.
    pub successor_read: bool,
    pub time_validation: WorkPrepayReceiptV1,
    pub lookup_work: WorkPrepayReceiptV1,
}
fn knot_word(index: u64, time: f64) -> NativeMnaDriveKnotV1 {
    NativeMnaDriveKnotV1 {
        index,
        time_bits: time.to_bits(),
    }
}
impl JobBudgetV1 {
    /// Strict successor of a finite in-range authored time. On an exact
    /// final knot the successor is None. No interpolation or value-row read.
    pub fn next_native_mna_drive_knot_v1<'j>(
        &'j self,
        permit: &NativeMnaDrivePwlPermitV1,
        program: &NativeMnaDriveProgramV1<'_, 'j>,
        current_time: f64,
        cancel: &AtomicBool,
    ) -> Result<NativeMnaDriveNextKnotReceiptV1, NativeMnaDrivePwlErrorV1> {
        let DriveLookup {
            position,
            time_validation,
            mut meter,
        } = self.drive_sample_lookup(Some(permit), program, current_time, cancel)?;
        let k = program.descriptor.knot_count;
        let visits = u64::try_from(meter.work.receipt().actions)
            .map_err(|_| meter.fail(Cause::Invariant))?;
        meter.stage = S::NextKnot;
        let mut successor_read = false;
        let (relation, lower, next, insertion) = match position {
            LookupPosition::Hit { index, knot, upper } => {
                let successor = index
                    .checked_add(1)
                    .ok_or_else(|| meter.fail(Cause::Invariant))?;
                let next = if successor < k {
                    let actual = if let Some((i, t)) = upper.filter(|(i, _)| *i == successor) {
                        (i, t)
                    } else {
                        meter.pay(Some(successor), 8)?;
                        let t = *program
                            .times()
                            .get(
                                usize::try_from(successor)
                                    .map_err(|_| meter.fail(Cause::Invariant))?,
                            )
                            .ok_or_else(|| meter.fail(Cause::Invariant))?;
                        successor_read = true;
                        (successor, t)
                    };
                    Some(actual)
                } else {
                    None
                };
                (
                    NativeMnaDriveNextKnotRelationV1::Exact,
                    Some((index, knot)),
                    next,
                    None,
                )
            }
            LookupPosition::Miss {
                insertion,
                lower,
                upper,
            } => (
                NativeMnaDriveNextKnotRelationV1::Interior,
                lower,
                upper,
                Some(insertion),
            ),
        };
        // The final actual metadata/adjacency proof is paid separately
        // even when the successor came from the shared search cache.
        meter.pay(None, 8)?;
        if insertion.is_some_and(|i| i == 0 || i >= k) {
            return Err(meter
                .fail(input(
                    O::TargetTime,
                    Code::OutOfRange,
                    None,
                    Some(current_time.to_bits()),
                ))
                .into());
        }
        let Some((index, knot)) = lower else {
            return Err(meter.fail(Cause::Invariant).into());
        };
        if index >= k || !knot.is_finite() {
            return Err(meter.fail(Cause::Invariant).into());
        }
        let lower_valid = match relation {
            NativeMnaDriveNextKnotRelationV1::Exact => knot == current_time,
            NativeMnaDriveNextKnotRelationV1::Interior => knot < current_time && next.is_some(),
        };
        if !lower_valid {
            return Err(meter.fail(Cause::Invariant).into());
        }
        match next {
            Some((i, t))
                if index.checked_add(1) == Some(i)
                    && i < k
                    && t.is_finite()
                    && t > current_time
                    && insertion.is_none_or(|actual| actual == i) => {}
            None if relation == NativeMnaDriveNextKnotRelationV1::Exact
                && index.checked_add(1) == Some(k) => {}
            _ => return Err(meter.fail(Cause::Invariant).into()),
        }
        let lookup_work = meter.seal()?;
        Ok(NativeMnaDriveNextKnotReceiptV1 {
            program: program.descriptor,
            query_time_bits: current_time.to_bits(),
            relation,
            lower: knot_word(index, knot),
            next: next.map(|(i, t)| knot_word(i, t)),
            search_visits: visits,
            successor_read,
            time_validation,
            lookup_work,
        })
    }
}

fn finish_drive_exact_row<'p, 'a, 'j>(
    program: &'p NativeMnaDriveProgramV1<'a, 'j>,
    target_time: f64,
    index: u64,
    knot: f64,
    time_validation: WorkPrepayReceiptV1,
    mut m: DriveMeter<'_, '_>,
) -> A<(
    NativeMnaDriveSampleV1<'p, 'a, 'j>,
    NativeMnaDriveSampleReceiptV1,
)> {
    let d = &program.descriptor;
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
const DRIVE_SCAN_COMMON: usize = size_of::<NativeMnaDriveProgramDescriptorV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<DriveMeter>()
    + size_of::<&[u64]>()
    + size_of::<[u64; 6]>()
    + size_of::<Option<u64>>()
    + size_of::<Option<f64>>();
const DRIVE_SCAN: usize =
    DRIVE_SCAN_COMMON + size_of::<core::iter::Enumerate<core::slice::Iter<'static, f64>>>();
// V2/V3 read a real contiguous range, one actual value and its typed source
// identity. No V1 iterator is live in this disjoint phase, no tag array.
const DRIVE_SCAN_V2: usize = DRIVE_SCAN_COMMON
    + size_of::<std::ops::Range<u64>>()
    + size_of::<[u64; 4]>() // flat index, column, ordinal, tag
    + size_of::<f64>()
    + size_of::<usize>() // checked record offset
    + size_of::<&[f64]>()
    + size_of::<Option<usize>>()
    + size_of::<Option<&u64>>()
    + size_of::<Result<(), E>>();
const DRIVE_SAMPLE_OUTER: usize = DRIVE_OUTER
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<&NativeMnaDriveProgramDescriptorV1>()
    + size_of::<f64>();
// The shared search retains only two actual last-paid endpoints. The
// returned position moves those scalars; it is not a second clock copy.
const DRIVE_LOOKUP: usize = size_of::<DriveMeter>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<Option<&NativeMnaDrivePwlPermitV1>>()
    + size_of::<[u64; 5]>()
    + size_of::<f64>()
    + size_of::<u128>()
    + role_max(
        size_of::<[Option<(u64, f64)>; 2]>(),
        size_of::<LookupPosition>(),
    );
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
            size_of::<NativeMnaDrivePwlErrorV1>(),
        ),
    DRIVE_SAMPLE_OUTER
        + size_of::<NativeMnaDriveSampleV1>()
        + size_of::<NativeMnaDriveSampleReceiptV1>(),
];
const _: () = {
    // Both added fieldless input codes fit the previous one-byte code;
    // V3's const profile does not add a stored flag or numeric input role.
    assert!(size_of::<NativeMnaDriveCodeV1>() == size_of::<u8>());
    // Same shell; preserve the public V1 role roster exactly.
    assert!(
        DRIVE_OUTER
            + DRIVE_SCAN_V2
            + role_max(DRIVE_METER_LOCK, size_of::<NativeMnaDriveErrorV1>())
            <= SHELL_BYTES as usize
    );
    let mut i = 0;
    while i < NATIVE_MNA_DRIVE_METADATA_ROLES_V1.len() {
        assert!(NATIVE_MNA_DRIVE_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

// Dedicated stateless PWL scope, privately tied to one genuine context.
pub struct NativeMnaDrivePwlPermitV1 {
    pub(super) context: Arc<ContextInner>,
}
impl std::fmt::Debug for NativeMnaDrivePwlPermitV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDrivePwlPermitV1")
            .finish_non_exhaustive()
    }
}
pub fn quote_native_mna_drive_pwl_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(request, slots, NATIVE_MNA_DRIVE_PWL_METADATA_SHELL_BYTES_V1)
}
pub fn create_native_mna_drive_pwl_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, NativeMnaDrivePwlPermitV1), E> {
    let context = create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVE_PWL_METADATA_SHELL_BYTES_V1,
    )?;
    let permit = NativeMnaDrivePwlPermitV1 {
        context: Arc::clone(&context.inner),
    };
    Ok((context, permit))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveInterpolatedDescriptorV1 {
    pub program: NativeMnaDriveProgramDescriptorV1,
    pub target_time_bits: u64,
    pub lower_knot_index: u64,
    pub upper_knot_index: u64,
    pub lower_knot_time_bits: u64,
    pub upper_knot_time_bits: u64,
    pub lower_row_start: u64,
    pub upper_row_start: u64,
    pub value_count: u64,
    pub output_owner_id: ResourceOwnerIdV1,
    pub actual_capacity_bytes: u64,
}
pub struct NativeMnaDriveInterpolatedSampleV1<'p, 'a, 'j> {
    program: &'p NativeMnaDriveProgramV1<'a, 'j>,
    row: PinnedF64V1<'j>,
    descriptor: NativeMnaDriveInterpolatedDescriptorV1,
}
impl NativeMnaDriveInterpolatedSampleV1<'_, '_, '_> {
    pub fn descriptor(&self) -> NativeMnaDriveInterpolatedDescriptorV1 {
        self.descriptor
    }
    pub fn record_ordinals(&self) -> &[u64] {
        self.program.record_ordinals()
    }
    pub fn values(&self) -> &[f64] {
        self.row.as_slice()
    }
}
impl std::fmt::Debug for NativeMnaDriveInterpolatedSampleV1<'_, '_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDriveInterpolatedSampleV1")
            .field("descriptor", &self.descriptor)
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivePwlDescriptorV1 {
    Exact(NativeMnaDriveSampleDescriptorV1),
    Interpolated(NativeMnaDriveInterpolatedDescriptorV1),
}
#[derive(Debug)]
pub enum NativeMnaDrivePwlSampleV1<'p, 'a, 'j> {
    Exact(NativeMnaDriveSampleV1<'p, 'a, 'j>),
    Interpolated(NativeMnaDriveInterpolatedSampleV1<'p, 'a, 'j>),
}
impl NativeMnaDrivePwlSampleV1<'_, '_, '_> {
    pub fn descriptor(&self) -> NativeMnaDrivePwlDescriptorV1 {
        match self {
            Self::Exact(s) => NativeMnaDrivePwlDescriptorV1::Exact(s.descriptor()),
            Self::Interpolated(s) => NativeMnaDrivePwlDescriptorV1::Interpolated(s.descriptor()),
        }
    }
    pub fn record_ordinals(&self) -> &[u64] {
        match self {
            Self::Exact(s) => s.record_ordinals(),
            Self::Interpolated(s) => s.record_ordinals(),
        }
    }
    pub fn values(&self) -> &[f64] {
        match self {
            Self::Exact(s) => s.values(),
            Self::Interpolated(s) => s.values(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveInterpolationReceiptV1 {
    pub descriptor: NativeMnaDriveInterpolatedDescriptorV1,
    pub time_validation: WorkPrepayReceiptV1,
    pub lookup_work: WorkPrepayReceiptV1,
    pub interpolation_work: WorkPrepayReceiptV1,
    pub requested_bytes: u64,
    pub actual_capacity_bytes: u64,
    pub initialized_values: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivePwlReceiptV1 {
    Exact(NativeMnaDriveSampleReceiptV1),
    Interpolated(NativeMnaDriveInterpolationReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivePwlStageV1 {
    Admission,
    Native,
    Actual,
    Initialize,
    Seal,
    PrepareShell,
    Commit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivePwlCauseV1 {
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Erasure {
        index: u64,
        left_bits: u64,
        right_bits: u64,
    },
    AboveRange {
        index: u64,
        left_bits: u64,
        right_bits: u64,
    },
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDriveInterpolationErrorV1 {
    pub stage: NativeMnaDrivePwlStageV1,
    pub cause: NativeMnaDrivePwlCauseV1,
    pub time_validation: WorkPrepayReceiptV1,
    pub lookup_work: WorkPrepayReceiptV1,
    pub interpolation_work: WorkPrepayReceiptV1,
    pub requested_bytes: u128,
    pub actual_capacity_bytes: Option<u64>,
    pub initialized_values: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // actual inline partial error, no unseen heap
pub enum NativeMnaDrivePwlErrorV1 {
    WrongPermitContext,
    Drive(NativeMnaDriveErrorV1),
    Interpolation(NativeMnaDriveInterpolationErrorV1),
}
impl From<NativeMnaDriveErrorV1> for NativeMnaDrivePwlErrorV1 {
    fn from(error: NativeMnaDriveErrorV1) -> Self {
        Self::Drive(error)
    }
}
impl From<NativeMnaDriveInterpolationErrorV1> for NativeMnaDrivePwlErrorV1 {
    fn from(error: NativeMnaDriveInterpolationErrorV1) -> Self {
        Self::Interpolation(error)
    }
}
use NativeMnaDrivePwlCauseV1 as PC;
use NativeMnaDrivePwlStageV1 as PS;
type Pwl<T> = Result<T, NativeMnaDrivePwlErrorV1>;
type IR<T> = Result<T, NativeMnaDriveInterpolationErrorV1>;

#[cfg(test)]
pub(crate) struct MnaDrivePwlBracketObservationV1<'a> {
    pub program: &'a NativeMnaDriveProgramDescriptorV1,
    pub target_time_bits: u64,
    pub lower_knot_index: u64,
    pub upper_knot_index: u64,
    pub lower_knot_time_bits: u64,
    pub upper_knot_time_bits: u64,
    pub lower_row_start: u64,
    pub upper_row_start: u64,
    pub ordinals: &'a [u64],
    pub times: &'a [f64],
    pub values: &'a [f64],
    pub left: &'a [f64],
    pub right: &'a [f64],
}
#[cfg(test)]
type DrivePwlBracketProbe = Box<dyn for<'a> FnMut(MnaDrivePwlBracketObservationV1<'a>)>;
#[cfg(test)]
std::thread_local! {
    pub(crate) static TEST_MNA_DRIVE_PWL_BRACKET_PROBE:std::cell::RefCell<Option<DrivePwlBracketProbe>>=std::cell::RefCell::new(None);
}

struct DriveBracket<'a> {
    lower: (u64, f64),
    upper: (u64, f64),
    target: f64,
    lower_row_start: u64,
    upper_row_start: u64,
    left: &'a [f64],
    right: &'a [f64],
}
fn drive_bracket<'p>(
    program: &'p NativeMnaDriveProgramV1<'_, '_>,
    target: f64,
    insertion: u64,
    lower: Option<(u64, f64)>,
    upper: Option<(u64, f64)>,
    mut meter: DriveMeter<'_, '_>,
) -> A<(DriveBracket<'p>, WorkPrepayReceiptV1)> {
    let d = &program.descriptor;
    if insertion == 0 || insertion >= d.knot_count {
        return Err(meter.fail(input(
            O::TargetTime,
            Code::OutOfRange,
            None,
            Some(target.to_bits()),
        )));
    }
    // Use the endpoints already actually read and paid at the binary
    // search visits. No reread, re-search or computed fractional alpha.
    let (Some(lower), Some(upper)) = (lower, upper) else {
        return Err(meter.fail(Cause::Invariant));
    };
    meter.stage = S::Bracket;
    meter.pay(Some(lower.0), 16)?;
    if lower.0.checked_add(1) != Some(insertion)
        || upper.0 != insertion
        || !lower.1.is_finite()
        || !upper.1.is_finite()
        || !(lower.1 < target && target < upper.1)
    {
        return Err(meter.fail(Cause::Invariant));
    }
    let row = |idx: u64| -> A<(u64, &[f64])> {
        let from = idx
            .checked_mul(d.source_count)
            .ok_or_else(|| meter.fail(Cause::Invariant))?;
        let to = from
            .checked_add(d.source_count)
            .ok_or_else(|| meter.fail(Cause::Invariant))?;
        let begin = usize::try_from(from).map_err(|_| meter.fail(Cause::Invariant))?;
        let end = usize::try_from(to).map_err(|_| meter.fail(Cause::Invariant))?;
        Ok((
            from,
            program
                .values()
                .get(begin..end)
                .ok_or_else(|| meter.fail(Cause::Invariant))?,
        ))
    };
    let (lower_row_start, left) = row(lower.0)?;
    let (upper_row_start, right) = row(upper.0)?;
    let bracket = DriveBracket {
        lower,
        upper,
        target,
        lower_row_start,
        upper_row_start,
        left,
        right,
    };
    #[cfg(test)]
    TEST_MNA_DRIVE_PWL_BRACKET_PROBE.with(|probe| {
        if let Some(callback) = probe.borrow_mut().as_mut() {
            callback(MnaDrivePwlBracketObservationV1 {
                program: d,
                target_time_bits: bracket.target.to_bits(),
                lower_knot_index: bracket.lower.0,
                upper_knot_index: bracket.upper.0,
                lower_knot_time_bits: bracket.lower.1.to_bits(),
                upper_knot_time_bits: bracket.upper.1.to_bits(),
                lower_row_start,
                upper_row_start,
                ordinals: program.record_ordinals(),
                times: program.times(),
                values: program.values(),
                left,
                right,
            });
        }
    });
    let work = meter.seal()?;
    Ok((bracket, work))
}
const PWL_TABLE: [RoleSpec; 1] = [RoleSpec::new(NativePrimitive::F64, true)];
const PWL_OP: RoleOp = RoleOp {
    lane: Lane::DrivePwl,
    role: 0,
};
struct PwlDraft<'j> {
    res: PhaseReservation<'j, 1>,
    output: Option<NativeBuffer<f64>>,
    pending: Option<Arc<OwnerInner<f64>>>,
}
impl Drop for PwlDraft<'_> {
    fn drop(&mut self) {
        if self.res.active != 0 {
            drop_shared(PWL_OP, &mut self.output, &mut self.pending);
            let _ = self.res.release_roles(self.res.active);
        }
    }
}
#[derive(Clone, Copy)]
struct PwlProgress {
    time: WorkPrepayReceiptV1,
    lookup: WorkPrepayReceiptV1,
    requested: u128,
    actual: Option<u64>,
    initialized: u64,
}
impl PwlProgress {
    fn fail(
        self,
        stage: PS,
        cause: PC,
        work: WorkPrepayReceiptV1,
    ) -> NativeMnaDriveInterpolationErrorV1 {
        NativeMnaDriveInterpolationErrorV1 {
            stage,
            cause,
            time_validation: self.time,
            lookup_work: self.lookup,
            interpolation_work: work,
            requested_bytes: self.requested,
            actual_capacity_bytes: self.actual,
            initialized_values: self.initialized,
        }
    }
    fn native(
        mut self,
        e: RoleFailure,
        work: WorkPrepayReceiptV1,
    ) -> NativeMnaDriveInterpolationErrorV1 {
        let stage = match e.phase {
            Phase::Native => PS::Native,
            Phase::Actual => PS::Actual,
            Phase::PrepareShell => PS::PrepareShell,
            _ => PS::Admission,
        };
        if e.actual.is_some() {
            self.actual = e.actual;
        }
        self.fail(stage, PC::Ledger { error: e.error }, work)
    }
}
impl JobBudgetV1 {
    /// Sample an authored knot or interpolate inside an authentic adjacent
    /// bracket with the existing exact dyadic rational primitive.
    pub fn sample_native_mna_drive_pwl_v1<'p, 'a, 'j>(
        &'j self,
        permit: &NativeMnaDrivePwlPermitV1,
        program: &'p NativeMnaDriveProgramV1<'a, 'j>,
        target_time: f64,
        cancel: &AtomicBool,
    ) -> Pwl<(
        NativeMnaDrivePwlSampleV1<'p, 'a, 'j>,
        NativeMnaDrivePwlReceiptV1,
    )> {
        let lookup = self.drive_sample_lookup(Some(permit), program, target_time, cancel)?;
        match lookup.position {
            LookupPosition::Hit { index, knot, .. } => {
                let (sample, receipt) = finish_drive_exact_row(
                    program,
                    target_time,
                    index,
                    knot,
                    lookup.time_validation,
                    lookup.meter,
                )?;
                Ok((
                    NativeMnaDrivePwlSampleV1::Exact(sample),
                    NativeMnaDrivePwlReceiptV1::Exact(receipt),
                ))
            }
            LookupPosition::Miss {
                insertion,
                lower,
                upper,
            } => {
                let (bracket, lookup_work) =
                    drive_bracket(program, target_time, insertion, lower, upper, lookup.meter)?;
                let (sample, receipt) = self.interpolate_drive_row(
                    program,
                    bracket,
                    lookup.time_validation,
                    lookup_work,
                    cancel,
                )?;
                Ok((
                    NativeMnaDrivePwlSampleV1::Interpolated(sample),
                    NativeMnaDrivePwlReceiptV1::Interpolated(receipt),
                ))
            }
        }
    }
    fn interpolate_drive_row<'p, 'a, 'j>(
        &'j self,
        program: &'p NativeMnaDriveProgramV1<'a, 'j>,
        bracket: DriveBracket<'p>,
        time: WorkPrepayReceiptV1,
        lookup: WorkPrepayReceiptV1,
        cancel: &AtomicBool,
    ) -> IR<(
        NativeMnaDriveInterpolatedSampleV1<'p, 'a, 'j>,
        NativeMnaDriveInterpolationReceiptV1,
    )> {
        let d = program.descriptor.source_count;
        let mut progress = PwlProgress {
            time,
            lookup,
            requested: 8 * u128::from(d),
            actual: None,
            initialized: 0,
        };
        let ceiling = 512 * u128::from(d);
        let mut work = WorkPrepayV1::with_ceiling(self, cancel, ceiling);
        let mut draft = PwlDraft {
            res: PhaseReservation::new(self, &PWL_TABLE),
            output: None,
            pending: None,
        };
        let floor = work.additional_needed(ceiling);
        #[cfg(test)]
        checkpoint(TestPoint::MnaDrivePwlBeforeAdmit {
            elements: d,
            requested_bytes: progress.requested,
            work_floor: floor,
        });
        draft
            .res
            .admit_stage::<1, 1>([0], [d], floor, cancel)
            .map_err(|e| {
                progress.fail(PS::Admission, PC::Ledger { error: e.error }, work.receipt())
            })?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaDrivePwlAfterAdmit { elements: d });
        let (_, actual) = allocate_shared(&draft.res, PWL_OP, &mut draft.output, cancel)
            .map_err(|e| progress.native(e, work.receipt()))?;
        progress.actual = Some(actual);
        let buf = draft
            .output
            .as_mut()
            .expect("actual admitted native row")
            .get_mut();
        for index in 0..d {
            #[cfg(test)]
            checkpoint(TestPoint::MnaDrivePwlBeforeInterpolateAction {
                index,
                cost: 512,
                work: work.receipt(),
            });
            work.charge(512).map_err(|error| {
                progress.fail(PS::Initialize, PC::Ledger { error }, work.receipt())
            })?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaDrivePwlAfterInterpolateAction {
                index,
                cost: 512,
                work: work.receipt(),
            });
            check_cancel(cancel).map_err(|error| {
                progress.fail(PS::Initialize, PC::Ledger { error }, work.receipt())
            })?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaDrivePwlBeforeInterpolateData { index, cost: 512 });
            let y0 = bracket.left[index as usize];
            let y1 = bracket.right[index as usize];
            let y = crate::dyadic::interpolate_linear(
                bracket.lower.1,
                bracket.target,
                bracket.upper.1,
                y0,
                y1,
            )
            .map_err(|e| {
                let left_bits = y0.to_bits();
                let right_bits = y1.to_bits();
                let cause = match e {
                    crate::dyadic::RoundingError::BelowRange => PC::Erasure {
                        index,
                        left_bits,
                        right_bits,
                    },
                    crate::dyadic::RoundingError::AboveRange => PC::AboveRange {
                        index,
                        left_bits,
                        right_bits,
                    },
                };
                progress.fail(PS::Initialize, cause, work.receipt())
            })?;
            // Actual admitted capacity guarantees one native push per scalar.
            if !y.is_finite() || buf.len() >= buf.capacity() {
                return Err(progress.fail(PS::Initialize, PC::Invariant, work.receipt()));
            }
            buf.push(y);
            progress.initialized += 1;
            #[cfg(test)]
            checkpoint(TestPoint::MnaDrivePwlAfterInterpolateValue {
                index,
                left_bits: y0.to_bits(),
                right_bits: y1.to_bits(),
                result_bits: y.to_bits(),
                initialized: progress.initialized,
            });
        }
        let before = work.receipt();
        #[cfg(test)]
        checkpoint(TestPoint::MnaDrivePwlBeforeRowSeal);
        let work = work
            .seal()
            .map_err(|error| progress.fail(PS::Seal, PC::Ledger { error }, before))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaDrivePwlAfterRowSeal { work });
        prepare_shared(
            &draft.res,
            PWL_OP,
            &mut draft.output,
            &mut draft.pending,
            progress.actual,
            cancel,
        )
        .map_err(|e| progress.native(e, work))?;
        let pending = Arc::get_mut(draft.pending.as_mut().expect("actual prepared shell"))
            .expect("unique prepared owner");
        let descriptor = NativeMnaDriveInterpolatedDescriptorV1 {
            program: program.descriptor,
            target_time_bits: bracket.target.to_bits(),
            lower_knot_index: bracket.lower.0,
            upper_knot_index: bracket.upper.0,
            lower_knot_time_bits: bracket.lower.1.to_bits(),
            upper_knot_time_bits: bracket.upper.1.to_bits(),
            lower_row_start: bracket.lower_row_start,
            upper_row_start: bracket.upper_row_start,
            value_count: d,
            output_owner_id: pending.id,
            actual_capacity_bytes: actual,
        };
        let receipt = NativeMnaDriveInterpolationReceiptV1 {
            descriptor,
            time_validation: time,
            lookup_work: lookup,
            interpolation_work: work,
            requested_bytes: progress.requested as u64,
            actual_capacity_bytes: actual,
            initialized_values: progress.initialized,
        };
        #[cfg(test)]
        checkpoint(TestPoint::MnaDrivePwlBeforeCommit);
        let [key] = draft
            .res
            .commit_set([PendingCommitMember::from_unique(0, pending)], cancel)
            .map_err(|error| progress.fail(PS::Commit, PC::Ledger { error }, work))?;
        // No success callback or fallible operation after actual commit.
        let row = PinnedF64V1 {
            job: self,
            key,
            owner: TrackedF64V1 {
                inner: draft.pending.take().expect("committed owner"),
            },
        };
        Ok((
            NativeMnaDriveInterpolatedSampleV1 {
                program,
                row,
                descriptor,
            },
            receipt,
        ))
    }
}

// Dedicated PWL logical control roles. All input program/table refs refer
// to existing ledger ownership. Count the one actual output Draft plus
// its current nested allocation/lock, or the actual dyadic local frames.
// No inferred FLOP/stack or numerical payload bytes in this shell.
const PWL_ENTRY: usize = DRIVE_SAMPLE_OUTER
    + size_of::<&NativeMnaDrivePwlPermitV1>()
    + size_of::<NativeMnaDrivePwlPermitV1>();
const PWL_LOOKUP_ROLE: usize = PWL_ENTRY
    + role_max(
        DRIVE_BIND_AUTH + DRIVE_IDENTITY,
        DRIVE_LOOKUP + role_max(DRIVE_METER_LOCK, size_of::<NativeMnaDrivePwlErrorV1>()),
    );
const PWL_BRACKET_ROLE: usize = PWL_ENTRY
    + size_of::<DriveLookup>()
    + size_of::<DriveBracket>()
    + size_of::<[usize; 2]>()
    + size_of::<[u64; 2]>()
    + role_max(DRIVE_METER_LOCK, size_of::<NativeMnaDriveErrorV1>());
const PWL_EXACT_ROLE: usize = PWL_ENTRY
    + role_max(
        DRIVE_LOOKUP + DRIVE_ROW + DRIVE_METER_LOCK,
        size_of::<NativeMnaDrivePwlSampleV1>() + size_of::<NativeMnaDrivePwlReceiptV1>(),
    );
const PWL_OUTER: usize = size_of::<ContextInner>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&NativeMnaDrivePwlPermitV1>()
    + size_of::<&NativeMnaDriveProgramV1>()
    + size_of::<DriveBracket>()
    + size_of::<PwlProgress>()
    + size_of::<WorkPrepayV1>()
    + size_of::<PwlDraft>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + size_of::<u128>()
    + size_of::<[u64; 2]>();
// Native role actual storage moves into its holder; before_native and
// inspect_actual are locked separately from the allocator itself.
const PWL_ADMISSION: usize = size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + size_of::<StageFailure>()
    + size_of::<ReservationEntry>()
    + size_of::<[usize; 1]>()
    + 3 * size_of::<[Key; 1]>()
    + size_of::<[u64; 1]>()
    + size_of::<[u128; 6]>();
const PWL_ALLOCATE_CALL: usize = size_of::<RoleOp>()
    + size_of::<RoleSpec>()
    + size_of::<RoleFailure>()
    + size_of::<&mut Option<NativeBuffer<f64>>>()
    + size_of::<&mut Vec<f64>>()
    + size_of::<[u128; 4]>()
    + size_of::<[usize; 8]>();
const PWL_ALLOCATE: usize = PWL_ALLOCATE_CALL
    + role_max(
        size_of::<NativeBuffer<f64>>() + size_of::<&mut Vec<f64>>(),
        size_of::<MutexGuard<'static, LedgerState>>()
            + size_of::<RoleRecord>()
            + 2 * size_of::<ReservationEntry>()
            + size_of::<Reservation>()
            + size_of::<ResolvedResourcePolicyV1>()
            + size_of::<JobEntry>()
            + size_of::<&mut JobEntry>()
            + size_of::<E>()
            + size_of::<[u128; 8]>()
            + size_of::<[usize; 12]>(),
    );
// Existing compact primitive: actual four signed-product terms and
// compact sum scalars, then smaller denominator term sum, then exact
// integer ratio. These are sequential, not simultaneously wide bins.
const PWL_COMPACT_TERMS: usize = size_of::<[(bool, u128, usize); 4]>()
    + size_of::<[u128; 4]>()
    + size_of::<[usize; 4]>()
    + size_of::<Option<(std::cmp::Ordering, u128, usize)>>();
const PWL_COMPACT_RATIO: usize = size_of::<[u128; 7]>()
    + size_of::<[usize; 5]>()
    + size_of::<std::cmp::Ordering>()
    + size_of::<Option<Result<f64, crate::dyadic::RoundingError>>>();
const PWL_DYADIC_COMPACT: usize =
    size_of::<[f64; 5]>() + role_max(PWL_COMPACT_TERMS, PWL_COMPACT_RATIO);
// Existing fixed-grid fallback: both source-local signed bins are
// initialized after denominator construction. Count both actual inline
// root bins through the nested ratio; mag/den are passed by value and
// never used again by the caller, so price those magnitude arrays once.
// The ratio retains num, den, divisor and one shifted array/return at
// a time; a shifted array moves out of its Result before use.
type DyadicWords = [u64; 67];
const PWL_DYADIC_BINS: usize = 2 * size_of::<crate::dyadic::Bins<67>>()
    + 2 * size_of::<DyadicWords>()
    + size_of::<[(f64, f64, bool); 4]>()
    + size_of::<[(bool, u64, usize); 2]>()
    + size_of::<u128>()
    + size_of::<(std::cmp::Ordering, &DyadicWords)>();
const PWL_DYADIC_RATIO: usize = 2 * size_of::<crate::dyadic::Bins<67>>()
    + 3 * size_of::<DyadicWords>()
    + role_max(
        size_of::<DyadicWords>(),
        size_of::<Result<DyadicWords, crate::dyadic::RoundingError>>(),
    )
    + size_of::<[usize; 10]>()
    + size_of::<[u128; 3]>()
    + size_of::<[u64; 4]>()
    + size_of::<&DyadicWords>();
const PWL_DYADIC_WIDE: usize = size_of::<[f64; 5]>() + role_max(PWL_DYADIC_BINS, PWL_DYADIC_RATIO);
const PWL_INITIALIZE: usize = size_of::<&mut Vec<f64>>()
    + size_of::<u64>()
    + size_of::<[f64; 3]>()
    + size_of::<Result<f64, crate::dyadic::RoundingError>>()
    + role_max(
        role_max(PWL_DYADIC_COMPACT, PWL_DYADIC_WIDE),
        DRIVE_METER_LOCK,
    );
const PWL_RAW_DROP: usize = size_of::<RoleOp>()
    + size_of::<Option<NativeBuffer<f64>>>()
    + size_of::<Option<Arc<OwnerInner<f64>>>>()
    + size_of::<Option<Vec<f64>>>();
const PWL_RELEASE_ROLES: usize = size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<[Option<(Key, Key)>; 1]>()
    + role_max(
        size_of::<RoleRecord>()
            + size_of::<RoleSpec>()
            + size_of::<ReservationEntry>()
            + size_of::<&OwnerEntry>()
            + size_of::<&PinEntry>(),
        size_of::<JobEntry>() + size_of::<&mut JobEntry>() + size_of::<[u64; 6]>() + size_of::<E>(),
    );
const PWL_PREPARE: usize = size_of::<RoleOp>()
    + size_of::<RoleFailure>()
    + role_max(
        size_of::<NativeBuffer<f64>>()
            + size_of::<Option<Vec<f64>>>()
            + size_of::<OwnerInner<f64>>(),
        size_of::<MutexGuard<'static, LedgerState>>()
            + size_of::<Reservation>()
            + size_of::<RoleRecord>()
            + size_of::<ReservationEntry>()
            + size_of::<ResolvedResourcePolicyV1>()
            + size_of::<&mut JobEntry>(),
    );
const PWL_COMMIT: usize = size_of::<NativeMnaDriveInterpolatedDescriptorV1>()
    + size_of::<NativeMnaDriveInterpolationReceiptV1>()
    + size_of::<[PendingCommitMember; 1]>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<[CommitKeyRecord; 1]>()
    + size_of::<RoleRecord>()
    + size_of::<ReservationEntry>()
    + size_of::<RoleSpec>()
    + size_of::<OwnerEntry>()
    + size_of::<PinEntry>()
    + size_of::<&mut JobEntry>()
    + size_of::<[u64; 6]>()
    + size_of::<[u32; 2]>();
// The shared lookup is complete before successor/final metadata. The
// actual immutable table is borrowed; only two paid endpoint words survive.
pub const NATIVE_MNA_DRIVE_NEXT_KNOT_METADATA_ROLES_V1: [usize; 3] = [
    PWL_LOOKUP_ROLE,
    PWL_ENTRY
        + size_of::<DriveLookup>()
        + size_of::<[Option<(u64, f64)>; 2]>()
        + size_of::<Option<u64>>()
        + size_of::<[u64; 4]>()
        + size_of::<[f64; 2]>()
        + size_of::<NativeMnaDriveNextKnotRelationV1>()
        + size_of::<bool>()
        + size_of::<&mut DriveMeter>()
        + size_of::<&mut WorkPrepayV1>()
        + role_max(
            DRIVE_METER_LOCK,
            size_of::<NativeMnaDriveErrorV1>() + size_of::<NativeMnaDrivePwlErrorV1>(),
        ),
    PWL_ENTRY
        + size_of::<[Option<(u64, f64)>; 2]>()
        + size_of::<[u64; 4]>()
        + 2 * size_of::<WorkPrepayReceiptV1>()
        + size_of::<NativeMnaDriveNextKnotRelationV1>()
        + size_of::<bool>()
        + size_of::<Result<NativeMnaDriveNextKnotReceiptV1, NativeMnaDrivePwlErrorV1>>(),
];
pub const NATIVE_MNA_DRIVE_PWL_METADATA_ROLES_V1: [usize; 9] = [
    PWL_LOOKUP_ROLE,
    PWL_BRACKET_ROLE,
    PWL_EXACT_ROLE,
    PWL_OUTER + role_max(PWL_ADMISSION, PWL_ALLOCATE),
    PWL_OUTER + PWL_INITIALIZE,
    PWL_OUTER
        + size_of::<NativeMnaDriveInterpolationErrorV1>()
        + role_max(PWL_RAW_DROP, PWL_RELEASE_ROLES),
    PWL_OUTER + role_max(PWL_PREPARE, PWL_COMMIT),
    PWL_ENTRY + size_of::<NativeMnaDrivePwlSampleV1>() + size_of::<NativeMnaDrivePwlReceiptV1>(),
    size_of::<ResourceContextV1>()
        + size_of::<NativeMnaDrivePwlPermitV1>()
        + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_DRIVE_PWL_METADATA_SHELL_BYTES_V1: u64 = {
    let mut max = SHELL_BYTES as usize;
    let mut i = 0;
    while i < NATIVE_MNA_DRIVE_PWL_METADATA_ROLES_V1.len() {
        max = role_max(max, NATIVE_MNA_DRIVE_PWL_METADATA_ROLES_V1[i]);
        i += 1;
    }
    let mut i = 0;
    while i < NATIVE_MNA_DRIVE_NEXT_KNOT_METADATA_ROLES_V1.len() {
        max = role_max(max, NATIVE_MNA_DRIVE_NEXT_KNOT_METADATA_ROLES_V1[i]);
        i += 1;
    }
    assert!(max as u128 <= u64::MAX as u128);
    max as u64
};

// One sealed lane accompanies each actual evaluation result. The old
// specialization is a zero-sized marker; neither lane exposes a constructor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct UndrivenSeal;
pub(super) struct DriveEndpoint<'s, 'p, 'a, 'j> {
    sample: &'s NativeMnaDrivePwlSampleV1<'p, 'a, 'j>,
    descriptor: NativeMnaDrivePwlDescriptorV1,
}
impl<'s, 'p, 'a, 'j> DriveEndpoint<'s, 'p, 'a, 'j> {
    pub(super) fn new(sample: &'s NativeMnaDrivePwlSampleV1<'p, 'a, 'j>) -> Self {
        Self {
            sample,
            descriptor: sample.descriptor(),
        }
    }
    fn program(&self) -> &NativeMnaDriveProgramV1<'a, 'j> {
        match self.sample {
            NativeMnaDrivePwlSampleV1::Exact(s) => s.program,
            NativeMnaDrivePwlSampleV1::Interpolated(s) => s.program,
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct DrivenSeal<'e, 's, 'p, 'a, 'j>(pub(super) &'e DriveEndpoint<'s, 'p, 'a, 'j>);
impl PartialEq for DrivenSeal<'_, '_, '_, '_, '_> {
    fn eq(&self, rhs: &Self) -> bool {
        std::ptr::eq(self.0, rhs.0) && self.0.descriptor == rhs.0.descriptor
    }
}
impl Eq for DrivenSeal<'_, '_, '_, '_, '_> {}
// Only the test observer names the existing six independently borrowed
// numerical views; the production representation and all callbacks are unchanged.
#[cfg(test)]
type DrivenEndpointNumericObservation<'d, 'f, 'e, 'v, 'p, 'r> = (
    &'d NativeMnaEvaluationDescriptorV1,
    &'f [f64],
    &'e [f64],
    &'v [f64],
    &'p [u64],
    &'r [u64],
);
pub(in super::super) trait DriveLane: Copy + Eq {
    type Cursor: DriveCursorLane;
    const COST: u64;
    fn cursor(self) -> Self::Cursor;
    fn bind(
        self,
        job: &JobBudgetV1,
        structure: &NativeMnaStructureV1<'_>,
        guard: &mut LedgerState,
    ) -> bool;
    fn local(self, job: &JobBudgetV1, structure: &NativeMnaStructureV1<'_>) -> bool;
    fn extra_bytes(self, existing: &[Option<ResourceOwnerIdV1>]) -> u128;
    #[cfg(test)]
    fn observe(
        self,
        phase: NativeMnaDrivenEndpointPhaseV1,
        records: &[u64],
        parameters: &[f64],
        iterate: &[f64],
        output: Option<DrivenEndpointNumericObservation<'_, '_, '_, '_, '_, '_>>,
    );
}
impl DriveLane for UndrivenSeal {
    type Cursor = UndrivenCursor;
    const COST: u64 = 0;
    fn cursor(self) -> Self::Cursor {
        UndrivenCursor
    }
    fn bind(self, _: &JobBudgetV1, _: &NativeMnaStructureV1<'_>, _: &mut LedgerState) -> bool {
        true
    }
    fn local(self, _: &JobBudgetV1, _: &NativeMnaStructureV1<'_>) -> bool {
        true
    }
    fn extra_bytes(self, _: &[Option<ResourceOwnerIdV1>]) -> u128 {
        0
    }
    #[cfg(test)]
    fn observe(
        self,
        _: NativeMnaDrivenEndpointPhaseV1,
        _: &[u64],
        _: &[f64],
        _: &[f64],
        _: Option<DrivenEndpointNumericObservation<'_, '_, '_, '_, '_, '_>>,
    ) {
    }
}
impl<'e, 's, 'p, 'a, 'j> DriveLane for DrivenSeal<'e, 's, 'p, 'a, 'j> {
    type Cursor = DrivenCursor<'e>;
    const COST: u64 = 8;
    fn cursor(self) -> Self::Cursor {
        DrivenCursor {
            ordinals: self.0.sample.record_ordinals(),
            row: self.0.sample.values(),
            next: 0,
        }
    }
    fn bind(
        self,
        job: &JobBudgetV1,
        structure: &NativeMnaStructureV1<'_>,
        guard: &mut LedgerState,
    ) -> bool {
        if job
            .authenticate_driven_program_open(structure, self.0.program(), guard)
            .is_err()
            || !self.local(job, structure)
        {
            return false;
        }
        match self.0.sample {
            NativeMnaDrivePwlSampleV1::Exact(s) => {
                let d = s.descriptor;
                d.program == self.0.program().descriptor
                    && d.row_len == d.program.source_count
                    && d.row_start
                        .checked_add(d.row_len)
                        .and_then(|end| s.program.values().get(d.row_start as usize..end as usize))
                        .is_some_and(|row| std::ptr::eq(row, s.row))
            }
            NativeMnaDrivePwlSampleV1::Interpolated(s) => {
                let d = s.descriptor;
                d.program == self.0.program().descriptor
                    && d.output_owner_id == s.row.owner_id()
                    && d.actual_capacity_bytes == s.row.capacity_bytes()
                    && d.value_count == s.row.as_slice().len() as u64
                    && job
                        .bind_source(guard, s.row.job, s.row.key, &s.row.owner.inner)
                        .is_ok()
            }
        }
    }
    fn local(self, job: &JobBudgetV1, structure: &NativeMnaStructureV1<'_>) -> bool {
        let p = self.0.program();
        let sr = structure.receipt_ref();
        std::ptr::eq(job, p.origin_job)
            && Arc::ptr_eq(&job.ctx, &p.origin_job.ctx)
            && p.descriptor.source == sr.source
            && p.descriptor.structure_owner_ids == sr.owner_ids
            && p.descriptor.branch_kind_owner_id == sr.branch_kind_owner_id
            && self.0.descriptor == self.0.sample.descriptor()
    }
    fn extra_bytes(self, existing: &[Option<ResourceOwnerIdV1>]) -> u128 {
        let p = self.0.program();
        let mut entries = [
            Some((p.ordinals.owner_id(), p.ordinals.capacity_bytes())),
            Some((p.times.owner_id(), p.times.capacity_bytes())),
            Some((p.values.owner_id(), p.values.capacity_bytes())),
            None,
        ];
        if let NativeMnaDrivePwlSampleV1::Interpolated(s) = self.0.sample {
            entries[3] = Some((s.row.owner_id(), s.row.capacity_bytes()));
        }
        entries
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let (id, bytes) = (*e)?;
                (!existing.contains(&Some(id)) && !entries[..i].iter().flatten().any(|x| x.0 == id))
                    .then_some(u128::from(bytes))
            })
            .sum()
    }
    #[cfg(test)]
    fn observe(
        self,
        phase: NativeMnaDrivenEndpointPhaseV1,
        records: &[u64],
        parameters: &[f64],
        iterate: &[f64],
        output: Option<DrivenEndpointNumericObservation<'_, '_, '_, '_, '_, '_>>,
    ) {
        TEST_MNA_DRIVEN_ENDPOINT_PROBE.with(|p| {
            if let Some(f) = p.borrow_mut().as_mut() {
                f(MnaDrivenEndpointObservationV1 {
                    phase,
                    sample: &self.0.descriptor,
                    ordinals: self.0.sample.record_ordinals(),
                    row: self.0.sample.values(),
                    records,
                    parameters,
                    iterate,
                    descriptor: output.map(|v| v.0),
                    f: output.map(|v| v.1),
                    ferr: output.map(|v| v.2),
                    j: output.map(|v| v.3),
                    ptr: output.map(|v| v.4),
                    rows: output.map(|v| v.5),
                });
            }
        });
    }
}
pub(in super::super) trait DriveCursorLane {
    fn select(
        &mut self,
        record: u64,
        tag: u64,
        base: Option<f64>,
    ) -> Result<(Option<u64>, Option<f64>), ()>;
    fn finished(&self) -> bool;
}
pub(in super::super) struct UndrivenCursor;
impl DriveCursorLane for UndrivenCursor {
    fn select(
        &mut self,
        _: u64,
        _: u64,
        base: Option<f64>,
    ) -> Result<(Option<u64>, Option<f64>), ()> {
        Ok((None, base))
    }
    fn finished(&self) -> bool {
        true
    }
}
pub(super) struct DrivenCursor<'a> {
    ordinals: &'a [u64],
    row: &'a [f64],
    next: usize,
}
impl DriveCursorLane for DrivenCursor<'_> {
    fn select(
        &mut self,
        record: u64,
        tag: u64,
        base: Option<f64>,
    ) -> Result<(Option<u64>, Option<f64>), ()> {
        if let Some(&next) = self.ordinals.get(self.next) {
            if next < record {
                return Err(());
            }
            if next == record {
                // This cursor is constructed only from the actual private
                // DrivenSeal and its authenticated authored or allocated
                // sample row. V1 cannot select G; V2's strictly-positive
                // knots and exact convex PWL (erasure refusal) cannot yield
                // zero G. Only genuine V3 selected G may be exactly zero.
                // Return the actual row value, not base G or an epsilon.
                if !matches!(tag, 1 | 2 | 10) {
                    return Err(());
                }
                let i = self.next;
                let value = *self.row.get(i).ok_or(())?;
                if tag == 10 && (!value.is_finite() || value < 0.) {
                    return Err(());
                }
                self.next += 1;
                return Ok((Some(i as u64), Some(value)));
            }
        }
        Ok((None, base))
    }
    fn finished(&self) -> bool {
        self.next == self.ordinals.len() && self.next == self.row.len()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenCursorPhaseV1 {
    Evaluation,
    Physical,
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenEndpointPhaseV1 {
    EvaluationBound,
    ConvergedTerminal,
    PhysicalBound,
}
#[cfg(test)]
pub(crate) struct MnaDrivenEndpointObservationV1<'a> {
    pub phase: NativeMnaDrivenEndpointPhaseV1,
    pub sample: &'a NativeMnaDrivePwlDescriptorV1,
    pub ordinals: &'a [u64],
    pub row: &'a [f64],
    pub records: &'a [u64],
    pub parameters: &'a [f64],
    pub iterate: &'a [f64],
    pub descriptor: Option<&'a NativeMnaEvaluationDescriptorV1>,
    pub f: Option<&'a [f64]>,
    pub ferr: Option<&'a [f64]>,
    pub j: Option<&'a [f64]>,
    pub ptr: Option<&'a [u64]>,
    pub rows: Option<&'a [u64]>,
}
#[cfg(test)]
type DrivenEndpointProbe = Box<dyn for<'a> FnMut(MnaDrivenEndpointObservationV1<'a>)>;
#[cfg(test)]
thread_local! {pub(crate) static TEST_MNA_DRIVEN_ENDPOINT_PROBE:std::cell::RefCell<Option<DrivenEndpointProbe>>=const{std::cell::RefCell::new(None)};}

// Authentication reuses the real bind carrier descriptor (including its
// distinct-byte roster), not a new table or allocation.
pub(super) const DRIVEN_AUTH_ROLE: usize = role_max(
    // Actual shared program carrier bind, identity and sequential base-source checks.
    size_of::<DriveInputs>()
        + size_of::<NativeMnaDriveProgramDescriptorV1>()
        + size_of::<NativeMnaDriveCompletedV1>()
        + size_of::<[Option<(ResourceOwnerIdV1, u64)>; 8]>()
        + size_of::<SourceBindingError>()
        + size_of::<[usize; 4]>(),
    // After carrier authentication, only one actual exact/interpolated
    // descriptor copy or the PWL variant comparison and pin/range refs.
    role_max(
        size_of::<NativeMnaDrivePwlDescriptorV1>(),
        role_max(
            size_of::<NativeMnaDriveSampleDescriptorV1>(),
            size_of::<NativeMnaDriveInterpolatedDescriptorV1>(),
        ),
    ) + size_of::<&NativeMnaDriveProgramV1>()
        + size_of::<&NativeMnaStructureReceiptV1>()
        + size_of::<Option<&[f64]>>()
        + size_of::<Option<std::ops::Range<usize>>>()
        + size_of::<SourceBindingError>(),
);
