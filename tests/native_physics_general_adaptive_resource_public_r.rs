//! Independent genuine Text7 file and output resource contracts.
#![cfg(feature = "runtime-scalable-value-experimental")]
#![allow(clippy::result_large_err)]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
const TEXT: &str = "NVMNATEXT7 3 9 10 1 4 5\n[topology]\nG 0 gnd\nG 1 gnd\nVCCS 0 gnd 1 gnd\nVCCS 1 gnd 0 gnd\nVCCS 0 gnd 2 gnd\nVCCS 1 gnd 2 gnd\nV 2 gnd\nR 2 gnd\nL 2 gnd\n[parameters]\n0 1 S\n1 1 S\n2 2 S\n3 1 S\n4 -3 S\n5 -2 S\n6 1 V\n7 1 ohm\n8 1 H 1 A\n[driven]\n6\n[knots]\n0 s\n.5 s\n1 s\n2 s\n[amplitudes]\n1 V\n5 V\n1 V\n1 V\n[guess]\n1 V\n1 V\n1 V\n-2 A\n1 A\n[end]\n";
struct Temp(PathBuf);
impl Temp {
    fn new(s: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n6b3-r-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, s).unwrap();
        Self(p)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
type Opt = NativePhysicsTextGeneralAdaptiveFileOptionsV1;
type R = NativePhysicsGeneralAdaptiveObservationRunReceiptV1;
type Err = NativePhysicsGeneralAdaptiveObservationRunErrorV1;
type FE = NativePhysicsTextGeneralAdaptiveFileRunErrorV1;
type Cause = NativePhysicsGeneralAdaptiveObservationCauseV1;
type F = NativePhysicsGeneralAdaptiveObservationFrameV1;
type B = NativePhysicsAdaptiveObservationFrameV1;
fn options() -> Opt {
    let lu = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 25,
    };
    Opt {
        file: NativePhysicsAdaptiveFileOptionsV1 {
            limits: ResourceLimitsV1 {
                resident_bytes: 128 << 20,
                work_credits: 1_000_000_000,
                payload_bytes: 32 << 20,
                disk_bytes: 0,
                workers: 1,
            },
            slots: LedgerSlotsV1 {
                jobs: 1,
                owners: 128,
                reservations: 64,
                pins: 256,
                metadata_bytes: 8_000_000,
            },
            input_bytes: TEXT.len() as u64,
            response_bytes: 1 << 20,
            selection: NativePhysicsObservationSelectionV2::All,
            initial_time: 0.,
            policy: NativePhysicsAdaptiveFilePolicyV1 {
                end_time: 0.5,
                minimum_h: 0.125,
                initial_h: 0.5,
                maximum_h: 0.5,
                tolerance: NativeMnaAdaptiveBeToleranceV1 {
                    absolute_v: 0.25,
                    absolute_a: 0.25,
                    relative: 0.,
                },
                max_total_attempts: 4,
                max_consecutive_rejections: 2,
            },
        },
        linear: NativeMnaGeneralLinearPolicyV1 {
            correction: NativeCscLuPolicyV1 {
                profile: NativeCscLuProfileV1::OrdinaryF64,
                ..lu
            },
            terminal: lu,
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
        },
    }
}
#[inline(never)]
fn run(p: &Path, o: Opt, w: &mut dyn Write) -> Result<R, FE> {
    run_native_physics_text_general_adaptive_file_v1(p, o, w, &NO)
}
// Borrow the sole actual result in-place; no error-sized unwrap/move chain.
fn host_error(result: &Result<R, FE>) -> &Err {
    match result {
        Err(FE::Host { error }) => error,
        Err(other) => panic!("unexpected ingress {other:?}"),
        Ok(_) => panic!("expected genuine host failure"),
    }
}
fn receipt(result: &Result<R, FE>) -> &R {
    match result {
        Ok(r) => r,
        Err(error) => panic!("unexpected file failure {error:?}"),
    }
}
fn expected() -> Vec<F> {
    let mut f = vec![
        F::Base { frame: B::Header },
        F::Base {
            frame: B::StateBegin { ordinal: 0 },
        },
        F::InitialProof,
        F::Base {
            frame: B::Observations {
                ordinal: 0,
                start: 0,
                count: 5,
            },
        },
        F::Base {
            frame: B::StateEnd { ordinal: 0 },
        },
    ];
    for round in 0..3 {
        f.push(F::Base {
            frame: B::RoundBegin { round },
        });
        for step in 0..3 {
            f.push(F::Base {
                frame: B::TrialStep { round, step },
            });
            f.push(F::TrialProof { round, step });
        }
        f.push(F::Base {
            frame: B::RoundEnd { round },
        });
        if round != 0 {
            for ordinal in [2 * round - 1, 2 * round] {
                f.extend([
                    F::Base {
                        frame: B::StateBegin { ordinal },
                    },
                    F::Base {
                        frame: B::Observations {
                            ordinal,
                            start: 0,
                            count: 5,
                        },
                    },
                    F::Base {
                        frame: B::StateEnd { ordinal },
                    },
                ]);
            }
        }
    }
    f.push(F::Base { frame: B::End });
    assert_eq!(f.len(), 42);
    f
}
fn kind(f: F) -> &'static str {
    match f {
        F::InitialProof => "initial_proof",
        F::TrialProof { .. } => "trial_proof",
        F::Base { frame } => match frame {
            B::Header => "header",
            B::StateBegin { .. } => "state_begin",
            B::Observations { .. } => "observations",
            B::StateEnd { .. } => "state_end",
            B::RoundBegin { .. } => "round_begin",
            B::TrialStep { .. } => "trial_step",
            B::RoundEnd { .. } => "round_end",
            B::End => "end",
        },
    }
}
#[inline(never)]
fn baseline(p: &Path) -> (Vec<u8>, u64, u128) {
    let mut buf = Vec::new();
    let result = run(p, options(), &mut buf);
    let r = receipt(&result);
    assert_eq!(r.progress.common.accepted_prefix, 5);
    assert_eq!(r.progress.common.emitted_prefix, 5);
    assert_eq!(r.progress.common.completed_rounds, 3);
    assert_eq!(r.progress.common.emitted_rounds, 3);
    assert_eq!(r.progress.trial_proofs_flushed, 9);
    assert!(r.progress.initial_proof_emitted);
    assert_eq!(r.progress.active_trial_proofs, 0);
    assert!(r.progress.common.footer_emitted);
    assert_eq!(r.progress.common.response_bytes, buf.len() as u64);
    assert_eq!(r.progress.common.flushed_bytes, buf.len() as u64);
    assert_eq!(
        r.progress.common.status,
        NativeMnaAdaptiveBeControllerStatusV1::Finished
    );
    assert_eq!(
        r.last_round
            .as_ref()
            .unwrap()
            .trial
            .as_ref()
            .unwrap()
            .common
            .steps[2]
            .as_ref()
            .unwrap()
            .lineage_id,
        10
    );
    for (f, l) in expected()
        .into_iter()
        .zip(std::str::from_utf8(&buf).unwrap().lines())
    {
        assert!(l.starts_with(&format!("{{\"schema\":9,\"kind\":\"{}\"", kind(f))));
    }
    assert_eq!(buf.split_inclusive(|&b| b == b'\n').count(), 42);
    (buf, r.job.payload_spent, r.job.work_spent)
}
#[test]
fn n6b3_r_all_response_one_short_actual_frames() {
    let p = Temp::new(TEXT);
    let (base, _, _) = baseline(p.path());
    let mut n = 0;
    for (f, line) in expected()
        .into_iter()
        .zip(base.split_inclusive(|&b| b == b'\n'))
    {
        response_case(p.path(), f, &base[..n], line.len());
        n += line.len();
    }
}
#[inline(never)]
fn response_case(p: &Path, f: F, prefix: &[u8], line_len: usize) {
    let n = prefix.len();
    let mut o = options();
    o.file.response_bytes = (n + line_len - 1) as u64;
    let mut out = Vec::new();
    let result = run(p, o, &mut out);
    let e = host_error(&result);
    assert_eq!(e.frame, Some(f));
    assert!(
        matches!(&e.cause,Cause::ResponseLimit{need,cap} if *need==(n+line_len)as u64&&*cap==o.file.response_bytes)
    );
    assert_eq!(out, prefix);
    assert_eq!(e.progress.common.response_bytes, n as u64);
    assert_eq!(e.progress.common.flushed_bytes, n as u64);
}

#[test]
fn n6b3_r_all_payload_one_short_actual_frames() {
    let p = Temp::new(TEXT);
    let (base, payload, _) = baseline(p.path());
    let ingress = payload - base.len() as u64;
    let mut n = 0;
    for (f, line) in expected()
        .into_iter()
        .zip(base.split_inclusive(|&b| b == b'\n'))
    {
        payload_case(p.path(), f, ingress, &base[..n], line.len());
        n += line.len();
    }
}
#[inline(never)]
fn payload_case(p: &Path, f: F, ingress: u64, prefix: &[u8], line_len: usize) {
    let n = prefix.len();
    let mut o = options();
    o.file.limits.payload_bytes = ingress + (n + line_len - 1) as u64;
    let mut out = Vec::new();
    let result = run(p, o, &mut out);
    let e = host_error(&result);
    assert_eq!(e.frame, Some(f));
    assert!(
        matches!(&e.cause,Cause::Ledger{error} if error.code==ResourceLedgerCodeV1::PayloadLimit)
    );
    assert_eq!(out, prefix);
    assert_eq!(e.progress.common.response_bytes, n as u64);
    assert_eq!(e.progress.common.flushed_bytes, n as u64);
}

struct FailSink {
    buf: Vec<u8>,
    target: usize,
    frames: usize,
    flush: bool,
    partial: bool,
}
impl Write for FailSink {
    fn write(&mut self, x: &[u8]) -> io::Result<usize> {
        if self.frames == self.target && !self.flush {
            if self.partial {
                return Err(io::Error::other("actual second write refusal"));
            }
            let n = x.len().min(7);
            self.buf.extend_from_slice(&x[..n]);
            self.partial = true;
            return Ok(n);
        }
        self.buf.extend_from_slice(x);
        Ok(x.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.frames == self.target && self.flush {
            return Err(io::Error::other("actual flush refusal"));
        }
        self.frames += 1;
        Ok(())
    }
}
#[test]
fn n6b3_r_every_proof_and_footer_partial_write_or_flush() {
    let p = Temp::new(TEXT);
    let (base, _, _) = baseline(p.path());
    let mut n = 0;
    for (i, (f, line)) in expected()
        .into_iter()
        .zip(base.split_inclusive(|&b| b == b'\n'))
        .enumerate()
    {
        if matches!(
            f,
            F::InitialProof | F::TrialProof { .. } | F::Base { frame: B::End }
        ) {
            for flush in [false, true] {
                sink_case(
                    p.path(),
                    f,
                    i,
                    flush,
                    &base[..n + if flush { line.len() } else { 7 }],
                    n,
                    line.len(),
                );
            }
        }
        n += line.len();
    }
}
#[inline(never)]
fn sink_case(p: &Path, f: F, i: usize, flush: bool, expected: &[u8], n: usize, line_len: usize) {
    let mut w = FailSink {
        buf: Vec::new(),
        target: i,
        frames: 0,
        flush,
        partial: false,
    };
    let result = run(p, options(), &mut w);
    let e = host_error(&result);
    assert_eq!(e.frame, Some(f));
    assert!(matches!(&e.cause, Cause::OutputIo));
    assert_eq!(e.progress.common.flushed_bytes, n as u64);
    assert_eq!(e.progress.common.response_bytes, (n + line_len) as u64);
    assert_eq!(w.buf, expected);
    assert!(!e.progress.common.footer_emitted);
}

#[test]
fn n6b3_r_metadata_and_ingress_caps_exact() {
    let p = Temp::new(TEXT);
    let mut o = options();
    let q = quote_native_physics_text_general_adaptive_file_context_v1(o).unwrap();
    let host = quote_native_physics_general_adaptive_observation_context_v1(
        ResourceRequestV1::ExplicitV1(o.file.limits),
        o.file.slots,
    )
    .unwrap();
    assert_eq!(
        q.metadata.shell_bytes,
        host.metadata.shell_bytes.max(
            *NATIVE_PHYSICS_TEXT_GENERAL_ADAPTIVE_FILE_METADATA_ROLES_V1
                .iter()
                .max()
                .unwrap() as u64
        )
    );
    assert_eq!(
        host.metadata.shell_bytes,
        NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1.max(
            *NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_ROLES_V1
                .iter()
                .max()
                .unwrap() as u64
        )
    );
    o.file.slots.metadata_bytes = q.metadata.metadata_bytes - 1;
    ingress_cut(p.path(), o, |e| {
        assert!(
            matches!(e,FE::Ingress{cause:NativePhysicsCauseV1::Ledger{error},..} if error.code==ResourceLedgerCodeV1::MetadataLimit)
        );
    });
    o = options();
    o.file.input_bytes -= 1;
    ingress_cut(p.path(), o, |e| {
        assert!(
            matches!(e,FE::Ingress{cause:NativePhysicsCauseV1::InputLimit{need,cap},..}if *need==TEXT.len() as u64&&*cap==o.file.input_bytes)
        );
    });
    for bad in [
        TEXT.replacen("NVMNATEXT7", "NVMNATEXT2", 1),
        TEXT.replacen("0 1 S", "0 1 A", 1),
        format!("{TEXT}extra"),
        TEXT.replace("[end]", ""),
    ] {
        let p = Temp::new(&bad);
        let mut o = options();
        o.file.input_bytes = bad.len() as u64;
        ingress_cut(p.path(), o, |e| assert!(matches!(e, FE::Ingress { .. })));
    }
}
#[inline(never)]
fn ingress_cut(p: &Path, o: Opt, check: impl FnOnce(&FE)) {
    let mut buf = Vec::new();
    let result = run(p, o, &mut buf);
    match &result {
        Err(e) => check(e),
        Ok(_) => panic!("expected actual ingress error"),
    }
    assert!(buf.is_empty());
}
#[test]
fn n6b3_r_real_stop_and_initial_failure() {
    let p = Temp::new(TEXT);
    stopped_case(p.path());
    initial_failure(p.path());
}
#[inline(never)]
fn stopped_case(p: &Path) {
    let mut o = options();
    o.file.policy.max_total_attempts = 1;
    let mut buf = Vec::new();
    let result = run(p, o, &mut buf);
    let r = receipt(&result);
    assert_eq!(r.progress.common.accepted_prefix, 1);
    assert_eq!(r.progress.common.emitted_prefix, 1);
    assert_eq!(r.progress.trial_proofs_flushed, 3);
    assert!(r.progress.common.footer_emitted);
    assert!(matches!(
        r.progress.common.status,
        NativeMnaAdaptiveBeControllerStatusV1::Stopped(_)
    ));
    assert_eq!(buf.split_inclusive(|&x| x == b'\n').count(), 14);
}
#[inline(never)]
fn initial_failure(p: &Path) {
    let mut o = options();
    o.linear.terminal.fill_slots = 1;
    let mut buf = Vec::new();
    let result = run(p, o, &mut buf);
    let e = host_error(&result);
    assert!(matches!(&e.cause, Cause::Initial { .. }));
    assert_eq!(e.progress.common.accepted_prefix, 0);
    assert_eq!(e.progress.common.flushed_bytes, 0);
    assert!(buf.is_empty());
}
fn cli(p: &Path, attempts: &str, response: &str) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_ruat"))
        .arg("native-physics-general-adaptive")
        .arg(p)
        .args([
            "--observe-all",
            "--initial-time",
            "0",
            "--end-time",
            "0.5",
            "--minimum-h",
            "0.125",
            "--initial-h",
            "0.5",
            "--maximum-h",
            "0.5",
            "--absolute-v",
            "0.25",
            "--absolute-a",
            "0.25",
            "--relative",
            "0",
            "--max-total-attempts",
            attempts,
            "--max-consecutive-rejections",
            "2",
            "--correction-profile",
            "ordinary-f64",
            "--correction-scaling",
            "none",
            "--correction-fill-slots",
            "25",
            "--solve-audit",
            "exact-componentwise",
            "--solve-relative-tolerance",
            "0",
            "--terminal-scaling",
            "none",
            "--terminal-fill-slots",
            "25",
            "--resident-bytes",
            "134217728",
            "--work-credits",
            "1000000000",
            "--payload-bytes",
            "33554432",
            "--metadata-bytes",
            "8000000",
            "--owner-slots",
            "128",
            "--pin-slots",
            "256",
            "--reservation-slots",
            "64",
            "--input-bytes",
            "65536",
            "--response-bytes",
            response,
        ])
        .output()
        .unwrap()
}
#[test]
fn n6b3_r_actual_cli_stdout_caps_and_stopped_exit() {
    let p = Temp::new(TEXT);
    let normal = cli(p.path(), "4", "1048576");
    assert_eq!(
        normal.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&normal.stderr)
    );
    let (base, _, _) = baseline(p.path());
    assert_eq!(normal.stdout, base);
    let stopped = cli(p.path(), "1", "1048576");
    assert_eq!(
        stopped.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&stopped.stderr)
    );
    assert_eq!(stopped.stdout.split_inclusive(|&b| b == b'\n').count(), 14);
    let n = base
        .split_inclusive(|&b| b == b'\n')
        .take(3)
        .map(|l| l.len())
        .sum::<usize>();
    let cut = cli(p.path(), "4", &(n - 1).to_string());
    assert_eq!(cut.status.code(), Some(2));
    let pre = base
        .split_inclusive(|&b| b == b'\n')
        .take(2)
        .map(|l| l.len())
        .sum::<usize>();
    assert_eq!(cut.stdout, base[..pre]);
    let err = String::from_utf8_lossy(&cut.stderr);
    assert!(
        err.contains("ResponseLimit") && err.contains("initial_proof"),
        "{err}"
    );
}
