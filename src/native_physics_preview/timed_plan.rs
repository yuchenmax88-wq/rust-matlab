//! Bounded explicit schema-6/7 preview over the shared canonical recorded decoder.
use super::{
    Bucket, NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1, NativePhysicsPreviewModeV1 as Mode, PlotSample,
};
use crate::native_physics_series::{
    NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_ROLES_V1 as OPEN_DECODER_ROLES,
    NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1 as DECODER_ROLES,
    NativePhysicsOpenTimedPlanRecordedConsumerV1 as OpenConsumer,
    NativePhysicsOpenTimedPlanRecordedDecoderV1 as OpenDecoder,
    NativePhysicsOpenTimedPlanRecordedEventV1 as OpenEvent,
    NativePhysicsOpenTimedPlanRecordedFailureV1 as OpenFailure,
    NativePhysicsOpenTimedPlanRecordedPointV1 as OpenDecodedPoint,
    NativePhysicsOpenTimedPlanRecordedProofV1 as Proof, NativePhysicsRecordedOwnerV1 as Owner,
    NativePhysicsSeriesUnitV1 as Unit, NativePhysicsTimedPlanRecordedConsumerStopV1 as Stop,
    NativePhysicsTimedPlanRecordedConsumerV1 as Consumer,
    NativePhysicsTimedPlanRecordedDecoderV1 as Decoder, NativePhysicsTimedPlanRecordedEndV1 as End,
    NativePhysicsTimedPlanRecordedErrorCodeV1 as DecoderCode,
    NativePhysicsTimedPlanRecordedErrorV1 as DecoderError,
    NativePhysicsTimedPlanRecordedEventV1 as Event,
    NativePhysicsTimedPlanRecordedFailureV1 as Failure,
    NativePhysicsTimedPlanRecordedHeaderV1 as Header,
    NativePhysicsTimedPlanRecordedMethodV1 as Method,
    NativePhysicsTimedPlanRecordedOptionsV1 as DecoderOptions,
    NativePhysicsTimedPlanRecordedOutcomeV1 as Outcome,
    NativePhysicsTimedPlanRecordedPointV1 as DecodedPoint,
    NativePhysicsTimedPlanRecordedProgressV1 as DecodedProgress,
    NativePhysicsTimedPlanRecordedStreamProgressV1 as StreamProgress,
};
use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTimedPlanPreviewOptionsV1 {
    pub index: u64,
    pub point_budget: u32,
    pub file_bytes: u64,
    pub input_bytes: u64,
    pub viewport_bytes: u64,
}
type Options = NativePhysicsTimedPlanPreviewOptionsV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum NativePhysicsTimedPlanPreviewStatusV1 {
    Reading = 0,
    CompleteRecorded = 1,
    ErrorRecorded = 3,
    Incomplete = 4,
    Invalid = 5,
    Cancelled = 6,
}
type Status = NativePhysicsTimedPlanPreviewStatusV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum NativePhysicsTimedPlanPreviewErrorCodeV1 {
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
type Code = NativePhysicsTimedPlanPreviewErrorCodeV1;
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
pub struct NativePhysicsTimedPlanPreviewErrorV1 {
    pub code: Code,
    pub offset: u64,
}
type Error = NativePhysicsTimedPlanPreviewErrorV1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsTimedPlanPreviewProgressV1 {
    pub decoded: DecodedProgress,
    pub received_bytes: u64,
    pub delivered_events: u64,
    pub delivered_points: u64,
    pub buffered_bytes: u64,
    pub finished: bool,
    pub retained_points: u32,
    pub capacity_bytes: u64,
    pub bin_shift: u8,
    pub mode: Mode,
    pub delivered_ordinary_points: u64,
    pub delivered_event_points: u64,
    pub sampled_ordinary_points: u32,
    pub sampled_event_points: u32,
}
type Progress = NativePhysicsTimedPlanPreviewProgressV1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTimedPlanPreviewBeforeV1 {
    pub ordinal: u64,
    pub time_bits: u64,
    pub value_bits: u64,
    pub lineage: u64,
    pub method: Method,
    pub x_owner_id: Owner,
    pub drive_owner_ids: [Owner; 3],
}
type Before = NativePhysicsTimedPlanPreviewBeforeV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTimedPlanPreviewPointV1 {
    pub ordinal: u64,
    pub time_bits: u64,
    pub index: u64,
    pub unit: Unit,
    pub value_bits: u64,
    pub method: Method,
    pub lineage: u64,
    pub predecessor: Option<u64>,
    pub older_lineage: Option<u64>,
    pub x_owner_id: Owner,
    pub drive_owner_ids: [Owner; 3],
    pub h_bits: Option<u64>,
    pub event_before: Option<Before>,
}
type Point = NativePhysicsTimedPlanPreviewPointV1;
impl Point {
    fn before(self) -> Before {
        Before {
            ordinal: self.ordinal,
            time_bits: self.time_bits,
            value_bits: self.value_bits,
            lineage: self.lineage,
            method: self.method,
            x_owner_id: self.x_owner_id,
            drive_owner_ids: self.drive_owner_ids,
        }
    }
}
impl PlotSample for Point {
    fn ordinal(self) -> u64 {
        self.ordinal
    }
    fn value_bits(self) -> u64 {
        self.value_bits
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsOpenTimedPlanPreviewPointV1 {
    pub point: Point,
    pub proof: Proof,
    pub event_before_proof: Option<Proof>,
}
type OpenPoint = NativePhysicsOpenTimedPlanPreviewPointV1;
impl PlotSample for OpenPoint {
    fn ordinal(self) -> u64 {
        self.point.ordinal
    }
    fn value_bits(self) -> u64 {
        self.point.value_bits
    }
}
trait TimedPlotPoint: PlotSample + Copy {
    type Before: Copy;
    fn base(self) -> Point;
    fn last(self) -> Self::Before;
    fn base_before(b: Self::Before) -> Before;
}
impl TimedPlotPoint for Point {
    type Before = Before;
    fn base(self) -> Point {
        self
    }
    fn last(self) -> Before {
        self.before()
    }
    fn base_before(b: Before) -> Before {
        b
    }
}
#[derive(Clone, Copy)]
struct OpenBefore {
    base: Before,
    proof: Proof,
}
impl TimedPlotPoint for OpenPoint {
    type Before = OpenBefore;
    fn base(self) -> Point {
        self.point
    }
    fn last(self) -> OpenBefore {
        OpenBefore {
            base: self.point.before(),
            proof: self.proof,
        }
    }
    fn base_before(b: OpenBefore) -> Before {
        b.base
    }
}
fn class<T: TimedPlotPoint>(p: T) -> usize {
    usize::from(p.base().method == Method::Event)
}
fn bin<T: TimedPlotPoint>(p: T, shift: u8) -> u64 {
    if shift == 64 { 0 } else { p.ordinal() >> shift }
}
const REPRESENTATIVES: usize = 8;
type ClassBucket<T> = Bucket<T, ()>;
struct Group<T: TimedPlotPoint> {
    lanes: [Option<ClassBucket<T>>; 2],
}
impl<T: TimedPlotPoint> Group<T> {
    fn new() -> Self {
        Self { lanes: [None; 2] }
    }
    fn push(&mut self, p: T) {
        let lane = &mut self.lanes[class(p)];
        if let Some(b) = lane {
            b.push(p);
        } else {
            *lane = Some(Bucket::new((), p));
        }
    }
    fn sorted(&self) -> Samples<T> {
        let mut out = Samples {
            points: [None; REPRESENTATIVES],
            len: 0,
            counts: [0; 2],
        };
        for lane in self.lanes.iter().flatten() {
            for p in lane.sorted() {
                out.points[out.len] = Some(p);
                out.len += 1;
            }
        }
        out.points[..out.len]
            .sort_unstable_by_key(|p| p.expect("populated representative").ordinal());
        let mut n = 0;
        for i in 0..out.len {
            let p = out.points[i].expect("populated representative");
            if n == 0
                || out.points[n - 1]
                    .expect("prior unique representative")
                    .ordinal()
                    != p.ordinal()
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
struct Samples<T: TimedPlotPoint> {
    points: [Option<T>; REPRESENTATIVES],
    len: usize,
    counts: [u32; 2],
}
impl<T: TimedPlotPoint> Samples<T> {
    fn iter(&self) -> impl Iterator<Item = T> + '_ {
        self.points[..self.len]
            .iter()
            .map(|v| v.expect("actual distinct representative"))
    }
}
struct Sampler<T: TimedPlotPoint> {
    options: Options,
    points: Vec<T>,
    requested: usize,
    capacity_bytes: u64,
    shift: u8,
    delivered: [u64; 2],
    seen: u64,
    sampled: [u32; 2],
    last: Option<T::Before>,
    failure: Option<Code>,
}
impl<T: TimedPlotPoint> Sampler<T> {
    fn new(options: Options) -> Self {
        Self {
            options,
            points: Vec::new(),
            requested: 0,
            capacity_bytes: 0,
            shift: 0,
            delivered: [0; 2],
            seen: 0,
            sampled: [0; 2],
            last: None,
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
            n.checked_mul(size_of::<T>())
                .and_then(|v| u64::try_from(v).ok())
                .filter(|&v| v <= self.options.viewport_bytes)
                .ok_or(Code::ViewportLimit)
        };
        bytes(requested)?;
        let mut points = Vec::<T>::new();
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
        let mut counts = [0u32; 2];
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
    fn admit_point(&mut self, point: T) -> Result<(), Code> {
        let lane = class(point);
        if self.requested == 0
            || point.ordinal() != self.seen
            || (point.base().event_before.is_some() != (lane == 1))
            || !f64::from_bits(point.value_bits()).is_finite()
        {
            return Err(Code::Protocol);
        }
        let seen = self.seen.checked_add(1).ok_or(Code::Protocol)?;
        let delivered = self.delivered[lane].checked_add(1).ok_or(Code::Protocol)?;
        loop {
            if self.try_tail(point)? {
                self.seen = seen;
                self.delivered[lane] = delivered;
                self.last = Some(point.last());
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
    fn try_tail(&mut self, point: T) -> Result<bool, Code> {
        let id = bin(point, self.shift);
        let mut start = self.points.len();
        while start > 0 && bin(self.points[start - 1], self.shift) == id {
            start -= 1;
        }
        let mut group = Group::new();
        let mut removed = [0u32; 2];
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

impl<T: TimedPlotPoint> Sampler<T> {
    fn project_base(&self, p: DecodedPoint) -> Result<Point, Code> {
        let s = p.state;
        let event_before = if s.method == Method::Event {
            let before = T::base_before(self.last.ok_or(Code::Protocol)?);
            if before.ordinal.checked_add(1) != Some(s.ordinal)
                || before.time_bits != s.time_bits
                || Some(before.lineage) != s.predecessor
                || before.drive_owner_ids == s.drive_owner_ids
            {
                return Err(Code::Protocol);
            }
            Some(before)
        } else {
            None
        };
        Ok(Point {
            ordinal: s.ordinal,
            time_bits: s.time_bits,
            index: p.index,
            unit: p.unit,
            value_bits: p.value_bits,
            method: s.method,
            lineage: s.lineage,
            predecessor: s.predecessor,
            older_lineage: s.older_lineage,
            x_owner_id: s.x_owner_id,
            drive_owner_ids: s.drive_owner_ids,
            h_bits: s.h_bits,
            event_before,
        })
    }
}
impl Consumer for Sampler<Point> {
    fn consume(&mut self, event: Event<'_>) -> Result<(), Stop> {
        let outcome = match event {
            Event::Header(_) => self.admit_header(),
            Event::Point(p) => self.project_base(p).and_then(|p| self.admit_point(p)),
            Event::StateBegin { .. } | Event::Failure(_) | Event::End(_) => Ok(()),
        };
        outcome.map_err(|code| {
            self.failure = Some(code);
            Stop
        })
    }
}
impl OpenConsumer for Sampler<OpenPoint> {
    fn consume(&mut self, event: OpenEvent<'_>) -> Result<(), Stop> {
        let outcome = match event {
            OpenEvent::Header(_) => self.admit_header(),
            OpenEvent::Point(p) => self.project_base(p.point).and_then(|point| {
                let event_before_proof = if point.event_before.is_some() {
                    Some(self.last.ok_or(Code::Protocol)?.proof)
                } else {
                    None
                };
                self.admit_point(OpenPoint {
                    point,
                    proof: p.proof,
                    event_before_proof,
                })
            }),
            OpenEvent::StateBegin { .. } | OpenEvent::Failure(_) | OpenEvent::End(_) => Ok(()),
        };
        outcome.map_err(|code| {
            self.failure = Some(code);
            Stop
        })
    }
}
// A typed decoder lane binds the same preview host to the canonical decoder;
// each live preview owns one decoder and one sampler allocation.
trait PreviewLane {
    type Point: TimedPlotPoint;
    type Decoder;
    type Failure;
    fn new_decoder(options: DecoderOptions) -> Result<Self::Decoder, DecoderError>;
    fn header(d: &Self::Decoder) -> Option<Header>;
    fn end(d: &Self::Decoder) -> Option<End>;
    fn failure(d: &Self::Decoder) -> Option<Self::Failure>;
    fn progress(d: &Self::Decoder) -> StreamProgress;
    fn feed(
        d: &mut Self::Decoder,
        chunk: &[u8],
        sampler: &mut Sampler<Self::Point>,
        cancel: &AtomicBool,
    ) -> Result<(), DecoderError>;
    fn finish(d: &mut Self::Decoder, cancel: &AtomicBool) -> Result<End, DecoderError>;
}
struct StrictLane;
struct OpenLane;
macro_rules! lane {
    ($lane:ident, $point:ident, $decoder:ident, $failure:ident) => {
        impl PreviewLane for $lane {
            type Point = $point;
            type Decoder = $decoder;
            type Failure = $failure;
            fn new_decoder(options: DecoderOptions) -> Result<Self::Decoder, DecoderError> {
                $decoder::new(options)
            }
            fn header(d: &Self::Decoder) -> Option<Header> {
                d.header()
            }
            fn end(d: &Self::Decoder) -> Option<End> {
                d.end()
            }
            fn failure(d: &Self::Decoder) -> Option<Self::Failure> {
                d.failure()
            }
            fn progress(d: &Self::Decoder) -> StreamProgress {
                d.progress()
            }
            fn feed(
                d: &mut Self::Decoder,
                chunk: &[u8],
                sampler: &mut Sampler<Self::Point>,
                cancel: &AtomicBool,
            ) -> Result<(), DecoderError> {
                d.feed(chunk, sampler, cancel)
            }
            fn finish(d: &mut Self::Decoder, cancel: &AtomicBool) -> Result<End, DecoderError> {
                d.finish(cancel)
            }
        }
    };
}
lane!(StrictLane, Point, Decoder, Failure);
lane!(OpenLane, OpenPoint, OpenDecoder, OpenFailure);
struct PreviewCore<L: PreviewLane> {
    options: Options,
    decoder: Option<L::Decoder>,
    sampler: Sampler<L::Point>,
    status: Status,
    error: Option<Error>,
}
impl<L: PreviewLane> PreviewCore<L> {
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
            match L::new_decoder(DecoderOptions {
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
        self.decoder.as_ref().and_then(L::header)
    }
    pub fn end(&self) -> Option<End> {
        self.decoder.as_ref().and_then(L::end)
    }
    pub fn failure(&self) -> Option<L::Failure> {
        self.decoder.as_ref().and_then(L::failure)
    }
    pub fn point(&self, index: u32) -> Option<L::Point> {
        self.sampler.points.get(index as usize).copied()
    }
    fn decoded(&self) -> StreamProgress {
        self.decoder
            .as_ref()
            .map_or_else(StreamProgress::default, L::progress)
    }
    pub fn progress(&self) -> Progress {
        self.progress_from(self.decoded())
    }
    fn progress_from(&self, d: StreamProgress) -> Progress {
        let s = &self.sampler;
        Progress {
            decoded: d.decoded,
            received_bytes: d.received_bytes,
            delivered_events: d.delivered_events,
            delivered_points: d.delivered_points,
            buffered_bytes: d.buffered_bytes,
            finished: d.finished,
            retained_points: s.points.len() as u32,
            capacity_bytes: s.capacity_bytes,
            bin_shift: s.shift,
            mode: s.mode(),
            delivered_ordinary_points: s.delivered[0],
            delivered_event_points: s.delivered[1],
            sampled_ordinary_points: s.sampled[0],
            sampled_event_points: s.sampled[1],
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
        let result = L::feed(
            self.decoder.as_mut().expect("actual Reading decoder"),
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
        let result = L::finish(
            self.decoder.as_mut().expect("actual Reading decoder"),
            cancel,
        );
        match result {
            Ok(e) => {
                self.status = match e.outcome {
                    Outcome::Complete => Status::CompleteRecorded,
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
macro_rules! preview_wrapper {
    ($preview:ident, $lane:ident, $point:ident, $failure:ident) => {
        #[repr(transparent)]
        pub struct $preview(PreviewCore<$lane>);
        impl $preview {
            pub fn new(options: Options) -> Self {
                Self(PreviewCore::new(options))
            }
            pub fn status(&self) -> Status {
                self.0.status()
            }
            pub fn error(&self) -> Option<Error> {
                self.0.error()
            }
            pub fn header(&self) -> Option<Header> {
                self.0.header()
            }
            pub fn end(&self) -> Option<End> {
                self.0.end()
            }
            pub fn failure(&self) -> Option<$failure> {
                self.0.failure()
            }
            pub fn point(&self, index: u32) -> Option<$point> {
                self.0.point(index)
            }
            pub fn progress(&self) -> Progress {
                self.0.progress()
            }
            pub fn refuse_oversized_chunk(&mut self, len: u32) -> Status {
                self.0.refuse_oversized_chunk(len)
            }
            pub fn feed(&mut self, chunk: &[u8], cancel: &AtomicBool) -> Status {
                self.0.feed(chunk, cancel)
            }
            pub fn finish(&mut self, cancel: &AtomicBool) -> Status {
                self.0.finish(cancel)
            }
            pub fn cancel(&mut self) -> Status {
                self.0.cancel()
            }
        }
    };
}
preview_wrapper!(NativePhysicsTimedPlanPreviewV1, StrictLane, Point, Failure);
preview_wrapper!(
    NativePhysicsOpenTimedPlanPreviewV1,
    OpenLane,
    OpenPoint,
    OpenFailure
);
type Preview = NativePhysicsTimedPlanPreviewV1;
type OpenPreview = NativePhysicsOpenTimedPlanPreviewV1;
pub const NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_POINT_BYTES_V1: usize = size_of::<Point>();
pub const NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_INLINE_BYTES_V1: usize = size_of::<Preview>();
// Decoder is an actual inline field of the preview, so replace its
// inline role rather than adding a second decoder/assembly buffer.
const P: usize = size_of::<Preview>();
const REF: usize = size_of::<&mut Preview>() + size_of::<&[u8]>() + size_of::<&AtomicBool>();
const STREAM: usize = DECODER_ROLES[1] - size_of::<Decoder>();
const DELIVERY: usize = DECODER_ROLES[2] - size_of::<Decoder>();
// Charge incoming caller value, by-value tail argument, and transient
// representative conservatively, even though compaction follows the tail phase.
const POINT_CALLBACK: usize = size_of::<Group<Point>>()
    + size_of::<Samples<Point>>()
    + 3 * size_of::<Point>()
    + size_of::<DecodedPoint>()
    + size_of::<Before>()
    + size_of::<Option<Before>>()
    + size_of::<[Point; 4]>()
    + 3 * size_of::<[u32; 2]>()
    + 4 * size_of::<usize>()
    + 4 * size_of::<u64>();
pub const NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1: [usize; 4] = [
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
pub const NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_METADATA_BYTES_V1: u64 = {
    let r = NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1;
    let a = if r[0] > r[1] { r[0] } else { r[1] };
    let b = if r[2] > r[3] { r[2] } else { r[3] };
    let m = if a > b { a } else { b };
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

pub const NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_POINT_BYTES_V1: usize = size_of::<OpenPoint>();
pub const NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_INLINE_BYTES_V1: usize = size_of::<OpenPreview>();
const OPEN_P: usize = size_of::<OpenPreview>();
const OPEN_REF: usize =
    size_of::<&mut OpenPreview>() + size_of::<&[u8]>() + size_of::<&AtomicBool>();
const OPEN_STREAM: usize = OPEN_DECODER_ROLES[1] - size_of::<OpenDecoder>();
const OPEN_DELIVERY: usize = OPEN_DECODER_ROLES[2] - size_of::<OpenDecoder>();
const OPEN_CALLBACK: usize = size_of::<Group<OpenPoint>>()
    + size_of::<Samples<OpenPoint>>()
    + 3 * size_of::<OpenPoint>()
    + size_of::<OpenDecodedPoint>()
    + size_of::<Point>()
    + size_of::<Before>()
    + size_of::<OpenBefore>()
    + size_of::<Option<OpenBefore>>()
    + size_of::<Option<Proof>>()
    + size_of::<[OpenPoint; 4]>()
    + 3 * size_of::<[u32; 2]>()
    + 4 * size_of::<usize>()
    + 4 * size_of::<u64>();
pub const NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1: [usize; 4] = [
    OPEN_P + size_of::<Options>() + size_of::<OpenDecoder>() + size_of::<Error>(),
    OPEN_P + OPEN_STREAM + OPEN_REF + size_of::<DecoderError>() + size_of::<StreamProgress>(),
    OPEN_P
        + OPEN_DELIVERY
        + OPEN_REF
        + size_of::<Vec<OpenPoint>>()
        + size_of::<Header>()
        + 3 * size_of::<usize>()
        + size_of::<u64>(),
    OPEN_P + OPEN_DELIVERY + OPEN_REF + OPEN_CALLBACK,
];
pub const NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_METADATA_BYTES_V1: u64 = {
    let r = NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1;
    let a = if r[0] > r[1] { r[0] } else { r[1] };
    let b = if r[2] > r[3] { r[2] } else { r[3] };
    let m = if a > b { a } else { b };
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

// Schema8 uses the same sampler and generic preview core; only the typed point
// carries the recorded proof of its actual group and immediate Event witness.
use crate::native_physics_series::{
    NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_METADATA_ROLES_V1 as GENERAL_DECODER_ROLES,
    NativePhysicsGeneralTimedPlanRecordedConsumerV1 as GeneralConsumer,
    NativePhysicsGeneralTimedPlanRecordedDecoderV1 as GeneralDecoder,
    NativePhysicsGeneralTimedPlanRecordedDetailV1 as GeneralDetail,
    NativePhysicsGeneralTimedPlanRecordedEventV1 as GeneralEvent,
    NativePhysicsGeneralTimedPlanRecordedFailureActiveV1 as GeneralActive,
    NativePhysicsGeneralTimedPlanRecordedFailurePrefixV1 as GeneralPrefix,
    NativePhysicsGeneralTimedPlanRecordedFailureV1 as GeneralFailure,
    NativePhysicsGeneralTimedPlanRecordedPolicyV1 as GeneralPolicy,
    NativePhysicsGeneralTimedPlanRecordedProofV1 as GeneralProof,
    NativePhysicsGeneralTimedPlanRecordedStreamProgressV1 as GeneralDecoderProgress,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsGeneralTimedPlanPreviewPointV1 {
    pub point: Point,
    pub proof: GeneralProof,
    pub event_before_proof: Option<GeneralProof>,
}
type GeneralPoint = NativePhysicsGeneralTimedPlanPreviewPointV1;
impl PlotSample for GeneralPoint {
    fn ordinal(self) -> u64 {
        self.point.ordinal
    }
    fn value_bits(self) -> u64 {
        self.point.value_bits
    }
}
#[derive(Clone, Copy)]
struct GeneralBefore {
    base: Before,
    proof: GeneralProof,
}
impl TimedPlotPoint for GeneralPoint {
    type Before = GeneralBefore;
    fn base(self) -> Point {
        self.point
    }
    fn last(self) -> GeneralBefore {
        GeneralBefore {
            base: self.point.before(),
            proof: self.proof,
        }
    }
    fn base_before(b: GeneralBefore) -> Before {
        b.base
    }
}
impl GeneralConsumer for Sampler<GeneralPoint> {
    fn consume(&mut self, event: GeneralEvent<'_>) -> Result<(), Stop> {
        let outcome = match event {
            GeneralEvent::Header { .. } => self.admit_header(),
            GeneralEvent::Point { point: p, proof } => self.project_base(p).and_then(|point| {
                let event_before_proof = if point.event_before.is_some() {
                    Some(self.last.ok_or(Code::Protocol)?.proof)
                } else {
                    None
                };
                self.admit_point(GeneralPoint {
                    point,
                    proof,
                    event_before_proof,
                })
            }),
            GeneralEvent::StateBegin { .. }
            | GeneralEvent::LinearProof { .. }
            | GeneralEvent::LinearFailurePrefix { .. }
            | GeneralEvent::LinearFailureActive { .. }
            | GeneralEvent::Failure(_)
            | GeneralEvent::End(_) => Ok(()),
        };
        outcome.map_err(|code| {
            self.failure = Some(code);
            Stop
        })
    }
}
struct GeneralLane;
impl PreviewLane for GeneralLane {
    type Point = GeneralPoint;
    type Decoder = GeneralDecoder;
    type Failure = GeneralFailure;
    fn new_decoder(options: DecoderOptions) -> Result<Self::Decoder, DecoderError> {
        GeneralDecoder::new(options)
    }
    fn header(d: &Self::Decoder) -> Option<Header> {
        d.header()
    }
    fn end(d: &Self::Decoder) -> Option<End> {
        d.end()
    }
    fn failure(d: &Self::Decoder) -> Option<Self::Failure> {
        d.failure()
    }
    fn progress(d: &Self::Decoder) -> StreamProgress {
        d.progress().common
    }
    fn feed(
        d: &mut Self::Decoder,
        chunk: &[u8],
        sampler: &mut Sampler<GeneralPoint>,
        cancel: &AtomicBool,
    ) -> Result<(), DecoderError> {
        d.feed(chunk, sampler, cancel)
    }
    fn finish(d: &mut Self::Decoder, cancel: &AtomicBool) -> Result<End, DecoderError> {
        d.finish(cancel)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsGeneralTimedPlanPreviewProgressV1 {
    pub common: Progress,
    pub proof_frames: u64,
    pub failure_prefix_seen: bool,
    pub failure_active_seen: bool,
}
type GeneralProgress = NativePhysicsGeneralTimedPlanPreviewProgressV1;
#[repr(transparent)]
pub struct NativePhysicsGeneralTimedPlanPreviewV1(PreviewCore<GeneralLane>);
type GeneralPreview = NativePhysicsGeneralTimedPlanPreviewV1;
impl GeneralPreview {
    pub fn new(options: Options) -> Self {
        Self(PreviewCore::new(options))
    }
    pub fn status(&self) -> Status {
        self.0.status()
    }
    pub fn error(&self) -> Option<Error> {
        self.0.error()
    }
    pub fn header(&self) -> Option<Header> {
        self.0.header()
    }
    pub fn end(&self) -> Option<End> {
        self.0.end()
    }
    pub fn failure(&self) -> Option<GeneralFailure> {
        self.0.failure()
    }
    pub fn point(&self, index: u32) -> Option<GeneralPoint> {
        self.0.point(index)
    }
    pub fn progress(&self) -> GeneralProgress {
        match self.0.decoder.as_ref() {
            Some(d) => {
                let d = d.progress();
                GeneralProgress {
                    common: self.0.progress_from(d.common),
                    proof_frames: d.proof_frames,
                    failure_prefix_seen: d.failure_prefix_seen,
                    failure_active_seen: d.failure_active_seen,
                }
            }
            None => GeneralProgress {
                common: self.0.progress_from(StreamProgress::default()),
                ..GeneralProgress::default()
            },
        }
    }
    pub fn linear_policy_ref(&self) -> Option<&GeneralPolicy> {
        self.0.decoder.as_ref()?.linear_policy_ref()
    }
    pub fn last_proof_ref(&self) -> Option<&GeneralProof> {
        self.0.decoder.as_ref()?.last_proof_ref()
    }
    pub fn active_proof_ref(&self) -> Option<(u64, &GeneralProof)> {
        self.0.decoder.as_ref()?.active_proof_ref()
    }
    pub fn failure_prefix_ref(&self) -> Option<(Option<u64>, &GeneralPrefix)> {
        self.0.decoder.as_ref()?.failure_prefix_ref()
    }
    pub fn failure_active_ref(&self) -> Option<(Option<u64>, &GeneralActive)> {
        self.0.decoder.as_ref()?.failure_active_ref()
    }
    pub fn failure_detail_ref(&self) -> Option<&GeneralDetail> {
        self.0.decoder.as_ref()?.failure_detail_ref()
    }
    pub fn refuse_oversized_chunk(&mut self, len: u32) -> Status {
        self.0.refuse_oversized_chunk(len)
    }
    pub fn feed(&mut self, chunk: &[u8], cancel: &AtomicBool) -> Status {
        self.0.feed(chunk, cancel)
    }
    pub fn finish(&mut self, cancel: &AtomicBool) -> Status {
        self.0.finish(cancel)
    }
    pub fn cancel(&mut self) -> Status {
        self.0.cancel()
    }
}
pub const NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_POINT_BYTES_V1: usize =
    size_of::<GeneralPoint>();
pub const NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_INLINE_BYTES_V1: usize =
    size_of::<GeneralPreview>();
const GENERAL_P: usize = size_of::<GeneralPreview>();
const GENERAL_REF: usize =
    size_of::<&mut GeneralPreview>() + size_of::<&[u8]>() + size_of::<&AtomicBool>();
const GENERAL_STREAM: usize = GENERAL_DECODER_ROLES[1] - size_of::<GeneralDecoder>();
const GENERAL_DELIVERY: usize = GENERAL_DECODER_ROLES[2] - size_of::<GeneralDecoder>();
const GENERAL_CALLBACK: usize = size_of::<Group<GeneralPoint>>()
    + size_of::<Samples<GeneralPoint>>()
    + 3 * size_of::<GeneralPoint>()
    + size_of::<DecodedPoint>()
    + size_of::<GeneralProof>()
    + size_of::<Point>()
    + size_of::<Before>()
    + size_of::<GeneralBefore>()
    + size_of::<Option<GeneralBefore>>()
    + size_of::<Option<GeneralProof>>()
    + size_of::<[GeneralPoint; 4]>()
    + 3 * size_of::<[u32; 2]>()
    + 4 * size_of::<usize>()
    + 4 * size_of::<u64>();
// One returned getter value at a time, no second decoded state or sample storage.
const fn general_max(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
const GENERAL_QUERY: usize = size_of::<&GeneralPreview>()
    + general_max(
        size_of::<Option<GeneralPoint>>(),
        general_max(
            size_of::<Option<GeneralFailure>>(),
            general_max(
                size_of::<GeneralProgress>()
                    + size_of::<GeneralDecoderProgress>()
                    + size_of::<StreamProgress>(),
                general_max(
                    size_of::<Option<(u64, &GeneralProof)>>(),
                    general_max(
                        size_of::<Option<(Option<u64>, &GeneralPrefix)>>(),
                        general_max(
                            size_of::<Option<(Option<u64>, &GeneralActive)>>(),
                            general_max(
                                size_of::<Option<&GeneralDetail>>(),
                                size_of::<Option<&GeneralPolicy>>(),
                            ),
                        ),
                    ),
                ),
            ),
        ),
    );
pub const NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1: [usize; 4] = [
    GENERAL_P + size_of::<Options>() + size_of::<GeneralDecoder>() + size_of::<Error>(),
    GENERAL_P
        + GENERAL_STREAM
        + GENERAL_REF
        + size_of::<DecoderError>()
        + size_of::<GeneralDecoderProgress>(),
    GENERAL_P
        + GENERAL_DELIVERY
        + GENERAL_REF
        + size_of::<Vec<GeneralPoint>>()
        + size_of::<Header>()
        + 3 * size_of::<usize>()
        + size_of::<u64>(),
    general_max(
        GENERAL_P + GENERAL_DELIVERY + GENERAL_REF + GENERAL_CALLBACK,
        GENERAL_P + GENERAL_QUERY,
    ),
];
pub const NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_METADATA_BYTES_V1: u64 = {
    let r = NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1;
    let m = general_max(general_max(r[0], r[1]), general_max(r[2], r[3]));
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};

#[cfg(test)]
mod n6a7d_resource;
