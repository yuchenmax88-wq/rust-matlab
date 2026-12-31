#![cfg(feature = "runtime-scalable-value-experimental")]

use ruat::{
    native_physics::*,
    native_physics_series::*,
    resource_context_v1::{ResourceLimitsV1, ledger_v1::LedgerSlotsV1},
};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

fn deck() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-physics-refined/fixtures/nonmonotonic_rc.txt")
}
fn native() -> NativePhysicsObservationOptionsV2 {
    NativePhysicsObservationOptionsV2 {
        limits: ResourceLimitsV1 {
            resident_bytes: 134217728,
            work_credits: 1000000000,
            payload_bytes: 33554432,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            pins: 128,
            reservations: 48,
            metadata_bytes: 1000000,
        },
        input_bytes: 65536,
        response_bytes: 1048576,
        selection: NativePhysicsObservationSelectionV2::All,
    }
}
fn series(input: u64, output: u64) -> NativePhysicsSeriesOptionsV1 {
    NativePhysicsSeriesOptionsV1 {
        index: 0,
        input_bytes: input,
        output_bytes: output,
    }
}
fn run(input: u64, output: u64, writer: &mut dyn Write) -> NativePhysicsRefinedSeriesRunV2 {
    run_native_physics_text_refined_series_v2(
        &deck(),
        native(),
        series(input, output),
        writer,
        &AtomicBool::new(false),
    )
}

// Frame boundaries come from an actual *same-policy* native solve, not the
// historical original-profile wire lengths.  Numeric content is checked
// independently below and the raw receipt must equal the live producer.
fn bounds(bytes: &[u8], kind: &str, ordinal: Option<u64>) -> Option<(u64, u64)> {
    let mut offset = 0u64;
    let needle = format!("\"kind\":\"{kind}\"");
    let ord = ordinal.map(|n| format!("\"ordinal\":{n},"));
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        let start = offset;
        offset += line.len() as u64;
        let text = std::str::from_utf8(line).unwrap();
        if text.contains(&needle) && ord.as_ref().is_none_or(|needle| text.contains(needle)) {
            return Some((start, offset));
        }
    }
    None
}

fn token<'a>(line: &'a str, key: &str) -> &'a str {
    let v = line.split_once(&format!("\"{key}\":")).unwrap().1;
    if v.starts_with('[') {
        &v[..=v.find(']').unwrap()]
    } else {
        v.split([',', '}']).next().unwrap()
    }
}
fn raw_f64(word: &str) -> f64 {
    let v = f64::from_bits(u64::from_str_radix(word.trim_matches('"'), 16).unwrap());
    assert!(v.is_finite());
    v
}
fn max_pair(line: &str, key: &str) -> f64 {
    let mut words = token(line, key).trim_matches(['[', ']']).split(',');
    let a = raw_f64(words.next().unwrap());
    let b = raw_f64(words.next().unwrap());
    assert!(a >= 0. && b >= 0. && words.next().is_none());
    a.max(b)
}
fn compare_repair(raw: &str, point: &str) {
    // The host's actual repair evidence is not the historical frozen
    // original witness on every target. Compare every output witness
    // component to the true producer and confirm its strict descent.
    for key in [
        "record",
        "branch_row",
        "signed_lower_bits",
        "signed_upper_bits",
        "defect_upper_bits",
        "local_scale_bits",
        "threshold_bits",
        "first_x_owner",
        "final_x_owner",
    ] {
        assert_eq!(token(raw, key), token(point, key), "{key}");
    }
    let lo = raw_f64(token(raw, "signed_lower_bits"));
    let hi = raw_f64(token(raw, "signed_upper_bits"));
    let defect = raw_f64(token(raw, "defect_upper_bits"));
    let scale = raw_f64(token(raw, "local_scale_bits"));
    let threshold = raw_f64(token(raw, "threshold_bits"));
    assert!(lo <= hi && defect >= lo.abs().max(hi.abs()) && defect > threshold && scale > 0.);
    assert_eq!(threshold, (64. * f64::EPSILON) * scale);
    assert_ne!(token(raw, "first_x_owner"), token(raw, "final_x_owner"));
    let eligibility = raw.split_once("\"eligibility_work\":{").unwrap().1;
    assert_eq!(
        token(eligibility, "authorized"),
        token(point, "eligibility_authorized")
    );
    assert_eq!(token(point, "eligibility_authorized"), "64");
    assert!(
        raw.contains("\"decision_within\":true")
            && raw.contains("\"decision_strict_descent\":true")
    );
    assert!(max_pair(raw, "new_upper_bits") < max_pair(raw, "old_lower_bits"));
}

struct ActualDefault {
    raw: Vec<u8>,
    projected: Vec<u8>,
    native: NativePhysicsRefinedObservationRunReceiptV3,
    refinement: NativePhysicsRecordedRefinementSummaryV1,
}
fn independent_default() -> ActualDefault {
    let mut raw = Vec::new();
    let actual = run_native_physics_text_refined_observation_v3(
        &deck(),
        native(),
        &mut raw,
        &AtomicBool::new(false),
    )
    .unwrap();
    let header = std::str::from_utf8(raw.split(|b| *b == b'\n').next().unwrap()).unwrap();
    assert!(
        header.contains("\"direction_profile\":\"exact-original-projected-defect-refinement\"")
    );
    assert_eq!(actual.progress.accepted_prefix, 18);
    assert_eq!(actual.progress.emitted_prefix, 18);
    let mut projected = Vec::new();
    let live = run(raw.len() as u64, 65536, &mut projected);
    assert_eq!(live.native, Some(Ok(actual)));
    assert_eq!(live.error, None);
    assert_eq!(live.receipt.series.received_bytes, raw.len() as u64);
    assert_eq!(live.receipt.series.projected_complete_prefix, 18);
    assert_eq!(live.receipt.series.projected_bytes, projected.len() as u64);
    assert!(live.receipt.series.end_emitted);
    // Independently authored R=C=1, h=1, v(0)=0, and
    // I=[0,4,-4,7,-7,8,-7,4,1,-9,12,-12,12,-4,10,-15,9,-2].
    // Exact BE recurrence gives the following pedagogical voltage trajectory.
    let expected: [f64; 18] = [
        0., 2., -1., 3., -2., 3., -2., 1., 1., -4., 4., -4., 4., 0., 5., -5., 2., 0.,
    ];
    let projected_text = std::str::from_utf8(&projected).unwrap();
    let raw_text = std::str::from_utf8(&raw).unwrap();
    let mut last = None;
    let mut count = 0u64;
    for (ordinal, &want) in expected.iter().enumerate() {
        let i = ordinal as u64;
        let (a, b) = bounds(&projected, "point", Some(i)).unwrap();
        let line = &projected_text[a as usize..b as usize];
        let value = line.split_once("\"value_bits\":\"").unwrap().1;
        let bits = u64::from_str_radix(&value[..16], 16).unwrap();
        let f = f64::from_bits(bits);
        assert!(f.is_finite() && (f - want).abs() <= 256. * f64::EPSILON * want.abs().max(1.));
        let (a, b) = bounds(&raw, "observations", Some(i)).unwrap();
        let raw_line = &raw_text[a as usize..b as usize];
        assert!(raw_line.contains(&format!(
            "\"index\":0,\"unit\":\"V\",\"bits\":\"{bits:016x}\""
        )));
        let actual_repair = bounds(&raw, "physical_refinement", Some(i));
        assert_eq!(
            line.contains("\"physical_refinement\":{"),
            actual_repair.is_some()
        );
        if let Some((a, b)) = actual_repair {
            compare_repair(&raw_text[a as usize..b as usize], line);
            count += 1;
            last = Some(i);
        }
    }
    assert_eq!(live.receipt.refinement.completed_repairs, count);
    assert_eq!(live.receipt.refinement.last.map(|r| r.ordinal), last);
    // The historical Linux t8 witness remains in the explicit original
    // comparator and the Linux independent frozen wire tests. This live
    // default resource test requires valid evidence only when actually emitted.
    ActualDefault {
        raw,
        projected,
        native: actual,
        refinement: live.receipt.refinement,
    }
}

fn summary_before(
    raw: &[u8],
    ordinal: u64,
    summary: NativePhysicsRecordedRefinementSummaryV1,
) -> u64 {
    // Prior complete repair evidence is from frames strictly before the
    // targeted ordinal. Keep the accepted-prefix accounting independent.
    let count = (0..ordinal)
        .filter(|&i| bounds(raw, "physical_refinement", Some(i)).is_some())
        .count() as u64;
    assert!(count <= summary.completed_repairs);
    count
}

#[test]
fn live_refinement_projection_real_native_receipt_and_one_short_caps() {
    let actual = independent_default();
    let ordinal = actual.refinement.last.map_or(8, |r| r.ordinal);
    let (prior, after) = bounds(&actual.projected, "point", Some(ordinal)).unwrap();
    let (state_start, state_end) = bounds(&actual.raw, "state_end", Some(ordinal)).unwrap();
    let (first_start, first_end) = bounds(&actual.raw, "physical_refinement", Some(ordinal))
        .unwrap_or_else(|| bounds(&actual.raw, "state_begin", Some(ordinal)).unwrap());
    let previous_repairs = summary_before(&actual.raw, ordinal, actual.refinement);
    for (input, output, code, committed, received) in [
        (
            first_end - 1,
            65536,
            NativePhysicsSeriesErrorCodeV1::InputLimit,
            first_start,
            first_start,
        ),
        (
            65536,
            after - 1,
            NativePhysicsSeriesErrorCodeV1::OutputLimit,
            state_start,
            state_end,
        ),
    ] {
        let mut bytes = Vec::new();
        let refused = run(input, output, &mut bytes);
        assert!(matches!(refused.native, Some(Err(_))));
        assert_eq!(
            refused.error,
            Some(NativePhysicsSeriesErrorV1 {
                code,
                offset: committed
            })
        );
        let p = refused.receipt.series;
        assert_eq!(
            (
                p.received_bytes,
                p.decoded.frame_bytes,
                p.projected_complete_prefix,
                p.projected_bytes
            ),
            (received, committed, ordinal, prior)
        );
        assert!(!p.end_emitted);
        assert_eq!(
            refused.receipt.refinement.completed_repairs,
            previous_repairs
        );
        assert_eq!(bytes, &actual.projected[..prior as usize]);
    }
    let mut bytes = Vec::new();
    let raw_len = actual.raw.len() as u64;
    let end_refused = run(raw_len, actual.projected.len() as u64 - 1, &mut bytes);
    assert_eq!(end_refused.native, Some(Ok(actual.native)));
    assert_eq!(
        end_refused.error,
        Some(NativePhysicsSeriesErrorV1 {
            code: NativePhysicsSeriesErrorCodeV1::OutputLimit,
            offset: raw_len
        })
    );
    assert_eq!(end_refused.receipt.refinement, actual.refinement);
    assert_eq!(end_refused.receipt.series.projected_complete_prefix, 18);
    assert!(!end_refused.receipt.series.end_emitted);
    let (footer, _) = bounds(&actual.projected, "series_end", None).unwrap();
    assert_eq!(bytes, &actual.projected[..footer as usize]);
}

struct PartialWriter {
    bytes: Vec<u8>,
    wrote_part: bool,
    prior: u64,
}
impl Write for PartialWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.bytes.len() as u64 >= self.prior {
            if self.wrote_part {
                return Err(io::Error::from(io::ErrorKind::BrokenPipe));
            }
            self.wrote_part = true;
            self.bytes.extend_from_slice(&bytes[..7]);
            return Ok(7);
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
#[test]
fn live_refinement_partial_real_writer_charges_line_but_not_complete_repair() {
    let actual = independent_default();
    let ordinal = actual.refinement.last.map_or(8, |r| r.ordinal);
    let (prior, after) = bounds(&actual.projected, "point", Some(ordinal)).unwrap();
    let (state_start, state_end) = bounds(&actual.raw, "state_end", Some(ordinal)).unwrap();
    let mut writer = PartialWriter {
        bytes: Vec::new(),
        wrote_part: false,
        prior,
    };
    let result = run(65536, 65536, &mut writer);
    let native = result.native.as_ref().unwrap().as_ref().unwrap_err();
    assert_eq!(
        native.frame,
        Some(NativePhysicsRefinedObservationFrameV3::StateEnd { ordinal })
    );
    assert_eq!(
        (
            native.progress.accepted_prefix,
            native.progress.emitted_prefix
        ),
        (ordinal + 1, ordinal)
    );
    assert_eq!(
        result.error,
        Some(NativePhysicsSeriesErrorV1 {
            code: NativePhysicsSeriesErrorCodeV1::OutputIo,
            offset: state_start
        })
    );
    let p = result.receipt.series;
    assert_eq!(
        (
            p.received_bytes,
            p.decoded.frame_bytes,
            p.projected_bytes,
            p.projected_complete_prefix
        ),
        (state_end, state_start, after, ordinal)
    );
    assert_eq!(
        result.receipt.refinement.completed_repairs,
        summary_before(&actual.raw, ordinal, actual.refinement)
    );
    assert!(!p.end_emitted);
    assert_eq!(writer.bytes.len() as u64, prior + 7);
    assert_eq!(writer.bytes, &actual.projected[..prior as usize + 7]);
}
