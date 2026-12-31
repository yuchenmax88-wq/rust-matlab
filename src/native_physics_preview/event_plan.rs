//! Bounded schema-5 recorded preview over the published incremental decoder.
use super::{
    Bucket, NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1, NativePhysicsPreviewModeV1 as Mode, PlotSample,
};
use crate::native_physics_series::{
    NATIVE_PHYSICS_EVENT_PLAN_RECORDED_METADATA_ROLES_V1 as DECODER_ROLES,
    NativePhysicsEventPlanRecordedActionV1 as Action,
    NativePhysicsEventPlanRecordedConsumerStopV1 as Stop,
    NativePhysicsEventPlanRecordedConsumerV1 as Consumer,
    NativePhysicsEventPlanRecordedDecoderV1 as Decoder, NativePhysicsEventPlanRecordedEndV1 as End,
    NativePhysicsEventPlanRecordedErrorCodeV1 as DecoderCode,
    NativePhysicsEventPlanRecordedErrorV1 as DecoderError,
    NativePhysicsEventPlanRecordedEventV1 as Event,
    NativePhysicsEventPlanRecordedHeaderV1 as Header,
    NativePhysicsEventPlanRecordedOptionsV1 as DecoderOptions,
    NativePhysicsEventPlanRecordedOutcomeV1 as Outcome,
    NativePhysicsEventPlanRecordedPointV1 as Point,
    NativePhysicsEventPlanRecordedProgressV1 as DecodedProgress,
    NativePhysicsEventPlanRecordedRoleV1 as Role,
    NativePhysicsEventPlanRecordedStreamProgressV1 as StreamProgress,
};
use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsEventPlanPreviewOptionsV1 {
    pub index: u64,
    pub point_budget: u32,
    pub file_bytes: u64,
    pub input_bytes: u64,
    pub viewport_bytes: u64,
}
type Options = NativePhysicsEventPlanPreviewOptionsV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum NativePhysicsEventPlanPreviewStatusV1 {
    Reading = 0,
    CompleteRecorded = 1,
    StoppedRecorded = 2,
    ErrorRecorded = 3,
    Incomplete = 4,
    Invalid = 5,
    Cancelled = 6,
}
type Status = NativePhysicsEventPlanPreviewStatusV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum NativePhysicsEventPlanPreviewErrorCodeV1 {
    InvalidOptions = 1,
    InputLimit = 2,
    FrameExtent = 3,
    FrameSyntax = 4,
    Protocol = 5,
    Selection = 6,
    Value = 7,
    Incomplete = 8,
    Consumer = 9,
    Cancelled = 10,
    ViewportLimit = 11,
    Allocation = 12,
    FileExtent = 13,
}
type Code = NativePhysicsEventPlanPreviewErrorCodeV1;
impl From<DecoderCode> for Code {
    fn from(c: DecoderCode) -> Self {
        match c {
            DecoderCode::InvalidOptions => Self::InvalidOptions,
            DecoderCode::InputLimit => Self::InputLimit,
            DecoderCode::FrameExtent => Self::FrameExtent,
            DecoderCode::FrameSyntax => Self::FrameSyntax,
            DecoderCode::Protocol => Self::Protocol,
            DecoderCode::Selection => Self::Selection,
            DecoderCode::Value => Self::Value,
            DecoderCode::Incomplete => Self::Incomplete,
            DecoderCode::Consumer => Self::Consumer,
            DecoderCode::Cancelled => Self::Cancelled,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsEventPlanPreviewErrorV1 {
    pub code: Code,
    pub offset: u64,
}
type Error = NativePhysicsEventPlanPreviewErrorV1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsEventPlanPreviewProgressV1 {
    pub decoded: DecodedProgress,
    pub received_bytes: u64,
    pub delivered_events: u64,
    pub buffered_bytes: u64,
    pub finished: bool,
    pub retained_points: u32,
    pub capacity_bytes: u64,
    pub bin_shift: u8,
    pub mode: Mode,
    pub delivered_ordinary_points: u64,
    pub delivered_candidate_points: u64,
    pub delivered_event_points: u64,
    pub sampled_ordinary_points: u32,
    pub sampled_candidate_points: u32,
    pub sampled_event_points: u32,
}
type Progress = NativePhysicsEventPlanPreviewProgressV1;
impl PlotSample for Point {
    fn ordinal(self) -> u64 {
        self.state.ordinal
    }
    fn value_bits(self) -> u64 {
        self.value_bits
    }
}
fn class(p: Point) -> usize {
    match p.state.role {
        Role::Initial | Role::Midpoint | Role::Fine => 0,
        Role::RetainedMidpoint | Role::RetainedFine => 1,
        Role::Event => 2,
    }
}
fn bin(p: Point, shift: u8) -> u64 {
    if shift == 64 {
        0
    } else {
        p.state.ordinal >> shift
    }
}
const REPRESENTATIVES: usize = 12;
type ClassBucket = Bucket<Point, ()>;
struct Group {
    lanes: [Option<ClassBucket>; 3],
}
impl Group {
    fn new() -> Self {
        Self { lanes: [None; 3] }
    }
    fn push(&mut self, p: Point) {
        let lane = &mut self.lanes[class(p)];
        if let Some(b) = lane {
            b.push(p);
        } else {
            *lane = Some(Bucket::new((), p));
        }
    }
    fn sorted(&self) -> Samples {
        let mut out = Samples {
            points: [None; REPRESENTATIVES],
            len: 0,
            counts: [0; 3],
        };
        for lane in self.lanes.iter().flatten() {
            for p in lane.sorted() {
                out.points[out.len] = Some(p);
                out.len += 1;
            }
        }
        out.points[..out.len]
            .sort_unstable_by_key(|p| p.expect("populated representative").state.ordinal);
        let mut n = 0;
        for i in 0..out.len {
            let p = out.points[i].expect("populated representative");
            if n == 0
                || out.points[n - 1]
                    .expect("prior unique representative")
                    .state
                    .ordinal
                    != p.state.ordinal
            {
                out.points[n] = Some(p);
                n += 1;
                out.counts[class(p)] += 1;
            }
        }
        out.len = n;
        out
    }
}
struct Samples {
    points: [Option<Point>; REPRESENTATIVES],
    len: usize,
    counts: [u32; 3],
}
impl Samples {
    fn iter(&self) -> impl Iterator<Item = Point> + '_ {
        self.points[..self.len]
            .iter()
            .map(|v| v.expect("actual distinct representative"))
    }
}
struct Sampler {
    options: Options,
    points: Vec<Point>,
    requested: usize,
    capacity_bytes: u64,
    shift: u8,
    delivered: [u64; 3],
    seen: u64,
    sampled: [u32; 3],
    last_action: Option<Action>,
    failure: Option<Code>,
}
impl Sampler {
    fn new(options: Options) -> Self {
        Self {
            options,
            points: Vec::new(),
            requested: 0,
            capacity_bytes: 0,
            shift: 0,
            delivered: [0; 3],
            seen: 0,
            sampled: [0; 3],
            last_action: None,
            failure: None,
        }
    }
    fn admit_header(&mut self) -> Result<(), Code> {
        if self.requested != 0 {
            return Err(Code::Protocol);
        }
        let requested =
            usize::try_from(self.options.point_budget).map_err(|_| Code::ViewportLimit)?;
        let bytes = |n: usize| {
            n.checked_mul(size_of::<Point>())
                .and_then(|v| u64::try_from(v).ok())
                .filter(|&v| v <= self.options.viewport_bytes)
                .ok_or(Code::ViewportLimit)
        };
        bytes(requested)?;
        let mut points = Vec::<Point>::new();
        points
            .try_reserve_exact(requested)
            .map_err(|_| Code::Allocation)?;
        let capacity_bytes = bytes(points.capacity())?;
        if points.capacity() < requested {
            return Err(Code::ViewportLimit);
        }
        self.points = points;
        self.requested = requested;
        self.capacity_bytes = capacity_bytes;
        Ok(())
    }
    fn mode(&self) -> Mode {
        if self.requested == 0 {
            Mode::Unknown
        } else if self.points.len() as u64 == self.seen {
            Mode::Exact
        } else {
            Mode::Extrema
        }
    }
    // All read groups are partitioned by their new coarser ordinal bin.
    // Output representatives are a subset of the corresponding input group,
    // therefore writes can never run beyond the already-read prefix. The
    // vector's allocation and requested ceiling do not change.
    fn compact(&mut self) {
        let len = self.points.len();
        let mut read = 0;
        let mut write = 0;
        let mut counts = [0u32; 3];
        while read < len {
            let id = bin(self.points[read], self.shift);
            let mut group = Group::new();
            while read < len && bin(self.points[read], self.shift) == id {
                group.push(self.points[read]);
                read += 1;
            }
            let samples = group.sorted();
            for p in samples.iter() {
                self.points[write] = p;
                write += 1;
            }
            debug_assert!(write <= read);
            for (total, added) in counts.iter_mut().zip(samples.counts) {
                *total += added;
            }
        }
        self.points.truncate(write);
        self.sampled = counts;
    }
    fn admit_point(&mut self, point: Point) -> Result<(), Code> {
        let lane = class(point);
        if self.requested == 0
            || point.state.ordinal != self.seen
            || (point.state.committed != (lane != 1))
            || !f64::from_bits(point.value_bits).is_finite()
        {
            return Err(Code::Protocol);
        }
        let seen = self.seen.checked_add(1).ok_or(Code::Protocol)?;
        let delivered = self.delivered[lane].checked_add(1).ok_or(Code::Protocol)?;
        loop {
            if self.try_tail(point)? {
                self.seen = seen;
                self.delivered[lane] = delivered;
                return Ok(());
            }
            if self.shift == 64 {
                return Err(Code::Protocol);
            }
            self.shift += 1;
            self.compact();
        }
    }
    // Tail scratch returns before promotion. No simultaneous second Group
    // or Samples survives across the in-place compaction call.
    #[inline(never)]
    fn try_tail(&mut self, point: Point) -> Result<bool, Code> {
        let id = bin(point, self.shift);
        let mut start = self.points.len();
        while start > 0 && bin(self.points[start - 1], self.shift) == id {
            start -= 1;
        }
        let mut group = Group::new();
        let mut removed = [0u32; 3];
        for &p in &self.points[start..] {
            group.push(p);
            removed[class(p)] += 1;
        }
        group.push(point);
        let samples = group.sorted();
        if start
            .checked_add(samples.len)
            .is_some_and(|n| n <= self.requested && n <= self.points.capacity())
        {
            let mut counts = self.sampled;
            for ((total, old), new) in counts.iter_mut().zip(removed).zip(samples.counts) {
                *total = total
                    .checked_sub(old)
                    .and_then(|x| x.checked_add(new))
                    .ok_or(Code::Protocol)?;
            }
            self.points.truncate(start);
            for p in samples.iter() {
                self.points.push(p);
            }
            self.sampled = counts;
            return Ok(true);
        }
        Ok(false)
    }
}
impl Consumer for Sampler {
    fn consume(&mut self, event: Event<'_>) -> Result<(), Stop> {
        let outcome = match event {
            Event::Header(_) => self.admit_header(),
            Event::Point(p) => self.admit_point(p),
            Event::Action(a) => {
                self.last_action = Some(a);
                Ok(())
            }
            Event::StateBegin { .. } | Event::End(_) => Ok(()),
        };
        outcome.map_err(|code| {
            self.failure = Some(code);
            Stop
        })
    }
}
pub struct NativePhysicsEventPlanPreviewV1 {
    options: Options,
    decoder: Option<Decoder>,
    sampler: Sampler,
    status: Status,
    error: Option<Error>,
}
type Preview = NativePhysicsEventPlanPreviewV1;
impl Preview {
    pub fn new(options: Options) -> Self {
        let mut this = Self {
            options,
            decoder: None,
            sampler: Sampler::new(options),
            status: Status::Reading,
            error: None,
        };
        if options.point_budget < REPRESENTATIVES as u32
            || options.input_bytes == 0
            || options.viewport_bytes == 0
        {
            this.fail(Status::Invalid, Code::InvalidOptions, 0);
        } else if options.file_bytes > options.input_bytes {
            this.fail(Status::Invalid, Code::InputLimit, 0);
        } else {
            match Decoder::new(DecoderOptions {
                index: options.index,
                input_bytes: options.input_bytes,
            }) {
                Ok(d) => this.decoder = Some(d),
                Err(e) => this.decoder_fail(e),
            }
        }
        this
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn error(&self) -> Option<Error> {
        self.error
    }
    pub fn header(&self) -> Option<Header> {
        self.decoder.as_ref().and_then(Decoder::header)
    }
    pub fn end(&self) -> Option<End> {
        self.decoder.as_ref().and_then(Decoder::end)
    }
    pub fn last_action(&self) -> Option<Action> {
        self.sampler.last_action
    }
    pub fn point(&self, index: u32) -> Option<Point> {
        self.sampler.points.get(index as usize).copied()
    }
    fn decoded(&self) -> StreamProgress {
        self.decoder
            .as_ref()
            .map_or_else(StreamProgress::default, Decoder::progress)
    }
    pub fn progress(&self) -> Progress {
        let d = self.decoded();
        let s = &self.sampler;
        Progress {
            decoded: d.decoded,
            received_bytes: d.received_bytes,
            delivered_events: d.delivered_events,
            buffered_bytes: d.buffered_bytes,
            finished: d.finished,
            retained_points: s.points.len() as u32,
            capacity_bytes: s.capacity_bytes,
            bin_shift: s.shift,
            mode: s.mode(),
            delivered_ordinary_points: s.delivered[0],
            delivered_candidate_points: s.delivered[1],
            delivered_event_points: s.delivered[2],
            sampled_ordinary_points: s.sampled[0],
            sampled_candidate_points: s.sampled[1],
            sampled_event_points: s.sampled[2],
        }
    }
    fn fail(&mut self, status: Status, code: Code, offset: u64) {
        if self.status == Status::Reading {
            self.status = status;
            self.error = Some(Error { code, offset });
        }
    }
    fn decoder_fail(&mut self, e: DecoderError) {
        let code = if e.code == DecoderCode::Consumer {
            self.sampler.failure.unwrap_or(Code::Consumer)
        } else {
            Code::from(e.code)
        };
        let status = match code {
            Code::Incomplete => Status::Incomplete,
            Code::Cancelled => Status::Cancelled,
            _ => Status::Invalid,
        };
        self.fail(status, code, e.offset);
    }
    fn actual_feed(&mut self, chunk: &[u8], cancel: &AtomicBool) -> Status {
        let result = self.decoder.as_mut().expect("actual Reading decoder").feed(
            chunk,
            &mut self.sampler,
            cancel,
        );
        if let Err(e) = result {
            self.decoder_fail(e);
        }
        self.status
    }
    pub fn refuse_oversized_chunk(&mut self, len: u32) -> Status {
        if self.status == Status::Reading
            && u64::from(len) > NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 as u64
        {
            self.fail(
                Status::Invalid,
                Code::FrameExtent,
                self.decoded().decoded.frame_bytes,
            );
        }
        self.status
    }
    pub fn feed(&mut self, chunk: &[u8], cancel: &AtomicBool) -> Status {
        if self.status != Status::Reading {
            return self.status;
        }
        if cancel.load(Ordering::Acquire) {
            return self.actual_feed(&[], cancel);
        }
        if chunk.is_empty() {
            return self.status;
        }
        let d = self.decoded();
        if chunk.len() > NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 {
            self.fail(Status::Invalid, Code::FrameExtent, d.decoded.frame_bytes);
            return self.status;
        }
        let Some(next) = d
            .received_bytes
            .checked_add(chunk.len() as u64)
            .filter(|&n| n <= self.options.input_bytes)
        else {
            self.fail(Status::Invalid, Code::InputLimit, d.decoded.frame_bytes);
            return self.status;
        };
        if next > self.options.file_bytes {
            self.fail(Status::Invalid, Code::FileExtent, d.decoded.frame_bytes);
            return self.status;
        }
        self.actual_feed(chunk, cancel)
    }
    pub fn finish(&mut self, cancel: &AtomicBool) -> Status {
        if self.status != Status::Reading {
            return self.status;
        }
        if cancel.load(Ordering::Acquire) {
            return self.actual_feed(&[], cancel);
        }
        let d = self.decoded();
        if d.received_bytes != self.options.file_bytes {
            self.fail(Status::Incomplete, Code::FileExtent, d.decoded.frame_bytes);
            return self.status;
        }
        let result = self
            .decoder
            .as_mut()
            .expect("actual Reading decoder")
            .finish(cancel);
        match result {
            Ok(e) => {
                self.status = match e.outcome {
                    Outcome::Complete => Status::CompleteRecorded,
                    Outcome::Stopped => Status::StoppedRecorded,
                    Outcome::Error => Status::ErrorRecorded,
                }
            }
            Err(e) => self.decoder_fail(e),
        }
        self.status
    }
    pub fn cancel(&mut self) -> Status {
        if self.status != Status::Reading {
            return self.status;
        }
        self.actual_feed(&[], &AtomicBool::new(true))
    }
}
pub const NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_POINT_BYTES_V1: usize = size_of::<Point>();
pub const NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_INLINE_BYTES_V1: usize = size_of::<Preview>();
// Decoder is an actual inline field of the preview, so replace its
// inline role rather than adding a second decoder/assembly buffer.
const P: usize = size_of::<Preview>();
const REF: usize = size_of::<&mut Preview>() + size_of::<&[u8]>() + size_of::<&AtomicBool>();
const STREAM: usize = DECODER_ROLES[1] - size_of::<Decoder>();
const DELIVERY: usize = DECODER_ROLES[2] - size_of::<Decoder>();
// Charge incoming caller value, by-value tail argument, and transient
// representative conservatively, even though compaction follows the tail phase.
const POINT_CALLBACK: usize = size_of::<Group>()
    + size_of::<Samples>()
    + 3 * size_of::<Point>()
    + size_of::<[Point; 4]>()
    + 3 * size_of::<[u32; 3]>()
    + 4 * size_of::<usize>()
    + 4 * size_of::<u64>();
pub const NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_METADATA_ROLES_V1: [usize; 4] = [
    P + size_of::<Options>() + size_of::<Decoder>() + size_of::<Error>(),
    P + STREAM + REF + size_of::<DecoderError>() + size_of::<StreamProgress>(),
    P + DELIVERY
        + REF
        + size_of::<Vec<Point>>()
        + size_of::<Header>()
        + 3 * size_of::<usize>()
        + size_of::<u64>(),
    P + DELIVERY + REF + POINT_CALLBACK,
];
pub const NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_METADATA_BYTES_V1: u64 = {
    let r = NATIVE_PHYSICS_EVENT_PLAN_PREVIEW_METADATA_ROLES_V1;
    let a = if r[0] > r[1] { r[0] } else { r[1] };
    let b = if r[2] > r[3] { r[2] } else { r[3] };
    let m = if a > b { a } else { b };
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

#[cfg(test)]
mod sampling_math_private {
    use super::*;
    use crate::native_physics_series::{
        NativePhysicsEventPlanRecordedDispositionV1 as Disposition,
        NativePhysicsEventPlanRecordedMethodV1 as Method,
        NativePhysicsEventPlanRecordedSampleV1 as Sample,
        NativePhysicsEventPlanRecordedSideV1 as Side,
        NativePhysicsEventPlanRecordedStateV1 as State, NativePhysicsRecordedOwnerV1 as Owner,
        NativePhysicsSeriesUnitV1 as Unit,
    };
    use std::collections::BTreeMap;
    // Pure sampler mathematical controls, not a fabricated schema-5
    // recording or a claim of actual physical solver output.
    fn point(i: u64) -> Point {
        let (role, committed, method) = match i % 6 {
            0 => (Role::Initial, true, Method::Initial),
            1 => (Role::Midpoint, true, Method::BackwardEuler),
            2 => (Role::Fine, true, Method::BackwardEuler),
            3 => (Role::RetainedMidpoint, false, Method::BackwardEuler),
            4 => (Role::RetainedFine, false, Method::BackwardEuler),
            _ => (Role::Event, true, Method::Event),
        };
        let v = match i % 31 {
            0 => -0.0,
            1 => 0.0,
            _ => ((i.wrapping_mul(167) % 127) as i64 - 63) as f64,
        };
        Point {
            state: State {
                ordinal: i,
                action: Some(i / 6),
                role,
                committed,
                side: if i.is_multiple_of(2) {
                    Side::Left
                } else {
                    Side::Right
                },
                method,
                time_bits: ((i / 3) as f64 * 0.125).to_bits(),
                h_bits: None,
                lineage: i + 1,
                predecessor: i.checked_sub(1),
                step_index: i,
                x_owner_id: Owner {
                    slot: 0,
                    generation: 1,
                },
                sample: Sample::Exact,
                lower_knot_index: 0,
                upper_knot_index: 0,
                disposition: Disposition::RepinnedAdequate,
                physical_authorized: 0,
            },
            index: 0,
            unit: Unit::Volt,
            value_bits: v.to_bits(),
        }
    }
    #[test]
    fn n4d3d_private_hundred_thousand_true_sample_representatives() {
        for budget in [12u32, 13, 1024] {
            let mut s = Sampler::new(Options {
                index: 0,
                point_budget: budget,
                file_bytes: 1,
                input_bytes: 1,
                viewport_bytes: 2_000_000,
            });
            s.admit_header().unwrap();
            for i in 0..100_003 {
                s.admit_point(point(i)).unwrap();
            }
            let mut bins: BTreeMap<(u64, usize), Vec<Point>> = BTreeMap::new();
            for i in 0..100_003 {
                let p = point(i);
                let lane = match p.state.role {
                    Role::Event => 2,
                    Role::RetainedMidpoint | Role::RetainedFine => 1,
                    _ => 0,
                };
                let id = if s.shift == 64 { 0 } else { i >> s.shift };
                bins.entry((id, lane)).or_default().push(p);
            }
            let mut expected = Vec::new();
            for ps in bins.values() {
                let first = ps[0];
                let last = *ps.last().unwrap();
                let mut lo = first;
                let mut hi = first;
                for &p in &ps[1..] {
                    if f64::from_bits(p.value_bits) < f64::from_bits(lo.value_bits) {
                        lo = p;
                    }
                    if f64::from_bits(p.value_bits) > f64::from_bits(hi.value_bits) {
                        hi = p;
                    }
                }
                expected.extend([first, last, lo, hi]);
            }
            expected.sort_unstable_by_key(|p| p.state.ordinal);
            expected.dedup_by_key(|p| p.state.ordinal);
            assert_eq!(s.points, expected);
            assert_eq!(s.mode(), Mode::Extrema);
            assert!(s.points.len() <= budget as usize);
            assert_eq!(s.seen, 100_003);
            assert_eq!(s.delivered.iter().sum::<u64>(), s.seen);
            let mut counts = [0u32; 3];
            for &p in &s.points {
                counts[class(p)] += 1;
            }
            assert_eq!(s.sampled, counts);
        }
        let mut p = point(0);
        p.state.ordinal = u64::MAX;
        assert_eq!(bin(p, 64), 0);
        assert_eq!(bin(p, 63), 1);
    }
}
