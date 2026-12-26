//! Content identity of a bounded result. No authority, keys, signing or external I/O.
use super::{
    ClosedProject, RESULT_LIMIT, Result, ResultProject, V2_LIMIT, capture, encode_assets, field,
};
use crate::content_digest::addressed;
use std::fmt::Write;
pub(super) const MAGIC: &str = "ruat-sampled-feedback 3";
const MANIFEST: &str = "ruat-result-content 1\nalgorithm SHA-256\n";
const CONTRACT: &str = "ruat-integration-contract 1\nsolver native-unified-dense-be-zoh-1\nclock source-bound native-graph and MNA event order\nprojection native terminal points 1\nworkspace ruat-workspace 1\nreport ruat-native-result/1\n";
const STATUS: &str = "complete; unchecked; exit=3; independent-reference=none\n";
fn manifest(result: &ResultProject<'_>, v2: &str) -> Result<(String, String)> {
    let source = ClosedProject::open(result.source)?;
    let (deck, lock) = source.plant.original_deck_and_lock();
    let assets = [
        ("algorithm-contract", CONTRACT),
        ("status", STATUS),
        ("source-project", result.source),
        ("locked-plant", source.nested),
        ("physical-database", source.plant.database_bytes()),
        ("native-physics", deck),
        ("physical-bindings", lock),
        ("graph", source.graph),
        ("feedback-bindings", source.bindings),
        ("selection", result.selection),
        ("native-run", result.metadata),
        ("workspace", result.workspace),
        ("complete-v2-result", v2),
    ];
    let mut s = String::from(MANIFEST);
    for (key, v) in assets {
        let _ = writeln!(s, "{key} {} {}", v.len(), addressed(key, v));
    }
    let id = addressed("manifest", &s);
    let _ = writeln!(s, "identity {id}");
    Ok((s, id))
}
pub fn seal(source: &str, selection: &str) -> Result<String> {
    let original = capture(source, selection)?;
    let parsed = ResultProject::old(&original)?;
    let (m, _) = manifest(&parsed, &original)?;
    Ok(encode_assets(
        MAGIC,
        [("result-v2", &original), ("content-manifest", &m)],
    ))
}
pub(super) fn open(raw: &str) -> Result<ResultProject<'_>> {
    if raw.len() > RESULT_LIMIT {
        return Err("C19_LIMIT sealed result too large".into());
    }
    let mut rest = raw
        .strip_prefix(MAGIC)
        .and_then(|r| r.strip_prefix('\n'))
        .ok_or("C19_FORMAT expected v3")?;
    let old = field(&mut rest, "result-v2", V2_LIMIT)?;
    let m = field(&mut rest, "content-manifest", 4096)?;
    if rest != "end\n" {
        return Err("C19_FORMAT unexpected content asset".into());
    }
    let mut result = ResultProject::old(old)?;
    let (expected, id) = manifest(&result, old)?;
    if expected != m {
        return Err(
            "C19_CONTENT original bytes or declared identity differ from the manifest".into(),
        );
    }
    result.identity = Some(id);
    Ok(result)
}
impl ResultProject<'_> {
    /// V2 has no SHA-256 identity. This method never authenticates a publisher.
    pub fn content_id(&self) -> Result<&str> {
        self.identity.as_deref().ok_or(
            "C19_LEGACY v2 has CRC and numerical replay, no embedded SHA-256 identity".into(),
        )
    }
    pub fn require_pin(&self, expected: &str) -> Result<()> {
        let id = self.content_id()?;
        if expected.len() != 64
            || !expected
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("C19_PIN expected 64 lowercase hex characters".into());
        }
        if id != expected {
            return Err("C19_PIN result differs from supplied external identity".into());
        }
        Ok(())
    }
}
