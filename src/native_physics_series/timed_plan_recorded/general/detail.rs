//! Compact recorded error projection; no raw receipt retention or reparsing.
use super::*;
record!(
    struct NativePhysicsGeneralTimedPlanRecordedPaidV1 {
        pub prepaid: u128,
        pub authorized: u128,
    }
);
pub(super) use self::NativePhysicsGeneralTimedPlanRecordedPaidV1 as Paid;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedCscCauseV1 {
        Input {
            code: CscCode,
            operand: CscOperand,
            index: Option<u64>,
            column: Option<u64>,
            raw_word: Option<u64>,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Ledger {
            code: LedgerCode,
            need: Option<u128>,
            cap: Option<u128>,
        },
    }
);
pub(super) use self::NativePhysicsGeneralTimedPlanRecordedCscCauseV1 as CscCause;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedF64CauseV1 {
        Input {
            code: F64Code,
            operand: F64Operand,
            index: Option<u64>,
            raw_word: Option<u64>,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Ledger {
            code: LedgerCode,
            need: Option<u128>,
            cap: Option<u128>,
        },
    }
);
pub(super) use self::NativePhysicsGeneralTimedPlanRecordedF64CauseV1 as F64Cause;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedDefectCauseV1 {
        Input {
            code: DefectCode,
            operand: DefectOperand,
            site: Site,
            raw_word: Option<u64>,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Ledger {
            code: LedgerCode,
            role: Option<DefectRole>,
            phase: Option<Phase>,
            site: Site,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Numeric {
            code: DefectNumeric,
            site: Site,
        },
    }
);
pub(super) use self::NativePhysicsGeneralTimedPlanRecordedDefectCauseV1 as DefectCause;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedLuCauseV1 {
        Input {
            code: LuCode,
            raw_word: Option<u64>,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Numeric {
            code: LuCode,
            raw_word: Option<u64>,
            bound_bits: Option<[u64; 2]>,
        },
        Ledger {
            role: Option<LuRole>,
            phase: Option<Phase>,
            code: LedgerCode,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Defect {
            stage: DefectStage,
            cause: DefectCause,
        },
        Residual {
            audit: AuditFields,
            tolerance_bits: u64,
        },
    }
);
pub(super) use self::NativePhysicsGeneralTimedPlanRecordedLuCauseV1 as LuCause;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedOriginalCauseV1 {
        Ledger {
            code: LedgerCode,
            index: Option<u64>,
        },
        Native {
            code: LedgerCode,
            role: Option<CorrectionRole>,
            phase: Phase,
            requested_bytes: u128,
            actual_capacity_bytes: Option<u64>,
        },
        Arithmetic {
            row: Option<u64>,
            column: Option<u64>,
            slot: Option<u64>,
        },
        RowUnit {
            row: u64,
        },
        Residual {
            row: u64,
            unit: Unit,
            lower_bits: u64,
            upper_bits: u64,
            scale_lower_bits: u64,
            threshold_bits: u64,
        },
    }
);
pub(super) use self::NativePhysicsGeneralTimedPlanRecordedOriginalCauseV1 as OriginalCause;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedGaugeCauseV1 {
        AuthenticationInput {
            code: CorrectionCode,
            operand: CorrectionOperand,
            raw_word: Option<u64>,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Ledger {
            code: LedgerCode,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Native {
            code: LedgerCode,
            role: Option<GaugeRole>,
            phase: Phase,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Representation,
        Invariant,
    }
);
pub(super) use self::NativePhysicsGeneralTimedPlanRecordedGaugeCauseV1 as GaugeCause;
record!(
    enum NativePhysicsGeneralTimedPlanRecordedDetailV1 {
        Policy {
            code: PolicyCode,
            raw_word: Option<u64>,
            paid: Paid,
        },
        Canonical {
            cause: CscCause,
            prepaid: u128,
        },
        NegativeRhs {
            cause: F64Cause,
        },
        Factor {
            stage: LuStage,
            site: Site,
            cause: LuCause,
            paid: Paid,
        },
        Solve {
            stage: LuStage,
            site: Site,
            cause: LuCause,
            paid: Paid,
        },
        OriginalAudit {
            cause: OriginalCause,
            paid: Paid,
        },
        Ledger {
            code: LedgerCode,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Invariant,
        Gauge {
            stage: GaugeStage,
            record: Option<u64>,
            node: Option<u64>,
            index: Option<u64>,
            cause: GaugeCause,
            open_devices: u64,
            paid: Paid,
        },
        Floating,
    }
);
impl NativePhysicsGeneralTimedPlanRecordedDetailV1 {
    pub(super) fn kind(&self) -> DetailCause {
        match self {
            Self::Policy { .. } => DetailCause::Policy,
            Self::Canonical { .. } => DetailCause::Canonical,
            Self::NegativeRhs { .. } => DetailCause::NegativeRhs,
            Self::Factor { .. } => DetailCause::Factor,
            Self::Solve { .. } => DetailCause::Solve,
            Self::OriginalAudit { .. } => DetailCause::OriginalAudit,
            Self::Ledger { .. } => DetailCause::Ledger,
            Self::Invariant => DetailCause::Invariant,
            Self::Gauge { .. } => DetailCause::Gauge,
            Self::Floating => DetailCause::Floating,
        }
    }
    pub(super) fn prepaid(&self) -> u128 {
        match self {
            Self::Canonical { prepaid, .. } => *prepaid,
            Self::Policy { paid, .. }
            | Self::Factor { paid, .. }
            | Self::Solve { paid, .. }
            | Self::OriginalAudit { paid, .. }
            | Self::Gauge { paid, .. } => paid.prepaid,
            _ => 0,
        }
    }
}
