//! Exact mxDOUBLE storage planes for the explicit experimental profile only.
//! Shared enclosing Level5 framing/flags/name/limits stay in mat5.rs.
use super::*;
use crate::Matrix;
const MI_UINT8: u16 = 2;
const MI_INT16: u16 = 3;
const MI_UINT16: u16 = 4;

pub(super) fn read_plane(
    inner: &mut Cursor<'_>,
    rows: usize,
    cols: usize,
    side: &'static str,
) -> Result<(Matrix, &'static str)> {
    let tag = inner.tag()?;
    let (width, label) = match tag.kind {
        MI_UINT8 => (1, "miUINT8"),
        MI_INT16 => (2, "miINT16"),
        MI_UINT16 => (2, "miUINT16"),
        MI_INT32 => (4, "miINT32"),
        MI_DOUBLE if tag.small.is_none() => (8, "miDOUBLE"),
        _ => {
            return Err(at(
                "STORAGE",
                tag.offset,
                "expected exact mxDOUBLE plane storage (miUINT8, miINT16, miUINT16, miINT32, or regular miDOUBLE)",
            ));
        }
    };
    let count = rows * cols; // already bounded by shared dimensions() and scalar budget.
    let expected = count
        .checked_mul(width)
        .ok_or_else(|| at("LIMIT", tag.offset, "numeric plane byte count overflow"))?;
    if tag.count != expected {
        return Err(at(
            "FRAME",
            tag.offset,
            &format!("{side} payload does not match dimensions and storage width"),
        ));
    }
    let value = inner.payload(tag)?; // exact frame and zero padding, both tag forms.
    let mut real = vec![0.; count];
    for (index, bytes) in value.data.chunks_exact(width).enumerate() {
        // All admitted integer widths have magnitude <= 2^31 (or 2^16-1),
        // so loading the declared MATLAB DOUBLE class is an exact conversion.
        // This does not interpret an mxINT class as double.
        let number = match tag.kind {
            MI_UINT8 => f64::from(bytes[0]),
            MI_INT16 => f64::from(inner.endian.u16(word(bytes, 0)) as i16),
            MI_UINT16 => f64::from(inner.endian.u16(word(bytes, 0))),
            MI_INT32 => f64::from(inner.endian.u32(word(bytes, 0)) as i32),
            MI_DOUBLE => inner.endian.f64(word(bytes, 0)),
            _ => unreachable!("checked exact storage type"),
        };
        if !number.is_finite() {
            return Err(at(
                "NONFINITE",
                tag.offset,
                &format!("non-finite {side} component"),
            ));
        }
        real[(index % rows) * cols + index / rows] = number;
    }
    Ok((
        Matrix::new(rows, cols, real)
            .map_err(|_| at("SHAPE", tag.offset, "invalid dense binary64 plane"))?,
        label,
    ))
}
