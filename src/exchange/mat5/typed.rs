//! Experimental inert typed Level5 file inspection and lossless extraction.
//! No conversion to the binary64 workspace or execution of source data.
use super::*;
use crate::content_digest::sha256;
use std::{fmt::Write as _, ops::Range};

#[derive(Debug)]
pub struct TypedVariable {
    pub name: String,
    pub rows: usize,
    pub cols: usize,
    pub class: &'static str,
    pub storage: &'static str,
    pub logical: bool,
    pub width: usize,
    pub wire: Range<usize>,
    pub plane: Range<usize>,
    pub wire_sha256: String,
    pub plane_sha256: String,
}
#[derive(Debug)]
pub struct TypedMat5<'a> {
    raw: &'a [u8],
    endian: Endian,
    source_sha256: String,
    components: usize,
    variables: Vec<TypedVariable>,
}
#[derive(Debug)]
pub struct TypedExtracted {
    pub bytes: Vec<u8>,
    pub selection: Selection,
    pub target_sha256: String,
}

fn digest(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(64);
    for b in sha256(bytes) {
        write!(&mut out, "{b:02x}").expect("String write");
    }
    out
}
#[derive(Clone, Copy)]
struct Codec {
    class: &'static str,
    storage: &'static str,
    kind: u16,
    width: usize,
    logical: bool,
}
impl Codec {
    fn from_flags(v: u32) -> Option<Self> {
        let (class, storage, kind, width) = match v {
            6 => ("mxDOUBLE", "miDOUBLE", 9, 8),
            7 => ("mxSINGLE", "miSINGLE", 7, 4),
            8 => ("mxINT8", "miINT8", 1, 1),
            9 | 0x209 => ("mxUINT8", "miUINT8", 2, 1),
            10 => ("mxINT16", "miINT16", 3, 2),
            11 => ("mxUINT16", "miUINT16", 4, 2),
            12 => ("mxINT32", "miINT32", 5, 4),
            13 => ("mxUINT32", "miUINT32", 6, 4),
            14 => ("mxINT64", "miINT64", 12, 8),
            15 => ("mxUINT64", "miUINT64", 13, 8),
            _ => return None,
        };
        Some(Self {
            class,
            storage,
            kind,
            width,
            logical: v == 0x209,
        })
    }
    fn valid(self, data: &[u8], endian: Endian) -> bool {
        if self.logical {
            return data.iter().all(|&v| v == 0 || v == 1);
        }
        match self.kind {
            7 => data
                .as_chunks::<4>()
                .0
                .iter()
                .all(|v| endian.u32(word(v, 0)) & 0x7f800000 != 0x7f800000),
            9 => data
                .as_chunks::<8>()
                .0
                .iter()
                .all(|v| endian.f64(word(v, 0)).is_finite()),
            _ => true,
        }
    }
}
impl<'a> TypedMat5<'a> {
    pub fn decode(file: &'a [u8]) -> Result<Self> {
        if file.len() > FILE_LIMIT {
            return Err("P_MAT5_TYPED_LIMIT source exceeds 2 MiB".into());
        }
        let endian = header(file)?;
        let mut top = Cursor {
            rest: &file[HEADER..],
            position: HEADER,
            endian,
        };
        let mut components = 0usize;
        let mut variables = Vec::new();
        let mut names = BTreeSet::new();
        while !top.rest.is_empty() {
            let tag = top.tag()?;
            if tag.kind != MI_MATRIX || tag.small.is_some() {
                return Err(at(
                    "TYPED_STORAGE",
                    tag.offset,
                    "expected regular uncompressed miMATRIX",
                ));
            }
            if variables.len() >= MAX_VARS {
                return Err(at("TYPED_LIMIT", tag.offset, "file exceeds 128 variables"));
            }
            let matrix = top.payload(tag)?;
            let wire = matrix.offset..top.position;
            let mut inner = Cursor {
                rest: matrix.data,
                position: matrix.offset + TAG_BYTES,
                endian,
            };
            let flags =
                inner.required(MI_UINT32, false, "expected regular miUINT32 array flags")?;
            if flags.data.len() != 8 || endian.u32(word(flags.data, 4)) != 0 {
                return Err(at(
                    "TYPED_FLAGS",
                    flags.offset,
                    "expected eight-byte flags and zero reserved word",
                ));
            }
            let c = Codec::from_flags(endian.u32(word(flags.data, 0))).ok_or_else(|| {
                at(
                    "TYPED_FLAGS",
                    flags.offset,
                    "unsupported noncanonical typed real array attributes",
                )
            })?;
            let dims = inner.required(MI_INT32, false, "expected regular miINT32 dimensions")?;
            let (rows, cols, count) = dimensions(dims, endian)?;
            components = components
                .checked_add(count)
                .filter(|n| *n <= limits::WORKSPACE_SCALARS)
                .ok_or_else(|| {
                    at(
                        "TYPED_LIMIT",
                        matrix.offset,
                        "file exceeds 200000 components",
                    )
                })?;
            let name = record_name(inner.required(MI_INT8, true, "expected miINT8 array name")?)?;
            if !names.insert(name) {
                return Err(at(
                    "TYPED_NAME",
                    matrix.offset,
                    &format!("duplicate variable {name}"),
                ));
            }
            let tag = inner.tag()?;
            let bytes = count
                .checked_mul(c.width)
                .ok_or_else(|| at("TYPED_LIMIT", tag.offset, "plane count overflow"))?;
            if tag.kind != c.kind || tag.count != bytes {
                return Err(at(
                    "TYPED_STORAGE",
                    tag.offset,
                    "expected exact class/plane storage and count",
                ));
            }
            let start = tag.offset + if tag.small.is_some() { 4 } else { TAG_BYTES };
            let element = inner.payload(tag)?;
            if !c.valid(element.data, endian) {
                return Err(at(
                    "TYPED_VALUE",
                    element.offset,
                    "nonfinite float or noncanonical logical word",
                ));
            }
            if !inner.rest.is_empty() {
                return Err(at(
                    "TYPED_STORAGE",
                    inner.position,
                    "unexpected extra array element",
                ));
            }
            let plane = start..start + bytes;
            if plane.start < wire.start
                || plane.end > wire.end
                || file.get(plane.clone()) != Some(element.data)
            {
                return Err(at(
                    "TYPED_FRAME",
                    start,
                    "plane not within validated matrix",
                ));
            }
            variables.push(TypedVariable {
                name: name.to_owned(),
                rows,
                cols,
                class: c.class,
                storage: c.storage,
                logical: c.logical,
                width: c.width,
                wire: wire.clone(),
                plane: plane.clone(),
                wire_sha256: digest(&file[wire]),
                plane_sha256: digest(&file[plane]),
            });
        }
        if variables.is_empty() {
            return Err("P_MAT5_TYPED_FORMAT expected at least one matrix".into());
        }
        Ok(Self {
            raw: file,
            endian,
            source_sha256: digest(file),
            components,
            variables,
        })
    }
    pub fn source_endian(&self) -> Endian {
        self.endian
    }
    pub fn source_bytes(&self) -> usize {
        self.raw.len()
    }
    pub fn source_sha256(&self) -> &str {
        &self.source_sha256
    }
    pub fn components(&self) -> usize {
        self.components
    }
    pub fn variables(&self) -> &[TypedVariable] {
        &self.variables
    }
    pub fn extract(&self, requested: &[&str]) -> Result<TypedExtracted> {
        if requested.len() > MAX_VARS {
            return Err("P_MAT5_TYPED_SELECTION too many selectors".into());
        }
        let mut wanted = BTreeSet::new();
        for &name in requested {
            if !portable(name)
                || !wanted.insert(name)
                || !self.variables.iter().any(|v| v.name == name)
            {
                return Err("P_MAT5_TYPED_SELECTION invalid, duplicate or missing selector".into());
            }
        }
        let (included, excluded): (Vec<_>, Vec<_>) = self
            .variables
            .iter()
            .partition(|v| wanted.is_empty() || wanted.contains(v.name.as_str()));
        let len = included
            .iter()
            .try_fold(HEADER, |n, v| n.checked_add(v.wire.len()))
            .filter(|n| *n <= self.raw.len() && *n <= FILE_LIMIT)
            .ok_or("P_MAT5_TYPED_LIMIT target bytes")?;
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(len)
            .map_err(|_| "P_MAT5_TYPED_LIMIT target allocation")?;
        if bytes.capacity() != len {
            return Err("P_MAT5_TYPED_LIMIT target capacity".into());
        }
        bytes.extend_from_slice(&self.raw[..HEADER]);
        for v in &included {
            bytes.extend_from_slice(&self.raw[v.wire.clone()]);
        }
        if bytes.len() != len || bytes.capacity() != len {
            return Err("P_MAT5_TYPED_FRAME target accounting".into());
        }
        // Validate the entire resulting carrier, not merely a source pointer.
        let checked = TypedMat5::decode(&bytes)?;
        if checked.endian != self.endian
            || checked.variables.len() != included.len()
            || checked.raw[..HEADER] != self.raw[..HEADER]
        {
            return Err("P_MAT5_TYPED_FRAME target identity".into());
        }
        for (a, b) in included.iter().zip(&checked.variables) {
            if (
                a.name.as_str(),
                a.rows,
                a.cols,
                a.class,
                a.storage,
                a.logical,
                a.width,
                a.plane.start - a.wire.start,
                a.wire_sha256.as_str(),
                a.plane_sha256.as_str(),
            ) != (
                b.name.as_str(),
                b.rows,
                b.cols,
                b.class,
                b.storage,
                b.logical,
                b.width,
                b.plane.start - b.wire.start,
                b.wire_sha256.as_str(),
                b.plane_sha256.as_str(),
            ) || self.raw[a.wire.clone()] != checked.raw[b.wire.clone()]
                || self.raw[a.plane.clone()] != checked.raw[b.plane.clone()]
            {
                return Err(
                    "P_MAT5_TYPED_FRAME extracted matrix differs from validated source".into(),
                );
            }
        }
        let target_sha256 = checked.source_sha256.clone();
        drop(checked);
        Ok(TypedExtracted {
            bytes,
            selection: Selection {
                selected: included.iter().map(|v| v.name.clone()).collect(),
                excluded: excluded.iter().map(|v| v.name.clone()).collect(),
            },
            target_sha256,
        })
    }
}
