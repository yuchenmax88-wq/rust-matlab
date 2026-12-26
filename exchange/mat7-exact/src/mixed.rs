//! Explicit mixed Level5 data transport. Never a fallback for the old decoder.
use super::*;

#[derive(Clone, Copy, Debug)]
enum Wire {
    Direct,
    Zlib,
}
#[derive(Debug)]
struct MixedSpan {
    kind: Wire,
    wire: Range<usize>,
    body: Option<Range<usize>>,
}
#[derive(Debug)]
pub struct MixedMemberInfo {
    pub kind: &'static str,
    pub wire_offset: usize,
    pub wire_bytes: usize,
    pub wire_sha256: String,
    pub packed_offset: Option<usize>,
    pub packed_bytes: Option<usize>,
    pub clear_offset: usize,
    pub clear_bytes: usize,
    pub clear_sha256: String,
    pub calls: usize,
    pub work: usize,
}
#[derive(Debug)]
pub struct MixedDecoded {
    pub source_sha256: String,
    pub clear_sha256: String,
    pub source_bytes: usize,
    pub clear_bytes: usize,
    pub source_endian: &'static str,
    pub clear_capacity: usize,
    pub members: Vec<MixedMemberInfo>,
    pub direct_members: usize,
    pub direct_bytes: usize,
    pub compressed_members: usize,
    pub inflater: Ledger,
    pub adapter_prepaid_work: usize,
    pub total_prepaid_work: usize,
    pub transport_peak_bound: usize,
    pub codec_peak_bound: usize,
    pub mat: Mat5,
}
impl MixedDecoded {
    pub fn import(&self, requested: &[&str]) -> Result<mat5::Imported> {
        self.mat.import_exact(requested)
    }
}
fn preflight_mixed(raw: &[u8], e: Order) -> Result<Vec<MixedSpan>> {
    let mut p = HEADER;
    let mut out = Vec::new();
    while p < raw.len() {
        if out.len() >= TOP_LIMIT {
            return Err(at("MIXED_LIMIT", p, "more than 128 top-level matrices"));
        }
        let tag = raw
            .get(p..p + 8)
            .ok_or_else(|| at("MIXED_FRAME", p, "truncated regular top tag"))?;
        let n = e.u32(word(tag, 4)) as usize;
        let begin = p + 8;
        match e.u32(word(tag, 0)) {
            14 => {
                let end = n
                    .checked_add(7)
                    .map(|n| n & !7)
                    .and_then(|n| begin.checked_add(n))
                    .ok_or_else(|| at("MIXED_FRAME", p, "matrix count overflow"))?;
                let wire = raw
                    .get(p..end)
                    .ok_or_else(|| at("MIXED_FRAME", p, "truncated direct matrix"))?;
                matrix_envelope(wire, e, p)?;
                out.push(MixedSpan {
                    kind: Wire::Direct,
                    wire: p..end,
                    body: None,
                });
                p = end;
            }
            15 => {
                let end = begin
                    .checked_add(n)
                    .ok_or_else(|| at("MIXED_FRAME", p, "compressed count overflow"))?;
                if n == 0 || end > raw.len() {
                    return Err(at("MIXED_FRAME", p, "empty or truncated compressed body"));
                }
                out.push(MixedSpan {
                    kind: Wire::Zlib,
                    wire: p..end,
                    body: Some(begin..end),
                });
                p = end;
            }
            _ => {
                return Err(at(
                    "MIXED_TOP",
                    p,
                    "expected regular miMATRIX or unpadded miCOMPRESSED",
                ));
            }
        }
    }
    if !out.iter().any(|m| matches!(m.kind, Wire::Direct))
        || !out.iter().any(|m| matches!(m.kind, Wire::Zlib))
    {
        return Err("P_MAT7_MIXED_FORMAT expected both direct and compressed matrices; use the explicitly chosen single-transport reader otherwise".into());
    }
    Ok(out)
}
/// Validate the whole explicitly mixed carrier before selection. Every regular
/// direct body occupies the same clear-byte budget as an inflated matrix.
pub fn decode_mixed(raw: &[u8]) -> Result<MixedDecoded> {
    if raw.len() > MAX_BYTES {
        return Err("P_MAT7_MIXED_LIMIT source exceeds 2MiB".into());
    }
    let e = header(raw)?;
    let frames = preflight_mixed(raw, e)?;
    let direct_members = frames
        .iter()
        .filter(|m| matches!(m.kind, Wire::Direct))
        .count();
    let compressed_members = frames.len() - direct_members;
    let direct_bytes = frames
        .iter()
        .filter(|m| matches!(m.kind, Wire::Direct))
        .map(|m| m.wire.len())
        .sum::<usize>();
    let packed_sum = frames
        .iter()
        .filter_map(|m| m.body.as_ref())
        .map(Range::len)
        .sum::<usize>();
    let compressed_cap = (MAX_BYTES - HEADER)
        .checked_sub(direct_bytes)
        .ok_or("P_MAT7_MIXED_LIMIT direct matrix bytes exceed clear cap")?
        .min(
            packed_sum
                .checked_mul(64)
                .ok_or("P_MAT7_MIXED_LIMIT ratio bound overflow")?,
        );
    if compressed_cap == 0 {
        return Err("P_MAT7_MIXED_LIMIT no compressed clear-byte budget remains".into());
    }
    let clear_capacity = HEADER + direct_bytes + compressed_cap;
    let adapter_prepaid_work = 200000
        + 4 * raw.len()
        + 4 * clear_capacity
        + 2 * direct_bytes
        + 16 * SCALARS
        + 6 * 1024 * 1024;
    let mut policy = Policy::narrow();
    policy.expanded_member = compressed_cap;
    policy.expanded_total = compressed_cap;
    policy.work = policy.work.min(
        WORK_LIMIT
            .checked_sub(adapter_prepaid_work)
            .ok_or("P_MAT7_MIXED_LIMIT adapter work bound")?,
    );
    let mut inflater = Batch::new(policy)
        .map_err(|x| format!("P_MAT7_MIXED_LIMIT invalid bounded inflater policy {x:?}"))?;
    let mut clear = Vec::new();
    clear
        .try_reserve_exact(clear_capacity)
        .map_err(|_| "P_MAT7_MIXED_LIMIT clear allocation")?;
    if clear.capacity() != clear_capacity {
        return Err("P_MAT7_MIXED_LIMIT clear capacity".into());
    }
    clear.extend_from_slice(&raw[..HEADER]);
    let mut members = Vec::new();
    for frame in frames {
        let wire = &raw[frame.wire.clone()];
        let offset = frame.wire.start;
        let clear_offset = clear.len();
        let mut info = MixedMemberInfo {
            kind: "miMATRIX",
            wire_offset: offset,
            wire_bytes: wire.len(),
            wire_sha256: digest(wire),
            packed_offset: None,
            packed_bytes: None,
            clear_offset,
            clear_bytes: wire.len(),
            clear_sha256: String::new(),
            calls: 0,
            work: 0,
        };
        match frame.kind {
            Wire::Direct => {
                info.clear_sha256 = info.wire_sha256.clone();
                if wire.len() > clear_capacity - clear.len() {
                    return Err(at("MIXED_LIMIT", offset, "combined clear exceeds bound"));
                }
                clear.extend_from_slice(wire);
            }
            Wire::Zlib => {
                let body = frame
                    .body
                    .ok_or("P_MAT7_MIXED_FRAME missing compressed body")?;
                let before = *inflater.ledger();
                let value = inflater
                    .decode(&raw[body.clone()])
                    .map_err(|x| at("MIXED_ZLIB", offset, &format!("{x:?}")))?;
                matrix_envelope(&value, e, offset)?;
                if value.len() > clear_capacity - clear.len() {
                    return Err(at("MIXED_LIMIT", offset, "combined clear exceeds bound"));
                }
                let after = *inflater.ledger();
                info.kind = "miCOMPRESSED";
                info.packed_offset = Some(body.start);
                info.packed_bytes = Some(body.len());
                info.clear_bytes = value.len();
                info.clear_sha256 = digest(&value);
                info.calls = after.calls - before.calls;
                info.work = after.work - before.work;
                clear.extend_from_slice(&value);
            }
        }
        members.push(info);
    }
    let ledger = *inflater.ledger();
    if ledger.failed
        || ledger.packed_bytes != packed_sum
        || ledger.consumed_bytes != packed_sum
        || ledger.decoded_bytes != clear.len() - HEADER - direct_bytes
        || ledger.produced_bytes != ledger.decoded_bytes
        || ledger.accepted_members != compressed_members
        || members.len() != direct_members + compressed_members
    {
        return Err("P_MAT7_MIXED_ZLIB mismatched successful member accounting".into());
    }
    if clear.capacity() != clear_capacity {
        return Err("P_MAT7_MIXED_LIMIT unexpected clear buffer growth".into());
    }
    let total_prepaid_work = adapter_prepaid_work + ledger.work;
    if total_prepaid_work > WORK_LIMIT {
        return Err("P_MAT7_MIXED_LIMIT total prepaid work".into());
    }
    let clear_bytes = clear.len();
    let source_sha256 = digest(raw);
    let clear_sha256 = digest(&clear);
    let mat = Mat5::decode_exact(&clear).map_err(|e| format!("P_MAT7_MIXED_CONTENT {e}"))?;
    if mat.variables.len() != members.len() || mat.bytes != clear_bytes || mat.components > SCALARS
    {
        return Err("P_MAT7_MIXED_CONTENT wrong whole carrier accounting".into());
    }
    let transport_peak_bound = raw.len()
        + clear_capacity
        + ledger.peak_buffers
        + raw.len().max(clear_capacity)
        + 72
        + META_BYTES;
    let codec_peak_bound = raw.len() + clear_capacity + 2 * mat.components * 8 + META_BYTES;
    Ok(MixedDecoded {
        source_sha256,
        clear_sha256,
        source_bytes: raw.len(),
        clear_bytes,
        source_endian: e.label(),
        clear_capacity,
        members,
        direct_members,
        direct_bytes,
        compressed_members,
        inflater: ledger,
        adapter_prepaid_work,
        total_prepaid_work,
        transport_peak_bound,
        codec_peak_bound,
        mat,
    })
}
