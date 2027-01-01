//! Immutable sparse authored right-program roster on the actual timed
//! Event trajectory; no duplicate schedule position or numerical path.
#![allow(clippy::result_large_err)]
use super::*;
mod open_roster;
pub use open_roster::*;

type Program<'a, 'j> = NativeMnaDriveProgramV1<'a, 'j>;

#[derive(Clone, Copy, Debug)]
pub struct NativeMnaDrivenTimedEventRosterRowV1<'a, 'j> {
    pub schedule_ordinal: u64,
    pub right_program: &'a Program<'a, 'j>,
}
type Row<'a, 'j> = NativeMnaDrivenTimedEventRosterRowV1<'a, 'j>;

#[derive(Debug)]
pub struct NativeMnaDrivenTimedEventRosterPermitV1 {
    timed: NativeMnaDrivenTimedEventPermitV1,
}
type RP = NativeMnaDrivenTimedEventRosterPermitV1;
impl RP {
    pub fn timed_mut(&mut self) -> &mut NativeMnaDrivenTimedEventPermitV1 {
        &mut self.timed
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDrivenTimedEventRosterDescriptorV1 {
    pub schedule: NativeMnaDrivenScheduleDescriptorV1,
    pub source: NativeMnaSourceDescriptorV1,
    pub structure_owner_ids: [ResourceOwnerIdV1; 2],
    pub branch_kind_owner_id: Option<ResourceOwnerIdV1>,
    pub initial_program: NativeMnaDriveProgramDescriptorV1,
    pub row_count: u64,
    pub borrowed_row_bytes: u128,
}
type RD = NativeMnaDrivenTimedEventRosterDescriptorV1;

pub struct NativeMnaDrivenTimedEventRosterV1<'a, 'j> {
    origin_job: &'j JobBudgetV1,
    schedule: &'a NativeMnaDrivenScheduleV1<'a, 'j>,
    structure: &'a NativeMnaStructureV1<'j>,
    initial_program: &'a Program<'a, 'j>,
    rows: &'a [Row<'a, 'j>],
    descriptor: RD,
}
type Roster<'a, 'j> = NativeMnaDrivenTimedEventRosterV1<'a, 'j>;
impl std::fmt::Debug for Roster<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeMnaDrivenTimedEventRosterV1")
            .field("descriptor", &self.descriptor)
            .finish_non_exhaustive()
    }
}
impl Roster<'_, '_> {
    pub fn descriptor(&self) -> RD {
        self.descriptor
    }
}
#[derive(Debug)]
pub struct NativeMnaDrivenTimedEventRosterCursorV1<'r, 'a, 'j> {
    roster: &'r Roster<'a, 'j>,
    timed: NativeMnaDrivenTimedEventTrajectoryV1<'r, 'a, 'j>,
    active_program: &'a Program<'a, 'j>,
}
type Runner<'r, 'a, 'j> = NativeMnaDrivenTimedEventRosterCursorV1<'r, 'a, 'j>;
impl<'j> Runner<'_, '_, 'j> {
    pub fn current_descriptor(&self) -> NativeMnaDrivenAcceptedStateDescriptorV1 {
        self.timed.current_descriptor()
    }
    pub fn older_descriptor(&self) -> Option<NativeMnaDrivenAcceptedStateDescriptorV1> {
        self.timed.older_descriptor()
    }
    pub fn current_values(&self) -> &PinnedF64V1<'j> {
        self.timed.current_values()
    }
    pub fn older_values(&self) -> Option<&PinnedF64V1<'j>> {
        self.timed.older_values()
    }
    pub fn current_as_slice(&self) -> &[f64] {
        self.timed.current_as_slice()
    }
    pub fn older_as_slice(&self) -> Option<&[f64]> {
        self.timed.older_as_slice()
    }
    pub fn schedule_descriptor(&self) -> NativeMnaDrivenScheduleDescriptorV1 {
        self.timed.schedule_descriptor()
    }
    pub fn roster_descriptor(&self) -> RD {
        self.roster.descriptor()
    }
    pub fn active_program(&self) -> NativeMnaDriveProgramDescriptorV1 {
        self.active_program.descriptor()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDrivenTimedEventRosterBindReceiptV1 {
    pub descriptor: RD,
    pub metadata: WorkPrepayReceiptV1,
    pub scan: WorkPrepayReceiptV1,
}
type BR = NativeMnaDrivenTimedEventRosterBindReceiptV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenTimedEventRosterStageV1 {
    Entry,
    Bind,
    Metadata,
    ScheduleScan,
    RowScan,
    Seal,
    Select,
    Start,
    Pull,
}
type RS = NativeMnaDrivenTimedEventRosterStageV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeMnaDrivenTimedEventRosterCodeV1 {
    ForeignRoster,
    CountOverflow,
    BorrowedBytesOverflow,
    MissingRow,
    ExtraRow,
    MisalignedRow,
    SameProgram,
    Invariant,
}
type RCode = NativeMnaDrivenTimedEventRosterCodeV1;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenTimedEventRosterCauseV1 {
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Schedule {
        error: NativeMnaDrivenScheduleErrorV1,
    },
    Drive {
        error: NativeMnaDriveErrorV1,
    },
    Input {
        code: RCode,
    },
}
type RC = NativeMnaDrivenTimedEventRosterCauseV1;
#[derive(Debug, PartialEq)]
pub struct NativeMnaDrivenTimedEventRosterBindErrorV1 {
    pub stage: RS,
    pub schedule_ordinal: Option<u64>,
    pub row_index: Option<u64>,
    pub actual_row_ordinal: Option<u64>,
    pub cause: RC,
    pub metadata: Option<WorkPrepayReceiptV1>,
    pub active_work: Option<WorkPrepayReceiptV1>,
    pub schedule_rows_validated: u64,
    pub roster_rows_validated: u64,
}
type BE = NativeMnaDrivenTimedEventRosterBindErrorV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeMnaDrivenTimedEventRosterSelectionV1 {
    pub row_index: u64,
    pub schedule_ordinal: u64,
    pub right_program: NativeMnaDriveProgramDescriptorV1,
    pub work: WorkPrepayReceiptV1,
}
type RSelection = NativeMnaDrivenTimedEventRosterSelectionV1;
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeMnaDrivenTimedEventRosterErrorV1 {
    Auth {
        cause: RC,
    },
    Timed {
        selection: Option<RSelection>,
        error: NativeMnaDrivenTimedEventErrorV1,
    },
    Select {
        schedule_selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        active_work: Option<WorkPrepayReceiptV1>,
        cause: RC,
    },
}
type RE = NativeMnaDrivenTimedEventRosterErrorV1;
#[derive(Debug)]
pub struct NativeMnaDrivenTimedEventRosterPullV1<'j> {
    pub selection: Option<RSelection>,
    pub outcome: NativeMnaDrivenTimedEventPullV1<'j>,
}
type RPull<'j> = NativeMnaDrivenTimedEventRosterPullV1<'j>;
type RResult<Ty> = Result<Ty, RE>;

struct RosterFindError {
    schedule_selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    active_work: Option<WorkPrepayReceiptV1>,
    cause: RC,
}
impl From<RosterFindError> for RE {
    fn from(error: RosterFindError) -> Self {
        Self::Select {
            schedule_selection: error.schedule_selection,
            active_work: error.active_work,
            cause: error.cause,
        }
    }
}

fn input(code: RCode) -> RC {
    RC::Input { code }
}
fn sched(error: NativeMnaDrivenScheduleErrorV1) -> RC {
    RC::Schedule { error }
}
fn drive(error: NativeMnaDriveErrorV1) -> RC {
    RC::Drive { error }
}
fn ledger(error: E) -> RC {
    RC::Ledger { error }
}

#[derive(Clone, Copy, Default)]
struct ScanProgress {
    schedule_ordinal: Option<u64>,
    row_index: Option<u64>,
    actual_row_ordinal: Option<u64>,
    metadata: Option<WorkPrepayReceiptV1>,
    schedule_rows_validated: u64,
    roster_rows_validated: u64,
}
impl ScanProgress {
    fn fail(self, stage: RS, cause: RC, active_work: Option<WorkPrepayReceiptV1>) -> BE {
        BE {
            stage,
            cause,
            active_work,
            schedule_ordinal: self.schedule_ordinal,
            row_index: self.row_index,
            actual_row_ordinal: self.actual_row_ordinal,
            metadata: self.metadata,
            schedule_rows_validated: self.schedule_rows_validated,
            roster_rows_validated: self.roster_rows_validated,
        }
    }
}

fn roster_charge(
    work: &mut WorkPrepayV1<'_, '_>,
    stage: RS,
    row_index: Option<u64>,
    cancel: &AtomicBool,
) -> Result<(), E> {
    #[cfg(test)]
    checkpoint(TestPoint::MnaTimedEventRosterBeforeAction {
        stage,
        row_index,
        cost: 64,
        work: work.receipt(),
    });
    work.charge(64)?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaTimedEventRosterAfterAction {
        stage,
        row_index,
        cost: 64,
        work: work.receipt(),
    });
    let _ = (stage, row_index);
    check_cancel(cancel)
}
fn roster_row_read<'r, 'a, 'j>(
    rows: &'r [Row<'a, 'j>],
    index: u64,
    stage: RS,
    cancel: &AtomicBool,
) -> Result<&'r Row<'a, 'j>, RC> {
    #[cfg(test)]
    checkpoint(TestPoint::MnaTimedEventRosterBeforeRowRead {
        stage,
        row_index: index,
    });
    check_cancel(cancel).map_err(ledger)?;
    let row = rows
        .get(usize::try_from(index).map_err(|_| input(RCode::Invariant))?)
        .ok_or_else(|| input(RCode::Invariant))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaTimedEventRosterAfterRowRead {
        stage,
        row_index: index,
        schedule_ordinal: row.schedule_ordinal,
    });
    let _ = stage;
    Ok(row)
}
fn roster_seal(
    work: WorkPrepayV1<'_, '_>,
    stage: RS,
    cancel: &AtomicBool,
) -> Result<WorkPrepayReceiptV1, (E, WorkPrepayReceiptV1)> {
    let before = work.receipt();
    #[cfg(test)]
    checkpoint(TestPoint::MnaTimedEventRosterBeforeSeal {
        stage,
        work: before,
    });
    let receipt = work.seal().map_err(|error| (error, before))?;
    #[cfg(test)]
    checkpoint(TestPoint::MnaTimedEventRosterAfterSeal {
        stage,
        work: receipt,
    });
    let _ = stage;
    check_cancel(cancel).map_err(|error| (error, receipt))?;
    Ok(receipt)
}

impl JobBudgetV1 {
    // Same actual scope and supplied structure pin auth as the direct timed
    // runner. No guard is held across a WorkPrepay authorization.
    fn timed_roster_inputs_profile<const OPEN: bool>(
        &self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        schedule: &NativeMnaDrivenScheduleV1<'_, '_>,
        structure: &NativeMnaStructureV1<'_>,
        program: &Program<'_, '_>,
        cancel: &AtomicBool,
    ) -> Result<(), (RS, RC)> {
        let mut guard = self
            .schedule_entry(permit, cancel)
            .map_err(|error| (RS::Entry, sched(error)))?;
        self.authenticate_schedule_profile::<true>(schedule, &mut guard)
            .map_err(|error| (RS::Bind, sched(error)))?;
        self.authenticate_mna_structure_pins(structure, &mut guard)
            .map_err(|(_, error)| {
                (
                    RS::Bind,
                    sched(ScheduleProgress::default().fail(
                        SS::Bind,
                        schedule_binding_error(SO::Current, error),
                        None,
                    )),
                )
            })?;
        if OPEN {
            self.authenticate_driven_program_open(structure, program, &mut guard)
        } else {
            self.authenticate_driven_program(structure, program, &mut guard)
        }
        .map_err(|error| (RS::Bind, drive(error)))
    }

    fn timed_roster_program_auth_profile<const OPEN: bool>(
        &self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        structure: &NativeMnaStructureV1<'_>,
        program: &Program<'_, '_>,
        cancel: &AtomicBool,
    ) -> Result<(), RC> {
        let mut guard = self.schedule_entry(permit, cancel).map_err(sched)?;
        if OPEN {
            self.authenticate_driven_program_open(structure, program, &mut guard)
        } else {
            self.authenticate_driven_program(structure, program, &mut guard)
        }
        .map_err(drive)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn bind_native_mna_driven_timed_event_roster_v1<'a, 'j>(
        &'j self,
        permit: &RP,
        schedule: &'a NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &'a NativeMnaStructureV1<'j>,
        initial_program: &'a Program<'a, 'j>,
        rows: &'a [Row<'a, 'j>],
        cancel: &AtomicBool,
    ) -> Result<(Roster<'a, 'j>, BR), BE> {
        self.bind_timed_roster_profile::<false>(
            &permit.timed.scheduled,
            schedule,
            structure,
            initial_program,
            rows,
            cancel,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn bind_timed_roster_profile<'a, 'j, const OPEN: bool>(
        &'j self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        schedule: &'a NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &'a NativeMnaStructureV1<'j>,
        initial_program: &'a Program<'a, 'j>,
        rows: &'a [Row<'a, 'j>],
        cancel: &AtomicBool,
    ) -> Result<(Roster<'a, 'j>, BR), BE> {
        let p = ScanProgress::default();
        self.timed_roster_inputs_profile::<OPEN>(
            permit,
            schedule,
            structure,
            initial_program,
            cancel,
        )
        .map_err(|(stage, cause)| p.fail(stage, cause, None))?;
        let mut work = WorkPrepayV1::with_ceiling(self, cancel, 64);
        roster_charge(&mut work, RS::Metadata, None, cancel)
            .map_err(|error| p.fail(RS::Metadata, ledger(error), Some(work.receipt())))?;
        let row_count = u64::try_from(rows.len()).map_err(|_| {
            p.fail(
                RS::Metadata,
                input(RCode::CountOverflow),
                Some(work.receipt()),
            )
        })?;
        let borrowed_row_bytes = (rows.len() as u128)
            .checked_mul(size_of::<Row>() as u128)
            .ok_or_else(|| {
                p.fail(
                    RS::Metadata,
                    input(RCode::BorrowedBytesOverflow),
                    Some(work.receipt()),
                )
            })?;
        let sr = structure.receipt_ref();
        let descriptor = RD {
            schedule: schedule.descriptor(),
            source: sr.source,
            structure_owner_ids: sr.owner_ids,
            branch_kind_owner_id: sr.branch_kind_owner_id,
            initial_program: initial_program.descriptor(),
            row_count,
            borrowed_row_bytes,
        };
        let metadata = roster_seal(work, RS::Metadata, cancel)
            .map_err(|(error, prefix)| p.fail(RS::Seal, ledger(error), Some(prefix)))?;
        let scan = self.timed_roster_scan_profile::<OPEN>(
            permit,
            schedule,
            structure,
            initial_program,
            rows,
            row_count,
            metadata,
            cancel,
        )?;
        Ok((
            Roster {
                origin_job: self,
                schedule,
                structure,
                initial_program,
                rows,
                descriptor,
            },
            BR {
                descriptor,
                metadata,
                scan,
            },
        ))
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn timed_roster_scan_profile<'a, 'j, const OPEN: bool>(
        &'j self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        schedule: &NativeMnaDrivenScheduleV1<'a, 'j>,
        structure: &NativeMnaStructureV1<'j>,
        initial: &Program<'a, 'j>,
        rows: &'a [Row<'a, 'j>],
        row_count: u64,
        metadata: WorkPrepayReceiptV1,
        cancel: &AtomicBool,
    ) -> Result<WorkPrepayReceiptV1, BE> {
        let count = schedule.descriptor.count;
        let ceiling = 16 * u128::from(count) + 64 * u128::from(row_count);
        let mut work = WorkPrepayV1::with_ceiling(self, cancel, ceiling);
        let mut p = ScanProgress {
            metadata: Some(metadata),
            ..ScanProgress::default()
        };
        let mut preceding = None;
        let mut prior_program = initial;
        for ordinal in 0..count {
            p.schedule_ordinal = Some(ordinal);
            p.row_index = None;
            p.actual_row_ordinal = None;
            let pair = schedule_read_pair(
                schedule.times,
                schedule.methods,
                ordinal,
                SS::Scan,
                Some(metadata),
                &mut work,
                cancel,
            )
            .map_err(|error| p.fail(RS::ScheduleScan, sched(error), Some(work.receipt())))?;
            validate_timed_pair(pair, preceding, SS::Scan, work.receipt())
                .map_err(|error| p.fail(RS::ScheduleScan, sched(error), Some(work.receipt())))?;
            preceding = pair.target_time_bits.zip(pair.method_tag);
            if pair.method_tag == Some(3) {
                let index = p.roster_rows_validated;
                p.row_index = Some(index);
                if index == row_count {
                    return Err(p.fail(
                        RS::RowScan,
                        input(RCode::MissingRow),
                        Some(work.receipt()),
                    ));
                }
                roster_charge(&mut work, RS::RowScan, Some(index), cancel)
                    .map_err(|error| p.fail(RS::RowScan, ledger(error), Some(work.receipt())))?;
                let row = roster_row_read(rows, index, RS::RowScan, cancel)
                    .map_err(|cause| p.fail(RS::RowScan, cause, Some(work.receipt())))?;
                p.actual_row_ordinal = Some(row.schedule_ordinal);
                check_cancel(cancel)
                    .map_err(|error| p.fail(RS::RowScan, ledger(error), Some(work.receipt())))?;
                if row.schedule_ordinal != ordinal {
                    return Err(p.fail(
                        RS::RowScan,
                        input(RCode::MisalignedRow),
                        Some(work.receipt()),
                    ));
                }
                let right = row.right_program;
                self.timed_roster_program_auth_profile::<OPEN>(permit, structure, right, cancel)
                    .map_err(|cause| p.fail(RS::RowScan, cause, Some(work.receipt())))?;
                if prior_program.descriptor_ref().drive_owner_ids
                    == right.descriptor_ref().drive_owner_ids
                {
                    return Err(p.fail(
                        RS::RowScan,
                        input(RCode::SameProgram),
                        Some(work.receipt()),
                    ));
                }
                prior_program = right;
                p.roster_rows_validated += 1;
            }
            p.schedule_rows_validated += 1;
        }
        p.schedule_ordinal = None;
        p.row_index = None;
        p.actual_row_ordinal = None;
        if p.roster_rows_validated != row_count {
            p.row_index = Some(p.roster_rows_validated);
            return Err(p.fail(RS::RowScan, input(RCode::ExtraRow), Some(work.receipt())));
        }
        roster_seal(work, RS::Seal, cancel)
            .map_err(|(error, prefix)| p.fail(RS::Seal, ledger(error), Some(prefix)))
    }

    fn timed_roster_identity(&self, roster: &Roster<'_, '_>) -> Result<(), RC> {
        if !std::ptr::eq(self, roster.origin_job) {
            return Err(input(RCode::ForeignRoster));
        }
        let d = &roster.descriptor;
        let sr = roster.structure.receipt_ref();
        if d.schedule != roster.schedule.descriptor()
            || d.source != sr.source
            || d.structure_owner_ids != sr.owner_ids
            || d.branch_kind_owner_id != sr.branch_kind_owner_id
            || &d.initial_program != roster.initial_program.descriptor_ref()
            || u128::from(d.row_count) != roster.rows.len() as u128
            || Some(d.borrowed_row_bytes)
                != (roster.rows.len() as u128).checked_mul(size_of::<Row>() as u128)
        {
            return Err(input(RCode::Invariant));
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start_native_mna_driven_timed_event_roster_v1<'r, 'a, 'j>(
        &'j self,
        permit: &mut RP,
        roster: &'r Roster<'a, 'j>,
        guess: &PinnedF64V1<'j>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> RResult<(Runner<'r, 'a, 'j>, NativeMnaDrivenScheduledInitialReceiptV1)> {
        self.timed_roster_identity(roster)
            .map_err(|cause| RE::Auth { cause })?;
        self.timed_roster_inputs_profile::<false>(
            &permit.timed.scheduled,
            roster.schedule,
            roster.structure,
            roster.initial_program,
            cancel,
        )
        .map_err(|(_, cause)| RE::Auth { cause })?;
        let (timed, receipt) = self
            .start_native_mna_driven_timed_event_trajectory_v1(
                &mut permit.timed,
                roster.schedule,
                roster.structure,
                guess,
                roster.initial_program,
                gmres,
                policy,
                cancel,
            )
            .map_err(|error| RE::Timed {
                selection: None,
                error,
            })?;
        Ok((
            Runner {
                roster,
                timed,
                active_program: roster.initial_program,
            },
            receipt,
        ))
    }

    #[inline(never)]
    fn timed_roster_find<'a, 'j>(
        &'j self,
        permit: &RP,
        roster: &Roster<'a, 'j>,
        active: &Program<'a, 'j>,
        schedule_selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        cancel: &AtomicBool,
    ) -> RResult<(&'a Program<'a, 'j>, RSelection)> {
        self.timed_roster_find_profile::<false>(
            &permit.timed.scheduled,
            roster,
            active,
            schedule_selection,
            cancel,
        )
        .map_err(RE::from)
    }

    #[inline(never)]
    fn timed_roster_find_profile<'a, 'j, const OPEN: bool>(
        &'j self,
        permit: &NativeMnaDrivenScheduledPermitV1,
        roster: &Roster<'a, 'j>,
        active: &Program<'a, 'j>,
        schedule_selection: NativeMnaDrivenScheduleSelectionReceiptV1,
        cancel: &AtomicBool,
    ) -> Result<(&'a Program<'a, 'j>, RSelection), RosterFindError> {
        let count = roster.descriptor.row_count;
        let fail = |cause, active_work| RosterFindError {
            schedule_selection,
            active_work,
            cause,
        };
        if count == 0 {
            return Err(fail(input(RCode::MissingRow), None));
        }
        let ceiling = 64 * u128::from(u64::BITS - count.leading_zeros());
        let mut work = WorkPrepayV1::with_ceiling(self, cancel, ceiling);
        let (mut lo, mut hi) = (0, count);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            roster_charge(&mut work, RS::Select, Some(mid), cancel)
                .map_err(|error| fail(ledger(error), Some(work.receipt())))?;
            let row = roster_row_read(roster.rows, mid, RS::Select, cancel)
                .map_err(|cause| fail(cause, Some(work.receipt())))?;
            check_cancel(cancel).map_err(|error| fail(ledger(error), Some(work.receipt())))?;
            match row.schedule_ordinal.cmp(&schedule_selection.ordinal) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    let right = row.right_program;
                    self.timed_roster_program_auth_profile::<OPEN>(
                        permit,
                        roster.structure,
                        right,
                        cancel,
                    )
                    .map_err(|cause| fail(cause, Some(work.receipt())))?;
                    if active.descriptor_ref().drive_owner_ids
                        == right.descriptor_ref().drive_owner_ids
                    {
                        return Err(fail(input(RCode::SameProgram), Some(work.receipt())));
                    }
                    let selection = roster_seal(work, RS::Select, cancel)
                        .map_err(|(error, prefix)| fail(ledger(error), Some(prefix)))?;
                    return Ok((
                        right,
                        RSelection {
                            row_index: mid,
                            schedule_ordinal: schedule_selection.ordinal,
                            right_program: right.descriptor(),
                            work: selection,
                        },
                    ));
                }
            }
        }
        Err(fail(input(RCode::MissingRow), Some(work.receipt())))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pull_native_mna_driven_timed_event_roster_v1<'j>(
        &'j self,
        permit: &mut RP,
        cursor: &mut Runner<'_, '_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
    ) -> RResult<RPull<'j>> {
        self.timed_roster_identity(cursor.roster)
            .map_err(|cause| RE::Auth { cause })?;
        if !std::ptr::eq(cursor.roster.schedule, cursor.timed.inner.schedule) {
            return Err(RE::Auth {
                cause: input(RCode::Invariant),
            });
        }
        let Some((ordinal, preceding)) = self
            .timed_next(
                &permit.timed,
                &cursor.timed,
                cursor.roster.structure,
                cursor.active_program,
                cancel,
            )
            .map_err(|error| RE::Timed {
                selection: None,
                error,
            })?
        else {
            return Ok(RPull {
                selection: None,
                outcome: TP::Finished {
                    last_step_index: cursor
                        .timed
                        .inner
                        .trajectory
                        .current
                        .state
                        .descriptor
                        .step_index,
                },
            });
        };
        let selection = self
            .schedule_select_profile::<true>(
                cursor.roster.schedule,
                ordinal,
                Some(preceding),
                cancel,
            )
            .map_err(|error| RE::Timed {
                selection: None,
                error: error.into(),
            })?;
        if selection.method_tag == 3 {
            self.timed_roster_pull_event(permit, cursor, guess, gmres, policy, cancel, selection)
        } else {
            self.timed_roster_pull_elapsed(permit, cursor, guess, gmres, policy, cancel, selection)
        }
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn timed_roster_pull_elapsed<'j>(
        &'j self,
        permit: &mut RP,
        cursor: &mut Runner<'_, '_, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> RResult<RPull<'j>> {
        let outcome = self
            .timed_elapsed_pull(
                &mut permit.timed,
                &mut cursor.timed,
                cursor.roster.structure,
                cursor.active_program,
                guess,
                gmres,
                policy,
                cancel,
                selection,
            )
            .map_err(|error| RE::Timed {
                selection: None,
                error,
            })?;
        Ok(RPull {
            selection: None,
            outcome,
        })
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn timed_roster_pull_event<'a, 'j>(
        &'j self,
        permit: &mut RP,
        cursor: &mut Runner<'_, 'a, 'j>,
        guess: Option<&PinnedF64V1<'j>>,
        gmres: GmresPolicyV1,
        policy: NativeMnaNonlinearPolicyV1,
        cancel: &AtomicBool,
        schedule_selection: NativeMnaDrivenScheduleSelectionReceiptV1,
    ) -> RResult<RPull<'j>> {
        let (right, selection) = self.timed_roster_find(
            permit,
            cursor.roster,
            cursor.active_program,
            schedule_selection,
            cancel,
        )?;
        let outcome = self
            .timed_event_pull(
                &mut permit.timed,
                &mut cursor.timed,
                cursor.roster.structure,
                cursor.active_program,
                right,
                guess,
                gmres,
                policy,
                cancel,
                schedule_selection,
            )
            .map_err(|error| RE::Timed {
                selection: Some(selection),
                error,
            })?;
        // One actual Event Publish has committed. No possible paid action
        // or fallible step follows the real ownership move.
        cursor.active_program = right;
        Ok(RPull {
            selection: Some(selection),
            outcome,
        })
    }
}

pub fn quote_native_mna_driven_timed_event_roster_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> Result<ResourceContextQuoteV1, E> {
    quote_context_with_shell(
        request,
        slots,
        NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1,
    )
}
pub fn create_native_mna_driven_timed_event_roster_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> Result<(ResourceContextV1, RP), E> {
    create_native_mna_driven_timed_event_roster_context_with_shell_v1(
        request,
        slots,
        cancel,
        NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1,
    )
}
pub(in crate::resource_context_v1::ledger_v1) fn create_native_mna_driven_timed_event_roster_context_with_shell_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> Result<(ResourceContextV1, RP), E> {
    let (context, scheduled) = create_scheduled_context_with_shell(request, slots, cancel, shell)?;
    Ok((
        context,
        RP {
            timed: NativeMnaDrivenTimedEventPermitV1 { scheduled },
        },
    ))
}

// Actual borrowed array is caller-owned, no engine copy. The roster
// scope retains one plan/structure/program/row tuple and real runner.
const R_BIND_ARGS: usize = size_of::<&JobBudgetV1>()
    + size_of::<&RP>()
    + size_of::<&NativeMnaDrivenScheduleV1>()
    + size_of::<&NativeMnaStructureV1>()
    + size_of::<&Program>()
    + size_of::<&[Row]>()
    + size_of::<&AtomicBool>();
const R_SCAN: usize = R_BIND_ARGS
    + size_of::<RD>()
    + size_of::<ScanProgress>()
    + size_of::<WorkPrepayV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<[u64; 3]>()
    + size_of::<Option<(u64, u64)>>()
    + size_of::<ScheduleProgress>()
    + size_of::<&Row>()
    + size_of::<&Program>();
const R_AUTH: usize = SCHEDULED_PIN_BIND + DRIVEN_AUTH + size_of::<RC>();
const R_OVERLAY: usize =
    size_of::<Roster>() + size_of::<&Roster>() + size_of::<&Program>() + size_of::<&mut Runner>();
const R_SELECT: usize = SCHEDULED_CALLER
    + R_OVERLAY
    + size_of::<WorkPrepayV1>()
    + size_of::<NativeMnaDrivenScheduleSelectionReceiptV1>()
    + size_of::<[u64; 3]>()
    + size_of::<&Row>()
    + max_roles([
        R_AUTH,
        size_of::<RE>(),
        size_of::<RSelection>() + size_of::<&Program>() + size_of::<WorkPrepayReceiptV1>(),
    ]);
const R_RESULT: usize = SCHEDULED_CALLER
    + R_OVERLAY
    + size_of::<ContextInner>()
    + max_roles([
        size_of::<RPull>(),
        size_of::<RE>(),
        size_of::<NativeMnaDrivenScheduledInitialReceiptV1>(),
    ]);
pub const NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1: [usize; 10] = [
    R_BIND_ARGS + R_AUTH + size_of::<BE>(),
    R_BIND_ARGS + size_of::<RD>() + size_of::<WorkPrepayV1>() + size_of::<BR>() + size_of::<BE>(),
    R_SCAN + max_role(R_AUTH, size_of::<BE>()),
    R_BIND_ARGS + size_of::<Roster>() + size_of::<BR>(),
    TIMED_AUTH + R_OVERLAY + size_of::<RC>(),
    TIMED_SELECTOR + R_OVERLAY,
    R_SELECT,
    max_roles(NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1)
        + R_OVERLAY
        + size_of::<Option<RSelection>>(),
    R_RESULT,
    size_of::<ResourceContextV1>() + size_of::<RP>() + size_of::<ResourceContextQuoteV1>(),
];
pub const NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1: u64 = {
    let bytes = max_role(
        NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1 as usize,
        max_roles(NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1),
    );
    assert!(bytes as u128 <= u64::MAX as u128);
    bytes as u64
};
