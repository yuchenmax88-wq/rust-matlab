//! Independent supplied numerical evidence. The comparison verdict is not the
//! native execution status, real-device validation or an identity assertion.
use super::{RESULT_LIMIT, Result, ResultProject, encode_assets, field};
use crate::{
    Waveforms,
    content_digest::sha256,
    engineering_project::{Reference, ReferenceStatus},
    report::quote,
};
use std::fmt::Write;
const REF: &str = "ruat-feedback-reference 1";
const CHECK: &str = "ruat-feedback-comparison 1";
const DATA: usize = 3 * 1024 * 1024;
const DETAILS: usize = 65536;
pub const REFERENCE_LIMIT: usize = 2 * DATA + DETAILS + 16384;
pub const CHECK_LIMIT: usize = RESULT_LIMIT + REFERENCE_LIMIT + DETAILS + 512;
fn digest(raw: &str) -> String {
    let mut s = String::with_capacity(64);
    for b in sha256(raw.as_bytes()) {
        let _ = write!(s, "{b:02x}");
    }
    s
}
fn pin(raw: &str) -> bool {
    raw.len() == 64
        && raw
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn start<'a>(b: &'a str, fmt: &str) -> Result<&'a str> {
    b.strip_prefix(fmt)
        .and_then(|s| s.strip_prefix('\n'))
        .ok_or_else(|| format!("C20_FORMAT expected {fmt}"))
}
struct Independent<'a> {
    reference: Reference,
    projection: &'a str,
    original: &'a str,
    data: &'a str,
    evidence: &'a str,
    csv: &'a str,
}
impl<'a> Independent<'a> {
    fn read(raw: &'a str, expected: &str, result_id: &str, selection: &str) -> Result<Self> {
        if raw.len() > REFERENCE_LIMIT {
            return Err("C20_LIMIT reference too large".into());
        }
        if !pin(expected) || digest(raw) != expected {
            return Err("C20_REFERENCE_PIN differs from expected external reference".into());
        }
        let mut r = start(raw, REF)?;
        let origin = field(&mut r, "origin", 1024)?;
        let data = field(&mut r, "original-reference", DATA)?;
        let view = field(&mut r, "selection", super::SMALL)?;
        let metadata = field(&mut r, "evidence", DETAILS)?;
        let csv = field(&mut r, "reference-waves", DATA)?;
        if r != "end\n" {
            return Err("C20_FORMAT unexpected reference asset".into());
        }
        if view != selection {
            return Err("C20_DIRECTION different native channel role, alias, ordered terminal pair, time side or SI symbol".into());
        }
        let mut lines = start(origin, "ruat-reference-origin 1")?
            .strip_suffix('\n')
            .ok_or("C20_ORIGIN final LF required")?
            .split('\n');
        let original = lines
            .next()
            .and_then(|s| s.strip_prefix("original-sha256 "))
            .filter(|s| pin(s))
            .ok_or("C20_ORIGIN valid original SHA-256 required")?;
        let projection = lines
            .next()
            .and_then(|s| s.strip_prefix("projection "))
            .filter(|s| {
                !s.is_empty()
                    && s.len() <= 128
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_./:".contains(&b))
            })
            .ok_or("C20_ORIGIN projection revision required")?;
        let authorized = lines
            .next()
            .and_then(|s| s.strip_prefix("result-id "))
            .filter(|s| pin(s))
            .ok_or("C20_ORIGIN result identity required")?;
        if lines.next().is_some() || authorized != result_id || digest(data) != original {
            return Err("C20_ORIGIN wrong original bytes or result identity".into());
        }
        let reference = Reference::parse(csv, metadata)?;
        Ok(Self {
            reference,
            projection,
            original,
            data,
            evidence: metadata,
            csv,
        })
    }
}
pub struct Comparison {
    pub waves: Waveforms,
    pub report: String,
    pub exit: u8,
}
struct Assessment<'a> {
    outcome: Comparison,
    project: ResultProject<'a>,
    reference: Independent<'a>,
}
fn evaluate<'a>(
    result: &'a str,
    result_pin: &str,
    source: &'a str,
    reference_pin: &str,
) -> Result<Assessment<'a>> {
    let p = ResultProject::open(result)?;
    p.require_pin(result_pin)?;
    let reference = Independent::read(source, reference_pin, result_pin, p.selection)?;
    let (run, _) = p.recheck()?;
    let check = reference.reference.compare(&run.waves);
    let exit = match check.status {
        ReferenceStatus::Pass => 0,
        ReferenceStatus::Fail => 1,
        ReferenceStatus::Unchecked | ReferenceStatus::Error => {
            return Err(format!(
                "C20_REFERENCE {}",
                check
                    .message
                    .as_deref()
                    .unwrap_or("missing independent comparison")
            ));
        }
    };
    let report = format!(
        r#"{{"schema":"ruat-numerical-comparison/1","numerical_comparison":{},"original_simulation":"unchecked","original_exit":3,"result_id":{},"reference_sha256":{},"original_reference_sha256":{},"projection_revision":{},"author_identity":"not_authenticated","human_review":"not_verified","reference":{}}}"#,
        quote(check.status.name()),
        quote(result_pin),
        quote(reference_pin),
        quote(reference.original),
        quote(reference.projection),
        check.json()
    );
    if report.len() > DETAILS {
        return Err("C20_LIMIT comparison audit too large".into());
    }
    Ok(Assessment {
        outcome: Comparison {
            waves: run.waves,
            report,
            exit,
        },
        project: p,
        reference,
    })
}
/// The original source and continuous physics do not acquire an approval status.
pub fn create(
    result: &str,
    result_pin: &str,
    source: &str,
    reference_pin: &str,
) -> Result<(String, u8)> {
    let verdict = evaluate(result, result_pin, source, reference_pin)?.outcome;
    let new = encode_assets(
        CHECK,
        [
            ("sealed-result", result),
            ("independent-reference", source),
            ("comparison-audit", &verdict.report),
        ],
    );
    Ok((new, verdict.exit))
}
struct CheckedFrame<'a> {
    assessment: Assessment<'a>,
    sealed: &'a str,
    reference: &'a str,
}
fn check_frame<'a>(
    raw: &'a str,
    result_pin: &str,
    reference_pin: &str,
) -> Result<CheckedFrame<'a>> {
    if raw.len() > CHECK_LIMIT {
        return Err("C20_LIMIT comparison too large".into());
    }
    let mut r = start(raw, CHECK)?;
    let result = field(&mut r, "sealed-result", RESULT_LIMIT)?;
    let reference = field(&mut r, "independent-reference", REFERENCE_LIMIT)?;
    let audit = field(&mut r, "comparison-audit", DETAILS)?;
    if r != "end\n" {
        return Err("C20_FORMAT extra comparison asset".into());
    }
    let computed = evaluate(result, result_pin, reference, reference_pin)?;
    if computed.outcome.report != audit {
        return Err("C20_AUDIT stored verdict differs from full recheck".into());
    }
    Ok(CheckedFrame {
        assessment: computed,
        sealed: result,
        reference,
    })
}
pub fn reopen(raw: &str, result_pin: &str, reference_pin: &str) -> Result<Comparison> {
    Ok(check_frame(raw, result_pin, reference_pin)?
        .assessment
        .outcome)
}
/// Checked extraction shares the same numerical replay and saved-verdict check
/// as report/export. The caller chooses one typed role and one output name.
pub fn recover<'a>(
    raw: &'a str,
    result_pin: &str,
    reference_pin: &str,
    role: &str,
) -> Result<(&'a str, u8)> {
    let f = check_frame(raw, result_pin, reference_pin)?;
    let a = &f.assessment;
    let bytes = match role {
        "sealed-result" => f.sealed,
        "independent-reference" => f.reference,
        "original-reference" => a.reference.data,
        "reference-waves" => a.reference.csv,
        "reference-evidence" => a.reference.evidence,
        _ => a.project.recovered_source(role)?,
    };
    Ok((bytes, a.outcome.exit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engineering_project::sampled_feedback::result::seal;
    const SOURCE: &str =
        include_str!("../../../../validation/fixtures/g3_result_identity/linear.ruaf");
    const VIEW: &str = "ruat-wave-selection 1\ncap after voltage C1 G A V\n";
    fn comparison_inputs(bad_time: bool) -> (String, String, String, String) {
        let result = seal(SOURCE, VIEW).unwrap();
        let pin = ResultProject::open(&result)
            .unwrap()
            .content_id()
            .unwrap()
            .to_owned();
        // Independent, deliberately incorrect constant-zero hypothesis.
        let data = "synthetic zero-voltage comparison, not a physical oracle";
        let origin = format!(
            "ruat-reference-origin 1\noriginal-sha256 {}\nprojection constant-zero/1\nresult-id {pin}\n",
            digest(data)
        );
        let evidence = "ruat-reference 1\nsource constant-zero negative hypothesis\nrevision test1\nconditions signed physical capacitor voltage\ntolerance cap 0 0\n";
        let mut csv = String::from("time_s,cap_V\n");
        for i in 0..257 {
            let t = (i as f64 + if bad_time { 0.5 } else { 0. }) / 1024.;
            writeln!(&mut csv, "{t},0").unwrap();
        }
        let r = encode_assets(
            REF,
            [
                ("origin", origin.as_str()),
                ("original-reference", data),
                ("selection", VIEW),
                ("evidence", evidence),
                ("reference-waves", csv.as_str()),
            ],
        );
        let sp = digest(&r);
        (result, pin, r, sp)
    }
    #[test]
    fn recovering_sources_requires_the_same_checked_verdict() {
        let (sealed, rpin, capsule, cpin) = comparison_inputs(false);
        let (archive, exit) = create(&sealed, &rpin, &capsule, &cpin).unwrap();
        assert_eq!(exit, 1);
        for (role, expected) in [
            ("source-project", SOURCE),
            ("selection", VIEW),
            ("sealed-result", sealed.as_str()),
            ("independent-reference", capsule.as_str()),
        ] {
            assert_eq!(
                recover(&archive, &rpin, &cpin, role).unwrap(),
                (expected, 1)
            );
        }
        assert!(recover(&archive, &rpin, &cpin, "missing-role").is_err());
        assert!(recover(&archive, &rpin, &"0".repeat(64), "source-project").is_err());
    }
    #[test]
    fn unchecked_source_does_not_turn_into_a_passing_result() {
        let sealed = seal(SOURCE, VIEW).unwrap();
        let p = ResultProject::open(&sealed).unwrap();
        let id = p.content_id().unwrap();
        assert_eq!(
            ResultProject::recover_source(&sealed, id, "source-project").unwrap(),
            (SOURCE, 3)
        );
        assert!(ResultProject::recover_source(&sealed, id, "reference-waves").is_err());
    }
    #[test]
    fn finished_mismatch_is_not_raw_run_failure_or_human_approval() {
        let (r, id, s, sp) = comparison_inputs(false);
        let (check, code) = create(&r, &id, &s, &sp).unwrap();
        assert_eq!(code, 1);
        let x = reopen(&check, &id, &sp).unwrap();
        assert_eq!(x.exit, 1);
        assert!(x.report.contains(r#""original_simulation":"unchecked""#));
        assert!(x.report.contains(r#""human_review":"not_verified""#));
    }
    #[test]
    fn unrelated_pin_or_grid_never_yields_a_comparison() {
        let (r, id, s, sp) = comparison_inputs(true);
        assert!(
            create(&r, &id, &s, &sp)
                .unwrap_err()
                .contains("time axis mismatch")
        );
        assert!(
            create(&r, &id, &s, &"0".repeat(64))
                .unwrap_err()
                .contains("C20_REFERENCE_PIN")
        );
    }
}
