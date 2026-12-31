#![cfg(feature = "runtime-scalable-value-experimental")]
// Independent mutations of actual new producer output: never synthetic solver receipts.
use ruat::native_physics_series::*;
use std::{path::Path, process::Command};
fn actual(refined: bool) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("validation/native-diode-wire/fixtures/mixed_rcl_fixed.txt");
    let mut c = Command::new(env!("CARGO_BIN_EXE_ruat"));
    c.arg("native-physics").arg(path).args([
        "--format",
        "text",
        "--observe-all",
        "--resident-bytes",
        "134217728",
        "--work-credits",
        "1000000000",
        "--payload-bytes",
        "33554432",
        "--metadata-bytes",
        "1000000",
        "--owner-slots",
        "96",
        "--pin-slots",
        "128",
        "--reservation-slots",
        "48",
        "--input-bytes",
        "65536",
        "--response-bytes",
        "1048576",
    ]);
    if refined {
        c.arg("--physical-refinement");
    }
    let o = c.output().unwrap();
    assert!(
        o.status.success(),
        "{:?}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}
fn replace(s: &str, from: &str, to: &str) -> String {
    assert!(s.contains(from), "{from}");
    s.replacen(from, to, 1)
}
fn modify_frame(raw: &str, i: usize, mut f: impl FnMut(&str) -> String) -> String {
    raw.split_inclusive('\n')
        .enumerate()
        .map(|(j, s)| if j == i { f(s) } else { s.to_owned() })
        .collect()
}
fn omit_diode(s: &str) -> String {
    let start = s.find(",\"diode\":{").unwrap();
    let end = start + s[start..].find('}').unwrap() + 1;
    format!("{}{}", &s[..start], &s[end..])
}
fn change_number(s: &str, key: &str, value: &str) -> String {
    let marker = format!("\"{key}\":");
    let start = s.find(&marker).unwrap() + marker.len();
    let end = start + s[start..].find([',', '}']).unwrap();
    format!("{}{}{}", &s[..start], value, &s[end..])
}
fn decode(s: &str) -> Result<NativePhysicsSeriesDecodeProgressV1, NativePhysicsSeriesErrorCodeV1> {
    let mut d = NativePhysicsSeriesDecoderV2::new(0);
    for frame in s.split_inclusive('\n') {
        d.consume_frame(frame.as_bytes()).map_err(|e| e.code)?;
    }
    d.finish().map_err(|e| e.code)?;
    Ok(d.progress())
}
#[test]
fn diode_recorded_decoder_rejects_false_optional_fields_in_both_schemas() {
    use NativePhysicsSeriesErrorCodeV1 as C;
    for refined in [false, true] {
        let raw = actual(refined);
        let n = raw
            .lines()
            .position(|s| s.contains("\"kind\":\"state_begin\"") && s.contains("\"ordinal\":1,"))
            .unwrap();
        let ok = decode(&raw).unwrap();
        assert_eq!(ok.complete_prefix, 4);
        assert!(ok.ended);
        let cases = [
            (
                "header-zero",
                replace(&raw, ",\"diode_devices\":1", ",\"diode_devices\":0"),
                C::Protocol,
            ),
            (
                "header-too-many",
                replace(&raw, ",\"diode_devices\":1", ",\"diode_devices\":6"),
                C::Protocol,
            ),
            (
                "header-missing",
                replace(&raw, ",\"diode_devices\":1", ""),
                C::Protocol,
            ),
            (
                "state-missing",
                modify_frame(&raw, 1, omit_diode),
                C::Protocol,
            ),
            (
                "wrong-count",
                replace(&raw, "\"device_count\":1", "\"device_count\":2"),
                C::Protocol,
            ),
            (
                "negative",
                modify_frame(&raw, 1, |s| change_number(s, "absorbed_w", "-1.0")),
                C::Value,
            ),
            (
                "nonfinite",
                modify_frame(&raw, 1, |s| change_number(s, "absorbed_w", "1.0e999")),
                C::Value,
            ),
            (
                "initial-numeric",
                modify_frame(&raw, 1, |s| change_number(s, "interval_work_j", "0.0")),
                C::Protocol,
            ),
            (
                "interval-null",
                modify_frame(&raw, n, |s| change_number(s, "interval_work_j", "null")),
                C::Protocol,
            ),
            (
                "interval-negative",
                modify_frame(&raw, n, |s| change_number(s, "interval_work_j", "-1.0")),
                C::Value,
            ),
            (
                "unknown",
                replace(&raw, "\"device_count\":1", "\"device_counts\":1"),
                C::FrameSyntax,
            ),
            (
                "reordered",
                replace(
                    &raw,
                    "\"device_count\":1,\"absorbed_w\":0.00000000000000000e0",
                    "\"absorbed_w\":0.00000000000000000e0,\"device_count\":1",
                ),
                C::FrameSyntax,
            ),
        ];
        for (label, wrong, code) in cases {
            assert_eq!(decode(&wrong), Err(code), "{label} refined={refined}");
        }
        let last = raw.rfind("\n{\"schema\":").unwrap();
        assert_eq!(decode(&raw[..last + 1]), Err(C::Incomplete));
        assert!(decode(&(raw.clone() + "{}\n")).is_err());
        assert!(decode(&raw[..raw.len() - 1]).is_err());
    }
}
