//! Canonical, bounded recorded schema-2/3 consumption and strict V2 live projection.
//! A pure decoded stream is recorded data, not an authenticated solver receipt.
//! The live adapter obtains authority only from the actual V2 host return.
use crate::native_physics::*;
use std::{
    fmt::{self, Write as _},
    io::{self, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

pub const NATIVE_PHYSICS_SERIES_FRAME_BYTES_V1: usize = 4096;
pub const NATIVE_PHYSICS_SERIES_PROJECTION_BYTES_V1: usize = 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsSeriesUnitV1 {
    Volt,
    Ampere,
}
use NativePhysicsSeriesUnitV1 as Unit;
impl Unit {
    fn label(self) -> &'static str {
        match self {
            Self::Volt => "V",
            Self::Ampere => "A",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsSeriesHeaderV1 {
    pub nodes: u64,
    /// Positive declared source count, or zero when absent.
    pub diode_devices: u64,
    pub unknowns: u64,
    pub targets: u64,
    pub observe_start: u64,
    pub observe_count: u64,
    pub index: u64,
    pub unit: NativePhysicsSeriesUnitV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsSeriesPointV1 {
    pub ordinal: u64,
    pub time_bits: u64,
    pub index: u64,
    pub unit: NativePhysicsSeriesUnitV1,
    pub value_bits: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsSeriesEndV1 {
    pub accepted_prefix: u64,
    pub emitted_prefix: u64,
    pub response_before_end: u64,
    pub work_spent: u128,
    pub payload_before_end: u64,
    pub peak_resident_bytes: u64,
    pub resident_bytes: u64,
    pub work_credits: u128,
    pub payload_bytes: u64,
    pub metadata_bytes: u64,
    pub response_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsSeriesEventV1 {
    Header(NativePhysicsSeriesHeaderV1),
    Point(NativePhysicsSeriesPointV1),
    End(NativePhysicsSeriesEndV1),
}
use NativePhysicsSeriesEventV1 as Event;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct NativePhysicsSeriesDecodeProgressV1 {
    pub frame_bytes: u64,
    pub frames: u64,
    pub complete_prefix: u64,
    pub active_ordinal: Option<u64>,
    pub observations_in_active: u64,
    pub ended: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsSeriesErrorCodeV1 {
    InvalidOptions,
    InputLimit,
    FrameExtent,
    FrameSyntax,
    Protocol,
    Selection,
    Value,
    Incomplete,
    OutputLimit,
    OutputIo,
    Cancelled,
    ReceiptMismatch,
}
use NativePhysicsSeriesErrorCodeV1 as Code;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsSeriesErrorV1 {
    pub code: NativePhysicsSeriesErrorCodeV1,
    pub offset: u64,
}
type Parsed<T> = Result<T, Code>;
type SeriesResult<T> = Result<T, NativePhysicsSeriesErrorV1>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum NativePhysicsRecordedSchemaV2 {
    StrictV2 = 2,
    RefinedV3 = 3,
}
/// Recorded numeric identifiers, not authenticated native owner tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsRecordedOwnerV1 {
    pub slot: u32,
    pub generation: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsRecordedRepairV1 {
    pub ordinal: u64,
    pub time_bits: u64,
    pub record: u64,
    pub branch_row: u64,
    pub signed_lower_bits: u64,
    pub signed_upper_bits: u64,
    pub defect_upper_bits: u64,
    pub local_scale_bits: u64,
    pub threshold_bits: u64,
    pub first_x_owner: NativePhysicsRecordedOwnerV1,
    pub final_x_owner: NativePhysicsRecordedOwnerV1,
    pub eligibility_authorized: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsRecordedRefinementSummaryV1 {
    pub completed_repairs: u64,
    pub last: Option<NativePhysicsRecordedRepairV1>,
}
use NativePhysicsRecordedSchemaV2 as Schema;

#[derive(Clone, Copy, Default)]
struct RecordedExtension {
    schema: Option<Schema>,
    devices: u64,
    expected: bool,
    pending: Option<NativePhysicsRecordedRepairV1>,
    summary: NativePhysicsRecordedRefinementSummaryV1,
}
trait DecodeExtension {
    const RECORDED: bool;
    fn state(&mut self) -> &mut RecordedExtension;
}
struct StrictSchema;
impl DecodeExtension for StrictSchema {
    const RECORDED: bool = false;
    fn state(&mut self) -> &mut RecordedExtension {
        unreachable!("strict decoder has no recorded extension")
    }
}
impl DecodeExtension for &mut RecordedExtension {
    const RECORDED: bool = true;
    fn state(&mut self) -> &mut RecordedExtension {
        self
    }
}
const _: () = assert!(size_of::<StrictSchema>() == 0);

// One canonical non-recursive cursor over a bounded actual producer frame.
struct Parser<'a> {
    raw: &'a [u8],
    at: usize,
}
impl<'a> Parser<'a> {
    fn new(raw: &'a [u8]) -> Self {
        Self { raw, at: 0 }
    }
    fn lit(&mut self, needle: &[u8]) -> Parsed<()> {
        if self
            .raw
            .get(self.at..)
            .is_some_and(|rest| rest.starts_with(needle))
        {
            self.at += needle.len();
            Ok(())
        } else {
            Err(Code::FrameSyntax)
        }
    }
    fn peek(&self) -> Option<u8> {
        self.raw.get(self.at).copied()
    }
    fn starts(&self, needle: &[u8]) -> bool {
        self.raw
            .get(self.at..)
            .is_some_and(|r| r.starts_with(needle))
    }
    fn nonnegative(&mut self) -> Parsed<()> {
        let start = self.at;
        let value = self.float()?;
        // Reject negative tiny lexical values that rounded to -0.
        let raw = &self.raw[start..self.at];
        let negative_nonzero = raw.first() == Some(&b'-')
            && raw
                .iter()
                .skip(1)
                .take_while(|&&b| !matches!(b, b'e' | b'E'))
                .any(|&b| matches!(b, b'1'..=b'9'));
        if value < 0. || negative_nonzero {
            Err(Code::Value)
        } else {
            Ok(())
        }
    }

    fn digit(&self) -> bool {
        self.peek().is_some_and(|b| b.is_ascii_digit())
    }
    fn uint(&mut self) -> Parsed<u128> {
        let start = self.at;
        match self.peek() {
            Some(b'0') => {
                self.at += 1;
                if self.digit() {
                    return Err(Code::FrameSyntax);
                }
            }
            Some(b'1'..=b'9') => {
                while self.digit() {
                    self.at += 1;
                }
            }
            _ => return Err(Code::FrameSyntax),
        }
        let mut n = 0u128;
        for &b in &self.raw[start..self.at] {
            n = n
                .checked_mul(10)
                .and_then(|x| x.checked_add(u128::from(b - b'0')))
                .ok_or(Code::FrameSyntax)?;
        }
        Ok(n)
    }
    fn u64(&mut self) -> Parsed<u64> {
        u64::try_from(self.uint()?).map_err(|_| Code::FrameSyntax)
    }
    fn u32(&mut self) -> Parsed<u32> {
        u32::try_from(self.uint()?).map_err(|_| Code::FrameSyntax)
    }
    fn option_u64(&mut self) -> Parsed<Option<u64>> {
        if self.peek() == Some(b'n') {
            self.lit(b"null")?;
            Ok(None)
        } else {
            Ok(Some(self.u64()?))
        }
    }
    fn string(&mut self) -> Parsed<&'a [u8]> {
        self.lit(b"\"")?;
        let start = self.at;
        loop {
            match self.peek() {
                Some(b'"') => {
                    let s = &self.raw[start..self.at];
                    self.at += 1;
                    return Ok(s);
                }
                Some(b'\\' | 0..=31) => return Err(Code::FrameSyntax),
                Some(_) => self.at += 1,
                None => return Err(Code::FrameSyntax),
            }
        }
    }
    fn label(&mut self, want: &[u8]) -> Parsed<()> {
        if self.string()? == want {
            Ok(())
        } else {
            Err(Code::Protocol)
        }
    }
    fn bits(&mut self) -> Parsed<u64> {
        let raw = self.string()?;
        if raw.len() != 16 {
            return Err(Code::FrameSyntax);
        }
        let mut bits = 0u64;
        for &b in raw {
            let d = match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                _ => return Err(Code::FrameSyntax),
            };
            bits = (bits << 4) | u64::from(d);
        }
        Ok(bits)
    }
    fn float(&mut self) -> Parsed<f64> {
        let start = self.at;
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.at += 1;
                if self.digit() {
                    return Err(Code::FrameSyntax);
                }
            }
            Some(b'1'..=b'9') => {
                while self.digit() {
                    self.at += 1;
                }
            }
            _ => return Err(Code::FrameSyntax),
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            let a = self.at;
            while self.digit() {
                self.at += 1;
            }
            if self.at == a {
                return Err(Code::FrameSyntax);
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            let a = self.at;
            while self.digit() {
                self.at += 1;
            }
            if self.at == a {
                return Err(Code::FrameSyntax);
            }
        }
        let value = std::str::from_utf8(&self.raw[start..self.at])
            .map_err(|_| Code::FrameSyntax)?
            .parse::<f64>()
            .map_err(|_| Code::Value)?;
        if !value.is_finite() {
            return Err(Code::Value);
        }
        Ok(value)
    }
    fn finite_bits(&mut self, bits: u64) -> Parsed<()> {
        let value = self.float()?;
        if value.to_bits() != bits {
            return Err(Code::Value);
        }
        Ok(())
    }
    fn owner_pair(&mut self) -> Parsed<()> {
        self.lit(b"[[")?;
        self.u32()?;
        self.lit(b",")?;
        self.u64()?;
        self.lit(b"],[")?;
        self.u32()?;
        self.lit(b",")?;
        self.u64()?;
        self.lit(b"]]")
    }
    fn floats(&mut self, keys: &[&[u8]]) -> Parsed<()> {
        for &k in keys {
            self.lit(k)?;
            self.float()?;
        }
        Ok(())
    }
    fn done(&self) -> Parsed<()> {
        if self.at == self.raw.len() {
            Ok(())
        } else {
            Err(Code::FrameSyntax)
        }
    }
}
fn protocol(ok: bool) -> Parsed<()> {
    if ok { Ok(()) } else { Err(Code::Protocol) }
}
fn actual_unit(index: u64, nodes: u64) -> Unit {
    if index < nodes {
        Unit::Volt
    } else {
        Unit::Ampere
    }
}
fn unit(p: &mut Parser<'_>) -> Parsed<Unit> {
    match p.string()? {
        b"V" => Ok(Unit::Volt),
        b"A" => Ok(Unit::Ampere),
        _ => Err(Code::Protocol),
    }
}
fn policy(p: &mut Parser<'_>) -> Parsed<()> {
    p.lit(b",\"policy\":{\"direction_profile\":")?;
    match p.string()? {
        b"exact-original-defect-refinement" | b"exact-original-projected-defect-refinement" => (),
        _ => return Err(Code::Protocol),
    }
    p.lit(b",\"restart\":")?;
    p.u64()?;
    p.lit(b",\"max_iterations\":")?;
    p.u64()?;
    p.floats(&[
        b",\"relative_tolerance\":",
        b",\"absolute_tolerance\":",
        b",\"orthogonality_tolerance\":",
        b",\"breakdown_tolerance\":",
        b",\"pivot_tolerance\":",
        b",\"absolute_a\":",
        b",\"absolute_v\":",
        b",\"scale_a\":",
        b",\"scale_v\":",
        b",\"initial_damping\":",
        b",\"minimum_damping\":",
    ])?;
    p.lit(b",\"max_accepted_iterations\":")?;
    p.u64()?;
    p.lit(b",\"max_backtracks_per_direction\":")?;
    p.u64()?;
    p.lit(b"}")
}
fn nonlinear(p: &mut Parser<'_>) -> Parsed<()> {
    p.lit(b",\"nonlinear\":{\"directions_issued\":")?;
    p.u64()?;
    for k in [
        b",\"directions_completed\":".as_slice(),
        b",\"trials_issued\":",
        b",\"trials_completed\":",
        b",\"accepted_iterations\":",
        b",\"rejected_trials\":",
    ] {
        p.lit(k)?;
        p.u64()?;
    }
    p.lit(b"},\"selection\":{\"prepaid\":")?;
    p.uint()?;
    p.lit(b",\"authorized\":")?;
    p.uint()?;
    p.lit(b",\"unused\":")?;
    p.u64()?;
    p.lit(b",\"actions\":")?;
    p.uint()?;
    p.lit(b",\"refills\":")?;
    p.uint()?;
    p.lit(b",\"barriers\":")?;
    p.uint()?;
    p.lit(b"}")
}
fn physical(p: &mut Parser<'_>, method: &[u8], diode_devices: u64) -> Parsed<()> {
    p.floats(&[
        b",\"physical\":{\"max_kcl_a\":",
        b",\"max_kcl_relative\":",
        b",\"max_voltage_source_relative\":",
        b",\"max_storage_relative\":",
        b",\"source_delivered_w\":",
        b",\"resistor_absorbed_w\":",
        b",\"capacitor_absorbed_w\":",
        b",\"inductor_absorbed_w\":",
        b",\"power_balance_w\":",
        b",\"capacitor_stored_j\":",
        b",\"inductor_stored_j\":",
    ])?;
    p.lit(b",\"energy\":")?;
    if p.peek() == Some(b'n') {
        p.lit(b"null")?;
        protocol(method == b"initial")?;
    } else {
        p.lit(b"{\"kind\":")?;
        let kind = p.string()?;
        protocol(kind == method)?;
        p.floats(&[
            b",\"source_work_j\":",
            b",\"resistor_work_j\":",
            b",\"capacitor_change_j\":",
            b",\"inductor_change_j\":",
        ])?;
        match kind {
            b"be" => p.floats(&[
                b",\"capacitor_be_damping_j\":",
                b",\"inductor_be_damping_j\":",
            ])?,
            b"bdf2-fixed" => p.floats(&[
                b",\"capacitor_discrete_defect_j\":",
                b",\"inductor_discrete_defect_j\":",
                b",\"capacitor_g_change_j\":",
                b",\"inductor_g_change_j\":",
                b",\"capacitor_g_dissipation_j\":",
                b",\"inductor_g_dissipation_j\":",
            ])?,
            b"bdf2-variable" => p.floats(&[
                b",\"capacitor_discrete_defect_j\":",
                b",\"inductor_discrete_defect_j\":",
            ])?,
            _ => return Err(Code::Protocol),
        }
        p.floats(&[
            b",\"energy_balance_j\":",
            b",\"reciprocal_mismatch_bound\":",
            b",\"max_storage_energy_defect_j\":",
        ])?;
        if kind == b"bdf2-fixed" {
            p.floats(&[b",\"max_g_identity_defect_j\":"])?;
        }
        p.floats(&[b",\"energy_allowance_j\":"])?;
        p.lit(b"}")?;
    }
    let present = p.starts(b",\"diode\":");
    protocol(present == (diode_devices != 0))?;
    if present {
        p.lit(b",\"diode\":{\"device_count\":")?;
        protocol(p.u64()? == diode_devices)?;
        p.lit(b",\"absorbed_w\":")?;
        p.nonnegative()?;
        p.lit(b",\"interval_work_j\":")?;
        let null = p.peek() == Some(b'n');
        protocol(null == (method == b"initial"))?;
        if null {
            p.lit(b"null")?;
        } else {
            p.nonnegative()?;
        }
        p.lit(b"}")?;
    }
    p.lit(b"}")
}
#[derive(Clone, Copy)]
struct Active {
    time_bits: u64,
    selected: Option<u64>,
}
#[derive(Clone, Copy)]
pub struct NativePhysicsSeriesDecoderV1 {
    index: u64,
    header: Option<NativePhysicsSeriesHeaderV1>,
    progress: NativePhysicsSeriesDecodeProgressV1,
    active: Option<Active>,
    last_time: Option<u64>,
}
impl NativePhysicsSeriesDecoderV1 {
    pub fn new(index: u64) -> Self {
        Self {
            index,
            header: None,
            progress: NativePhysicsSeriesDecodeProgressV1::default(),
            active: None,
            last_time: None,
        }
    }
    pub fn progress(&self) -> NativePhysicsSeriesDecodeProgressV1 {
        self.progress
    }
    fn error(&self, code: Code) -> NativePhysicsSeriesErrorV1 {
        NativePhysicsSeriesErrorV1 {
            code,
            offset: self.progress.frame_bytes,
        }
    }
    pub fn finish(&self) -> SeriesResult<()> {
        if self.progress.ended && self.active.is_none() {
            Ok(())
        } else {
            Err(self.error(Code::Incomplete))
        }
    }
    fn validated_body<'a>(&self, line: &'a [u8]) -> SeriesResult<&'a [u8]> {
        if line.is_empty()
            || line.len() > NATIVE_PHYSICS_SERIES_FRAME_BYTES_V1
            || line.last() != Some(&b'\n')
            || line[..line.len() - 1].contains(&b'\n')
        {
            return Err(self.error(Code::FrameExtent));
        }
        if self.progress.ended {
            return Err(self.error(Code::Protocol));
        }
        let body = &line[..line.len() - 1];
        std::str::from_utf8(body).map_err(|_| self.error(Code::FrameSyntax))?;
        Ok(body)
    }
    fn decode_validated<E: DecodeExtension>(
        &mut self,
        body: &[u8],
        length: u64,
        extension: E,
    ) -> SeriesResult<Option<Event>> {
        // Used only on an unpublished candidate. Capture the genuine
        // rejected-frame offset before mutating that candidate.
        let offset = self.progress.frame_bytes;
        let failure = |code| NativePhysicsSeriesErrorV1 { code, offset };
        let event = self.decode(body, length, extension).map_err(failure)?;
        self.progress.frame_bytes = offset
            .checked_add(length)
            .ok_or_else(|| failure(Code::Protocol))?;
        self.progress.frames = self
            .progress
            .frames
            .checked_add(1)
            .ok_or_else(|| failure(Code::Protocol))?;
        Ok(event)
    }
    pub fn consume_frame(&mut self, line: &[u8]) -> SeriesResult<Option<Event>> {
        let body = self.validated_body(line)?;
        let mut candidate = *self;
        let event = candidate.decode_validated(body, line.len() as u64, StrictSchema)?;
        *self = candidate;
        Ok(event)
    }
    // The preview already holds its own candidate for actual point/header
    // admission; do not create a second decoder copy inside that candidate.
    pub(crate) fn consume_prepared(&mut self, line: &[u8]) -> SeriesResult<Option<Event>> {
        let body = self.validated_body(line)?;
        self.decode_validated(body, line.len() as u64, StrictSchema)
    }
    fn decode<E: DecodeExtension>(
        &mut self,
        body: &[u8],
        length: u64,
        mut extension: E,
    ) -> Parsed<Option<Event>> {
        let mut p = Parser::new(body);
        p.lit(b"{\"schema\":")?;
        if E::RECORDED {
            let schema = match p.u64()? {
                2 => Schema::StrictV2,
                3 => Schema::RefinedV3,
                _ => return Err(Code::Protocol),
            };
            let state = extension.state();
            if let Some(prior) = state.schema {
                protocol(prior == schema)?;
            } else {
                state.schema = Some(schema);
            }
        } else {
            protocol(p.u64()? == 2)?;
        }
        p.lit(b",\"kind\":")?;
        let kind = p.string()?;
        let event = match kind {
            b"header" => Some(Event::Header(self.decode_header(&mut p, extension)?)),
            b"state_begin" => {
                self.decode_begin(&mut p, extension)?;
                None
            }
            b"physical_refinement" if E::RECORDED => {
                self.decode_refinement(&mut p, extension.state())?;
                None
            }
            b"observations" => {
                self.decode_observations(&mut p, extension)?;
                None
            }
            b"state_end" => Some(Event::Point(self.decode_state_end(&mut p, extension)?)),
            b"end" => Some(Event::End(self.decode_end(&mut p, length, extension)?)),
            _ => return Err(Code::Protocol),
        };
        p.lit(b"}")?;
        p.done()?;
        Ok(event)
    }
    fn decode_header<E: DecodeExtension>(
        &mut self,
        p: &mut Parser<'_>,
        mut extension: E,
    ) -> Parsed<NativePhysicsSeriesHeaderV1> {
        protocol(self.header.is_none())?;
        p.lit(b",\"scope\":")?;
        if E::RECORDED && extension.state().schema == Some(Schema::RefinedV3) {
            p.label(b"native-scheduled-discrete-refined-observations-v3")?;
        } else {
            p.label(b"native-scheduled-discrete-observations-v2")?;
        }
        p.lit(b",\"format\":")?;
        protocol(matches!(p.string()?, b"NVMNA001" | b"NVMNATEXT1"))?;
        p.lit(b",\"nodes\":")?;
        let nodes = p.u64()?;
        p.lit(b",\"devices\":")?;
        let devices = p.u64()?;
        p.lit(b",\"unknowns\":")?;
        let unknowns = p.u64()?;
        p.lit(b",\"targets\":")?;
        let targets = p.u64()?;
        p.lit(b",\"observe_start\":")?;
        let observe_start = p.u64()?;
        p.lit(b",\"observe_count\":")?;
        let observe_count = p.u64()?;
        let end = observe_start
            .checked_add(observe_count)
            .ok_or(Code::Protocol)?;
        protocol(
            nodes > 0
                && devices > 0
                && unknowns >= nodes
                && targets > 0
                && observe_count > 0
                && end <= unknowns,
        )?;
        p.lit(b",\"selection\":")?;
        match p.string()? {
            b"all" => protocol(observe_start == 0 && observe_count == unknowns)?,
            b"range" => {}
            _ => return Err(Code::Protocol),
        }
        if E::RECORDED && extension.state().schema == Some(Schema::RefinedV3) {
            p.lit(b",\"physical_refinement\":")?;
            p.label(b"one-full-strict-descent")?;
            extension.state().devices = devices;
        }
        let diode_devices = if p.starts(b",\"diode_devices\":") {
            p.lit(b",\"diode_devices\":")?;
            let count = p.u64()?;
            protocol(count > 0 && count <= devices)?;
            count
        } else {
            0
        };
        for key in [
            b",\"source_owner_ids\":".as_slice(),
            b",\"structure_owner_ids\":",
            b",\"plan_owner_ids\":",
        ] {
            p.lit(key)?;
            p.owner_pair()?;
        }
        policy(p)?;
        if self.index < observe_start || self.index >= end {
            return Err(Code::Selection);
        }
        let h = NativePhysicsSeriesHeaderV1 {
            nodes,
            diode_devices,
            unknowns,
            targets,
            observe_start,
            observe_count,
            index: self.index,
            unit: actual_unit(self.index, nodes),
        };
        self.header = Some(h);
        Ok(h)
    }
    fn decode_begin<E: DecodeExtension>(
        &mut self,
        p: &mut Parser<'_>,
        mut extension: E,
    ) -> Parsed<()> {
        let h = self.header.ok_or(Code::Protocol)?;
        protocol(self.active.is_none())?;
        p.lit(b",\"ordinal\":")?;
        let ordinal = p.u64()?;
        protocol(ordinal == self.progress.complete_prefix && ordinal < h.targets)?;
        p.lit(b",\"time_bits\":")?;
        let time_bits = p.bits()?;
        p.lit(b",\"time\":")?;
        p.finite_bits(time_bits)?;
        if let Some(last) = self.last_time {
            protocol(f64::from_bits(time_bits) > f64::from_bits(last))?;
        }
        p.lit(b",\"method_tag\":")?;
        let tag = p.u64()?;
        p.lit(b",\"method\":")?;
        let method = p.string()?;
        protocol(match (ordinal, tag, method) {
            (0, 0, b"initial") => true,
            (1, 1, b"be") => true,
            (n, 1, b"be") if n >= 2 => true,
            (n, 2, b"bdf2-fixed" | b"bdf2-variable") if n >= 2 => true,
            _ => false,
        })?;
        p.lit(b",\"lineage\":")?;
        protocol(p.u64()? == ordinal + 1)?;
        p.lit(b",\"predecessor\":")?;
        protocol(p.option_u64()? == if ordinal == 0 { None } else { Some(ordinal) })?;
        p.lit(b",\"older\":")?;
        protocol(p.option_u64()? == if tag == 2 { Some(ordinal - 1) } else { None })?;
        p.lit(b",\"observe_start\":")?;
        protocol(p.u64()? == h.observe_start)?;
        p.lit(b",\"observe_count\":")?;
        protocol(p.u64()? == h.observe_count)?;
        p.lit(b",\"sample\":")?;
        protocol(matches!(p.string()?, b"exact" | b"interpolated"))?;
        p.lit(b",\"disposition\":")?;
        let disposition = p.string()?;
        protocol(matches!(
            disposition,
            b"repinned-adequate" | b"moved-corrected"
        ))?;
        if E::RECORDED && extension.state().schema == Some(Schema::RefinedV3) {
            p.lit(b",\"repair_expected\":")?;
            let expected = parse_bool(p)?;
            protocol(!expected || (ordinal > 0 && disposition == b"moved-corrected"))?;
            let ext = extension.state();
            protocol(!ext.expected && ext.pending.is_none())?;
            ext.expected = expected;
        }
        nonlinear(p)?;
        physical(p, method, h.diode_devices)?;
        self.active = Some(Active {
            time_bits,
            selected: None,
        });
        self.progress.active_ordinal = Some(ordinal);
        self.progress.observations_in_active = 0;
        Ok(())
    }
    fn decode_observations<E: DecodeExtension>(
        &mut self,
        p: &mut Parser<'_>,
        mut extension: E,
    ) -> Parsed<()> {
        let h = self.header.ok_or(Code::Protocol)?;
        let active = self.active.as_mut().ok_or(Code::Protocol)?;
        if E::RECORDED && extension.state().schema == Some(Schema::RefinedV3) {
            let ext = extension.state();
            protocol(ext.expected == ext.pending.is_some())?;
        }
        p.lit(b",\"ordinal\":")?;
        protocol(Some(p.u64()?) == self.progress.active_ordinal)?;
        p.lit(b",\"first_index\":")?;
        let first = p.u64()?;
        protocol(first == h.observe_start + self.progress.observations_in_active)?;
        p.lit(b",\"count\":")?;
        let count = p.u64()?;
        protocol(
            count > 0 && count == (h.observe_count - self.progress.observations_in_active).min(32),
        )?;
        p.lit(b",\"values\":[")?;
        for i in 0..count {
            if p.peek() == Some(b']') {
                return Err(Code::Protocol);
            }
            if i > 0 {
                p.lit(b",")?;
            }
            p.lit(b"{\"index\":")?;
            let index = p.u64()?;
            protocol(index == first + i)?;
            p.lit(b",\"unit\":")?;
            protocol(unit(p)? == actual_unit(index, h.nodes))?;
            p.lit(b",\"bits\":")?;
            let bits = p.bits()?;
            p.lit(b",\"value\":")?;
            p.finite_bits(bits)?;
            p.lit(b"}")?;
            if index == self.index {
                protocol(active.selected.is_none())?;
                active.selected = Some(bits);
            }
        }
        if p.peek() == Some(b',') {
            return Err(if p.raw.get(p.at + 1) == Some(&b']') {
                Code::FrameSyntax
            } else {
                Code::Protocol
            });
        }
        p.lit(b"]")?;
        self.progress.observations_in_active += count;
        Ok(())
    }
    fn decode_state_end<E: DecodeExtension>(
        &mut self,
        p: &mut Parser<'_>,
        mut extension: E,
    ) -> Parsed<NativePhysicsSeriesPointV1> {
        let h = self.header.ok_or(Code::Protocol)?;
        let active = self.active.ok_or(Code::Protocol)?;
        p.lit(b",\"ordinal\":")?;
        let ordinal = p.u64()?;
        protocol(Some(ordinal) == self.progress.active_ordinal)?;
        p.lit(b",\"observe_count\":")?;
        protocol(
            p.u64()? == h.observe_count && self.progress.observations_in_active == h.observe_count,
        )?;
        let point = NativePhysicsSeriesPointV1 {
            ordinal,
            time_bits: active.time_bits,
            index: self.index,
            unit: h.unit,
            value_bits: active.selected.ok_or(Code::Protocol)?,
        };
        if E::RECORDED && extension.state().schema == Some(Schema::RefinedV3) {
            let ext = extension.state();
            protocol(ext.expected == ext.pending.is_some())?;
            if let Some(repair) = ext.pending.take() {
                ext.summary.completed_repairs = ext
                    .summary
                    .completed_repairs
                    .checked_add(1)
                    .ok_or(Code::Protocol)?;
                ext.summary.last = Some(repair);
            }
            ext.expected = false;
        }
        self.progress.complete_prefix += 1;
        self.progress.active_ordinal = None;
        self.progress.observations_in_active = 0;
        self.active = None;
        self.last_time = Some(active.time_bits);
        Ok(point)
    }
    fn decode_end<E: DecodeExtension>(
        &mut self,
        p: &mut Parser<'_>,
        length: u64,
        mut extension: E,
    ) -> Parsed<NativePhysicsSeriesEndV1> {
        let h = self.header.ok_or(Code::Protocol)?;
        protocol(self.active.is_none() && self.progress.complete_prefix == h.targets)?;
        p.lit(b",\"scope\":")?;
        if E::RECORDED && extension.state().schema == Some(Schema::RefinedV3) {
            p.label(b"native-scheduled-discrete-refined-observations-v3")?;
        } else {
            p.label(b"native-scheduled-discrete-observations-v2")?;
        }
        p.lit(b",\"accepted_prefix\":")?;
        let accepted_prefix = p.u64()?;
        p.lit(b",\"emitted_prefix\":")?;
        let emitted_prefix = p.u64()?;
        p.lit(b",\"response_before_end\":")?;
        let response_before_end = p.u64()?;
        p.lit(b",\"work_spent\":")?;
        let work_spent = p.uint()?;
        p.lit(b",\"payload_before_end\":")?;
        let payload_before_end = p.u64()?;
        p.lit(b",\"peak_resident_bytes\":")?;
        let peak_resident_bytes = p.u64()?;
        p.lit(b",\"limits\":{\"resident_bytes\":")?;
        let resident_bytes = p.u64()?;
        p.lit(b",\"work_credits\":")?;
        let work_credits = p.uint()?;
        p.lit(b",\"payload_bytes\":")?;
        let payload_bytes = p.u64()?;
        p.lit(b",\"metadata_bytes\":")?;
        let metadata_bytes = p.u64()?;
        p.lit(b",\"response_bytes\":")?;
        let response_bytes = p.u64()?;
        p.lit(b"}")?;
        p.lit(b",\"verified_external\":")?;
        protocol(!parse_bool(p)?)?;
        p.lit(b",\"lte\":")?;
        protocol(!parse_bool(p)?)?;
        p.lit(b",\"active_ordinal\":")?;
        protocol(p.option_u64()?.is_none())?;
        p.lit(b",\"state_begin_emitted\":")?;
        protocol(!parse_bool(p)?)?;
        p.lit(b",\"observations_emitted\":")?;
        protocol(p.u64()? == 0)?;
        if E::RECORDED && extension.state().schema == Some(Schema::RefinedV3) {
            p.lit(b",\"repair_expected\":")?;
            protocol(!parse_bool(p)?)?;
            p.lit(b",\"repair_emitted\":")?;
            protocol(!parse_bool(p)?)?;
            let ext = extension.state();
            protocol(!ext.expected && ext.pending.is_none())?;
        }
        protocol(
            accepted_prefix == h.targets
                && emitted_prefix == h.targets
                && response_before_end == self.progress.frame_bytes
                && payload_before_end >= response_before_end
                && response_before_end
                    .checked_add(length)
                    .is_some_and(|n| n <= response_bytes)
                && payload_before_end
                    .checked_add(length)
                    .is_some_and(|n| n <= payload_bytes)
                && work_spent <= work_credits
                && peak_resident_bytes <= resident_bytes,
        )?;
        self.progress.ended = true;
        Ok(NativePhysicsSeriesEndV1 {
            accepted_prefix,
            emitted_prefix,
            response_before_end,
            work_spent,
            payload_before_end,
            peak_resident_bytes,
            resident_bytes,
            work_credits,
            payload_bytes,
            metadata_bytes,
            response_bytes,
        })
    }
}

/// Bounded recorded decoder: common strict state and one fixed O(1)
/// extension. All successful frames use the same parser and event shape.
#[derive(Clone, Copy)]
pub struct NativePhysicsSeriesDecoderV2 {
    common: NativePhysicsSeriesDecoderV1,
    extension: RecordedExtension,
}
pub const NATIVE_PHYSICS_SERIES_DECODER_INLINE_BYTES_V2: usize =
    size_of::<NativePhysicsSeriesDecoderV2>();
impl NativePhysicsSeriesDecoderV2 {
    pub fn new(index: u64) -> Self {
        Self {
            common: NativePhysicsSeriesDecoderV1::new(index),
            extension: RecordedExtension::default(),
        }
    }
    pub fn progress(&self) -> NativePhysicsSeriesDecodeProgressV1 {
        self.common.progress()
    }
    pub fn finish(&self) -> SeriesResult<()> {
        self.common.finish()
    }
    pub fn schema(&self) -> Option<NativePhysicsRecordedSchemaV2> {
        self.extension.schema
    }
    pub fn refinement_summary(&self) -> NativePhysicsRecordedRefinementSummaryV1 {
        self.extension.summary
    }
    pub fn consume_frame(&mut self, line: &[u8]) -> SeriesResult<Option<Event>> {
        let body = self.common.validated_body(line)?;
        let mut candidate = *self;
        let event =
            candidate
                .common
                .decode_validated(body, line.len() as u64, &mut candidate.extension)?;
        *self = candidate;
        Ok(event)
    }
    pub(crate) fn consume_prepared(&mut self, line: &[u8]) -> SeriesResult<Option<Event>> {
        let body = self.common.validated_body(line)?;
        self.common
            .decode_validated(body, line.len() as u64, &mut self.extension)
    }
}

fn recorded_owner(p: &mut Parser<'_>) -> Parsed<NativePhysicsRecordedOwnerV1> {
    p.lit(b"[")?;
    let slot = p.u32()?;
    p.lit(b",")?;
    let generation = p.u64()?;
    p.lit(b"]")?;
    protocol(generation > 0)?;
    Ok(NativePhysicsRecordedOwnerV1 { slot, generation })
}
#[derive(Clone, Copy)]
struct RecordedWork {
    prepaid: u128,
    authorized: u128,
    unused: u64,
    actions: u128,
    refills: u128,
    barriers: u128,
}
fn recorded_work(p: &mut Parser<'_>) -> Parsed<RecordedWork> {
    p.lit(b"{\"prepaid\":")?;
    let prepaid = p.uint()?;
    p.lit(b",\"authorized\":")?;
    let authorized = p.uint()?;
    p.lit(b",\"unused\":")?;
    let unused = p.u64()?;
    p.lit(b",\"actions\":")?;
    let actions = p.uint()?;
    p.lit(b",\"refills\":")?;
    let refills = p.uint()?;
    p.lit(b",\"barriers\":")?;
    let barriers = p.uint()?;
    p.lit(b"}")?;
    protocol(authorized.checked_add(u128::from(unused)) == Some(prepaid))?;
    Ok(RecordedWork {
        prepaid,
        authorized,
        unused,
        actions,
        refills,
        barriers,
    })
}
fn recorded_counts(p: &mut Parser<'_>) -> Parsed<()> {
    recorded_counts_completed(p).map(|_| ())
}
fn recorded_counts_completed(p: &mut Parser<'_>) -> Parsed<u64> {
    p.lit(b"{\"directions_issued\":")?;
    let directions_issued = p.u64()?;
    p.lit(b",\"directions_completed\":")?;
    let directions_completed = p.u64()?;
    p.lit(b",\"trials_issued\":")?;
    let trials_issued = p.u64()?;
    p.lit(b",\"trials_completed\":")?;
    let trials_completed = p.u64()?;
    p.lit(b",\"accepted_iterations\":")?;
    let accepted = p.u64()?;
    p.lit(b",\"rejected_trials\":")?;
    let rejected = p.u64()?;
    p.lit(b"}")?;
    protocol(
        directions_completed <= directions_issued
            && trials_completed <= trials_issued
            && accepted
                .checked_add(rejected)
                .is_some_and(|n| n <= trials_completed),
    )?;
    Ok(directions_completed)
}
fn recorded_finite(bits: u64) -> Parsed<f64> {
    let value = f64::from_bits(bits);
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Code::Value)
    }
}
fn recorded_bounds_pair(p: &mut Parser<'_>) -> Parsed<[f64; 2]> {
    p.lit(b"[")?;
    let a = recorded_finite(p.bits()?)?;
    p.lit(b",")?;
    let b = recorded_finite(p.bits()?)?;
    p.lit(b"]")?;
    protocol(a >= 0. && b >= 0.)?;
    Ok([a, b])
}
impl NativePhysicsSeriesDecoderV1 {
    fn decode_refinement(&self, p: &mut Parser<'_>, ext: &mut RecordedExtension) -> Parsed<()> {
        let h = self.header.ok_or(Code::Protocol)?;
        let active = self.active.ok_or(Code::Protocol)?;
        protocol(
            ext.schema == Some(Schema::RefinedV3)
                && ext.expected
                && ext.pending.is_none()
                && self.progress.observations_in_active == 0,
        )?;
        p.lit(b",\"ordinal\":")?;
        let ordinal = p.u64()?;
        protocol(ordinal > 0 && Some(ordinal) == self.progress.active_ordinal)?;
        p.lit(b",\"first_x_owner\":")?;
        let first_x_owner = recorded_owner(p)?;
        p.lit(b",\"final_x_owner\":")?;
        let final_x_owner = recorded_owner(p)?;
        protocol(first_x_owner != final_x_owner)?;
        p.lit(b",\"witness\":{\"record\":")?;
        let record = p.u64()?;
        p.lit(b",\"branch_row\":")?;
        let branch_row = p.u64()?;
        protocol(record < ext.devices && branch_row >= h.nodes && branch_row < h.unknowns)?;
        p.lit(b",\"signed_lower_bits\":")?;
        let signed_lower_bits = p.bits()?;
        let lo = recorded_finite(signed_lower_bits)?;
        p.lit(b",\"signed_upper_bits\":")?;
        let signed_upper_bits = p.bits()?;
        let hi = recorded_finite(signed_upper_bits)?;
        p.lit(b",\"defect_upper_bits\":")?;
        let defect_upper_bits = p.bits()?;
        let defect = recorded_finite(defect_upper_bits)?;
        p.lit(b",\"local_scale_bits\":")?;
        let local_scale_bits = p.bits()?;
        let scale = recorded_finite(local_scale_bits)?;
        p.lit(b",\"threshold_bits\":")?;
        let threshold_bits = p.bits()?;
        let threshold = recorded_finite(threshold_bits)?;
        protocol(
            lo <= hi
                && defect >= 0.
                && defect_upper_bits == lo.abs().max(hi.abs()).to_bits()
                && scale > 0.
                && threshold >= 0.
                && defect > threshold,
        )?;
        p.lit(b"},\"first_audit\":{\"stage\":")?;
        p.label(b"Device")?;
        p.lit(b",\"index\":")?;
        protocol(p.option_u64()? == Some(record))?;
        p.lit(b",\"lengths\":[")?;
        p.u64()?;
        p.lit(b",")?;
        p.u64()?;
        p.lit(b"],\"requested_bytes\":[")?;
        p.uint()?;
        p.lit(b",")?;
        p.uint()?;
        p.lit(b"],\"actual_capacity_bytes\":[")?;
        p.option_u64()?;
        p.lit(b",")?;
        p.option_u64()?;
        p.lit(b"],\"work\":")?;
        recorded_work(p)?;
        p.lit(b"},\"first_counts\":")?;
        recorded_counts(p)?;
        p.lit(b",\"eligibility_work\":")?;
        let eligibility = recorded_work(p)?;
        protocol(
            eligibility.prepaid == 64
                && eligibility.authorized == 64
                && eligibility.unused == 0
                && eligibility.actions == 1
                && eligibility.refills == 1
                && eligibility.barriers == 1,
        )?;
        p.lit(b",\"repair_direction_issued\":")?;
        protocol(parse_bool(p)?)?;
        p.lit(b",\"decision\":{\"checked_rows\":")?;
        protocol(p.u64()? == h.unknowns)?;
        p.lit(b",\"outcome\":")?;
        p.label(b"WithinRepresentedTolerance")?;
        p.lit(b",\"bounds\":{\"old_lower_bits\":")?;
        let old_lower = recorded_bounds_pair(p)?;
        p.lit(b",\"old_upper_bits\":")?;
        let old_upper = recorded_bounds_pair(p)?;
        p.lit(b",\"new_lower_bits\":")?;
        let new_lower = recorded_bounds_pair(p)?;
        p.lit(b",\"new_upper_bits\":")?;
        let new_upper = recorded_bounds_pair(p)?;
        protocol(
            old_lower.into_iter().zip(old_upper).all(|(a, b)| a <= b)
                && new_lower.into_iter().zip(new_upper).all(|(a, b)| a <= b),
        )?;
        p.lit(b"},\"work\":")?;
        recorded_work(p)?;
        p.lit(b"},\"decision_within\":")?;
        protocol(parse_bool(p)?)?;
        p.lit(b",\"decision_strict_descent\":")?;
        protocol(parse_bool(p)?)?;
        ext.pending = Some(NativePhysicsRecordedRepairV1 {
            ordinal,
            time_bits: active.time_bits,
            record,
            branch_row,
            signed_lower_bits,
            signed_upper_bits,
            defect_upper_bits,
            local_scale_bits,
            threshold_bits,
            first_x_owner,
            final_x_owner,
            eligibility_authorized: u64::try_from(eligibility.authorized)
                .map_err(|_| Code::Protocol)?,
        });
        Ok(())
    }
}

fn parse_bool(p: &mut Parser<'_>) -> Parsed<bool> {
    match p.peek() {
        Some(b't') => {
            p.lit(b"true")?;
            Ok(true)
        }
        Some(b'f') => {
            p.lit(b"false")?;
            Ok(false)
        }
        _ => Err(Code::FrameSyntax),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsSeriesOptionsV1 {
    pub index: u64,
    pub input_bytes: u64,
    pub output_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsSeriesReceiptV1 {
    pub decoded: NativePhysicsSeriesDecodeProgressV1,
    pub received_bytes: u64,
    pub projected_bytes: u64,
    pub projected_complete_prefix: u64,
    pub header_emitted: bool,
    pub end_emitted: bool,
}
#[derive(Debug, PartialEq)]
pub struct NativePhysicsSeriesRunV1 {
    pub native:
        Option<Result<NativePhysicsObservationRunReceiptV2, NativePhysicsObservationRunErrorV2>>,
    pub receipt: NativePhysicsSeriesReceiptV1,
    pub error: Option<NativePhysicsSeriesErrorV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsRefinedSeriesReceiptV2 {
    pub series: NativePhysicsSeriesReceiptV1,
    pub refinement: NativePhysicsRecordedRefinementSummaryV1,
}
#[derive(Debug, PartialEq)]
pub struct NativePhysicsRefinedSeriesRunV2 {
    pub native: Option<
        Result<
            NativePhysicsRefinedObservationRunReceiptV3,
            NativePhysicsRefinedObservationRunErrorV3,
        >,
    >,
    pub receipt: NativePhysicsRefinedSeriesReceiptV2,
    pub error: Option<NativePhysicsSeriesErrorV1>,
}
struct SeriesProjectionLineV1 {
    raw: [u8; NATIVE_PHYSICS_SERIES_PROJECTION_BYTES_V1],
    len: usize,
}
impl SeriesProjectionLineV1 {
    fn new() -> Self {
        Self {
            raw: [0; NATIVE_PHYSICS_SERIES_PROJECTION_BYTES_V1],
            len: 0,
        }
    }
    fn bytes(&self) -> &[u8] {
        &self.raw[..self.len]
    }
}
impl fmt::Write for SeriesProjectionLineV1 {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self
            .len
            .checked_add(text.len())
            .filter(|n| *n <= self.raw.len())
            .ok_or(fmt::Error)?;
        self.raw[self.len..end].copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SeriesProjectionKindV1 {
    Header,
    Point,
    End,
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SeriesTestPointV1 {
    BeforeRawCopy {
        len: u64,
        received_bytes: u64,
        committed_bytes: u64,
    },
    BeforeProjectionAuthorization {
        kind: SeriesProjectionKindV1,
        bytes: u64,
        projected_bytes: u64,
        complete_prefix: u64,
    },
}
#[cfg(test)]
type SeriesHook = Box<dyn FnMut(SeriesTestPointV1)>;
#[cfg(test)]
thread_local! {static SERIES_HOOK:std::cell::RefCell<Option<SeriesHook>>=std::cell::RefCell::new(None);}
#[cfg(test)]
fn with_series_test_hook<T>(
    hook: impl FnMut(SeriesTestPointV1) + 'static,
    run: impl FnOnce() -> T,
) -> T {
    struct Restore(Option<SeriesHook>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SERIES_HOOK.with(|slot| {
                slot.replace(self.0.take());
            });
        }
    }
    let _restore = Restore(SERIES_HOOK.with(|slot| slot.replace(Some(Box::new(hook)))));
    run()
}
#[cfg(test)]
fn series_checkpoint(point: SeriesTestPointV1) {
    SERIES_HOOK.with(|slot| {
        if let Some(hook) = slot.borrow_mut().as_mut() {
            hook(point);
        }
    });
}

// Static live producer lanes. The strict sink retains its original
// decoder and native receipt types; only the refined lane borrows actual
// recorded point metadata from the same unpublished decode candidate.
trait LiveSeriesDecoder: Copy + 'static {
    const REFINED: bool;
    type NativeReceipt;
    type PointMetadata<'a>
    where
        Self: 'a;
    fn new(index: u64) -> Self;
    fn progress(&self) -> NativePhysicsSeriesDecodeProgressV1;
    fn header_value(&self) -> Option<NativePhysicsSeriesHeaderV1>;
    fn consume_prepared(&mut self, line: &[u8]) -> SeriesResult<Option<Event>>;
    fn live_header_valid(&self) -> bool;
    fn point_metadata(&self, ordinal: u64) -> Self::PointMetadata<'_>;
    fn format_header(
        line: &mut SeriesProjectionLineV1,
        h: &NativePhysicsSeriesHeaderV1,
    ) -> fmt::Result;
    fn format_point(
        line: &mut SeriesProjectionLineV1,
        p: &NativePhysicsSeriesPointV1,
        meta: &Self::PointMetadata<'_>,
    ) -> fmt::Result;
    fn format_end(
        line: &mut SeriesProjectionLineV1,
        sink: &SeriesSink<'_, Self>,
        native: &Self::NativeReceipt,
    ) -> fmt::Result;
    fn match_native(
        sink: &SeriesSink<'_, Self>,
        native: &Self::NativeReceipt,
        options: NativePhysicsObservationOptionsV2,
    ) -> bool;
}
// One versioned formatting grammar. Only the explicit refined expansion
// supplies its extra fields; old schema1 writes the exact prior bytes.
macro_rules! live_format_methods {
    ($schema:literal,$scope:literal,$extra_header:literal; [$($summary:ident)?]) => {
        fn format_header(line:&mut SeriesProjectionLineV1,h:&NativePhysicsSeriesHeaderV1)->fmt::Result {
            write!(line,concat!("{{\"schema\":",$schema,",\"kind\":\"series_header\",\"scope\":\"",$scope,"\"",$extra_header,",\"index\":{},\"unit\":\"{}\",\"targets\":{},\"observe_start\":{},\"observe_count\":{}"),
                h.index,h.unit.label(),h.targets,h.observe_start,h.observe_count)?;
            if h.diode_devices != 0 {
                write!(line,",\"diode_devices\":{},\"physical_scope\":\"selected-va-only\"",h.diode_devices)?;
            }
            line.write_str("}\n")
        }
        fn format_point(line:&mut SeriesProjectionLineV1,p:&NativePhysicsSeriesPointV1,_meta:&Self::PointMetadata<'_>)->fmt::Result {
            write!(line,concat!("{{\"schema\":",$schema,",\"kind\":\"point\",\"ordinal\":{},\"time_bits\":\"{:016x}\",\"time\":{:.17e},\"index\":{},\"unit\":\"{}\",\"value_bits\":\"{:016x}\",\"value\":{:.17e}"),
                p.ordinal,p.time_bits,f64::from_bits(p.time_bits),p.index,p.unit.label(),p.value_bits,f64::from_bits(p.value_bits))?;
            $(let $summary = _meta; format_refinement_point(line, *$summary)?;)?
            line.write_str("}\n")
        }
        fn format_end(line:&mut SeriesProjectionLineV1,sink:&SeriesSink<'_,Self>,native:&Self::NativeReceipt)->fmt::Result {
            let decoded = sink.decoder.progress();
            write!(line,concat!("{{\"schema\":",$schema,",\"kind\":\"series_end\",\"scope\":\"",$scope,"\",\"complete_prefix\":{},\"accepted_prefix\":{},\"producer_emitted_prefix\":{},\"producer_response_bytes\":{},\"consumer_received_bytes\":{},\"consumer_committed_bytes\":{},\"projected_before_end\":{}"),
                decoded.complete_prefix,native.progress.accepted_prefix,native.progress.emitted_prefix,native.progress.response_bytes,
                sink.received_bytes,decoded.frame_bytes,sink.projected_bytes)?;
            $(let $summary = sink.decoder.refinement_summary(); write!(line,",\"completed_repairs\":{}", $summary.completed_repairs)?;)?
            line.write_str("}\n")
        }
    };
}
fn format_refinement_point(
    line: &mut SeriesProjectionLineV1,
    meta: Option<&NativePhysicsRecordedRepairV1>,
) -> fmt::Result {
    line.write_str(",\"physical_refinement\":")?;
    if let Some(r) = meta {
        write!(
            line,
            r#"{{"record":{},"branch_row":{},"signed_lower_bits":"{:016x}","signed_upper_bits":"{:016x}","defect_upper_bits":"{:016x}","local_scale_bits":"{:016x}","threshold_bits":"{:016x}","first_x_owner":[{},{}],"final_x_owner":[{},{}],"eligibility_authorized":{}}}"#,
            r.record,
            r.branch_row,
            r.signed_lower_bits,
            r.signed_upper_bits,
            r.defect_upper_bits,
            r.local_scale_bits,
            r.threshold_bits,
            r.first_x_owner.slot,
            r.first_x_owner.generation,
            r.final_x_owner.slot,
            r.final_x_owner.generation,
            r.eligibility_authorized
        )
    } else {
        line.write_str("null")
    }
}
macro_rules! actual_receipt_matches {
    ($sink:ident,$native:ident,$options:ident) => {{
        let Some(end) = $sink.recorded_end else {
            return false;
        };
        let Some(h) = $sink.decoder.header_value() else {
            return false;
        };
        let decoded = $sink.decoder.progress();
        let p = $native.progress;
        let j = $native.job;
        $sink.decoder.finish().is_ok()
            && $sink.header_emitted
            && $sink.len == 0
            && !$sink.end_emitted
            && h.diode_devices == $native.diode_devices
            && decoded.complete_prefix == h.targets
            && p.accepted_prefix == h.targets
            && p.emitted_prefix == h.targets
            && $sink.projected_complete_prefix == h.targets
            && $sink.received_bytes == decoded.frame_bytes
            && p.response_bytes == decoded.frame_bytes
            && p.active_ordinal.is_none()
            && !p.state_begin_emitted
            && p.observations_emitted == 0
            && end.accepted_prefix == p.accepted_prefix
            && end.emitted_prefix == p.emitted_prefix
            && end.work_spent == j.work_spent
            && end.peak_resident_bytes == j.peak_resident_bytes
            && decoded
                .frame_bytes
                .checked_sub(end.response_before_end)
                .and_then(|n| end.payload_before_end.checked_add(n))
                == Some(j.payload_spent)
            && end.resident_bytes == $options.limits.resident_bytes
            && end.work_credits == $options.limits.work_credits
            && end.payload_bytes == $options.limits.payload_bytes
            && end.metadata_bytes == $options.slots.metadata_bytes
            && end.response_bytes == $options.response_bytes
    }};
}
impl LiveSeriesDecoder for NativePhysicsSeriesDecoderV1 {
    const REFINED: bool = false;
    type NativeReceipt = NativePhysicsObservationRunReceiptV2;
    type PointMetadata<'a> = ();
    fn new(index: u64) -> Self {
        Self::new(index)
    }
    fn progress(&self) -> NativePhysicsSeriesDecodeProgressV1 {
        self.progress()
    }
    fn header_value(&self) -> Option<NativePhysicsSeriesHeaderV1> {
        self.header
    }
    fn consume_prepared(&mut self, line: &[u8]) -> SeriesResult<Option<Event>> {
        self.consume_prepared(line)
    }
    fn live_header_valid(&self) -> bool {
        true
    }
    fn point_metadata(&self, _ordinal: u64) -> Self::PointMetadata<'_> {}
    live_format_methods!("1","native-workbench-selected-series-v1","";[]);
    fn match_native(
        sink: &SeriesSink<'_, Self>,
        native: &Self::NativeReceipt,
        options: NativePhysicsObservationOptionsV2,
    ) -> bool {
        actual_receipt_matches!(sink, native, options)
    }
}
impl LiveSeriesDecoder for NativePhysicsSeriesDecoderV2 {
    const REFINED: bool = true;
    type NativeReceipt = NativePhysicsRefinedObservationRunReceiptV3;
    type PointMetadata<'a> = Option<&'a NativePhysicsRecordedRepairV1>;
    fn new(index: u64) -> Self {
        Self::new(index)
    }
    fn progress(&self) -> NativePhysicsSeriesDecodeProgressV1 {
        self.progress()
    }
    fn header_value(&self) -> Option<NativePhysicsSeriesHeaderV1> {
        self.common.header
    }
    fn consume_prepared(&mut self, line: &[u8]) -> SeriesResult<Option<Event>> {
        self.consume_prepared(line)
    }
    fn live_header_valid(&self) -> bool {
        self.schema() == Some(Schema::RefinedV3)
    }
    fn point_metadata(&self, ordinal: u64) -> Self::PointMetadata<'_> {
        self.extension
            .summary
            .last
            .as_ref()
            .filter(|r| r.ordinal == ordinal)
    }
    live_format_methods!("2","native-workbench-selected-refined-series-v2",r#","raw_schema":3,"physical_refinement":"one-full-strict-descent""#;[summary]);
    fn match_native(
        sink: &SeriesSink<'_, Self>,
        native: &Self::NativeReceipt,
        options: NativePhysicsObservationOptionsV2,
    ) -> bool {
        let summary = sink.decoder.refinement_summary();
        !native.progress.repair_expected
            && !native.progress.repair_emitted
            && sink.decoder.live_header_valid()
            && summary.completed_repairs <= sink.projected_complete_prefix
            && (summary.completed_repairs > 0) == summary.last.is_some()
            && actual_receipt_matches!(sink, native, options)
    }
}

struct SeriesSink<'a, D: LiveSeriesDecoder> {
    series: NativePhysicsSeriesOptionsV1,
    writer: &'a mut dyn Write,
    cancel: &'a AtomicBool,
    decoder: D,
    line: [u8; NATIVE_PHYSICS_SERIES_FRAME_BYTES_V1],
    len: usize,
    received_bytes: u64,
    projected_bytes: u64,
    projected_complete_prefix: u64,
    header_emitted: bool,
    end_emitted: bool,
    recorded_end: Option<NativePhysicsSeriesEndV1>,
    error: Option<NativePhysicsSeriesErrorV1>,
}
type SeriesSinkV1<'a> = SeriesSink<'a, NativePhysicsSeriesDecoderV1>;
type RefinedSeriesSinkV2<'a> = SeriesSink<'a, NativePhysicsSeriesDecoderV2>;
pub const NATIVE_PHYSICS_SERIES_DECODER_INLINE_BYTES_V1: usize =
    size_of::<NativePhysicsSeriesDecoderV1>();
pub const NATIVE_PHYSICS_SERIES_SINK_INLINE_BYTES_V1: usize = size_of::<SeriesSinkV1<'static>>();
pub const NATIVE_PHYSICS_SERIES_RUN_INLINE_BYTES_V1: usize = size_of::<NativePhysicsSeriesRunV1>();
pub const NATIVE_PHYSICS_SERIES_PROJECTION_INLINE_BYTES_V1: usize =
    size_of::<SeriesProjectionLineV1>();
pub const NATIVE_PHYSICS_REFINED_SERIES_SINK_INLINE_BYTES_V2: usize =
    size_of::<RefinedSeriesSinkV2<'static>>();
pub const NATIVE_PHYSICS_REFINED_SERIES_RUN_INLINE_BYTES_V2: usize =
    size_of::<NativePhysicsRefinedSeriesRunV2>();

enum Projection<'a, D: LiveSeriesDecoder> {
    Header(NativePhysicsSeriesHeaderV1),
    Point(NativePhysicsSeriesPointV1, D::PointMetadata<'a>),
    End(&'a D::NativeReceipt),
}
impl<'a, D: LiveSeriesDecoder> SeriesSink<'a, D> {
    fn new(
        series: NativePhysicsSeriesOptionsV1,
        writer: &'a mut dyn Write,
        cancel: &'a AtomicBool,
    ) -> Self {
        Self {
            series,
            writer,
            cancel,
            decoder: D::new(series.index),
            line: [0; NATIVE_PHYSICS_SERIES_FRAME_BYTES_V1],
            len: 0,
            received_bytes: 0,
            projected_bytes: 0,
            projected_complete_prefix: 0,
            header_emitted: false,
            end_emitted: false,
            recorded_end: None,
            error: None,
        }
    }
    fn receipt(&self) -> NativePhysicsSeriesReceiptV1 {
        NativePhysicsSeriesReceiptV1 {
            decoded: self.decoder.progress(),
            received_bytes: self.received_bytes,
            projected_bytes: self.projected_bytes,
            projected_complete_prefix: self.projected_complete_prefix,
            header_emitted: self.header_emitted,
            end_emitted: self.end_emitted,
        }
    }
    fn first_error(&self) -> Option<NativePhysicsSeriesErrorV1> {
        self.error
    }
    fn refuse(&mut self, code: Code) -> io::Error {
        self.error.get_or_insert(NativePhysicsSeriesErrorV1 {
            code,
            offset: self.decoder.progress().frame_bytes,
        });
        io::Error::from(io::ErrorKind::Other)
    }
    fn cancelled(&mut self) -> io::Result<()> {
        if self.cancel.load(Ordering::Acquire) {
            Err(self.refuse(Code::Cancelled))
        } else {
            Ok(())
        }
    }
    fn project(&mut self, event: Projection<'_, D>) -> io::Result<()> {
        let mut line = SeriesProjectionLineV1::new();
        let formatted = match &event {
            Projection::Header(h) => D::format_header(&mut line, h),
            Projection::Point(p, meta) => D::format_point(&mut line, p, meta),
            Projection::End(native) => D::format_end(&mut line, self, native),
        };
        formatted.map_err(|_| self.refuse(Code::OutputLimit))?;
        let bytes = line.len as u64;
        #[cfg(test)]
        series_checkpoint(SeriesTestPointV1::BeforeProjectionAuthorization {
            kind: match &event {
                Projection::Header(_) => SeriesProjectionKindV1::Header,
                Projection::Point(..) => SeriesProjectionKindV1::Point,
                Projection::End(_) => SeriesProjectionKindV1::End,
            },
            bytes,
            projected_bytes: self.projected_bytes,
            complete_prefix: self.projected_complete_prefix,
        });
        self.cancelled()?;
        let next = self
            .projected_bytes
            .checked_add(bytes)
            .filter(|n| *n <= self.series.output_bytes)
            .ok_or_else(|| self.refuse(Code::OutputLimit))?;
        self.projected_bytes = next;
        self.writer
            .write_all(line.bytes())
            .and_then(|()| self.writer.flush())
            .map_err(|_| self.refuse(Code::OutputIo))?;
        // No fallible action follows actual successful downstream flush.
        match event {
            Projection::Header(_) => self.header_emitted = true,
            Projection::Point(..) => self.projected_complete_prefix += 1,
            Projection::End(_) => self.end_emitted = true,
        }
        Ok(())
    }
    fn match_native(
        &self,
        native: &D::NativeReceipt,
        options: NativePhysicsObservationOptionsV2,
    ) -> bool {
        D::match_native(self, native, options)
    }
}
impl<D: LiveSeriesDecoder> Write for SeriesSink<'_, D> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.is_empty() {
            return Ok(0);
        }
        if self.error.is_some() {
            return Err(io::Error::from(io::ErrorKind::Other));
        }
        #[cfg(test)]
        series_checkpoint(SeriesTestPointV1::BeforeRawCopy {
            len: bytes.len() as u64,
            received_bytes: self.received_bytes,
            committed_bytes: self.decoder.progress().frame_bytes,
        });
        self.cancelled()?;
        let count = u64::try_from(bytes.len()).map_err(|_| self.refuse(Code::InputLimit))?;
        let next = self
            .received_bytes
            .checked_add(count)
            .filter(|n| *n <= self.series.input_bytes)
            .ok_or_else(|| self.refuse(Code::InputLimit))?;
        let end = self
            .len
            .checked_add(bytes.len())
            .filter(|n| *n <= self.line.len())
            .ok_or_else(|| self.refuse(Code::FrameExtent))?;
        if (self.len > 0 && self.line[self.len - 1] == b'\n')
            || bytes[..bytes.len() - 1].contains(&b'\n')
        {
            return Err(self.refuse(Code::FrameExtent));
        }
        self.line[self.len..end].copy_from_slice(bytes);
        self.len = end;
        self.received_bytes = next;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.error.is_some() {
            return Err(io::Error::from(io::ErrorKind::Other));
        }
        self.cancelled()?;
        if self.len == 0 || self.line[self.len - 1] != b'\n' {
            return Err(self.refuse(Code::FrameExtent));
        }
        let mut candidate = self.decoder;
        let event = match candidate.consume_prepared(&self.line[..self.len]) {
            Ok(v) => v,
            Err(e) => {
                self.error = Some(e);
                return Err(io::Error::from(io::ErrorKind::Other));
            }
        };
        match event {
            Some(Event::Header(h)) => {
                if D::REFINED && !candidate.live_header_valid() {
                    return Err(self.refuse(Code::Protocol));
                }
                self.project(Projection::Header(h))?;
            }
            Some(Event::Point(p)) => {
                let meta = candidate.point_metadata(p.ordinal);
                self.project(Projection::Point(p, meta))?;
            }

            Some(Event::End(end)) => self.recorded_end = Some(end),
            None => {}
        }
        self.decoder = candidate;
        self.len = 0;
        Ok(())
    }
}
impl RefinedSeriesSinkV2<'_> {
    fn refined_receipt(&self) -> NativePhysicsRefinedSeriesReceiptV2 {
        NativePhysicsRefinedSeriesReceiptV2 {
            series: self.receipt(),
            refinement: self.decoder.refinement_summary(),
        }
    }
}
// Exactly one genuine host call; type-specialized direct result construction
// avoids forwarding a second wide producer receipt or error envelope.
macro_rules! run_live_series {
    ($path:ident,$native:ident,$series:ident,$writer:ident,$cancel:ident,$text:ident;
     $sink:ident,$run:ident,$receipt:ident,$binary_run:ident,$text_run:ident) => {{
        let mut sink = $sink::new($series, $writer, $cancel);
        if $series.input_bytes == 0 || $series.output_bytes == 0 {
            let _ = sink.refuse(Code::InvalidOptions);
            return $run {
                native: None,
                receipt: sink.$receipt(),
                error: sink.first_error(),
            };
        }
        // The sole source of numerical authority is the actual native host call.
        let actual = if $text {
            $text_run($path, $native, &mut sink, $cancel)
        } else {
            $binary_run($path, $native, &mut sink, $cancel)
        };
        if let Ok(receipt) = &actual
            && sink.error.is_none()
        {
            if sink.match_native(receipt, $native) {
                let _ = sink.project(Projection::End(receipt));
            } else {
                let _ = sink.refuse(Code::ReceiptMismatch);
            }
        }
        $run {
            native: Some(actual),
            receipt: sink.$receipt(),
            error: sink.first_error(),
        }
    }};
}

fn run_series(
    path: &Path,
    native: NativePhysicsObservationOptionsV2,
    series: NativePhysicsSeriesOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    text: bool,
) -> NativePhysicsSeriesRunV1 {
    run_live_series!(path,native,series,writer,cancel,text;SeriesSinkV1,NativePhysicsSeriesRunV1,receipt,run_native_physics_observation_v2,run_native_physics_text_observation_v2)
}
fn run_refined_series(
    path: &Path,
    native: NativePhysicsObservationOptionsV2,
    series: NativePhysicsSeriesOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
    text: bool,
) -> NativePhysicsRefinedSeriesRunV2 {
    run_live_series!(path,native,series,writer,cancel,text;RefinedSeriesSinkV2,NativePhysicsRefinedSeriesRunV2,refined_receipt,run_native_physics_refined_observation_v3,run_native_physics_text_refined_observation_v3)
}
pub fn run_native_physics_series_v1(
    path: &Path,
    native: NativePhysicsObservationOptionsV2,
    series: NativePhysicsSeriesOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> NativePhysicsSeriesRunV1 {
    run_series(path, native, series, writer, cancel, false)
}
pub fn run_native_physics_text_series_v1(
    path: &Path,
    native: NativePhysicsObservationOptionsV2,
    series: NativePhysicsSeriesOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> NativePhysicsSeriesRunV1 {
    run_series(path, native, series, writer, cancel, true)
}

pub fn run_native_physics_refined_series_v2(
    path: &Path,
    native: NativePhysicsObservationOptionsV2,
    series: NativePhysicsSeriesOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> NativePhysicsRefinedSeriesRunV2 {
    run_refined_series(path, native, series, writer, cancel, false)
}
pub fn run_native_physics_text_refined_series_v2(
    path: &Path,
    native: NativePhysicsObservationOptionsV2,
    series: NativePhysicsSeriesOptionsV1,
    writer: &mut dyn Write,
    cancel: &AtomicBool,
) -> NativePhysicsRefinedSeriesRunV2 {
    run_refined_series(path, native, series, writer, cancel, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn cancellation_at_actual_raw_copy_keeps_consumer_unchanged() {
        let cancel = Arc::new(AtomicBool::new(false));
        let trigger = Arc::clone(&cancel);
        let mut output = Vec::new();
        let mut sink = SeriesSinkV1::new(
            NativePhysicsSeriesOptionsV1 {
                index: 0,
                input_bytes: 4096,
                output_bytes: 1024,
            },
            &mut output,
            &cancel,
        );
        let before = sink.receipt();
        with_series_test_hook(
            move |point| {
                assert_eq!(
                    point,
                    SeriesTestPointV1::BeforeRawCopy {
                        len: 1,
                        received_bytes: 0,
                        committed_bytes: 0,
                    }
                );
                trigger.store(true, Ordering::Release);
            },
            || {
                assert!(sink.write(b"{").is_err());
            },
        );
        assert_eq!(
            sink.first_error(),
            Some(NativePhysicsSeriesErrorV1 {
                code: Code::Cancelled,
                offset: 0,
            })
        );
        assert_eq!(sink.receipt(), before);
        assert_eq!(sink.len, 0);
        assert_eq!(sink.line[0], 0);
        assert!(output.is_empty());
    }
}

// Explicit recorded schema-5 decoder; original recorded series APIs unchanged.
mod event_plan_recorded;
pub use event_plan_recorded::*;

mod timed_plan_recorded;
pub use timed_plan_recorded::*;
