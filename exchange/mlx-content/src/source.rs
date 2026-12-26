//! Explicit passive source extraction for the observed ordinary R2024b wire
//! envelope. No execution, render, language conversion, opaque body decode,
//! or fallback to the previous marked ZIP profile.
use super::{DOCUMENT, IGNORE, PART_LIMIT, RELS, TYPES, WireProfile, selected_document};
use ruat::{content_digest::sha256, exchange::mlx_headers::FILE_LIMIT, report::quote};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Cursor, Read, Seek, SeekFrom},
    ops::Range,
    path::Path,
};

type Result<T> = std::result::Result<T, String>;
const TITLE_LIMIT: usize = 1024;
const CODE_LIMIT: usize = 4096;
// Header's original 1024 reads + repeated eight central fixed fields +
// three selected compressed bodies, not a raised existing header limit.
const READS: usize = 1024 + 8 + 3;
const BYTES: u64 = FILE_LIMIT + 8 * 46 + 3 * PART_LIMIT as u64;

fn fail(reason: &str) -> String {
    format!("P_MLX_R2024B {reason}")
}
fn hex(data: &[u8]) -> String {
    let mut out = String::with_capacity(64);
    for b in sha256(data) {
        use std::fmt::Write;
        write!(&mut out, "{b:02x}").expect("String");
    }
    out
}
fn valid_pin(pin: &str) -> bool {
    pin.len() == 64
        && pin
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn acquire(path: &Path) -> Result<Vec<u8>> {
    if !fs::symlink_metadata(path)
        .map_err(|_| fail("source metadata"))?
        .is_file()
    {
        return Err(fail("expected regular non-symlink input"));
    }
    let mut f = File::open(path).map_err(|_| fail("source open"))?;
    let before = f.metadata().map_err(|_| fail("source metadata"))?;
    let stamp = before.modified().map_err(|_| fail("source stamp"))?;
    if !before.is_file() || before.len() == 0 || before.len() > FILE_LIMIT {
        return Err(fail("source length limit"));
    }
    let n = usize::try_from(before.len()).map_err(|_| fail("source length"))?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(n)
        .map_err(|_| fail("source allocation"))?;
    if bytes.capacity() != n {
        return Err(fail("source capacity"));
    }
    bytes.resize(n, 0);
    f.read_exact(&mut bytes)
        .map_err(|_| fail("source short read"))?;
    if f.read(&mut [0; 1])
        .map_err(|_| fail("source growth check"))?
        != 0
    {
        return Err(fail("source length changed"));
    }
    let after = f.metadata().map_err(|_| fail("source recheck"))?;
    if after.len() != before.len() || after.modified().ok() != Some(stamp) {
        return Err(fail("source changed"));
    }
    // Reports identity of captured bytes only, not a guarantee against
    // hostile path races or concurrent modifications after capture.
    Ok(bytes)
}

struct Meter<'a> {
    cursor: Cursor<&'a [u8]>,
    trace: [(u64, u64); READS],
    reads: usize,
    seeks: usize,
    bytes: u64,
}
impl<'a> Meter<'a> {
    fn new(raw: &'a [u8]) -> Self {
        Self {
            cursor: Cursor::new(raw),
            trace: [(0, 0); READS],
            reads: 0,
            seeks: 0,
            bytes: 0,
        }
    }
    fn overlap(&self, start: u64, end: u64) -> u64 {
        self.trace[..self.reads]
            .iter()
            .map(|&(a, b)| end.min(b).saturating_sub(start.max(a)))
            .sum()
    }
}
impl Read for Meter<'_> {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        if self.reads == READS || dst.len() as u64 > BYTES - self.bytes {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let lo = self.cursor.position();
        let n = self.cursor.read(dst)?;
        if n != 0 {
            self.trace[self.reads] = (lo, lo + n as u64);
            self.reads += 1;
            self.bytes += n as u64;
        }
        Ok(n)
    }
}
impl Seek for Meter<'_> {
    fn seek(&mut self, p: SeekFrom) -> io::Result<u64> {
        if self.seeks == READS {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.seeks += 1;
        self.cursor.seek(p)
    }
}

#[derive(Debug)]
struct Block<'a> {
    role: &'static str,
    text: &'a str,
    span: Range<usize>,
}
fn parse_document(doc: &[u8]) -> Result<[Block<'_>; 2]> {
    // Exactly observed producer envelope/roles. Unknown attributes, entity
    // escapes, objects, links or other paragraphs must not be skipped.
    const START: &str = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
        r#"<w:p><w:pPr><w:pStyle w:val="title"/></w:pPr><w:r><w:t>"#
    );
    const MID: &str = concat!(
        "</w:t></w:r></w:p>",
        r#"<w:p><w:pPr><w:pStyle w:val="code"/></w:pPr><w:r><w:t><![CDATA["#
    );
    const END: &str = "]]></w:t></w:r></w:p></w:body></w:document>";
    let raw = std::str::from_utf8(doc).map_err(|_| fail("document UTF-8"))?;
    let content = raw
        .strip_prefix(START)
        .and_then(|s| s.strip_suffix(END))
        .ok_or_else(|| fail("document envelope"))?;
    let (title, code) = content
        .split_once(MID)
        .ok_or_else(|| fail("required title then code"))?;
    let invalid =
        |c: char| matches!(c,'\u{fffe}'|'\u{ffff}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}');
    if title.is_empty()
        || title.len() > TITLE_LIMIT
        || title
            .chars()
            .any(|c| c.is_control() || invalid(c) || matches!(c, '<' | '>' | '&'))
    {
        return Err(fail("plain title bounds or characters"));
    }
    if code.is_empty()
        || code.len() > CODE_LIMIT
        || code.contains("]]>")
        || code
            .chars()
            .any(|c| (c.is_control() && c != '\n' && c != '\t') || invalid(c))
    {
        return Err(fail("code text bounds or characters"));
    }
    let title_span = START.len()..START.len() + title.len();
    let code_start = title_span.end + MID.len();
    Ok([
        Block {
            role: "title",
            text: title,
            span: title_span,
        },
        Block {
            role: "code",
            text: code,
            span: code_start..code_start + code.len(),
        },
    ])
}

pub fn preview_snapshot(raw: &[u8], pin: Option<&str>) -> Result<String> {
    if raw.is_empty() || raw.len() as u64 > FILE_LIMIT {
        return Err(fail("source length limit"));
    }
    let digest = hex(raw);
    if let Some(p) = pin {
        if !valid_pin(p) {
            return Err(fail("expected SHA256 format"));
        }
        if p != digest {
            return Err(fail("source pin mismatch"));
        }
    }
    let mut reader = Meter::new(raw);
    // One and only one shared parser/decode call. It validates all selected
    // content before this new strict body parser receives bytes.
    let selected = selected_document(&mut reader, raw.len() as u64, WireProfile::OrdinaryR2024b)?;
    let blocks = parse_document(&selected.doc)?;
    let mut members = Vec::with_capacity(3);
    let mut opaque = Vec::with_capacity(5);
    let (mut packed, mut expanded) = (0_u64, 0_u64);
    for h in &selected.metadata.entries {
        let count = reader.overlap(h.member_start, h.member_end_exclusive);
        let data = match h.name.as_str() {
            TYPES => Some(&selected.types),
            RELS => Some(&selected.rels),
            DOCUMENT => Some(&selected.doc),
            _ => None,
        };
        if let Some(data) = data {
            if count != u64::from(h.compressed_size) || data.len() != h.expanded_size as usize {
                return Err(fail("selected body read count"));
            }
            packed += count;
            expanded += data.len() as u64;
            let wire = raw
                .get(h.member_start as usize..h.member_end_exclusive as usize)
                .ok_or_else(|| fail("wire span"))?;
            members.push(format!(r#"{{"role":{},"wire_span":[{},{}],"packed_bytes":{},"expanded_bytes":{},"crc32":"{:08x}","crc_verified":true,"packed_sha256":{},"decoded_sha256":{},"parser_body_reads":{}}}"#,
               quote(&h.name),h.member_start,h.member_end_exclusive,count,data.len(),h.header_crc32,quote(&hex(wire)),quote(&hex(data)),count));
        } else {
            if count != 0 || !IGNORE.contains(&h.name.as_str()) {
                return Err(fail("opaque body read"));
            }
            opaque.push(format!(r#"{{"role":{},"wire_span":[{},{}],"parser_body_reads":0,"content_decoded":false,"content_crc_verified":false}}"#,quote(&h.name),h.member_start,h.member_end_exclusive));
        }
    }
    if members.len() != 3
        || opaque.len() != 5
        || packed > 3 * PART_LIMIT as u64
        || expanded > 3 * PART_LIMIT as u64
    {
        return Err(fail("selected scope"));
    }
    let body = blocks
        .iter()
        .map(|b| {
            format!(
                r#"{{"role":{},"decoded_document_span":[{},{}],"text_sha256":{},"text":{}}}"#,
                quote(b.role),
                b.span.start,
                b.span.end,
                quote(&hex(b.text.as_bytes())),
                quote(b.text)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        concat!(
            r#"{{"schema":"ruat-mlx-source-r2024b/1","status":"passive-source-only","profile":"ordinary-zip32-title-code","source_execution":false,"rendered":false,"stored_results_decoded":false,"opaque_contents_verified":false,"identity_authenticated":false,"full_raw_snapshot_sha256":{},"source_bytes":{},"expected_sha256_verified":{},"selected_members":[{}],"opaque_members":[{}],"blocks":[{}],"selected_packed_bytes":{},"selected_expanded_bytes":{},"actual_parser_reads":{},"actual_parser_seeks":{},"actual_parser_bytes":{},"decoder_calls_upper_bound_not_measured":384,"trace_storage_bytes":{},"sha_snapshot_requested_capacity":{}}}"#
        ),
        quote(&digest),
        raw.len(),
        pin.is_some(),
        members.join(","),
        opaque.join(","),
        body,
        packed,
        expanded,
        reader.reads,
        reader.seeks,
        reader.bytes,
        std::mem::size_of_val(&reader.trace),
        raw.len() + 72
    ))
}

pub fn command(args: Vec<OsString>) -> Result<String> {
    let (arg, pin) = match args.as_slice() {
        [path] => (path, None),
        [path, flag, pin] if flag == "--expect-sha256" => (
            path,
            Some(pin.to_str().ok_or_else(|| fail("expected SHA256 format"))?),
        ),
        _ => {
            return Err(fail(
                "usage: source-preview-r2024b INPUT.mlx [--expect-sha256 HEX]",
            ));
        }
    };
    let path = Path::new(arg);
    if path
        .extension()
        .is_none_or(|e| !e.eq_ignore_ascii_case("mlx"))
    {
        return Err(fail("expected .mlx input"));
    }
    if pin.is_some_and(|p| !valid_pin(p)) {
        return Err(fail("expected SHA256 format"));
    }
    let raw = acquire(path)?;
    preview_snapshot(&raw, pin)
}
