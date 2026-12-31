//! Independent N3d real controller composition and resource/stream prefix gates.
// Independent frozen test scaffolding retains explicit failure paths and the actual rich receipt.
#![allow(
    clippy::collapsible_if,
    clippy::manual_div_ceil,
    clippy::result_large_err
)]
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::{
    io::{self, Write},
    sync::atomic::AtomicBool,
};
static NO: AtomicBool = AtomicBool::new(false);
const LIMIT: u128 = 1_000_000_000;
fn limits(workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: LIMIT,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 128,
        reservations: 64,
        pins: 256,
        metadata_bytes: 2_000_000,
    }
}
fn policy(atol: f64) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: 0.125,
        initial_h: 1.,
        maximum_h: 1.,
        end_time: 1.,
        max_total_attempts: 8,
        max_consecutive_rejections: 4,
        gmres: GmresPolicyV1 {
            restart: 3,
            max_iterations: 12,
            relative_tolerance: 1e-14,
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
        tolerance: NativeMnaAdaptiveBeToleranceV1 {
            absolute_v: 0.125,
            absolute_a: atol,
            relative: 0.,
        },
    }
}
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
    )
}
use NativePhysicsAdaptiveObservationCauseV1 as HC;
use NativePhysicsAdaptiveObservationFrameV1 as F;
use NativePhysicsAdaptiveObservationRunErrorV1 as HE;
use NativePhysicsAdaptiveObservationRunReceiptV1 as HR;
type Run = Result<HR, HE>;

#[derive(Default)]
struct Sink {
    flushed: Vec<Vec<u8>>,
    pending: Vec<u8>,
    fail: Option<(usize, u8)>, // 0 immediate, 1 partial write, 2 flush
    wrote_partial: bool,
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if let Some((index, kind)) = self.fail {
            if self.flushed.len() == index {
                if kind == 0 || (kind == 1 && self.wrote_partial) {
                    return Err(io::Error::other("independent write failure"));
                }
                if kind == 1 {
                    let n = (b.len() / 2).max(1);
                    self.pending.extend_from_slice(&b[..n]);
                    self.wrote_partial = true;
                    return Ok(n);
                }
            }
        }
        self.pending.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.fail == Some((self.flushed.len(), 2)) {
            return Err(io::Error::other("independent flush failure"));
        }
        self.flushed.push(std::mem::take(&mut self.pending));
        Ok(())
    }
}
#[derive(Clone, Copy)]
struct ManualRound {
    receipt: NativeMnaAdaptiveBeControllerAdvanceReceiptV1,
    cumulative_work: u128,
    attempts: u64,
    peak: u64,
}
struct Manual {
    initial_work: u128,
    start_work: u128,
    initial_attempts: u64,
    initial_peak: u64,
    rounds: Vec<ManualRound>,
}
fn options(cap: u64) -> NativePhysicsAdaptiveObservationOptionsV1 {
    NativePhysicsAdaptiveObservationOptionsV1 {
        selection: NativePhysicsObservationSelectionV2::All,
        response_bytes: cap,
    }
}
#[allow(clippy::type_complexity)]
fn exercise(
    manual: bool,
    sink: &mut Sink,
    response: u64,
    work_budget: Option<u128>,
    payload_budget: Option<u64>,
    stop: bool,
) -> (Option<Manual>, Option<Run>, u64, u64, u128) {
    let (ctx, mut permit) = create_native_physics_adaptive_observation_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    let other = ctx.open_job(limits(1), &NO).unwrap();
    let result;
    let attempts;
    let peak;
    let work;
    {
        let na = u64::MAX;
        let rec = j
            .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na, 5, 0, 1, na, na], &NO)
            .unwrap()
            .0;
        let par = j.import_f64(&[99., 1., 1., 1.], &NO).unwrap().0;
        let src = j.bind_native_mna_source_v1(1, &rec, &par, &NO).unwrap();
        let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = j.import_u64(&[0], &NO).unwrap().0;
        let times = j.import_f64(&[0., 1., 2.], &NO).unwrap().0;
        let table = j.import_f64(&[1., 5., 9.], &NO).unwrap().0;
        let (program, _) = j
            .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &NO)
            .unwrap();
        let guess = j.import_f64(&[1., -2., 1.], &NO).unwrap().0;
        let mut p = policy(0.5);
        if stop {
            p.minimum_h = 1.;
        }
        let live0 = live(&ctx);
        let before = ctx.snapshot().unwrap();
        if let Some(n) = work_budget {
            other
                .debit_work(LIMIT - before.work_spent - n, &NO)
                .unwrap();
        }
        if let Some(n) = payload_budget {
            other
                .debit_payload((32 << 20) - before.payload_spent - n, &NO)
                .unwrap();
        }
        let before = ctx.snapshot().unwrap();
        if manual {
            let (initial, _) = j
                .accept_native_mna_driven_initial_v1(
                    permit.controller_mut().adaptive_mut().driven_mut(),
                    &shape,
                    &guess,
                    &program,
                    0.,
                    p.gmres,
                    p.nonlinear,
                    &NO,
                )
                .unwrap();
            let initial_s = ctx.snapshot().unwrap();
            let (mut cursor, _) = j
                .begin_native_mna_adaptive_be_controller_v1(
                    permit.controller_mut(),
                    &shape,
                    &program,
                    initial,
                    p,
                    &NO,
                )
                .unwrap();
            let start = ctx.snapshot().unwrap();
            let mut rounds = Vec::new();
            while cursor.status() == NativeMnaAdaptiveBeControllerStatusV1::Ready {
                let receipt = j
                    .advance_native_mna_adaptive_be_controller_v1(
                        permit.controller_mut(),
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                let s = ctx.snapshot().unwrap();
                rounds.push(ManualRound {
                    receipt,
                    cumulative_work: s.work_spent - before.work_spent,
                    attempts: s.allocator_attempts - before.allocator_attempts,
                    peak: s.peak_resident_bytes,
                });
            }
            if !stop {
                assert_eq!(cursor.current().descriptor().state.lineage_id, 10);
                for (x, y) in cursor.current().as_slice().iter().zip([5., -9.5, 4.5]) {
                    assert!((x - y).abs() <= 64. * f64::EPSILON * y.abs().max(1.));
                }
                assert_eq!(rounds.len(), 3);
            }
            result = (
                Some(Manual {
                    initial_work: initial_s.work_spent - before.work_spent,
                    start_work: start.work_spent - before.work_spent,
                    initial_attempts: initial_s.allocator_attempts - before.allocator_attempts,
                    initial_peak: initial_s.peak_resident_bytes,
                    rounds,
                }),
                None,
            );
            drop(cursor);
        } else {
            let r = run_native_physics_adaptive_observation_v1(
                &j,
                &mut permit,
                &shape,
                &program,
                &guess,
                0.,
                p,
                options(response),
                sink,
                &NO,
            );
            let s = ctx.snapshot().unwrap();
            let (reported, job) = match &r {
                Ok(x) => (x.progress, Some(x.job)),
                Err(e) => (e.progress, e.job),
            };
            let job = job.expect("actual active caller job");
            assert_eq!(job.work_spent, j.snapshot().unwrap().work_spent);
            assert_eq!(job.payload_spent, j.snapshot().unwrap().payload_spent);
            assert_eq!(
                s.payload_spent - before.payload_spent,
                reported.response_bytes
            );
            assert_eq!(
                sink.flushed.iter().map(|x| x.len() as u64).sum::<u64>(),
                reported.flushed_bytes
            );
            result = (None, Some(r));
        }
        let s = ctx.snapshot().unwrap();
        attempts = s.allocator_attempts - before.allocator_attempts;
        peak = s.peak_resident_bytes;
        work = s.work_spent - before.work_spent;
        assert_eq!(
            live(&ctx),
            live0,
            "host/controller left new numerical owner/pin/reservation"
        );
    }
    drop(j);
    drop(other);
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
    (result.0, result.1, attempts, peak, work)
}
#[derive(Clone, Copy)]
struct Expected {
    frame: F,
    cost: u128,
    round: Option<usize>,
}
fn schedule() -> Vec<Expected> {
    let mut v = Vec::new();
    let mut push = |frame, cost, round| v.push(Expected { frame, cost, round });
    push(F::Header, 128, None);
    push(F::StateBegin { ordinal: 0 }, 128, None);
    push(
        F::Observations {
            ordinal: 0,
            start: 0,
            count: 3,
        },
        152,
        None,
    );
    push(F::StateEnd { ordinal: 0 }, 128, None);
    for round in 0..3u64 {
        let r = Some(round as usize);
        push(F::RoundBegin { round }, 256, r);
        for step in 0..3 {
            push(F::TrialStep { round, step }, 128, r);
        }
        push(F::RoundEnd { round }, 256, r);
        if round > 0 {
            for ordinal in [2 * round - 1, 2 * round] {
                push(F::StateBegin { ordinal }, 128, r);
                push(
                    F::Observations {
                        ordinal,
                        start: 0,
                        count: 3,
                    },
                    152,
                    r,
                );
                push(F::StateEnd { ordinal }, 128, r);
            }
        }
    }
    push(F::End, 128, Some(2));
    v
}
fn kind(f: F) -> &'static str {
    match f {
        F::Header => "header",
        F::RoundBegin { .. } => "round_begin",
        F::TrialStep { .. } => "trial_step",
        F::RoundEnd { .. } => "round_end",
        F::StateBegin { .. } => "state_begin",
        F::Observations { .. } => "observations",
        F::StateEnd { .. } => "state_end",
        F::End => "end",
    }
}
fn counters(m: &Manual, r: Option<usize>) -> NativeMnaAdaptiveBeControllerCountersV1 {
    r.map_or_else(NativeMnaAdaptiveBeControllerCountersV1::default, |i| {
        m.rounds[i].receipt.counters
    })
}
fn lower(m: &Manual, r: Option<usize>) -> (u128, u64, u64) {
    r.map_or((m.start_work, m.initial_attempts, m.initial_peak), |i| {
        let x = m.rounds[i];
        (x.cumulative_work, x.attempts, x.peak)
    })
}
fn validate_success_line(f: F, s: &[u8], m: &Manual) {
    let line = std::str::from_utf8(s).unwrap();
    assert!(line.starts_with(&format!("{{\"schema\":4,\"kind\":\"{}\"", kind(f))));
    assert!(line.ends_with("}\n"));
    assert!(s.len() <= 4096);
    if let F::TrialStep { round, step } = f {
        let s = m.rounds[round as usize].receipt.trial.unwrap().steps[step as usize].unwrap();
        for frag in [
            format!("\"lineage\":{}", s.lineage_id),
            format!("\"predecessor\":{}", s.predecessor_lineage_id),
            format!("\"step_index\":{}", s.step_index),
            format!("\"time_bits\":\"{:016x}\"", s.time_bits),
            format!(
                "\"x_owner_id\":[{},{}]",
                s.x_owner_id.slot, s.x_owner_id.generation
            ),
            format!(
                "\"source_delivered_w\":{:.17e}",
                s.physical.source_delivered_w
            ),
            format!(
                "\"inductor_stored_j\":{:.17e}",
                s.physical.inductor_stored_j
            ),
            format!("\"physical_authorized\":{}", s.physical_authorized),
        ] {
            assert!(line.contains(&frag), "missing actual lower field {frag}");
        }
    }
    if let F::StateBegin { ordinal } = f {
        if ordinal > 0 {
            let round = ((ordinal + 1) / 2) as usize;
            let step = if ordinal % 2 == 1 { 1 } else { 2 };
            let s = m.rounds[round].receipt.trial.unwrap().steps[step].unwrap();
            assert!(line.contains(&format!("\"lineage\":{}", s.lineage_id)));
            assert!(line.contains(&format!(
                "\"x_owner_id\":[{},{}]",
                s.x_owner_id.slot, s.x_owner_id.generation
            )));
            assert!(line.contains(&format!(
                "\"inductor_stored_j\":{:.17e}",
                s.physical.inductor_stored_j
            )));
        }
    }
}
fn compare_failure(e: &HE, idx: usize, spec: &[Expected], m: &Manual) {
    let f = spec[idx];
    assert_eq!(e.frame, Some(f.frame));
    assert_eq!(e.progress.controller_counters, counters(m, f.round));
    assert_eq!(e.last_round, f.round.map(|i| m.rounds[i].receipt));
    assert_eq!(
        e.progress.accepted_prefix,
        1 + 2 * counters(m, f.round).accepted
    );
    assert_eq!(
        e.progress.completed_rounds,
        f.round.map_or(0, |i| i as u64 + 1)
    );
    let prior = &spec[..idx];
    let states = prior
        .iter()
        .filter(|x| matches!(x.frame, F::StateEnd { .. }))
        .count() as u64;
    let rounds = prior
        .iter()
        .filter(|x| matches!(x.frame, F::RoundEnd { .. }))
        .count() as u64;
    assert_eq!(e.progress.emitted_prefix, states);
    assert_eq!(e.progress.emitted_macros, states.saturating_sub(1) / 2);
    assert_eq!(e.progress.emitted_rounds, rounds);
    assert!(!e.progress.footer_emitted);
}
#[test]
fn n3d_r_manual_composition_actual_commits_and_exact_output_cost() {
    let (m, _, _, _, _) = exercise(true, &mut Sink::default(), u64::MAX, None, None, false);
    let m = m.unwrap();
    let mut sink = Sink::default();
    let (_, r, alloc, peak, work) = exercise(false, &mut sink, u64::MAX, None, None, false);
    let r = r.unwrap().unwrap();
    let spec = schedule();
    assert_eq!(sink.flushed.len(), spec.len());
    for (s, f) in sink.flushed.iter().zip(&spec) {
        validate_success_line(f.frame, s, &m);
    }
    let (base, attempts, basepeak) = lower(&m, Some(2));
    assert_eq!(work, base + spec.iter().map(|x| x.cost).sum::<u128>());
    assert_eq!((alloc, peak), (attempts, basepeak));
    assert_eq!(r.last_round, Some(m.rounds[2].receipt));
    let p = r.progress;
    assert_eq!(
        (
            p.accepted_prefix,
            p.emitted_prefix,
            p.emitted_macros,
            p.completed_rounds,
            p.emitted_rounds
        ),
        (5, 5, 2, 3, 3)
    );
    assert_eq!(p.controller_counters, m.rounds[2].receipt.counters);
    assert_eq!(p.status, NativeMnaAdaptiveBeControllerStatusV1::Finished);
    assert!(p.header_emitted && p.footer_emitted);
    assert_eq!(p.response_bytes, p.flushed_bytes);
}
#[test]
fn n3d_r_actual_writer_failures_never_optimistically_emit() {
    let (m, _, _, _, _) = exercise(true, &mut Sink::default(), u64::MAX, None, None, false);
    let m = m.unwrap();
    let mut baseline = Sink::default();
    exercise(false, &mut baseline, u64::MAX, None, None, false)
        .1
        .unwrap()
        .unwrap();
    let spec = schedule();
    // first rejected round, midpoint and final complete prefix,
    // partial observation write and final-state flush failure.
    for (idx, mode) in [
        (4, 0),
        (9, 0),
        (14, 0),
        (15, 1),
        (16, 2),
        (17, 0),
        (18, 1),
        (19, 2),
        (spec.len() - 1, 0),
    ] {
        let mut sink = Sink {
            fail: Some((idx, mode)),
            ..Sink::default()
        };
        let (_, r, alloc, peak, work) = exercise(false, &mut sink, u64::MAX, None, None, false);
        let e = r.unwrap().unwrap_err();
        assert!(matches!(e.cause, HC::OutputIo));
        assert_eq!(sink.flushed, baseline.flushed[..idx]);
        let billed = baseline.flushed[..=idx]
            .iter()
            .map(|x| x.len() as u64)
            .sum::<u64>();
        assert_eq!(e.progress.response_bytes, billed);
        compare_failure(&e, idx, &spec, &m);
        let (base, a, pk) = lower(&m, spec[idx].round);
        assert_eq!(
            work,
            base + spec[..=idx].iter().map(|x| x.cost).sum::<u128>()
        );
        assert_eq!((alloc, peak), (a, pk));
        if mode == 1 {
            assert!(!sink.pending.is_empty() && sink.pending.len() < baseline.flushed[idx].len());
        }
        if mode == 2 {
            assert_eq!(sink.pending, baseline.flushed[idx]);
        }
    }
}
#[test]
fn n3d_r_response_payload_and_work_one_short_real_accepted_pair() {
    let (m, _, _, _, _) = exercise(true, &mut Sink::default(), u64::MAX, None, None, false);
    let m = m.unwrap();
    let mut baseline = Sink::default();
    exercise(false, &mut baseline, u64::MAX, None, None, false)
        .1
        .unwrap()
        .unwrap();
    let spec = schedule();
    let idx = 15; // first accepted macro's midpoint observations
    assert_eq!(
        spec[idx].frame,
        F::Observations {
            ordinal: 1,
            start: 0,
            count: 3
        }
    );
    let prior = baseline.flushed[..idx]
        .iter()
        .map(|x| x.len() as u64)
        .sum::<u64>();
    let need = prior + baseline.flushed[idx].len() as u64;
    let (base, a, pk) = lower(&m, spec[idx].round);
    let due = base + spec[..=idx].iter().map(|x| x.cost).sum::<u128>();
    for lane in 0..3 {
        let (cap, work_cap, payload_cap) = match lane {
            0 => (need - 1, None, None),
            1 => (u64::MAX, None, Some(need - 1)),
            _ => (u64::MAX, Some(due - 1), None),
        };
        let mut sink = Sink::default();
        let (_, r, alloc, peak, work) =
            exercise(false, &mut sink, cap, work_cap, payload_cap, false);
        let e = r.unwrap().unwrap_err();
        if lane == 0 {
            assert_eq!(
                e.cause,
                HC::ResponseLimit {
                    need,
                    cap: need - 1
                }
            );
        } else {
            assert!(matches!(e.cause, HC::Ledger { .. }));
        }
        assert_eq!(e.progress.response_bytes, prior);
        assert_eq!(sink.flushed, baseline.flushed[..idx]);
        compare_failure(&e, idx, &spec, &m);
        assert_eq!((alloc, peak), (a, pk));
        assert_eq!(work, if lane == 2 { due - spec[idx].cost } else { due });
    }
}
#[test]
fn n3d_r_start_one_short_after_actual_initial_no_fake_output() {
    let (m, _, _, _, _) = exercise(true, &mut Sink::default(), u64::MAX, None, None, false);
    let m = m.unwrap();
    assert_eq!(m.start_work - m.initial_work, 128);
    let mut sink = Sink::default();
    let (_, r, alloc, peak, work) = exercise(
        false,
        &mut sink,
        u64::MAX,
        Some(m.start_work - 1),
        None,
        false,
    );
    let e = r.unwrap().unwrap_err();
    assert_eq!(e.stage, NativePhysicsAdaptiveObservationStageV1::Start);
    assert!(matches!(e.cause, HC::Controller { .. }));
    assert_eq!(
        (
            e.progress.accepted_prefix,
            e.progress.emitted_prefix,
            e.progress.completed_rounds,
            e.progress.response_bytes
        ),
        (1, 0, 0, 0)
    );
    assert!(e.last_round.is_none() && sink.flushed.is_empty());
    assert_eq!(work, m.initial_work);
    assert_eq!((alloc, peak), (m.initial_attempts, m.initial_peak));
}
#[test]
fn n3d_r_real_policy_stop_not_finished_or_fake_state() {
    let (m, _, _, _, _) = exercise(true, &mut Sink::default(), u64::MAX, None, None, true);
    let m = m.unwrap();
    assert_eq!(m.rounds.len(), 1);
    let mut sink = Sink::default();
    let (_, r, alloc, peak, work) = exercise(false, &mut sink, u64::MAX, None, None, true);
    let r = r.unwrap().unwrap();
    let (base, a, pk) = lower(&m, Some(0));
    let expected = 128 + 128 + 152 + 128 + 256 + 3 * 128 + 256 + 128;
    assert_eq!(work, base + expected);
    assert_eq!((alloc, peak), (a, pk));
    assert_eq!(r.last_round, Some(m.rounds[0].receipt));
    let p = r.progress;
    assert_eq!(
        (
            p.accepted_prefix,
            p.emitted_prefix,
            p.emitted_macros,
            p.completed_rounds,
            p.emitted_rounds
        ),
        (1, 1, 0, 1, 1)
    );
    assert!(matches!(
        p.status,
        NativeMnaAdaptiveBeControllerStatusV1::Stopped(
            NativeMnaAdaptiveBeControllerCodeV1::MinStep
        )
    ));
    assert_eq!(
        (p.controller_counters.issued, p.controller_counters.rejected),
        (1, 1)
    );
    assert!(p.footer_emitted);
    assert_eq!(sink.flushed.len(), 10);
}
fn wide(no_trial: bool, sink: &mut Sink) -> Run {
    let (ctx, mut permit) = create_native_physics_adaptive_observation_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    let r;
    {
        let (mut records, mut params, mut ordinals) = (Vec::new(), Vec::new(), Vec::new());
        let na = u64::MAX;
        for i in 0..17 {
            records.extend([1, i, 17, na, na, 0, i, 17, na, na]);
            params.extend([99., 1.]);
            ordinals.push(2 * i);
        }
        let rec = j.import_u64(&records, &NO).unwrap().0;
        let par = j.import_f64(&params, &NO).unwrap().0;
        let src = j.bind_native_mna_source_v1(17, &rec, &par, &NO).unwrap();
        let shape = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = j.import_u64(&ordinals, &NO).unwrap().0;
        let knots: &[f64] = if no_trial {
            &[0., 0.0625, 1.]
        } else {
            &[0., 1.]
        };
        let times = j.import_f64(knots, &NO).unwrap().0;
        let table = j.import_f64(&vec![1.; 17 * knots.len()], &NO).unwrap().0;
        let (program, _) = j
            .bind_native_mna_drive_program_v1(&shape, &ord, &times, &table, &NO)
            .unwrap();
        let mut vals = [1.; 34];
        vals[17..].fill(-1.);
        let guess = j.import_f64(&vals, &NO).unwrap().0;
        let before = live(&ctx);
        r = run_native_physics_adaptive_observation_v1(
            &j,
            &mut permit,
            &shape,
            &program,
            &guess,
            0.,
            policy(0.5),
            options(u64::MAX),
            sink,
            &NO,
        );
        assert_eq!(live(&ctx), before);
    }
    drop(j);
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    r
}
#[test]
fn n3d_r_actual_second_chunk_partial_fails_with_first_chunk_retained() {
    let mut good = Sink::default();
    let ok = wide(false, &mut good).unwrap();
    assert_eq!(
        (
            ok.progress.accepted_prefix,
            ok.progress.emitted_prefix,
            ok.progress.completed_rounds
        ),
        (3, 3, 1)
    );
    let idx = 12;
    let frame = F::Observations {
        ordinal: 1,
        start: 32,
        count: 2,
    };
    let text = std::str::from_utf8(&good.flushed[idx]).unwrap();
    assert!(
        text.contains("\"kind\":\"observations\"")
            && text.contains("\"first_index\":32")
            && text.contains("\"count\":2")
    );
    let mut sink = Sink {
        fail: Some((idx, 1)),
        ..Sink::default()
    };
    let e = wide(false, &mut sink).unwrap_err();
    assert_eq!(e.frame, Some(frame));
    assert!(matches!(e.cause, HC::OutputIo));
    assert_eq!(sink.flushed, good.flushed[..idx]);
    let p = e.progress;
    assert_eq!(
        (
            p.accepted_prefix,
            p.emitted_prefix,
            p.emitted_macros,
            p.completed_rounds,
            p.emitted_rounds
        ),
        (3, 1, 0, 1, 1)
    );
    assert_eq!((p.active_ordinal, p.observations_emitted), (Some(1), 32));
    assert!(p.state_begin_emitted && !p.footer_emitted);
    assert_eq!(e.last_round, ok.last_round);
    assert_eq!(
        p.response_bytes,
        good.flushed[..=idx].iter().map(|x| x.len() as u64).sum()
    );
    assert_eq!(
        p.flushed_bytes,
        good.flushed[..idx].iter().map(|x| x.len() as u64).sum()
    );
}
#[test]
fn n3d_r_no_trial_real_knot_min_stop_not_issued_or_fabricated() {
    let mut sink = Sink::default();
    let r = wide(true, &mut sink).unwrap();
    let p = r.progress;
    assert_eq!(
        (
            p.accepted_prefix,
            p.emitted_prefix,
            p.emitted_macros,
            p.completed_rounds,
            p.emitted_rounds
        ),
        (1, 1, 0, 1, 1)
    );
    assert_eq!(
        p.controller_counters,
        NativeMnaAdaptiveBeControllerCountersV1::default()
    );
    assert_eq!(
        p.status,
        NativeMnaAdaptiveBeControllerStatusV1::Stopped(
            NativeMnaAdaptiveBeControllerCodeV1::MinStep
        )
    );
    assert!(p.footer_emitted);
    let round = r.last_round.unwrap();
    assert_eq!(round.cap_time_bits, Some(0.0625f64.to_bits()));
    assert!(round.knot.is_some() && round.plan.is_some());
    assert!(
        round.trial.is_none()
            && round.decision.is_none()
            && round.candidates.iter().all(Option::is_none)
    );
    assert_eq!(sink.flushed.len(), 8); // header, initial four frames, two round frames, end
    assert!(sink.flushed.iter().all(|x| {
        !std::str::from_utf8(x)
            .unwrap()
            .contains("\"kind\":\"trial_step\"")
    }));
}
