//! Independent six-section file ingress versus direct authenticated N3d host.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
const NA: u64 = u64::MAX;
const RECORDS: [u64; 15] = [1, 0, 1, NA, NA, 0, 0, 1, NA, NA, 5, 0, 1, NA, NA];
const PARAMETERS: [f64; 4] = [99., 1., 1., 1.];
const TIME: [f64; 3] = [0., 1., 2.];
const TABLE: [f64; 3] = [1., 5., 9.];
const GUESS: [f64; 3] = [1., -2., 1.];
const TEXT: &str = "NVMNATEXT2 1 3 4 1 3 3\n[topology]\nV 0 gnd\nR 0 gnd\nL 0 gnd\n[parameters]\n0 99 V\n1 1 ohm\n2 1 H 1 A\n[driven]\n0\n[knots]\n0 s\n1 s\n2 s\n[amplitudes]\n1 V\n5 V\n9 V\n[guess]\n1 V\n-2 A\n1 A\n[end]\n";
const BINARY_BYTES: u64 = 296;
const TEXT_WORK: u128 = 7694;
fn binary() -> Vec<u8> {
    let mut x = b"NVMNA002".to_vec();
    for v in [1u64, 3, 4, 1, 3, 0, 3]
        .into_iter()
        .chain(RECORDS)
        .chain(PARAMETERS.map(f64::to_bits))
        .chain([0])
        .chain(TIME.map(f64::to_bits))
        .chain(TABLE.map(f64::to_bits))
        .chain(GUESS.map(f64::to_bits))
    {
        x.extend(v.to_le_bytes());
    }
    assert_eq!(x.len() as u64, BINARY_BYTES);
    x
}
struct Temp(PathBuf);
impl Temp {
    fn new(bytes: &[u8]) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n3e-r-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, bytes).unwrap();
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
fn options() -> NativePhysicsAdaptiveFileOptionsV1 {
    NativePhysicsAdaptiveFileOptionsV1 {
        limits: ResourceLimitsV1 {
            resident_bytes: 128 << 20,
            work_credits: 1_000_000_000,
            payload_bytes: 32 << 20,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        input_bytes: 65_536,
        response_bytes: 1 << 20,
        selection: NativePhysicsObservationSelectionV2::All,
        initial_time: 0.,
        policy: NativePhysicsAdaptiveFilePolicyV1 {
            end_time: 1.,
            minimum_h: 0.125,
            initial_h: 1.,
            maximum_h: 1.,
            tolerance: NativeMnaAdaptiveBeToleranceV1 {
                absolute_v: 0.125,
                absolute_a: 0.5,
                relative: 0.,
            },
            max_total_attempts: 8,
            max_consecutive_rejections: 4,
        },
    }
}
fn controller(p: NativePhysicsAdaptiveFilePolicyV1) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: p.minimum_h,
        initial_h: p.initial_h,
        maximum_h: p.maximum_h,
        end_time: p.end_time,
        max_total_attempts: p.max_total_attempts,
        max_consecutive_rejections: p.max_consecutive_rejections,
        tolerance: p.tolerance,
        gmres: GmresPolicyV1 {
            restart: 3,
            max_iterations: 128,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        },
        nonlinear: NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_a: 1e-14,
                absolute_v: 1e-14,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 1.,
            minimum_damping: 0.5,
            max_accepted_iterations: 8,
            max_backtracks_per_direction: 4,
        },
    }
}
type HostRun = Result<
    NativePhysicsAdaptiveObservationRunReceiptV1,
    NativePhysicsAdaptiveObservationRunErrorV1,
>;
type FileRun =
    Result<NativePhysicsAdaptiveObservationRunReceiptV1, NativePhysicsAdaptiveFileRunErrorV1>;
#[allow(clippy::result_large_err)] // Test helper retains the genuine typed host error.
fn run(
    path: &Path,
    text: bool,
    o: NativePhysicsAdaptiveFileOptionsV1,
    w: &mut dyn Write,
) -> FileRun {
    if text {
        run_native_physics_text_adaptive_file_v1(path, o, w, &NO)
    } else {
        run_native_physics_adaptive_file_v1(path, o, w, &NO)
    }
}
struct Direct {
    run: HostRun,
    before_guess: u128,
    before_host: ResourceJobSnapshotV1,
    allocations: u64,
}
fn direct(o: NativePhysicsAdaptiveFileOptionsV1, w: &mut dyn Write) -> Direct {
    let (ctx, mut permit) = create_native_physics_adaptive_observation_context_v1(
        ResourceRequestV1::ExplicitV1(o.limits),
        o.slots,
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(o.limits, &NO).unwrap();
    let r;
    {
        let records = j.import_u64(&RECORDS, &NO).unwrap().0;
        let params = j.import_f64(&PARAMETERS, &NO).unwrap().0;
        let src = j
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = j.import_u64(&[0], &NO).unwrap().0;
        let time = j.import_f64(&TIME, &NO).unwrap().0;
        let table = j.import_f64(&TABLE, &NO).unwrap().0;
        let (program, _) = j
            .bind_native_mna_drive_program_v1(&shape, &ord, &time, &table, &NO)
            .unwrap();
        let before_guess = j.snapshot().unwrap().work_spent;
        let guess = j.import_f64(&GUESS, &NO).unwrap().0;
        let before_host = j.snapshot().unwrap();
        assert_eq!(before_host.payload_spent, 232);
        let old = ctx.snapshot().unwrap();
        let run = run_native_physics_adaptive_observation_v1(
            &j,
            &mut permit,
            &shape,
            &program,
            &guess,
            o.initial_time,
            controller(o.policy),
            NativePhysicsAdaptiveObservationOptionsV1 {
                selection: o.selection,
                response_bytes: o.response_bytes,
            },
            w,
            &NO,
        );
        let s = ctx.snapshot().unwrap();
        assert_eq!(
            (
                s.committed_bytes,
                s.pending_bytes,
                s.live_owners,
                s.live_pin_slots,
                s.live_reservations
            ),
            (
                old.committed_bytes,
                old.pending_bytes,
                old.live_owners,
                old.live_pin_slots,
                old.live_reservations
            )
        );
        r = Direct {
            run,
            before_guess,
            before_host,
            allocations: s.allocator_attempts,
        };
    }
    drop(j);
    let s = ctx.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations
        ),
        (0, 0, 0, 0, 0)
    );
    r
}
fn expected_extra(text: bool) -> (u128, u64) {
    if text {
        (2 * TEXT.len() as u128 + TEXT_WORK - 71, TEXT.len() as u64)
    } else {
        (64, 296)
    }
}
fn normalize_footer(mut s: String) -> String {
    for k in [
        "response_before_end",
        "flushed_before_end",
        "work_spent",
        "payload_before_end",
    ] {
        let token = format!("\"{k}\":");
        let a = s.find(&token).unwrap() + token.len();
        let b = a + s[a..].find([',', '}']).unwrap();
        s.replace_range(a..b, "#");
    }
    s
}
fn compare_frames(reference: &[u8], actual: &[u8], format: &str) {
    let x = std::str::from_utf8(reference)
        .unwrap()
        .lines()
        .collect::<Vec<_>>();
    let y = std::str::from_utf8(actual)
        .unwrap()
        .lines()
        .collect::<Vec<_>>();
    assert_eq!(x.len(), y.len());
    for (i, (a, b)) in x.iter().zip(y).enumerate() {
        if i == 0 {
            assert_eq!(a.replace("authenticated-native", format), b);
        } else if a.contains("\"kind\":\"end\"") {
            assert_eq!(
                normalize_footer((*a).to_owned()),
                normalize_footer(b.to_owned())
            );
        } else {
            assert_eq!(*a, b, "actual frame {i}");
        }
    }
}
#[test]
fn n3e_r_actual_six_sections_same_direct_host_and_file_tariffs() {
    let b = Temp::new(&binary());
    let t = Temp::new(TEXT.as_bytes());
    let o = options();
    let mut expected = Vec::new();
    let d = direct(o, &mut expected);
    let r = d.run.unwrap();
    assert_eq!(
        (
            r.progress.accepted_prefix,
            r.progress.emitted_prefix,
            r.progress.completed_rounds
        ),
        (5, 5, 3)
    );
    for (text, path, format) in [(false, &b, "NVMNA002"), (true, &t, "NVMNATEXT2")] {
        let mut got = Vec::new();
        let f = run(path.path(), text, o, &mut got).unwrap();
        let (extra_work, extra_payload) = expected_extra(text);
        assert_eq!(f.last_round, r.last_round);
        assert_eq!(
            f.progress.controller_counters,
            r.progress.controller_counters
        );
        assert_eq!(f.progress.status, r.progress.status);
        assert_eq!(f.job.work_spent, r.job.work_spent + extra_work);
        assert_eq!(
            f.job.payload_spent - f.progress.response_bytes,
            extra_payload
        );
        assert_eq!(f.job.peak_resident_bytes, r.job.peak_resident_bytes);
        assert_eq!(f.progress.response_bytes, got.len() as u64);
        assert_eq!(f.progress.flushed_bytes, got.len() as u64);
        compare_frames(&expected, &got, format);
    }
    let q = quote_native_physics_adaptive_file_context_v1(o).unwrap();
    let qt = quote_native_physics_text_adaptive_file_context_v1(o).unwrap();
    let dquote = quote_native_physics_adaptive_observation_context_v1(
        ResourceRequestV1::ExplicitV1(o.limits),
        o.slots,
    )
    .unwrap();
    assert!(q.metadata.metadata_bytes >= dquote.metadata.metadata_bytes);
    assert!(qt.metadata.metadata_bytes >= dquote.metadata.metadata_bytes);
    // The direct host count is used by the independent private context gate.
    assert!(d.allocations >= 6);
}
fn ingress(
    e: NativePhysicsAdaptiveFileRunErrorV1,
    s: NativePhysicsStageV1,
    c: NativePhysicsCauseV1,
) -> ResourceJobSnapshotV1 {
    let NativePhysicsAdaptiveFileRunErrorV1::Ingress { stage, cause, job } = e else {
        panic!("actual ingress expected")
    };
    assert_eq!(stage, s);
    assert_eq!(cause, c);
    job.unwrap()
}
#[test]
fn n3e_r_binary_header_reserved_extent_nonfinite_and_no_early_output() {
    use NativePhysicsCauseV1 as C;
    use NativePhysicsStageV1 as S;
    let o = options();
    for lane in 0..7 {
        let mut x = binary();
        let (stage, cause) = match lane {
            0 => {
                x[..8].copy_from_slice(b"NVMNA001");
                (S::Header, C::FileFormat { offset: 0 })
            }
            1 => {
                x[48..56].copy_from_slice(&1u64.to_le_bytes());
                (S::Extent, C::FileFormat { offset: 48 })
            }
            2 => {
                x.push(0);
                (
                    S::Extent,
                    C::Extent {
                        expected: 296,
                        actual: 297,
                    },
                )
            }
            3 => {
                x.pop();
                (
                    S::Extent,
                    C::Extent {
                        expected: 296,
                        actual: 295,
                    },
                )
            }
            4 => {
                x.truncate(63);
                (S::Header, C::FileFormat { offset: 63 })
            }
            5 => {
                x[16..24].copy_from_slice(&u64::MAX.to_le_bytes());
                (S::Extent, C::FileFormat { offset: 16 })
            }
            _ => {
                let bits = f64::INFINITY.to_bits();
                x[184..192].copy_from_slice(&bits.to_le_bytes());
                (
                    S::Parameters,
                    C::Nonfinite {
                        index: 0,
                        bits,
                        offset: 184,
                    },
                )
            }
        };
        let p = Temp::new(&x);
        let mut out = Vec::new();
        let job = ingress(run(p.path(), false, o, &mut out).unwrap_err(), stage, cause);
        assert!(out.is_empty());
        if lane < 6 {
            assert_eq!((job.work_spent, job.payload_spent), (64, 64));
        } else {
            assert_eq!((job.work_spent, job.payload_spent), (106, 216));
        }
    }
}
#[test]
fn n3e_r_input_type_extent_and_text_exact_errors_before_output() {
    use NativePhysicsCauseV1 as C;
    use NativePhysicsStageV1 as S;
    let b = Temp::new(&binary());
    let mut o = options();
    o.input_bytes = 295;
    let mut out = Vec::new();
    let j = ingress(
        run(b.path(), false, o, &mut out).unwrap_err(),
        S::Open,
        C::InputLimit {
            need: 296,
            cap: 295,
        },
    );
    assert_eq!((j.work_spent, j.payload_spent), (0, 0));
    let j = ingress(
        run(&std::env::temp_dir(), false, options(), &mut out).unwrap_err(),
        S::Open,
        C::FileFormat { offset: 0 },
    );
    assert_eq!((j.work_spent, j.payload_spent), (0, 0));
    for (from, to, stage, kind) in [
        ("NVMNATEXT2", "NVMNATEXT1", S::Header, 0),
        ("1 ohm", "1 V", S::Parameters, 1),
        ("5 V", "1e-999 V", S::Table, 2),
        ("[guess]", "[targets]", S::Guess, 0),
        ("[end]", "[end]\nextra", S::Guess, 3),
    ] {
        let changed = TEXT.replacen(from, to, 1);
        let at = changed.find(to).unwrap() as u64;
        let cause = match kind {
            0 => C::TextSyntax { offset: at },
            1 => C::TextUnit { offset: at + 2 },
            2 => C::TextNumber { offset: at },
            _ => C::TextSyntax { offset: at + 6 },
        };
        let p = Temp::new(changed.as_bytes());
        let j = ingress(
            run(p.path(), true, options(), &mut out).unwrap_err(),
            stage,
            cause,
        );
        assert_eq!(j.payload_spent, changed.len() as u64);
    }
    assert!(out.is_empty());
}
fn ledger_ingress(
    e: NativePhysicsAdaptiveFileRunErrorV1,
    stage: NativePhysicsStageV1,
) -> ResourceJobSnapshotV1 {
    let NativePhysicsAdaptiveFileRunErrorV1::Ingress {
        stage: actual,
        cause: NativePhysicsCauseV1::Ledger { error },
        job,
    } = e
    else {
        panic!("actual ledger ingress refusal")
    };
    assert_eq!(actual, stage);
    assert!(matches!(
        error.code,
        ResourceLedgerCodeV1::PayloadLimit | ResourceLedgerCodeV1::WorkLimit
    ));
    job.unwrap()
}
#[test]
fn n3e_r_actual_header_guess_and_text_eof_one_short() {
    use NativePhysicsStageV1 as S;
    let b = Temp::new(&binary());
    let t = Temp::new(TEXT.as_bytes());
    let mut expected = Vec::new();
    let d = direct(options(), &mut expected);
    assert!(d.run.is_ok());
    for (text, path, lane) in [
        (false, &b, 0),
        (false, &b, 1),
        (false, &b, 2),
        (false, &b, 3),
        (true, &t, 4),
        (true, &t, 5),
    ] {
        let mut o = options();
        let s = match lane {
            0 => {
                o.limits.work_credits = 63;
                S::Header
            }
            1 => {
                o.limits.payload_bytes = 63;
                S::Header
            }
            2 => {
                o.limits.payload_bytes = 295;
                S::Guess
            }
            3 => {
                o.limits.work_credits = d.before_guess + 64 + 9 - 1;
                S::Guess
            }
            4 => {
                o.limits.payload_bytes = TEXT.len() as u64 - 1;
                S::Header
            }
            _ => {
                o.limits.work_credits = d.before_host.work_spent + expected_extra(true).0 - 1;
                S::Guess
            }
        };
        let mut got = Vec::new();
        let j = ledger_ingress(run(path.path(), text, o, &mut got).unwrap_err(), s);
        assert!(got.is_empty());
        if matches!(lane, 0 | 1 | 4) {
            assert_eq!((j.work_spent, j.payload_spent), (0, 0));
        }
        if matches!(lane, 2 | 3) {
            assert_eq!(j.payload_spent, 272);
            assert_eq!(j.work_spent, d.before_guess + 64);
        }
        if lane == 5 {
            assert_eq!(j.payload_spent, TEXT.len() as u64);
            assert_eq!(j.work_spent, o.limits.work_credits);
        }
    }
}
struct Failing {
    full: Vec<Vec<u8>>,
    pending: Vec<u8>,
    partial: usize,
    hit: bool,
}
impl Write for Failing {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if self.full.len() == 15 {
            if self.hit {
                return Err(io::Error::other(
                    "injected partial midpoint observation failure",
                ));
            }
            self.hit = true;
            self.partial = b.len() / 2;
            self.pending.extend_from_slice(&b[..self.partial]);
            return Ok(self.partial);
        }
        self.pending.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.full.push(std::mem::take(&mut self.pending));
        Ok(())
    }
}
fn sink() -> Failing {
    Failing {
        full: Vec::new(),
        pending: Vec::new(),
        partial: 0,
        hit: false,
    }
}
#[test]
fn n3e_r_actual_partial_writer_preserves_host_commit_and_exact_own_ingress() {
    let mut ds = sink();
    let de = direct(options(), &mut ds).run.unwrap_err();
    assert!(matches!(
        de.cause,
        NativePhysicsAdaptiveObservationCauseV1::OutputIo
    ));
    assert_eq!(de.progress.accepted_prefix, 3);
    assert_eq!(de.progress.emitted_prefix, 1);
    assert_eq!(de.progress.completed_rounds, 2);
    assert_eq!(
        de.frame,
        Some(NativePhysicsAdaptiveObservationFrameV1::Observations {
            ordinal: 1,
            start: 0,
            count: 3
        })
    );
    let b = Temp::new(&binary());
    let t = Temp::new(TEXT.as_bytes());
    for (text, path, format) in [(false, &b, "NVMNA002"), (true, &t, "NVMNATEXT2")] {
        let mut actual = sink();
        let NativePhysicsAdaptiveFileRunErrorV1::Host { error: e } =
            run(path.path(), text, options(), &mut actual).unwrap_err()
        else {
            panic!("actual host error")
        };
        assert!(matches!(
            e.cause,
            NativePhysicsAdaptiveObservationCauseV1::OutputIo
        ));
        assert_eq!(e.frame, de.frame);
        assert_eq!(e.last_round, de.last_round);
        let mut p = de.progress;
        p.response_bytes = e.progress.response_bytes;
        p.flushed_bytes = e.progress.flushed_bytes;
        assert_eq!(e.progress, p);
        assert_eq!(actual.pending, ds.pending);
        assert_eq!(actual.partial, ds.partial);
        compare_frames(&ds.full.concat(), &actual.full.concat(), format);
        let j = e.job.unwrap();
        let dj = de.job.unwrap();
        let (extra, ingress) = expected_extra(text);
        assert_eq!(j.work_spent, dj.work_spent + extra);
        assert_eq!(j.payload_spent - e.progress.response_bytes, ingress);
    }
}
