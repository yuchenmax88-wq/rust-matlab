//! Passive bounded RFC1950 member decoder. No file format, path, model, script
//! or publication knowledge. Caller validates framing/identity and retains no
//! partial result if any later member fails. The budget is poisoned on failure.
#![forbid(unsafe_code)]
use miniz_oxide::inflate::{
    TINFLStatus,
    core::{DecompressorOxide, decompress, inflate_flags::*},
};
use std::mem::size_of;
const MIB: usize = 1024 * 1024;
const CALL_WORK: usize = 4096;
const MEMBER_WORK: usize = 4096;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    pub packed_member: usize,
    pub packed_total: usize,
    pub expanded_member: usize,
    pub expanded_total: usize,
    pub ratio: usize,
    pub members: usize,
    pub member_calls: usize,
    pub total_calls: usize,
    pub work: usize,
}
impl Policy {
    /// Shared hard ceilings. A profile can choose a strictly smaller policy.
    pub const fn narrow() -> Self {
        Self {
            packed_member: 2 * MIB,
            packed_total: 2 * MIB,
            expanded_member: 2 * MIB,
            expanded_total: 2 * MIB,
            ratio: 64,
            members: 128,
            member_calls: 128,
            total_calls: 512,
            work: 16 * MIB,
        }
    }
    fn valid(self) -> bool {
        let m = Self::narrow();
        let values = [
            (self.packed_member, m.packed_member),
            (self.packed_total, m.packed_total),
            (self.expanded_member, m.expanded_member),
            (self.expanded_total, m.expanded_total),
            (self.ratio, m.ratio),
            (self.members, m.members),
            (self.member_calls, m.member_calls),
            (self.total_calls, m.total_calls),
            (self.work, m.work),
        ];
        values.iter().all(|&(x, hi)| x > 0 && x <= hi)
            && self.packed_member <= self.packed_total
            && self.expanded_member <= self.expanded_total
            && self.member_calls <= self.total_calls
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Limit,
    Header,
    Trailing,
    Checksum,
    InvalidStream,
    BlockLimit,
    OutputLimit,
    WorkLimit,
    Allocation,
    Poisoned,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    /// Only fully consumed/checksummed members contribute accepted_members and decoded_bytes.
    pub accepted_members: usize,
    pub attempts: usize,
    pub packed_bytes: usize,
    pub decoded_bytes: usize,
    /// Actual low-level bytes consumed/produced even on a failure (including guard byte).
    pub consumed_bytes: usize,
    pub produced_bytes: usize,
    /// Scratch reservation cumulative; copy charged via work; peak includes previous accepted
    /// output sizes, scratch sentinel allocation, exact owned copy and fixed decoder state.
    pub reserved_bytes: usize,
    pub calls: usize,
    pub work: usize,
    pub peak_buffers: usize,
    pub failed: bool,
}
pub struct Batch {
    policy: Policy,
    ledger: Ledger,
}
impl Batch {
    pub fn new(policy: Policy) -> Result<Self, Fault> {
        if !policy.valid() {
            return Err(Fault::Limit);
        }
        Ok(Self {
            policy,
            ledger: Ledger::default(),
        })
    }
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }
    fn charge(&mut self, w: usize) -> Result<(), Fault> {
        let v = self.ledger.work.checked_add(w).ok_or(Fault::WorkLimit)?;
        if v > self.policy.work {
            return Err(Fault::WorkLimit);
        }
        self.ledger.work = v;
        Ok(())
    }
    /// The prior accepted member allocations may still be held by the caller; all counted.
    /// Returns exactly one checksum-validated member, never resized unbounded. If a subsequent
    /// member fails, caller must drop all outputs. No alternative decoding after a failure.
    pub fn decode(&mut self, input: &[u8]) -> Result<Vec<u8>, Fault> {
        if self.ledger.failed {
            return Err(Fault::Poisoned);
        }
        let result = self.decode_inner(input);
        if result.is_err() {
            self.ledger.failed = true
        }
        result
    }
    fn decode_inner(&mut self, input: &[u8]) -> Result<Vec<u8>, Fault> {
        let p = self.policy;
        let packed = input.len();
        self.ledger.attempts += 1;
        if self.ledger.attempts > p.members
            || packed == 0
            || packed > p.packed_member
            || packed > p.packed_total - self.ledger.packed_bytes
        {
            return Err(Fault::Limit);
        }
        self.ledger.packed_bytes += packed;
        // Explicit RFC1950 wrapper: CM=DEFLATE, CINFO<=7, FCHECK and no dictionary.
        if packed < 6
            || input[0] & 15 != 8
            || input[0] >> 4 > 7
            || !u16::from_be_bytes([input[0], input[1]]).is_multiple_of(31)
            || input[1] & 0x20 != 0
        {
            return Err(Fault::Header);
        }
        let bound = p
            .expanded_member
            .min(p.expanded_total - self.ledger.decoded_bytes)
            .min(packed.checked_mul(p.ratio).ok_or(Fault::Limit)?);
        if bound == 0 {
            return Err(Fault::OutputLimit);
        }
        let scratch = bound.checked_add(1).ok_or(Fault::Limit)?;
        // Logical upper-bound accounting before any allocation/inflate, not wall time or RSS.
        // Initial zeroing, output/checksum, owned result copy, input scan, fixed bookkeeping.
        self.charge(MEMBER_WORK + 2 * packed + 4 * scratch)?;
        let mut out = Vec::new();
        out.try_reserve_exact(scratch)
            .map_err(|_| Fault::Allocation)?;
        if out.capacity() != scratch {
            return Err(Fault::Allocation);
        }
        out.resize(scratch, 0);
        self.ledger.reserved_bytes += scratch;
        let retained = self.ledger.decoded_bytes;
        let state_size = size_of::<DecompressorOxide>();
        self.ledger.peak_buffers = self
            .ledger
            .peak_buffers
            .max(retained + scratch + state_size);
        const FLAGS: u32 = TINFL_FLAG_PARSE_ZLIB_HEADER
            | TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF
            | TINFL_FLAG_STOP_ON_BLOCK_BOUNDARY;
        let mut state = DecompressorOxide::default();
        let (mut consumed, mut written, mut calls) = (0, 0, 0);
        loop {
            if calls >= p.member_calls || self.ledger.calls >= p.total_calls {
                return Err(Fault::BlockLimit);
            }
            self.charge(CALL_WORK)?;
            calls += 1;
            self.ledger.calls += 1;
            let tail = &input[consumed..];
            let (status, used, made) = decompress(&mut state, tail, &mut out, written, FLAGS);
            if used > tail.len() || made > out.len() - written {
                return Err(Fault::InvalidStream);
            }
            consumed += used;
            written += made;
            self.ledger.consumed_bytes += used;
            self.ledger.produced_bytes += made;
            // Sentinel can be written once to distinguish exact output bound from excess.
            if written > bound {
                return Err(Fault::OutputLimit);
            }
            match status {
                TINFLStatus::BlockBoundary => continue, // Every call billed even if bytes don't advance.
                TINFLStatus::Done => {
                    if consumed != packed {
                        return Err(Fault::Trailing);
                    }
                    // Copy to exact-sized returned allocation. Scratch doesn't escape or become
                    // falsely counted as only actual output memory. Previous outputs may be held.
                    let mut value = Vec::new();
                    value
                        .try_reserve_exact(written)
                        .map_err(|_| Fault::Allocation)?;
                    if value.capacity() != written {
                        return Err(Fault::Allocation);
                    }
                    self.ledger.peak_buffers = self
                        .ledger
                        .peak_buffers
                        .max(retained + scratch + state_size + written);
                    value.extend_from_slice(&out[..written]);
                    self.ledger.accepted_members += 1;
                    self.ledger.decoded_bytes += written;
                    return Ok(value);
                }
                TINFLStatus::Adler32Mismatch => return Err(Fault::Checksum),
                TINFLStatus::HasMoreOutput => return Err(Fault::OutputLimit),
                _ => return Err(Fault::InvalidStream),
            }
        }
    }
}
