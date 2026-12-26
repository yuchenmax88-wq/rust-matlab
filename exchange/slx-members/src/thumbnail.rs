//! Closed passive thumbnail validator for the separately selected SLX profile.
//! No pixel rendering, external links, unknown chunks, or generic PNG import.
use super::{Fault, crc32, inflate_with_flags};
use miniz_oxide::inflate::core::inflate_flags::*;

const CAP: usize = 16_384;
const ROW: usize = 500 * 4 + 1;
const EXPANDED: usize = ROW * 500;
const HEADER: [u8; 13] = [0, 0, 1, 244, 0, 0, 1, 244, 8, 6, 0, 0, 0];

#[derive(Debug, PartialEq, Eq)]
pub enum ThumbnailFault {
    Limit,
    Header,
    Chunk,
    Checksum,
    Stream(Fault),
    Filter,
}
/// Validate a bounded, fixed 500×500 RGBA8 noninterlaced PNG. The accepted
/// ancillary field is pHYs only; input may have 1..8 consecutive IDAT chunks.
/// The zlib stream must consume all packed bytes and expand to exactly 500
/// framed rows, with verified Adler-32, a bounded block count, and filter ≤4.
/// This separate fixed expansion does not increase any ZIP member limit.
pub fn validate_fixed_thumbnail(raw: &[u8]) -> Result<(), ThumbnailFault> {
    use ThumbnailFault::*;
    if raw.len() > CAP {
        return Err(Limit);
    }
    let Some(mut tail) = raw.strip_prefix(b"\x89PNG\r\n\x1a\n") else {
        return Err(Header);
    };
    let mut stage = 0u8;
    let mut chunks = 0u8;
    let mut packed = Vec::new();
    packed.try_reserve_exact(CAP).map_err(|_| Limit)?;
    loop {
        let n =
            u32::from_be_bytes(tail.get(..4).ok_or(Chunk)?.try_into().map_err(|_| Chunk)?) as usize;
        let end = n.checked_add(8).ok_or(Limit)?;
        let next = end.checked_add(4).ok_or(Limit)?;
        let kind = tail.get(4..8).ok_or(Chunk)?;
        let body = tail.get(8..end).ok_or(Chunk)?;
        let actual = u32::from_be_bytes(
            tail.get(end..next)
                .ok_or(Chunk)?
                .try_into()
                .map_err(|_| Chunk)?,
        );
        if crc32(tail.get(4..end).ok_or(Chunk)?) != actual {
            return Err(Checksum);
        }
        tail = tail.get(next..).ok_or(Chunk)?;
        match (stage, kind) {
            (0, b"IHDR") if body == HEADER => stage = 1,
            (1, b"pHYs") if body.len() == 9 && body[8] <= 1 => stage = 2,
            (2, b"IDAT") if chunks < 8 && !body.is_empty() => {
                if body.len() > CAP - packed.len() {
                    return Err(Limit);
                }
                packed.extend_from_slice(body);
                chunks += 1;
            }
            (2, b"IEND") if chunks > 0 && body.is_empty() && tail.is_empty() => break,
            _ => return Err(Chunk),
        }
    }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(EXPANDED).map_err(|_| Limit)?;
    bytes.resize(EXPANDED, 0u8);
    let flags = TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF
        | TINFL_FLAG_STOP_ON_BLOCK_BOUNDARY
        | TINFL_FLAG_PARSE_ZLIB_HEADER;
    let mut left = 128;
    inflate_with_flags(&packed, &mut bytes, &mut left, flags).map_err(Stream)?;
    if bytes.as_chunks::<ROW>().0.iter().any(|row| row[0] > 4) {
        return Err(Filter);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    // Independent Python zlib.compress(...,9) on 1000500 zeros, wrong-length
    // zeros, or a non-allowed leading scanline filter, run-length compacted.
    fn stream(prefix: &[u8], suffix: &[u8]) -> Vec<u8> {
        let mut out = prefix.to_vec();
        out.resize(out.len() + 968, 0);
        out.extend_from_slice(suffix);
        out
    }
    fn zeros(suffix: &[u8]) -> Vec<u8> {
        stream(
            &[
                120, 218, 237, 193, 1, 1, 0, 0, 0, 130, 32, 255, 175, 110, 72, 64, 1,
            ],
            suffix,
        )
    }
    fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut out = (data.len() as u32).to_be_bytes().to_vec();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        out.extend_from_slice(&crc32(&out[4..]).to_be_bytes());
        out
    }
    fn png(head: &[u8], parts: &[&[u8]], extra: Option<(&[u8; 4], &[u8])>) -> Vec<u8> {
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        out.extend(chunk(b"IHDR", head));
        out.extend(chunk(b"pHYs", &[0, 0, 0, 1, 0, 0, 0, 1, 1]));
        for part in parts {
            out.extend(chunk(b"IDAT", part));
        }
        if let Some((kind, data)) = extra {
            out.extend(chunk(kind, data));
        }
        out.extend(chunk(b"IEND", b""));
        out
    }
    #[test]
    fn fixed_png_bounds_and_error_classes() {
        let z = zeros(&[240, 98, 69, 21, 0, 1]);
        let mut image = png(&HEADER, &[&z], None);
        assert_eq!(validate_fixed_thumbnail(&image), Ok(()));
        assert_eq!(
            validate_fixed_thumbnail(&png(&HEADER, &[&z[..30], &z[30..]], None)),
            Ok(())
        );
        let mut h = HEADER;
        for (i, delta) in [(3, 1), (7, 1), (8, 1), (9, 1), (10, 1), (11, 1), (12, 1)] {
            h[i] ^= delta;
            assert!(validate_fixed_thumbnail(&png(&h, &[&z], None)).is_err());
            h[i] ^= delta;
        }
        for extra in [b"tEXt", b"iTXt", b"IHDR", b"pHYs", b"tIME"] {
            assert_eq!(
                validate_fixed_thumbnail(&png(&HEADER, &[&z], Some((extra, b"test")))),
                Err(ThumbnailFault::Chunk)
            );
        }
        assert!(validate_fixed_thumbnail(&png(&HEADER, &[], None)).is_err());
        assert!(validate_fixed_thumbnail(&png(&HEADER, &[&z[0..0]], None)).is_err());
        assert!(validate_fixed_thumbnail(&png(&HEADER, &[&z[..1]; 9], None)).is_err());
        let n = image.len();
        image[n - 1] ^= 1;
        assert_eq!(
            validate_fixed_thumbnail(&image),
            Err(ThumbnailFault::Checksum)
        );
        image[n - 1] ^= 1;
        assert!(validate_fixed_thumbnail(&image[..n - 1]).is_err());
        image.push(0);
        assert!(validate_fixed_thumbnail(&image).is_err());
        assert_eq!(
            validate_fixed_thumbnail(&vec![0; CAP + 1]),
            Err(ThumbnailFault::Limit)
        );
        let mut imp = z.clone();
        *imp.last_mut().unwrap() ^= 1;
        assert!(matches!(
            validate_fixed_thumbnail(&png(&HEADER, &[&imp], None)),
            Err(ThumbnailFault::Stream(_))
        ));
        for q in [
            &z[..z.len() - 1],
            &zeros(&[112, 98, 69, 20, 0, 1]),
            &zeros(&[112, 99, 69, 22, 0, 1]),
        ] {
            assert!(matches!(
                validate_fixed_thumbnail(&png(&HEADER, &[q], None)),
                Err(ThumbnailFault::Stream(_))
            ));
        }
        let mut trailing = z.clone();
        trailing.push(0);
        assert!(matches!(
            validate_fixed_thumbnail(&png(&HEADER, &[&trailing], None)),
            Err(ThumbnailFault::Stream(Fault::Trailing))
        ));
        let bad = stream(
            &[
                120, 218, 237, 193, 33, 1, 0, 0, 0, 2, 32, 139, 255, 47, 59, 68, 160, 1,
            ],
            &[224, 197, 0, 158, 141, 0, 6],
        );
        assert_eq!(
            validate_fixed_thumbnail(&png(&HEADER, &[&bad], None)),
            Err(ThumbnailFault::Filter)
        );
        let mut blocks = z[..2].to_vec();
        for _ in 0..128 {
            blocks.extend_from_slice(&[0, 0, 0, 255, 255]);
        }
        blocks.extend_from_slice(&z[2..]);
        assert_eq!(
            validate_fixed_thumbnail(&png(&HEADER, &[&blocks], None)),
            Err(ThumbnailFault::Stream(Fault::BlockLimit))
        );
    }
}
