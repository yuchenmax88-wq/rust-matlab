//! Explicit Level5 zlib transport subset only. One miCOMPRESSED per miMATRIX;
//! exact unpadded physical transport; one whole B63 mxDOUBLE data validation.
//! No source code/model execution, no decompression dependency in core.
#![forbid(unsafe_code)]
use ruat::{
    Result,
    content_digest::sha256,
    exchange::mat5::{self, Mat5},
};
use ruat_zlib_bounded::{Batch, Ledger, Policy};
use std::{fmt::Write as _, ops::Range};
pub const MAX_BYTES: usize = mat5::FILE_LIMIT;
const HEADER: usize = 128;
const TOP_LIMIT: usize = 128;
const SCALARS: usize = 200_000; // existing exact B63 expanded scalar limit, never increased.
const WORK_LIMIT: usize = 48 * 1024 * 1024;
const META_BYTES: usize = 128 * 1024;
#[derive(Clone, Copy)]
enum Order {
    Little,
    Big,
}
impl Order {
    fn u32(self, x: [u8; 4]) -> u32 {
        match self {
            Self::Little => u32::from_le_bytes(x),
            Self::Big => u32::from_be_bytes(x),
        }
    }
    fn u16(self, x: [u8; 2]) -> u16 {
        match self {
            Self::Little => u16::from_le_bytes(x),
            Self::Big => u16::from_be_bytes(x),
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Little => "little",
            Self::Big => "big",
        }
    }
}
fn word<const N: usize>(b: &[u8], i: usize) -> [u8; N] {
    b[i..i + N].try_into().expect("fixed checked field")
}
fn at(code: &str, offset: usize, detail: &str) -> String {
    format!("P_MAT7_{code} at byte {offset}: {detail}")
}
fn header(raw: &[u8]) -> Result<Order> {
    if !raw.starts_with(b"MATLAB 5.0 MAT-file") {
        return Err("P_MAT7_FORMAT expected Level5 MAT with only compressed matrices".into());
    }
    let h = raw
        .get(..HEADER)
        .ok_or("P_MAT7_HEADER truncated Level5 header")?;
    let d = &h[..116];
    let n = d.iter().position(|&v| v == 0).unwrap_or(116);
    if !d[..n].iter().all(|v| (b' '..=b'~').contains(v)) || d[n..].iter().any(|&x| x != 0) {
        return Err("P_MAT7_HEADER invalid description framing".into());
    }
    if !h[116..124].iter().all(|&x| x == 0) && !h[116..124].iter().all(|&x| x == b' ') {
        return Err("P_MAT7_HEADER unsupported subsystem offset".into());
    }
    let e = match &h[126..128] {
        b"IM" => Order::Little,
        b"MI" => Order::Big,
        _ => return Err("P_MAT7_HEADER invalid endian indicator".into()),
    };
    if e.u16(word(h, 124)) != 0x100 {
        return Err("P_MAT7_HEADER unsupported Level5 version".into());
    }
    Ok(e)
}
#[derive(Debug)]
struct Span {
    header: usize,
    body: Range<usize>,
}
fn preflight(raw: &[u8], order: Order) -> Result<Vec<Span>> {
    let mut p = HEADER;
    let mut out = Vec::new();
    while p < raw.len() {
        if out.len() >= TOP_LIMIT {
            return Err(at("LIMIT", p, "more than 128 compressed members"));
        }
        let a = raw
            .get(p..p + 8)
            .ok_or_else(|| at("FRAME", p, "truncated top tag"))?;
        if order.u32(word(a, 0)) != 15 {
            return Err(at(
                "TOP",
                p,
                "expected regular miCOMPRESSED; no padding/mixed top-level element",
            ));
        }
        let n = order.u32(word(a, 4)) as usize;
        let begin = p + 8;
        let end = begin
            .checked_add(n)
            .ok_or_else(|| at("FRAME", p, "compressed count overflow"))?;
        if n == 0 || end > raw.len() {
            return Err(at("FRAME", p, "invalid or truncated compressed byte span"));
        }
        out.push(Span {
            header: p,
            body: begin..end,
        });
        p = end;
    }
    if out.is_empty() {
        return Err("P_MAT7_FRAME expected at least one compressed matrix".into());
    }
    Ok(out)
}
fn matrix_envelope(clear: &[u8], e: Order, offset: usize) -> Result<()> {
    let a = clear
        .get(..8)
        .ok_or_else(|| at("INNER", offset, "not a complete regular miMATRIX"))?;
    if e.u32(word(a, 0)) != 14 {
        return Err(at("INNER", offset, "expected exactly one regular miMATRIX"));
    }
    let n = e.u32(word(a, 4)) as usize;
    let aligned = n
        .checked_add(7)
        .map(|x| x & !7)
        .and_then(|x| x.checked_add(8))
        .ok_or_else(|| at("INNER", offset, "matrix count overflow"))?;
    if aligned != clear.len() || clear[8 + n..].iter().any(|&b| b != 0) {
        return Err(at(
            "INNER",
            offset,
            "extra/truncated inner data or nonzero alignment padding",
        ));
    }
    Ok(())
}
fn digest(data: &[u8]) -> String {
    let mut o = String::with_capacity(64);
    for b in sha256(data) {
        write!(&mut o, "{b:02x}").expect("String write")
    }
    o
}
#[derive(Debug)]
pub struct MemberInfo {
    pub header: usize,
    pub packed_offset: usize,
    pub packed: usize,
    pub expanded: usize,
    pub packed_sha256: String,
    pub expanded_sha256: String,
    pub calls: usize,
    pub work: usize,
}
#[derive(Debug)]
pub struct Decoded {
    pub source_sha256: String,
    pub clear_sha256: String,
    pub source_bytes: usize,
    pub clear_bytes: usize,
    pub source_endian: &'static str,
    pub clear_capacity: usize,
    pub members: Vec<MemberInfo>,
    pub inflater: Ledger,
    pub adapter_prepaid_work: usize,
    pub total_prepaid_work: usize,
    pub transport_peak_bound: usize,
    pub codec_peak_bound: usize,
    pub mat: Mat5,
}
impl Decoded {
    /// All input validated before any variable selection. The old B63 exact profile
    /// retains MATLAB logical class; no source history or code.
    pub fn import(&self, requested: &[&str]) -> Result<mat5::Imported> {
        self.mat.import_exact(requested)
    }
}
/// Bounded one-shot immutable transport. No partial output or cleared MAT file exposed.
pub fn decode(raw: &[u8]) -> Result<Decoded> {
    if raw.len() > MAX_BYTES {
        return Err("P_MAT7_LIMIT compressed source exceeds 2MiB".into());
    }
    let e = header(raw)?;
    let frames = preflight(raw, e)?;
    let sum_packed = frames.iter().map(|x| x.body.len()).sum::<usize>();
    let clear_capacity = HEADER
        + (MAX_BYTES - HEADER).min(
            sum_packed
                .checked_mul(64)
                .ok_or("P_MAT7_LIMIT ratio bound overflow")?,
        );
    let adapter_prepaid_work =
        200000 + 4 * raw.len() + 4 * clear_capacity + 16 * SCALARS + 6 * 1024 * 1024;
    let mut policy = Policy::narrow();
    policy.expanded_member = clear_capacity - HEADER;
    policy.expanded_total = clear_capacity - HEADER;
    policy.work = policy.work.min(
        WORK_LIMIT
            .checked_sub(adapter_prepaid_work)
            .ok_or("P_MAT7_LIMIT adapter work bound")?,
    );
    let mut inflater = Batch::new(policy)
        .map_err(|x| format!("P_MAT7_LIMIT invalid bounded inflater policy {x:?}"))?;
    let mut clear = Vec::new();
    clear
        .try_reserve_exact(clear_capacity)
        .map_err(|_| "P_MAT7_LIMIT clear allocation")?;
    if clear.capacity() != clear_capacity {
        return Err("P_MAT7_LIMIT clear capacity".into());
    }
    clear.extend_from_slice(&raw[..HEADER]);
    let source_sha256 = digest(raw);
    let mut members = Vec::new();
    for frame in frames {
        let before = *inflater.ledger();
        let packed = &raw[frame.body.clone()];
        let value = match inflater.decode(packed) {
            Ok(value) => value,
            Err(fault) => {
                let l = inflater.ledger();
                return Err(at(
                    "ZLIB",
                    frame.header,
                    &format!(
                        "{fault:?}; accepted={} attempts={} packed={} decoded={} consumed={} produced={} reserved={} calls={} work={} peak={} failed={}",
                        l.accepted_members,
                        l.attempts,
                        l.packed_bytes,
                        l.decoded_bytes,
                        l.consumed_bytes,
                        l.produced_bytes,
                        l.reserved_bytes,
                        l.calls,
                        l.work,
                        l.peak_buffers,
                        l.failed
                    ),
                ));
            }
        };
        matrix_envelope(&value, e, frame.header)?;
        if value.len() > clear_capacity - clear.len() {
            return Err(at("LIMIT", frame.header, "combined clear exceeds bound"));
        }
        let after = *inflater.ledger();
        let m = MemberInfo {
            header: frame.header,
            packed_offset: frame.body.start,
            packed: packed.len(),
            expanded: value.len(),
            packed_sha256: digest(packed),
            expanded_sha256: digest(&value),
            calls: after.calls - before.calls,
            work: after.work - before.work,
        };
        clear.extend_from_slice(&value);
        members.push(m);
    }
    let ledger = *inflater.ledger();
    if ledger.failed
        || ledger.packed_bytes != sum_packed
        || ledger.consumed_bytes != sum_packed
        || ledger.decoded_bytes != clear.len() - HEADER
        || ledger.produced_bytes != ledger.decoded_bytes
        || ledger.accepted_members != members.len()
    {
        return Err("P_MAT7_ZLIB mismatched successful member accounting".into());
    }
    if clear.capacity() != clear_capacity {
        return Err("P_MAT7_LIMIT unexpected clear buffer growth".into());
    }
    let total_prepaid_work = adapter_prepaid_work + ledger.work;
    if total_prepaid_work > WORK_LIMIT {
        return Err("P_MAT7_LIMIT total prepaid work".into());
    }
    let clear_bytes = clear.len();
    let clear_sha256 = digest(&clear);
    // Same existing Level5 exact decoder checks ALL array contents and duplicates,
    // source flags and dimensions. No model or executable data interpreted.
    let mat = Mat5::decode_exact(&clear).map_err(|e| format!("P_MAT7_CONTENT {e}"))?;
    if mat.variables.len() != members.len() || mat.bytes != clear_bytes || mat.components > SCALARS
    {
        return Err("P_MAT7_CONTENT wrong whole carrier accounting".into());
    }
    let transport_peak_bound =
        raw.len() + clear_capacity + ledger.peak_buffers + raw.len().max(clear_capacity) + 72;
    let codec_peak_bound = raw.len() + clear_capacity + 2 * mat.components * 8 + META_BYTES;
    Ok(Decoded {
        source_sha256,
        clear_sha256,
        source_bytes: raw.len(),
        clear_bytes,
        source_endian: e.label(),
        clear_capacity,
        members,
        inflater: ledger,
        adapter_prepaid_work,
        total_prepaid_work,
        transport_peak_bound,
        codec_peak_bound,
        mat,
    })
}
