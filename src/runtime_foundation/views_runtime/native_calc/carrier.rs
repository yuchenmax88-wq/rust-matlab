//! Canonical native interchange headers, shared with direct streaming import/export.
use super::*;
use crate::runtime_experimental::NativeOutputFormatV1 as Format;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NativeInputFormat {
    Dense(Format),
    Csc { nnz: u64 },
}
pub(super) struct NativeFile {
    pub file: File,
    pub shape: Shape,
    pub header_len: u64,
    pub format: NativeInputFormat,
}
pub(super) struct NativeHeader {
    bytes: [u8; 80],
    len: usize,
}
impl NativeHeader {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
    pub fn words(&self) -> u64 {
        self.len as u64 / 8
    }
}
impl Format {
    pub(super) fn encoding(self) -> &'static str {
        match self {
            Self::NvDense1 => "nvdense1-le-f64",
            Self::NvArray1 => "nvarray1-le-f64",
            Self::NvCompl1 => "nvcompl1-le-complex128-planar",
        }
    }
    pub(super) fn header(self, shape: Shape) -> Option<NativeHeader> {
        let mut bytes = [0; 80];
        let len = match self {
            Self::NvDense1 => {
                let [r, c] = shape.axes() else {
                    return None;
                };
                if *r == 0 || *c == 0 {
                    return None;
                }
                bytes[..8].copy_from_slice(b"NVDENSE1");
                bytes[8..16].copy_from_slice(&r.to_le_bytes());
                bytes[16..24].copy_from_slice(&c.to_le_bytes());
                24
            }
            Self::NvArray1 | Self::NvCompl1 => {
                bytes[..8].copy_from_slice(if self == Self::NvCompl1 {
                    b"NVCOMPL1"
                } else {
                    b"NVARRAY1"
                });
                bytes[8] = shape.axes().len() as u8;
                for (i, a) in shape.axes().iter().enumerate() {
                    bytes[16 + 8 * i..24 + 8 * i].copy_from_slice(&a.to_le_bytes());
                }
                16 + 8 * shape.axes().len()
            }
        };
        Some(NativeHeader { bytes, len })
    }
}
fn read_until(
    file: &mut File,
    bytes: &mut [u8],
    at: &mut usize,
    end: usize,
    cancel: &AtomicBool,
) -> O<()> {
    while *at < end {
        cancel_check(cancel, 0)?;
        let n = file
            .read(&mut bytes[*at..end])
            .map_err(|_| file_diag("R_NATIVE_FILE_IO", Some(*at as u64)))?;
        if n == 0 {
            return Err(format_at(*at as u64));
        }
        *at += n;
        cancel_check(cancel, 0)?;
    }
    Ok(())
}
pub(super) fn open(path: &Path, cancel: &AtomicBool) -> O<NativeFile> {
    cancel_check(cancel, 0)?;
    let meta = std::fs::metadata(path).map_err(|_| file_diag("R_NATIVE_FILE_IO", None))?;
    if !meta.is_file() {
        return Err(file_diag("R_NATIVE_FILE_IO", None));
    }
    let mut file = File::open(path).map_err(|_| file_diag("R_NATIVE_FILE_IO", None))?;
    let info = file
        .metadata()
        .map_err(|_| file_diag("R_NATIVE_FILE_IO", None))?;
    if !info.is_file() {
        return Err(file_diag("R_NATIVE_FILE_IO", None));
    }
    let mut bytes = [0; 80];
    let mut at = 0;
    read_until(&mut file, &mut bytes, &mut at, 8, cancel)?;
    let (format, shape, base) = match &bytes[..8] {
        b"NVDENSE1" => {
            read_until(&mut file, &mut bytes, &mut at, 24, cancel)?;
            let r = u64::from_le_bytes(bytes[8..16].try_into().expect("header"));
            let c = u64::from_le_bytes(bytes[16..24].try_into().expect("header"));
            if r == 0 {
                return Err(format_at(8));
            }
            if c == 0 {
                return Err(format_at(16));
            }
            (
                NativeInputFormat::Dense(Format::NvDense1),
                Shape::new(&[r, c], native_layout::POLICY).map_err(|_| format_at(8))?,
                8,
            )
        }
        b"NVARRAY1" | b"NVCOMPL1" => {
            read_until(&mut file, &mut bytes, &mut at, 9, cancel)?;
            let r = usize::from(bytes[8]);
            if r > 8 {
                return Err(format_at(8));
            }
            read_until(&mut file, &mut bytes, &mut at, 16, cancel)?;
            if let Some((i, _)) = bytes[9..16].iter().enumerate().find(|(_, b)| **b != 0) {
                return Err(format_at(9 + i as u64));
            }
            read_until(&mut file, &mut bytes, &mut at, 16 + r * 8, cancel)?;
            let mut axes = [0; 8];
            for (i, x) in axes[..r].iter_mut().enumerate() {
                *x = u64::from_le_bytes(bytes[16 + i * 8..24 + i * 8].try_into().expect("header"));
            }
            (
                NativeInputFormat::Dense(if &bytes[..8] == b"NVCOMPL1" {
                    Format::NvCompl1
                } else {
                    Format::NvArray1
                }),
                Shape::new(&axes[..r], native_layout::POLICY).map_err(|_| format_at(16))?,
                16,
            )
        }
        b"NVCSC001" => {
            read_until(&mut file, &mut bytes, &mut at, 32, cancel)?;
            let rows = u64::from_le_bytes(bytes[8..16].try_into().expect("header"));
            let cols = u64::from_le_bytes(bytes[16..24].try_into().expect("header"));
            let nnz = u64::from_le_bytes(bytes[24..32].try_into().expect("header"));
            let shape =
                Shape::new(&[rows, cols], native_layout::POLICY).map_err(|_| format_at(8))?;
            // Check the actual three stored extents; never price the logical
            // sparse matrix as if it were a dense byte array.
            let cap = (isize::MAX as u128)
                .min(usize::MAX as u128)
                .min(u64::MAX as u128);
            if (u128::from(cols) + 1) * 8 > cap {
                return Err(format_at(16));
            }
            if u128::from(nnz) * 8 > cap {
                return Err(format_at(24));
            }
            (NativeInputFormat::Csc { nnz }, shape, 8)
        }
        _ => return Err(format_at(0)),
    };
    let header_len = at as u64;
    let expected = match format {
        NativeInputFormat::Dense(Format::NvCompl1) => {
            native_layout::from_shape(shape, ROOT).map_err(|_| format_at(base))?;
            shape
                .logical()
                .checked_mul(16)
                .and_then(|b| b.checked_add(header_len))
                .ok_or_else(|| format_at(base))?
        }
        NativeInputFormat::Dense(_) => {
            native_layout::from_shape(shape, ROOT).map_err(|_| format_at(base))?;
            shape
                .logical()
                .checked_mul(8)
                .and_then(|b| b.checked_add(header_len))
                .ok_or_else(|| format_at(base))?
        }
        NativeInputFormat::Csc { nnz } => {
            let cols = shape.axes()[1];
            u64::try_from(u128::from(header_len) + 8 * (u128::from(cols) + 1 + 2 * u128::from(nnz)))
                .map_err(|_| format_at(24))?
        }
    };
    if info.len() != expected {
        return Err(format_at(info.len().min(expected)));
    }
    Ok(NativeFile {
        file,
        shape,
        header_len,
        format,
    })
}
