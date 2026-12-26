//! Explicit passive v7 profile. The physical compressed archive is never
//! converted into a fabricated v6 carrier. Logical spans belong to the
//! exact decoded member, not the original file.
#![forbid(unsafe_code)]
pub use ruat_fig_r2024b::MAX_INPUT_BYTES;
use ruat_fig_r2024b::{MAX_INPUT_BYTES as MAX, Rejected, validate_v7_decoded_parts};
const MAGIC: &[u8] = b"MATLAB 5.0 MAT-file";
type Result<T> = std::result::Result<T, Rejected>;
fn u32_at(bytes: &[u8], at: usize) -> Result<u32> {
    let end = at.checked_add(4).ok_or(Rejected("offset-limit"))?;
    Ok(u32::from_le_bytes(
        bytes
            .get(at..end)
            .ok_or(Rejected("short-word"))?
            .try_into()
            .map_err(|_| Rejected("short-word"))?,
    ))
}
use ruat_zlib_bounded::{Batch, Fault, Ledger, Policy};
use std::ops::Range;
#[allow(
    dead_code,
    reason = "Reuse the baseline safe SHA-256 implementation; no other content-addressed field is needed here"
)]
#[path = "../../../src/content_digest.rs"]
mod digest;

pub const WINDOWS_V7_PROFILE: &str = "r2024b-windows-v7-passive-v1";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompressedMember {
    pub tag_offset: usize,
    pub packed: Range<usize>,
    pub packed_sha256: String,
    pub expanded_bytes: usize,
    pub expanded_sha256: String,
}
#[derive(Debug, PartialEq, Eq)]
pub struct CompressedCurve {
    pub source_sha256: String,
    pub members: [CompressedMember; 4],
    /// 1-based index of the independently decoded compressed member.
    pub data_member: usize,
    pub decoded_spans: [Range<usize>; 2],
    pub pairs: [(u64, u64); 4],
    /// Only the shared decoder's deterministic logical budget/allocations,
    /// not process RSS, total host CPU, or semantic parser overhead.
    pub decompression: Ledger,
}
fn sha(bytes: &[u8]) -> String {
    digest::sha256(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn fault(f: Fault) -> Rejected {
    Rejected(match f {
        Fault::Limit => "zlib-limit",
        Fault::Header => "zlib-header",
        Fault::Trailing => "zlib-trailing",
        Fault::Checksum => "zlib-checksum",
        Fault::InvalidStream => "zlib-stream",
        Fault::BlockLimit => "zlib-block-cap",
        Fault::OutputLimit => "zlib-output-cap",
        Fault::WorkLimit => "zlib-work-cap",
        Fault::Allocation => "zlib-allocation",
        Fault::Poisoned => "zlib-poisoned",
    })
}
fn outer(raw: &[u8]) -> Result<[Range<usize>; 4]> {
    if !(128..=MAX).contains(&raw.len())
        || !raw.starts_with(MAGIC)
        || raw[124..128] != [0, 1, b'I', b'M']
    {
        return Err(Rejected("bounded-little-endian-level-five-required"));
    }
    let mut cursor = 128usize;
    let mut spans = Vec::with_capacity(4);
    for _ in 0..4 {
        if raw.len().saturating_sub(cursor) < 8 {
            return Err(Rejected("compressed-role-count"));
        }
        if u32_at(raw, cursor)? != 15 {
            return Err(Rejected("expected-compressed-member"));
        }
        let n = u32_at(raw, cursor + 4)? as usize;
        let start = cursor + 8;
        let end = start
            .checked_add(n)
            .filter(|v| *v <= raw.len())
            .ok_or(Rejected("compressed-span"))?;
        if n == 0 {
            return Err(Rejected("compressed-span"));
        }
        spans.push(start..end);
        cursor = end; // MAT v7 miCOMPRESSED physical stream has no 8-byte padding.
    }
    if cursor != raw.len() {
        return Err(Rejected("unclassified-compressed-tail"));
    }
    let anchor = u64::from_le_bytes(
        raw[116..124]
            .try_into()
            .map_err(|_| Rejected("subsystem-pointer"))?,
    );
    if anchor != (spans[3].start - 8) as u64 {
        return Err(Rejected("subsystem-pointer"));
    }
    spans
        .try_into()
        .map_err(|_| Rejected("compressed-role-count"))
}

fn decode_policy() -> Policy {
    Policy {
        packed_member: MAX,
        packed_total: MAX,
        expanded_member: MAX,
        expanded_total: MAX,
        members: 4,
        ..Policy::narrow()
    }
}

pub fn project_v7_xy(raw: &[u8]) -> Result<CompressedCurve> {
    let spans = outer(raw)?;
    let mut decoder = Batch::new(decode_policy()).map_err(fault)?;
    let mut values = Vec::with_capacity(4);
    for span in &spans {
        values.push(decoder.decode(&raw[span.clone()]).map_err(fault)?);
    }
    let [a, b, c, d]: [Vec<u8>; 4] = values
        .try_into()
        .map_err(|_| Rejected("compressed-role-count"))?;
    let parts = [a.as_slice(), b.as_slice(), c.as_slice(), d.as_slice()];
    let view = validate_v7_decoded_parts(parts)?;
    let decoded_spans = view.decoded_spans();
    if decoded_spans.iter().any(|s| s.end > d.len()) {
        return Err(Rejected("coordinate-decoded-span"));
    }
    let pairs: [(u64, u64); 4] = view
        .pairs()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| Rejected("coordinate-lengths"))?;
    let members = std::array::from_fn(|i| CompressedMember {
        tag_offset: spans[i].start - 8,
        packed: spans[i].clone(),
        packed_sha256: sha(&raw[spans[i].clone()]),
        expanded_bytes: parts[i].len(),
        expanded_sha256: sha(parts[i]),
    });
    Ok(CompressedCurve {
        source_sha256: sha(raw),
        members,
        data_member: 4,
        decoded_spans,
        pairs,
        decompression: *decoder.ledger(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const EMPTY: &[u8] = &[120, 156, 3, 0, 0, 0, 0, 1];
    const ONE_MAT: &[u8] = &[120, 156, 227, 99, 128, 0, 0, 0, 120, 0, 15];
    const TWO_MAT: &[u8] = &[120, 156, 227, 99, 128, 0, 62, 40, 13, 0, 1, 96, 0, 29];
    const RATIO: &[u8] = &[
        120, 156, 237, 193, 1, 13, 0, 0, 0, 194, 160, 247, 79, 109, 15, 7, 20, 0, 0, 0, 240, 110,
        16, 0, 0, 1,
    ];

    // Independent artificial outer frame and Python zlib synthetic streams.
    // Never made by rewriting or recompressing an actual producer witness.
    fn synthetic_frame(streams: [&[u8]; 4]) -> Vec<u8> {
        let mut b = vec![0u8; 128];
        b[..MAGIC.len()].copy_from_slice(MAGIC);
        b[124..128].copy_from_slice(&[0, 1, b'I', b'M']);
        for (i, s) in streams.into_iter().enumerate() {
            if i == 3 {
                let pos = b.len() as u64;
                b[116..124].copy_from_slice(&pos.to_le_bytes());
            }
            b.extend_from_slice(&15u32.to_le_bytes());
            b.extend_from_slice(&(s.len() as u32).to_le_bytes());
            b.extend_from_slice(s);
        }
        b
    }
    fn fail_outer(stream: &[u8], err: &'static str) {
        assert_eq!(
            project_v7_xy(&synthetic_frame([stream, EMPTY, EMPTY, EMPTY])),
            Err(Rejected(err))
        );
    }

    #[test]
    fn standalone_compressed_frames_reject_without_guessing() {
        let good = synthetic_frame([ONE_MAT, ONE_MAT, ONE_MAT, ONE_MAT]);
        assert_eq!(outer(&good).unwrap().len(), 4);
        assert!(project_v7_xy(&good).is_err()); // No actual graphics present.
        // Semantic gate first checks all four nonempty decoded member bounds.
        // Use artificial one-element members at the other three positions,
        // then the extra decoded tag is the exact reason for refusal.
        assert_eq!(
            project_v7_xy(&synthetic_frame([TWO_MAT, ONE_MAT, ONE_MAT, ONE_MAT])),
            Err(Rejected("unclassified-tail"))
        );
        fail_outer(EMPTY, "empty-decoded-member");
        fail_outer(RATIO, "zlib-output-cap");
        let mut dictionary = EMPTY.to_vec();
        dictionary[1] = 0x20;
        while !u16::from_be_bytes([dictionary[0], dictionary[1]]).is_multiple_of(31) {
            dictionary[1] += 1;
        }
        fail_outer(&dictionary, "zlib-header");
        let mut head = EMPTY.to_vec();
        head[0] ^= 1;
        fail_outer(&head, "zlib-header");
        let mut checksum = EMPTY.to_vec();
        *checksum.last_mut().unwrap() ^= 1;
        fail_outer(&checksum, "zlib-checksum");
        fail_outer(&EMPTY[..EMPTY.len() - 1], "zlib-stream");
        let mut trailing = EMPTY.to_vec();
        trailing.push(0);
        fail_outer(&trailing, "zlib-trailing");
        fail_outer(&[EMPTY, EMPTY].concat(), "zlib-trailing");
        let mut too_many = EMPTY[..2].to_vec();
        for _ in 0..128 {
            too_many.extend_from_slice(&[0, 0, 0, 255, 255]);
        }
        too_many.extend_from_slice(&EMPTY[2..]);
        fail_outer(&too_many, "zlib-block-cap");
        for (at, patch) in [
            (128, 14u32.to_le_bytes()),
            (132, 0u32.to_le_bytes()),
            (132, u32::MAX.to_le_bytes()),
            (116, 0u32.to_le_bytes()),
        ] {
            let mut b = good.clone();
            b[at..at + 4].copy_from_slice(&patch);
            assert!(project_v7_xy(&b).is_err());
        }
        let mut tail = good.clone();
        tail.push(0);
        assert_eq!(
            project_v7_xy(&tail),
            Err(Rejected("unclassified-compressed-tail"))
        );
        tail = good.clone();
        tail.pop();
        assert_eq!(project_v7_xy(&tail), Err(Rejected("compressed-span")));
        let span = outer(&good).unwrap()[0].clone();
        let mut padded = good;
        padded.insert(span.end, 0);
        assert!(project_v7_xy(&padded).is_err());
        assert!(project_v7_xy(&vec![0; MAX + 1]).is_err());
    }

    fn load(var: &str) -> Vec<u8> {
        let path = std::env::var_os(var).expect("set independently authenticated actual FIG path");
        let expected =
            std::env::var(format!("{var}_SHA256")).expect("set external pinned actual SHA256");
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(sha(&bytes), expected);
        bytes
    }
    fn decoded(b: &[u8]) -> [Vec<u8>; 4] {
        let mut d = Batch::new(decode_policy()).unwrap();
        outer(b).unwrap().map(|s| d.decode(&b[s]).unwrap())
    }
    fn view(parts: &[Vec<u8>; 4]) -> Result<ruat_fig_r2024b::DecodedV7CurveView<'_>> {
        validate_v7_decoded_parts([&parts[0], &parts[1], &parts[2], &parts[3]])
    }
    #[test]
    #[ignore = "requires externally authenticated RUAT_FIG_V7_A/B with SHA256 pins"]
    fn v7_actual_two_originals_exact_words_and_member_identity() {
        for var in ["RUAT_FIG_V7_A", "RUAT_FIG_V7_B"] {
            let b = load(var);
            assert_eq!(
                ruat_fig_r2024b::project_xy(&b).err(),
                Some(Rejected("nonzero-padding"))
            );
            let answer = project_v7_xy(&b).unwrap();
            assert_eq!(answer.source_sha256, sha(&b));
            assert_eq!(
                answer.members.each_ref().map(|x| x.tag_offset),
                [128, 228, 378, 580]
            );
            assert_eq!(
                answer.members.each_ref().map(|x| x.expanded_bytes),
                [136, 272, 808, 32304]
            );
            assert_eq!(answer.data_member, 4);
            assert_eq!(answer.decoded_spans, [15768..15800, 15856..15888]);
            let decoded = decoded(&b);
            for (i, m) in answer.members.iter().enumerate() {
                assert_eq!(m.packed_sha256, sha(&b[m.packed.clone()]));
                assert_eq!(m.expanded_sha256, sha(&decoded[i]));
            }
            let expected = [(0.0f64, 2.0f64), (1.0, -1.0), (2.0, 3.0), (4.0, 0.0)]
                .map(|(x, y)| (x.to_bits(), y.to_bits()));
            assert_eq!(answer.pairs, expected);
            for (i, (x, y)) in expected.into_iter().enumerate() {
                assert_eq!(
                    u64::from_le_bytes(
                        decoded[3][15768 + i * 8..15776 + i * 8].try_into().unwrap()
                    ),
                    x
                );
                assert_eq!(
                    u64::from_le_bytes(
                        decoded[3][15856 + i * 8..15864 + i * 8].try_into().unwrap()
                    ),
                    y
                );
            }
            let ledger = answer.decompression;
            assert_eq!(ledger.accepted_members, 4);
            assert_eq!(ledger.decoded_bytes, 33520);
            assert_eq!(ledger.produced_bytes, 33520);
            assert_eq!(ledger.calls, 10);
            assert_eq!(ledger.packed_bytes, ledger.consumed_bytes);
            assert!(!ledger.failed);
        }
    }

    #[test]
    #[ignore = "requires externally authenticated RUAT_FIG_V7_A; in-memory semantic variants only"]
    fn v7_actual_decoded_shape_role_callback_and_range_negatives() {
        let b = load("RUAT_FIG_V7_A");
        let parts = decoded(&b);
        assert!(view(&parts).is_ok());
        // Independently frozen offsets only in the TEST. Direct decoded matrix
        // mutation is a synthetic semantic test, never an actual re-encoded FIG.
        let refusal = |parts: &[Vec<u8>; 4], part: usize, at: usize, change: &[u8]| {
            let mut trial = parts.clone();
            trial[part][at..at + change.len()].copy_from_slice(change);
            assert!(
                view(&trial).is_err(),
                "accepted semantic mutation: member {part} byte {at}"
            );
        };
        assert_eq!(&parts[3][9432..9440], b"closereq");
        for value in [
            b"Closereq",
            b"closereQ",
            b"closere ",
            b" closere",
            b"callback",
            b"closere\0",
        ] {
            refusal(&parts, 3, 9432, value);
        }
        refusal(&parts, 3, 9424, &4u32.to_le_bytes()); // wrong encoding
        refusal(&parts, 3, 9412, &7u32.to_le_bytes()); // wrong dimension
        refusal(&parts, 3, 9428, &7u32.to_le_bytes()); // wrong byte length/trailing
        refusal(&parts, 3, 9428, &9u32.to_le_bytes()); // truncated expanded object
        refusal(&parts, 3, 9392, &6u32.to_le_bytes()); // wrong MATLAB class
        assert_eq!(&parts[3][757..769], b"NextPlotMode");
        refusal(&parts, 3, 757, b"SomeCallback"); // additional disallowed callback
        // A second otherwise-approved key in the LINE role must not pass.
        refusal(&parts, 3, 6740, &28u32.to_le_bytes());
        refusal(&parts, 3, 4708 + 4, &2u32.to_le_bytes()); // callback slot type
        refusal(&parts, 3, 6728 + 8, &57u32.to_le_bytes()); // double-owned slot
        refusal(&parts, 3, 2120 + 16, b"probe"); // unrecognized class namespace
        refusal(&parts, 3, 17496, &13u32.to_le_bytes()); // alias changes actual owner
        refusal(&parts, 3, 6944, &28u32.to_le_bytes()); // invalid new data storage role
        refusal(&parts, 3, 17308, &[1]); // wrong persisted X data mode
        let key = b"VariablePropertyValues";
        let at = parts[3].windows(key.len()).position(|w| w == key).unwrap();
        refusal(&parts, 3, at, b"UnknownVariableSources"); // no unvalidated source fields
        for v in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            refusal(&parts, 3, 15768, &v.to_le_bytes());
        }
        refusal(&parts, 3, 15748, &3u32.to_le_bytes()); // shape/width
        refusal(&parts, 3, 30360, &[1]); // alias pool
        refusal(&parts, 3, 32300, &1u32.to_le_bytes()); // terminal payload
        refusal(&parts, 1, 16, &0u32.to_le_bytes()); // root graph role
        let mut extra = parts.clone();
        extra[1].extend_from_slice(&[0; 8]);
        assert_eq!(view(&extra).err(), Some(Rejected("unclassified-tail")));
        extra = parts.clone();
        extra.swap(0, 1);
        assert!(view(&extra).is_err());
        // Synthetic finite-value leaveout preserving raw binary64 order,
        // sign of zero and subnormal, not a new MATLAB witness.
        let mut valid = parts.clone();
        let x = [
            (-0.0f64).to_bits(),
            1,
            (-3.0f64).to_bits(),
            f64::MAX.to_bits(),
        ];
        let y = [
            0,
            0x8000000000000001,
            (2.0f64).to_bits(),
            (-f64::MAX).to_bits(),
        ];
        for (i, (xb, yb)) in x.into_iter().zip(y).enumerate() {
            valid[3][15768 + i * 8..15776 + i * 8].copy_from_slice(&xb.to_le_bytes());
            valid[3][15856 + i * 8..15864 + i * 8].copy_from_slice(&yb.to_le_bytes());
        }
        assert_eq!(
            view(&valid).unwrap().pairs().collect::<Vec<_>>(),
            x.into_iter().zip(y).collect::<Vec<_>>()
        );
    }
}
