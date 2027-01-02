//! Actual ordinary FFT receipts and typed lower prefixes.
use crate::resource_context_v1::ledger_v1::*;
use std::fmt::{self, Display, Write};
pub(crate) const RESPONSE_EXTRA: usize = 256;
pub(crate) const RESPONSE_ROW: usize = 1536;
pub(crate) const ERROR_BOUND: usize = 2048;
fn opt<T: Display>(o: &mut impl Write, v: Option<T>) -> fmt::Result {
    if let Some(v) = v {
        write!(o, "{v}")
    } else {
        o.write_str("null")
    }
}
fn owner(o: &mut impl Write, id: Option<ResourceOwnerIdV1>) -> fmt::Result {
    if let Some(id) = id {
        write!(
            o,
            "{{\"slot\":{},\"generation\":{}}}",
            id.slot, id.generation
        )
    } else {
        o.write_str("null")
    }
}
fn direction(inverse: bool) -> &'static str {
    if inverse { "inverse" } else { "forward" }
}
fn dtype(complex: bool) -> &'static str {
    if complex { "complex128" } else { "f64" }
}
fn counts(o: &mut impl Write, c: &NativeFftCountsV1) -> fmt::Result {
    write!(
        o,
        "{{\"copied_pairs\":{},\"twiddles\":{},\"butterflies\":{},\"normalized_pairs\":{},\"adoption_words\":{}}}",
        c.copied_pairs, c.twiddles, c.butterflies, c.normalized_pairs, c.adoption_words
    )
}
pub(crate) fn write_receipt(o: &mut impl Write, r: &NativeFftReceiptV1) -> fmt::Result {
    write!(
        o,
        "{{\"direction\":\"{}\",\"input_dtype\":\"{}\",\"n\":{},\"source_owner_ids\":[",
        direction(r.inverse),
        dtype(r.complex),
        r.n
    )?;
    owner(o, r.source_owner_ids[0])?;
    o.write_char(',')?;
    owner(o, r.source_owner_ids[1])?;
    o.write_str("],\"source_capacity_bytes\":[")?;
    opt(o, r.source_capacity_bytes[0])?;
    o.write_char(',')?;
    opt(o, r.source_capacity_bytes[1])?;
    o.write_str("],\"output_owner_ids\":[")?;
    owner(o, Some(r.output_owner_ids[0]))?;
    o.write_char(',')?;
    owner(o, Some(r.output_owner_ids[1]))?;
    write!(
        o,
        "],\"output_capacity_bytes\":[{},{}],\"reserved_work\":{},\"paid_work\":{},\"counts\":",
        r.output_capacity_bytes[0], r.output_capacity_bytes[1], r.reserved_work, r.paid_work
    )?;
    counts(o, &r.counts)?;
    o.write_char('}')
}
fn phase(p: NativeFftPhaseV1) -> &'static str {
    use NativeFftPhaseV1::*;
    match p {
        Bind => "bind",
        Admission => "admission",
        Allocate => "allocate",
        Copy => "copy",
        Twiddle => "twiddle",
        Butterfly => "butterfly",
        Normalize => "normalize",
        Adopt => "adopt",
        Prepare => "prepare",
        Commit => "commit",
    }
}
pub(crate) fn write_error(o: &mut impl Write, e: &NativeFftErrorV1) -> fmt::Result {
    use NativeFftCauseV1::*;
    let cause = match e.cause {
        Ledger(_) => "ledger",
        ForeignContext => "foreign-context",
        WrongJob => "wrong-job",
        Shape => "shape",
        Length => "length",
        Nonfinite { .. } => "nonfinite",
        Invariant => "invariant",
    };
    write!(
        o,
        "{{\"direction\":\"{}\",\"input_dtype\":\"{}\",\"n\":{},\"phase\":\"{}\",\"site\":{{\"stage_length\":",
        direction(e.inverse),
        dtype(e.complex),
        e.n,
        phase(e.phase)
    )?;
    opt(o, e.site.stage_length)?;
    o.write_str(",\"j\":")?;
    opt(o, e.site.j)?;
    o.write_str(",\"block\":")?;
    opt(o, e.site.block)?;
    o.write_str(",\"offset\":")?;
    opt(o, e.site.offset)?;
    o.write_str(",\"plane\":")?;
    opt(o, e.site.plane)?;
    write!(o, "}},\"cause\":\"{cause}\",\"raw_bits\":")?;
    if let Nonfinite { raw_bits } = e.cause {
        write!(o, "\"{raw_bits:016x}\"")?;
    } else {
        o.write_str("null")?;
    }
    o.write_str(",\"ledger\":")?;
    if let Ledger(ref le) = e.cause {
        super::native_lu_wire::ledger_error(o, le)?;
    } else {
        o.write_str("null")?;
    }
    o.write_str(",\"counts\":")?;
    counts(o, &e.counts)?;
    write!(o, ",\"paid_work\":{}}}", e.paid_work)
}
