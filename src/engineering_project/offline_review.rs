//! Read-only, non-identifying receipt summary for local front ends; parsing
//! and evidence replay stay in the same core used by the native CLI.
use super::{
    EngineeringProject, HEADER, REVIEW_HEADER, SCIENCE_PROJECT_HEADER, SCIENCE_REVIEW_HEADER,
    ScienceProject,
};
use crate::{Result, report::quote};
pub fn inspect_portable_review(raw: &[u8], expected: Option<&str>) -> Result<String> {
    if raw.len() > super::MAX_BYTES
        || expected.is_some_and(|s| s.is_empty() || s.len() > super::Asset::ReviewReceipt.limit())
    {
        return Err("C26_LIMIT invalid project/expected receipt size".into());
    }
    let version = raw
        .splitn(2, |&b| b == b'\n')
        .next()
        .and_then(|h| std::str::from_utf8(h).ok())
        .ok_or("C26_FORMAT unknown review input")?;
    let engineering = match version {
        HEADER | REVIEW_HEADER => Some(EngineeringProject::open(
            std::str::from_utf8(raw).map_err(|_| "C26_UTF8 invalid engineering text")?,
        )?),
        SCIENCE_PROJECT_HEADER | SCIENCE_REVIEW_HEADER => {
            ScienceProject::decode(raw)?.engineering()?
        }
        _ => return Err("C26_FORMAT select a RUAT engineering or scientific project".into()),
    };
    let check = if let Some(expected) = expected {
        engineering
            .as_ref()
            .ok_or("C25_REVIEW_REQUIRED no attached engineering review")?
            .expect_review(expected)?;
        "matched"
    } else {
        "not-supplied"
    };
    let coverage = engineering.as_ref().and_then(|p| p.review_coverage);
    let (present, n, m) = coverage.map_or(("absent", 0, "null".to_owned()), |(n, m)| {
        ("content-matched", n, m.to_string())
    });
    Ok(format!(
        r#"{{"schema":1,"format":{},"internal":"{present}","external":"{check}","covered_records":{n},"selected_records":{m},"reviewer_identity_verified":false}}"#,
        quote(version)
    ))
}
