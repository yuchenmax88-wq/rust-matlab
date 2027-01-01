//! Bounded playback of recorded native schema-2/3 results. Structural validity
//! is not solver authentication. The series decoder is the only schema parser.
use crate::native_physics_series::{
    NativePhysicsRecordedRefinementSummaryV1, NativePhysicsRecordedSchemaV2,
    NativePhysicsSeriesDecodeProgressV1, NativePhysicsSeriesDecoderV1,
    NativePhysicsSeriesDecoderV2, NativePhysicsSeriesErrorCodeV1, NativePhysicsSeriesErrorV1,
    NativePhysicsSeriesEventV1, NativePhysicsSeriesHeaderV1, NativePhysicsSeriesPointV1,
};

pub const NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1: usize = 65536;
pub const NATIVE_PHYSICS_PREVIEW_FRAME_BYTES_V1: usize = 4096;
pub const NATIVE_PHYSICS_PREVIEW_POINT_BYTES_V1: usize = size_of::<NativePhysicsSeriesPointV1>();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsPreviewOptionsV1 {
    pub index: u64,
    pub point_budget: u32,
    pub file_bytes: u64,
    pub input_bytes: u64,
    pub viewport_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum NativePhysicsPreviewStatusV1 {
    Reading = 0,
    CompleteRecorded = 1,
    Incomplete = 2,
    Invalid = 3,
    Cancelled = 4,
}
use NativePhysicsPreviewStatusV1 as Status;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum NativePhysicsPreviewErrorCodeV1 {
    InvalidOptions = 1,
    InputLimit = 2,
    FrameExtent = 3,
    FrameSyntax = 4,
    Protocol = 5,
    Selection = 6,
    Value = 7,
    Incomplete = 8,
    OutputLimit = 9,
    OutputIo = 10,
    Cancelled = 11,
    ReceiptMismatch = 12,
    ViewportLimit = 13,
    Allocation = 14,
    FileExtent = 15,
}
use NativePhysicsPreviewErrorCodeV1 as Code;
impl From<NativePhysicsSeriesErrorCodeV1> for Code {
    fn from(code: NativePhysicsSeriesErrorCodeV1) -> Self {
        use NativePhysicsSeriesErrorCodeV1 as S;
        match code {
            S::InvalidOptions => Self::InvalidOptions,
            S::InputLimit => Self::InputLimit,
            S::FrameExtent => Self::FrameExtent,
            S::FrameSyntax => Self::FrameSyntax,
            S::Protocol => Self::Protocol,
            S::Selection => Self::Selection,
            S::Value => Self::Value,
            S::Incomplete => Self::Incomplete,
            S::OutputLimit => Self::OutputLimit,
            S::OutputIo => Self::OutputIo,
            S::Cancelled => Self::Cancelled,
            S::ReceiptMismatch => Self::ReceiptMismatch,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsPreviewErrorV1 {
    pub code: NativePhysicsPreviewErrorCodeV1,
    pub offset: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum NativePhysicsPreviewModeV1 {
    #[default]
    Unknown = 0,
    Exact = 1,
    Extrema = 2,
}
use NativePhysicsPreviewModeV1 as Mode;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsPreviewProgressV1 {
    pub received_bytes: u64,
    pub processed_bytes: u64,
    pub committed_bytes: u64,
    pub frames: u64,
    pub complete_prefix: u64,
    pub retained_points: u32,
    pub capacity_bytes: u64,
    pub bins: u32,
    pub mode: NativePhysicsPreviewModeV1,
}
use NativePhysicsSeriesPointV1 as Point;
// The actual recorded-event sampler shares the original real-sample
// first/last/extrema semantics. Default generic parameters retain the
// legacy bucket's field sizes and u32 bin mapping unchanged.
trait PlotSample: Copy {
    fn ordinal(self) -> u64;
    fn value_bits(self) -> u64;
}
impl PlotSample for Point {
    fn ordinal(self) -> u64 {
        self.ordinal
    }
    fn value_bits(self) -> u64 {
        self.value_bits
    }
}
#[derive(Clone, Copy)]
struct Bucket<P = Point, B = u32> {
    bin: B,
    first: P,
    last: P,
    min: P,
    max: P,
}
impl<P: PlotSample, B: Copy> Bucket<P, B> {
    fn new(bin: B, point: P) -> Self {
        Self {
            bin,
            first: point,
            last: point,
            min: point,
            max: point,
        }
    }
    fn push(&mut self, point: P) {
        self.last = point;
        let value = f64::from_bits(point.value_bits());
        if value < f64::from_bits(self.min.value_bits()) {
            self.min = point;
        }
        if value > f64::from_bits(self.max.value_bits()) {
            self.max = point;
        }
    }
    // All four values are genuine completed decoder events from this bucket.
    fn sorted(&self) -> [P; 4] {
        let mut candidates = [self.first, self.last, self.min, self.max];
        candidates.sort_unstable_by_key(|point| point.ordinal());
        candidates
    }
}

mod event_plan;
pub use event_plan::*;

// Both public wrappers own exactly one core and one actual point Vec.
// The strict decoder keeps its original layout; only recorded V2 has
// the fixed additional inline replay metadata.
trait PreviewDecoder: Copy {
    fn new(index: u64) -> Self;
    fn progress(&self) -> NativePhysicsSeriesDecodeProgressV1;
    fn finish(&self) -> Result<(), NativePhysicsSeriesErrorV1>;
    fn consume_prepared(
        &mut self,
        line: &[u8],
    ) -> Result<Option<NativePhysicsSeriesEventV1>, NativePhysicsSeriesErrorV1>;
}
macro_rules! preview_decoder {
    ($decoder:ty) => {
        impl PreviewDecoder for $decoder {
            fn new(index: u64) -> Self {
                <$decoder>::new(index)
            }
            fn progress(&self) -> NativePhysicsSeriesDecodeProgressV1 {
                <$decoder>::progress(self)
            }
            fn finish(&self) -> Result<(), NativePhysicsSeriesErrorV1> {
                <$decoder>::finish(self)
            }
            fn consume_prepared(
                &mut self,
                line: &[u8],
            ) -> Result<Option<NativePhysicsSeriesEventV1>, NativePhysicsSeriesErrorV1> {
                <$decoder>::consume_prepared(self, line)
            }
        }
    };
}
preview_decoder!(NativePhysicsSeriesDecoderV1);
preview_decoder!(NativePhysicsSeriesDecoderV2);

struct PreviewCore<D> {
    options: NativePhysicsPreviewOptionsV1,
    decoder: D,
    header: Option<NativePhysicsSeriesHeaderV1>,
    frame: [u8; NATIVE_PHYSICS_PREVIEW_FRAME_BYTES_V1],
    len: usize,
    status: Status,
    error: Option<NativePhysicsPreviewErrorV1>,
    received: u64,
    processed: u64,
    points: Vec<Point>,
    requested: usize,
    capacity_bytes: u64,
    bins: u32,
    mode: Mode,
    current: Option<Bucket>,
}
impl<D: PreviewDecoder> PreviewCore<D> {
    pub fn new(options: NativePhysicsPreviewOptionsV1) -> Self {
        let mut preview = Self {
            options,
            decoder: D::new(options.index),
            header: None,
            frame: [0; NATIVE_PHYSICS_PREVIEW_FRAME_BYTES_V1],
            len: 0,
            status: Status::Reading,
            error: None,
            received: 0,
            processed: 0,
            points: Vec::new(),
            requested: 0,
            capacity_bytes: 0,
            bins: 0,
            mode: Mode::Unknown,
            current: None,
        };
        if options.point_budget < 4 || options.input_bytes == 0 || options.viewport_bytes == 0 {
            preview.fail(Status::Invalid, Code::InvalidOptions);
        } else if options.file_bytes > options.input_bytes {
            preview.fail(Status::Invalid, Code::InputLimit);
        }
        preview
    }
    pub fn status(&self) -> NativePhysicsPreviewStatusV1 {
        self.status
    }
    pub fn error(&self) -> Option<NativePhysicsPreviewErrorV1> {
        self.error
    }
    pub fn progress(&self) -> NativePhysicsPreviewProgressV1 {
        let progress = self.decoder.progress();
        NativePhysicsPreviewProgressV1 {
            received_bytes: self.received,
            processed_bytes: self.processed,
            committed_bytes: progress.frame_bytes,
            frames: progress.frames,
            complete_prefix: progress.complete_prefix,
            // All appends are bounded by the u32 caller point budget.
            retained_points: self.points.len() as u32,
            capacity_bytes: self.capacity_bytes,
            bins: self.bins,
            mode: self.mode,
        }
    }
    pub fn header(&self) -> Option<NativePhysicsSeriesHeaderV1> {
        self.header
    }
    pub fn point(&self, index: u32) -> Option<NativePhysicsSeriesPointV1> {
        self.points.get(index as usize).copied()
    }
    fn capacity_for(&self, count: usize) -> Result<(), Code> {
        self.points
            .len()
            .checked_add(count)
            .filter(|&n| n <= self.requested && n <= self.points.capacity())
            .map(|_| ())
            .ok_or(Code::ViewportLimit)
    }
    fn flush_bucket(&mut self) -> Result<(), Code> {
        if let Some(bucket) = self.current {
            let candidates = bucket.sorted();
            let count = 1 + candidates
                .windows(2)
                .filter(|pair| pair[0].ordinal != pair[1].ordinal)
                .count();
            self.capacity_for(count)?;
            let mut previous = None;
            for point in candidates {
                if previous != Some(point.ordinal) {
                    self.points.push(point);
                    previous = Some(point.ordinal);
                }
            }
            self.current = None;
        }
        Ok(())
    }
    fn fail(&mut self, status: Status, code: Code) {
        self.error = Some(NativePhysicsPreviewErrorV1 {
            code,
            offset: self.decoder.progress().frame_bytes,
        });
        self.status = status;
        // Preserve the first actual diagnostic even if a violated capacity
        // invariant prevents finalizing the previously committed bucket.
        let _ = self.flush_bucket();
    }
    pub fn refuse_oversized_chunk(&mut self, len: u32) -> NativePhysicsPreviewStatusV1 {
        if self.status == Status::Reading
            && u64::from(len) > NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 as u64
        {
            self.fail(Status::Invalid, Code::FrameExtent);
        }
        self.status
    }
    pub fn feed(&mut self, chunk: &[u8]) -> NativePhysicsPreviewStatusV1 {
        if self.status != Status::Reading || chunk.is_empty() {
            return self.status;
        }
        if chunk.len() > NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 {
            self.fail(Status::Invalid, Code::FrameExtent);
            return self.status;
        }
        let Some(next) = self
            .received
            .checked_add(chunk.len() as u64)
            .filter(|&n| n <= self.options.input_bytes)
        else {
            self.fail(Status::Invalid, Code::InputLimit);
            return self.status;
        };
        if next > self.options.file_bytes {
            self.fail(Status::Invalid, Code::FileExtent);
            return self.status;
        }
        self.received = next;
        for &byte in chunk {
            // Each byte visited counts exactly once, including first offending byte.
            self.processed += 1;
            if self.decoder.progress().ended {
                self.fail(Status::Invalid, Code::Protocol);
                break;
            }
            if self.len == self.frame.len() {
                self.fail(Status::Invalid, Code::FrameExtent);
                break;
            }
            self.frame[self.len] = byte;
            self.len += 1;
            if byte == b'\n' {
                if let Err(code) = self.consume_line() {
                    self.fail(Status::Invalid, code);
                    break;
                }
                self.len = 0;
            }
        }
        self.status
    }
    fn consume_line(&mut self) -> Result<(), Code> {
        let mut candidate = self.decoder;
        let event = candidate
            .consume_prepared(&self.frame[..self.len])
            .map_err(|error| Code::from(error.code))?;
        match event {
            Some(NativePhysicsSeriesEventV1::Header(header)) => self.admit_header(header)?,
            Some(NativePhysicsSeriesEventV1::Point(point)) => self.admit_point(point)?,
            Some(NativePhysicsSeriesEventV1::End(_)) | None => {}
        }
        self.decoder = candidate;
        Ok(())
    }
    fn admit_header(&mut self, header: NativePhysicsSeriesHeaderV1) -> Result<(), Code> {
        let budget = self.options.point_budget;
        let (mode, bins, count) = if header.targets <= u64::from(budget) {
            (Mode::Exact, 0, header.targets)
        } else {
            let bins = budget / 4;
            (Mode::Extrema, bins, u64::from(bins) * 4)
        };
        let requested = usize::try_from(count).map_err(|_| Code::ViewportLimit)?;
        let bytes = |count: usize| {
            count
                .checked_mul(NATIVE_PHYSICS_PREVIEW_POINT_BYTES_V1)
                .and_then(|n| u64::try_from(n).ok())
                .filter(|&n| n <= self.options.viewport_bytes)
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
        self.bins = bins;
        self.mode = mode;
        self.header = Some(header);
        Ok(())
    }
    fn admit_point(&mut self, point: Point) -> Result<(), Code> {
        match self.mode {
            Mode::Unknown => Err(Code::Protocol),
            Mode::Exact => {
                self.capacity_for(1)?;
                self.points.push(point);
                Ok(())
            }
            Mode::Extrema => {
                let targets = self.header.ok_or(Code::Protocol)?.targets;
                if targets == 0 || point.ordinal >= targets {
                    return Err(Code::Protocol);
                }
                let bin = u32::try_from(
                    u128::from(point.ordinal) * u128::from(self.bins) / u128::from(targets),
                )
                .map_err(|_| Code::Protocol)?;
                if bin >= self.bins {
                    return Err(Code::Protocol);
                }
                if let Some(current) = &mut self.current {
                    if bin == current.bin {
                        current.push(point);
                        return Ok(());
                    }
                    if bin < current.bin {
                        return Err(Code::Protocol);
                    }
                }
                self.flush_bucket()?;
                self.current = Some(Bucket::new(bin, point));
                Ok(())
            }
        }
    }
    pub fn finish(&mut self) -> NativePhysicsPreviewStatusV1 {
        if self.status != Status::Reading {
            return self.status;
        }
        if self.received != self.options.file_bytes
            || self.len != 0
            || self.decoder.finish().is_err()
        {
            self.fail(Status::Incomplete, Code::Incomplete);
        } else if let Err(code) = self.flush_bucket() {
            self.fail(Status::Invalid, code);
        } else {
            self.status = Status::CompleteRecorded;
        }
        self.status
    }
    pub fn cancel(&mut self) -> NativePhysicsPreviewStatusV1 {
        if self.status == Status::Reading {
            self.fail(Status::Cancelled, Code::Cancelled);
        }
        self.status
    }
}

// Preserve the strict public wrapper's original storage and semantics.
#[repr(transparent)]
pub struct NativePhysicsPreviewV1(PreviewCore<NativePhysicsSeriesDecoderV1>);
/// Recorded playback accepts a validated schema2 or schema3 header. No
/// receipt token, numerical engine, or external verification is exposed.
#[repr(transparent)]
pub struct NativePhysicsRecordedPreviewV2(PreviewCore<NativePhysicsSeriesDecoderV2>);
pub const NATIVE_PHYSICS_RECORDED_PREVIEW_INLINE_BYTES_V2: usize =
    size_of::<NativePhysicsRecordedPreviewV2>();
macro_rules! preview_api {
    ($preview:ty) => {
        impl $preview {
            pub fn new(options: NativePhysicsPreviewOptionsV1) -> Self {
                Self(PreviewCore::new(options))
            }
            pub fn status(&self) -> NativePhysicsPreviewStatusV1 {
                self.0.status()
            }
            pub fn error(&self) -> Option<NativePhysicsPreviewErrorV1> {
                self.0.error()
            }
            pub fn progress(&self) -> NativePhysicsPreviewProgressV1 {
                self.0.progress()
            }
            pub fn header(&self) -> Option<NativePhysicsSeriesHeaderV1> {
                self.0.header()
            }
            pub fn point(&self, index: u32) -> Option<NativePhysicsSeriesPointV1> {
                self.0.point(index)
            }
            pub fn refuse_oversized_chunk(&mut self, len: u32) -> NativePhysicsPreviewStatusV1 {
                self.0.refuse_oversized_chunk(len)
            }
            pub fn feed(&mut self, chunk: &[u8]) -> NativePhysicsPreviewStatusV1 {
                self.0.feed(chunk)
            }
            pub fn finish(&mut self) -> NativePhysicsPreviewStatusV1 {
                self.0.finish()
            }
            pub fn cancel(&mut self) -> NativePhysicsPreviewStatusV1 {
                self.0.cancel()
            }
        }
    };
}
preview_api!(NativePhysicsPreviewV1);
preview_api!(NativePhysicsRecordedPreviewV2);
impl NativePhysicsRecordedPreviewV2 {
    pub fn schema(&self) -> Option<NativePhysicsRecordedSchemaV2> {
        self.0.decoder.schema()
    }
    pub fn refinement_summary(&self) -> NativePhysicsRecordedRefinementSummaryV1 {
        self.0.decoder.refinement_summary()
    }
}

mod timed_plan;
pub use timed_plan::*;
