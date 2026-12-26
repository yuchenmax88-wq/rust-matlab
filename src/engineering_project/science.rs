//! A science-first project without implicit files or model creation.
//!
//! The version-1 outer envelope holds exactly one typed science capture and
//! optionally one complete plain workbench archive. An explicit version-2
//! outer archive carries exactly one version-2 reviewed workbench. The latter is borrowed
//! as exact UTF-8 bytes, not reconstructed by the legacy encoder. A capture
//! and a model in the same envelope are independent: a science replay is not
//! a circuit run, and is not the model's independent reference evidence.
//! This module does not interpret labels or model comments as paths.
use super::{EngineeringProject, MAX_BYTES, REVIEW_HEADER};
use crate::{Result, data::ScienceCapture};

pub const SCIENCE_PROJECT_HEADER: &str = "ruat-science-project 1";
pub const SCIENCE_REVIEW_HEADER: &str = "ruat-science-project 2";
pub const MAX_SCIENCE_PROJECT_BYTES: usize = MAX_BYTES;
const SCIENCE: &str = "science ";
const ENGINEERING: &str = "engineering ";
const FRAME_LINE_LIMIT: usize = 64;

/// A validated project with one capture and optional exact engineering bytes.
///
/// The engineering view is borrowed from the input so a large legacy
/// attachment needn't be cloned merely to preserve it. No public mutator
/// changes or drops either part; callers may instantiate a checked model
/// separately with [Self::engineering].
pub struct ScienceProject<'a> {
    capture: ScienceCapture,
    engineering_text: Option<&'a str>,
    // Counts refer to the original checked frame, which need not be canonical.
    capture_bytes: usize,
    review: Option<(usize, usize)>,
}

impl<'a> ScienceProject<'a> {
    pub fn from_capture(capture: ScienceCapture, engineering: Option<&'a [u8]>) -> Result<Self> {
        let encoded = capture.encode();
        required_bytes(encoded.len(), engineering.map_or(0, <[u8]>::len))?;
        let (engineering_text, review) = validate_engineering(engineering)?;
        Ok(Self {
            capture,
            engineering_text,
            capture_bytes: encoded.len(),
            review,
        })
    }

    /// Decode the distinct outer envelope. A standalone old workbench archive
    /// is not implicitly upgraded or supplied with a missing science project.
    pub fn decode(mut raw: &'a [u8]) -> Result<Self> {
        let length = raw.len();
        if length > MAX_SCIENCE_PROJECT_BYTES {
            return Err("P_SCIENCE_PROJECT_LIMIT envelope exceeds 96 MiB".into());
        }
        let outer = line(&mut raw)?;
        if outer != SCIENCE_PROJECT_HEADER && outer != SCIENCE_REVIEW_HEADER {
            return Err("P_SCIENCE_PROJECT_VERSION expected science project version 1 or 2".into());
        }
        let scientific = size(&mut raw, SCIENCE)?;
        let engineering = size(&mut raw, ENGINEERING)?;
        let total = required_bytes(scientific, engineering)?;
        if !line(&mut raw)?.is_empty() || length != total || raw.len() != scientific + engineering {
            return Err("P_SCIENCE_PROJECT_FRAME wrong segment lengths or trailing bytes".into());
        }
        let (capture, embedded) = raw.split_at(scientific);
        let capture = ScienceCapture::decode(capture)?;
        let (engineering_text, review) =
            validate_engineering((engineering != 0).then_some(embedded))?;
        let project = Self {
            capture,
            engineering_text,
            capture_bytes: scientific,
            review,
        };
        if outer != project.format() {
            return Err(
                "P_SCIENCE_PROJECT_VERSION C26_SCIENCE_PAIR science v2 requires workbench v2; science v1 cannot carry it"
                    .into(),
            );
        }
        Ok(project)
    }
    pub fn format(&self) -> &'static str {
        if self
            .engineering_text
            .and_then(|s| s.split_once('\n'))
            .is_some_and(|(h, _)| h == REVIEW_HEADER)
        {
            SCIENCE_REVIEW_HEADER
        } else {
            SCIENCE_PROJECT_HEADER
        }
    }

    /// Produce canonical outer framing while preserving the embedded
    /// engineering archive verbatim, including asset order and formatting.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let capture = self.capture.encode();
        let engineering = self.engineering_bytes().unwrap_or_default();
        let size = required_bytes(capture.len(), engineering.len())?;
        let header = format!(
            "{}\n{SCIENCE}{}\n{ENGINEERING}{}\n\n",
            self.format(),
            capture.len(),
            engineering.len(),
        );
        let mut out = Vec::new();
        out.try_reserve_exact(size)
            .map_err(|_| "P_SCIENCE_PROJECT_LIMIT could not reserve envelope output")?;
        out.extend_from_slice(header.as_bytes());
        out.extend_from_slice(&capture);
        out.extend_from_slice(engineering);
        Ok(out)
    }

    /// Exact stored byte length, not the length when rendered canonically.
    pub fn original_capture_len(&self) -> usize {
        self.capture_bytes
    }

    /// Successful strict replay of the selected database records only.
    /// Not an external pin, a signature, or a numerical comparison.
    pub fn review_coverage(&self) -> Option<(usize, usize)> {
        self.review
    }

    pub fn capture(&self) -> &ScienceCapture {
        &self.capture
    }

    pub fn engineering_bytes(&self) -> Option<&'a [u8]> {
        self.engineering_text.map(str::as_bytes)
    }

    /// Compile the local, immutable legacy envelope independently of the
    /// science capture. Neither this call nor decoding runs the model.
    pub fn engineering(&self) -> Result<Option<EngineeringProject>> {
        self.engineering_text
            .map(EngineeringProject::open)
            .transpose()
    }
}

fn required_bytes(science_len: usize, engineering_len: usize) -> Result<usize> {
    if science_len == 0 {
        return Err("P_SCIENCE_PROJECT_FRAME science segment is required".into());
    }
    let digits = |count: usize| count.checked_ilog10().unwrap_or(0) as usize + 1;
    let overhead = SCIENCE_PROJECT_HEADER.len()
        + SCIENCE.len()
        + ENGINEERING.len()
        + digits(science_len)
        + digits(engineering_len)
        + 4;
    science_len
        .checked_add(engineering_len)
        .and_then(|bytes| bytes.checked_add(overhead))
        .filter(|&bytes| bytes <= MAX_SCIENCE_PROJECT_BYTES)
        .ok_or_else(|| "P_SCIENCE_PROJECT_LIMIT combined envelope exceeds 96 MiB".into())
}

type ValidatedAttachment<'a> = (Option<&'a str>, Option<(usize, usize)>);

fn validate_engineering(embedded: Option<&[u8]>) -> Result<ValidatedAttachment<'_>> {
    let Some(embedded) = embedded else {
        return Ok((None, None));
    };
    let text = std::str::from_utf8(embedded)
        .map_err(|_| "P_SCIENCE_PROJECT_ENGINEERING embedded archive must be UTF-8")?;
    let project =
        EngineeringProject::open(text).map_err(|e| format!("P_SCIENCE_PROJECT_ENGINEERING {e}"))?;
    Ok((Some(text), project.review_coverage))
}

fn line<'a>(rest: &mut &'a [u8]) -> Result<&'a str> {
    let delimiter = rest
        .iter()
        .take(FRAME_LINE_LIMIT)
        .position(|&b| b == b'\n')
        .ok_or("P_SCIENCE_PROJECT_FRAME missing or oversized header line")?;
    let text = std::str::from_utf8(&rest[..delimiter])
        .map_err(|_| "P_SCIENCE_PROJECT_FRAME header must be UTF-8")?;
    *rest = &rest[delimiter + 1..];
    Ok(text)
}

fn size(raw: &mut &[u8], key: &str) -> Result<usize> {
    let encoded = line(raw)?
        .strip_prefix(key)
        .ok_or_else(|| format!("P_SCIENCE_PROJECT_FRAME expected {key:?}"))?;
    if encoded.is_empty()
        || encoded.len() > 9
        || encoded.len() > 1 && encoded.starts_with('0')
        || !encoded.bytes().all(|b| b.is_ascii_digit())
    {
        // A valid archive, including the header, has at most nine decimal digits.
        // Reject oversized numerals before parsing their integer value.
        return Err(
            "P_SCIENCE_PROJECT_FRAME expected a canonical byte count with at most nine digits"
                .into(),
        );
    }
    encoded
        .parse::<usize>()
        .map_err(|_| "P_SCIENCE_PROJECT_FRAME invalid byte count".into())
}
