//! Post-candidate supplementary actual scale gate: full 200k coordinate stream, bounded sink.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::{
    io::{self, Write},
    sync::atomic::AtomicBool,
};
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
fn caps(large: bool) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: if large { 1 << 30 } else { 128 << 20 },
        work_credits: if large {
            100_000_000_000
        } else {
            1_000_000_000
        },
        payload_bytes: if large { 512 << 20 } else { 32 << 20 },
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: 1_000_000,
    }
}
fn gm(n: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: n.min(32),
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn nonlinear() -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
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
    }
}
type Descriptor = NativeMnaDrivenAcceptedStateDescriptorV1;
#[derive(Clone, Copy)]
struct Reference {
    initial: Descriptor,
    midpoint: Descriptor,
    final_state: Descriptor,
    round: NativeMnaAdaptiveBeControllerAdvanceReceiptV1,
    work: u128,
    peak: u64,
    attempts: u64,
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
fn word<'a>(s: &'a str, key: &str) -> &'a str {
    let rest = s
        .split_once(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .1;
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    &rest[..end]
}
fn number(s: &str, key: &str) -> u64 {
    word(s, key).parse().unwrap()
}
fn hex(s: &str, key: &str) -> u64 {
    u64::from_str_radix(word(s, key).trim_matches('"'), 16).unwrap()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Header,
    Begin,
    Observations,
    StateEnd,
    RoundBegin,
    TrialStep,
    RoundEnd,
    End,
    Done,
}
struct CheckingSink {
    n: u64,
    reference: Reference,
    buf: [u8; 4096],
    len: usize,
    phase: Phase,
    ordinal: u64,
    next_index: u64,
    trial_step: u64,
    frames: u64,
    bytes: u64,
    work: u128,
    values: u64,
    chunk_frames: u64,
}
impl CheckingSink {
    fn new(n: u64, r: Reference) -> Self {
        Self {
            n,
            reference: r,
            buf: [0; 4096],
            len: 0,
            phase: Phase::Header,
            ordinal: 0,
            next_index: 0,
            trial_step: 0,
            frames: 0,
            bytes: 0,
            work: 0,
            values: 0,
            chunk_frames: 0,
        }
    }
    fn desc(&self) -> Descriptor {
        match self.ordinal {
            0 => self.reference.initial,
            1 => self.reference.midpoint,
            2 => self.reference.final_state,
            _ => panic!("too many states"),
        }
    }
    fn check_frame(&mut self) {
        assert!(self.len > 0 && self.len <= 4096);
        let text = std::str::from_utf8(&self.buf[..self.len]).unwrap();
        assert!(text.ends_with("}\n"));
        let kind = match self.phase {
            Phase::Header => "header",
            Phase::Begin => "state_begin",
            Phase::Observations => "observations",
            Phase::StateEnd => "state_end",
            Phase::RoundBegin => "round_begin",
            Phase::TrialStep => "trial_step",
            Phase::RoundEnd => "round_end",
            Phase::End => "end",
            Phase::Done => panic!("unexpected extra frame"),
        };
        // Avoid per-value allocation. Constant strings and raw slicing suffice.
        assert_eq!(
            text.strip_prefix("{\"schema\":4,\"kind\":\"")
                .unwrap()
                .split_once('"')
                .unwrap()
                .0,
            kind
        );
        let cost = match self.phase {
            Phase::Header => {
                assert_eq!(number(text, "\"nodes\":"), self.n);
                assert_eq!(number(text, "\"unknowns\":"), 2 * self.n);
                assert_eq!(number(text, "\"devices\":"), 4 * self.n - 1);
                assert_eq!(number(text, "\"observe_count\":"), 2 * self.n);
                self.phase = Phase::Begin;
                128
            }
            Phase::Begin => {
                let d = self.desc().state;
                assert_eq!(number(text, "\"ordinal\":"), self.ordinal);
                assert_eq!(number(text, "\"lineage\":"), d.lineage_id);
                assert_eq!(number(text, "\"step_index\":"), d.step_index);
                assert_eq!(hex(text, "\"time_bits\":"), d.time_bits);
                assert!(text.contains(&format!(
                    "\"x_owner_id\":[{},{}]",
                    d.x_owner_id.slot, d.x_owner_id.generation
                )));
                self.next_index = 0;
                self.phase = Phase::Observations;
                128
            }
            Phase::Observations => {
                assert_eq!(number(text, "\"ordinal\":"), self.ordinal);
                assert_eq!(number(text, "\"first_index\":"), self.next_index);
                let count = (2 * self.n - self.next_index).min(32);
                assert_eq!(number(text, "\"count\":"), count);
                let values = text
                    .split_once("\"values\":[")
                    .unwrap()
                    .1
                    .strip_suffix("]}\n")
                    .unwrap();
                let mut actual = 0;
                for entry in values.split("},{") {
                    let i = number(entry, "\"index\":");
                    assert_eq!(i, self.next_index);
                    let unit = word(entry, "\"unit\":");
                    let bits = hex(entry, "\"bits\":");
                    let value: f64 = word(entry, "\"value\":").parse().unwrap();
                    assert_eq!(value.to_bits(), bits, "actual decimal/bits mismatch at {i}");
                    if i < self.n {
                        assert_eq!(unit, "\"V\"");
                        assert_eq!(value, 1.);
                    } else {
                        assert_eq!(unit, "\"A\"");
                        assert_eq!(value, 0.);
                    }
                    self.next_index += 1;
                    actual += 1;
                    self.values += 1;
                }
                assert_eq!(actual, count);
                self.chunk_frames += 1;
                if self.next_index == 2 * self.n {
                    self.phase = Phase::StateEnd;
                }
                128 + 8 * u128::from(count)
            }
            Phase::StateEnd => {
                assert_eq!(number(text, "\"ordinal\":"), self.ordinal);
                assert_eq!(number(text, "\"observe_count\":"), 2 * self.n);
                self.ordinal += 1;
                self.phase = match self.ordinal {
                    1 => Phase::RoundBegin,
                    2 => Phase::Begin,
                    3 => Phase::End,
                    _ => panic!("extra state"),
                };
                128
            }
            Phase::RoundBegin => {
                assert_eq!(number(text, "\"round\":"), 0);
                assert!(text.contains("\"trial_present\":true"));
                self.phase = Phase::TrialStep;
                256
            }
            Phase::TrialStep => {
                assert_eq!(number(text, "\"round\":"), 0);
                assert_eq!(number(text, "\"step\":"), self.trial_step);
                let s =
                    self.reference.round.trial.unwrap().steps[self.trial_step as usize].unwrap();
                assert_eq!(number(text, "\"lineage\":"), s.lineage_id);
                assert_eq!(hex(text, "\"time_bits\":"), s.time_bits);
                assert_eq!(
                    number(text, "\"physical_authorized\":"),
                    u64::try_from(s.physical_authorized).unwrap()
                );
                assert!(text.contains(&format!(
                    "\"x_owner_id\":[{},{}]",
                    s.x_owner_id.slot, s.x_owner_id.generation
                )));
                self.trial_step += 1;
                if self.trial_step == 3 {
                    self.phase = Phase::RoundEnd;
                }
                128
            }
            Phase::RoundEnd => {
                assert_eq!(number(text, "\"round\":"), 0);
                assert_eq!(number(text, "\"checked_coordinates\":"), 2 * self.n);
                assert!(text.contains("\"outcome\":\"accepted\""));
                assert_eq!(number(text, "\"accepted_prefix\":"), 3);
                assert_eq!(number(text, "\"emitted_prefix\":"), 1);
                self.phase = Phase::Begin;
                256
            }
            Phase::End => {
                assert_eq!(number(text, "\"accepted_prefix\":"), 3);
                assert_eq!(number(text, "\"emitted_prefix\":"), 3);
                assert_eq!(number(text, "\"emitted_macros\":"), 1);
                assert_eq!(number(text, "\"completed_rounds\":"), 1);
                assert_eq!(number(text, "\"emitted_rounds\":"), 1);
                assert_eq!(number(text, "\"response_before_end\":"), self.bytes);
                assert_eq!(number(text, "\"flushed_before_end\":"), self.bytes);
                assert!(text.contains("\"status\":\"finished\""));
                self.phase = Phase::Done;
                128
            }
            Phase::Done => unreachable!(),
        };
        self.work += cost;
        self.frames += 1;
        self.bytes += self.len as u64;
        self.len = 0;
    }
}
impl Write for CheckingSink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let end = self
            .len
            .checked_add(b.len())
            .filter(|&x| x <= self.buf.len())
            .ok_or_else(|| io::Error::other("frame exceeds independent 4096B buffer"))?;
        self.buf[self.len..end].copy_from_slice(b);
        self.len = end;
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.check_frame();
        Ok(())
    }
}

fn exercise(n: u64, reference: Option<Reference>) -> Reference {
    let l = caps(n > 1000);
    let (ctx, mut permit) = create_native_physics_adaptive_observation_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let result;
    {
        // Actual connected parent wide fixture: grounded RC and I per node,
        // plus n-1 resistors linking all neighbors; no disconnected fake bank.
        let (mut rr, mut pp, mut oo) = (Vec::new(), Vec::new(), Vec::new());
        for k in 0..n {
            rr.extend([0, k, n, X, X, 4, k, n, X, X, 2, n, k, X, X]);
            pp.extend([1., 1., 1., 99.]);
            oo.push(3 * k + 2);
        }
        for k in 1..n {
            rr.extend([0, k - 1, k, X, X]);
            pp.push(1.);
        }
        let rec = job.import_u64(&rr, &NO).unwrap().0;
        drop(rr);
        let params = job.import_f64(&pp, &NO).unwrap().0;
        drop(pp);
        let src = job
            .bind_native_mna_source_v1(n, &rec, &params, &NO)
            .unwrap();
        let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let q = shape.receipt().source;
        assert_eq!((q.nodes, q.devices, q.unknowns), (n, 4 * n - 1, 2 * n));
        let ord = job.import_u64(&oo, &NO).unwrap().0;
        drop(oo);
        let knots = job.import_f64(&[0., 1.], &NO).unwrap().0;
        let table = job.import_f64(&vec![1.; 2 * n as usize], &NO).unwrap().0;
        let (program, _) = job
            .bind_native_mna_drive_program_v1(&shape, &ord, &knots, &table, &NO)
            .unwrap();
        let mut x = vec![1.; n as usize];
        x.resize(2 * n as usize, -0.);
        let guess = job.import_f64(&x, &NO).unwrap().0;
        drop(x);
        let p = NativeMnaAdaptiveBeControllerPolicyV1 {
            minimum_h: 0.125,
            initial_h: 1.,
            maximum_h: 1.,
            end_time: 1.,
            max_total_attempts: 10,
            max_consecutive_rejections: 3,
            gmres: gm(2 * n),
            nonlinear: nonlinear(),
            tolerance: NativeMnaAdaptiveBeToleranceV1 {
                absolute_v: 0.125,
                absolute_a: 0.5,
                relative: 0.,
            },
        };
        let live0 = live(&ctx);
        let before = ctx.snapshot().unwrap();
        if let Some(reference) = reference {
            let mut sink = CheckingSink::new(n, reference);
            let receipt = run_native_physics_adaptive_observation_v1(
                &job,
                &mut permit,
                &shape,
                &program,
                &guess,
                0.,
                p,
                NativePhysicsAdaptiveObservationOptionsV1 {
                    selection: NativePhysicsObservationSelectionV2::All,
                    response_bytes: l.payload_bytes,
                },
                &mut sink,
                &NO,
            )
            .unwrap();
            let after = ctx.snapshot().unwrap();
            let progress = receipt.progress;
            assert_eq!(receipt.last_round, Some(reference.round));
            assert_eq!(
                (
                    progress.accepted_prefix,
                    progress.emitted_prefix,
                    progress.emitted_macros,
                    progress.completed_rounds,
                    progress.emitted_rounds
                ),
                (3, 3, 1, 1, 1)
            );
            assert_eq!(progress.controller_counters.issued, 1);
            assert_eq!(
                progress.status,
                NativeMnaAdaptiveBeControllerStatusV1::Finished
            );
            assert!(progress.header_emitted && progress.footer_emitted);
            assert_eq!(sink.phase, Phase::Done);
            assert_eq!(sink.len, 0);
            assert_eq!(sink.values, 6 * n);
            let chunks = (2 * n).div_ceil(32);
            assert_eq!(sink.chunk_frames, 3 * chunks);
            assert_eq!(sink.frames, 1 + 3 * (chunks + 2) + 5 + 1);
            let computed = 128
                + 3 * (256 + 128 * u128::from(chunks) + 16 * u128::from(n))
                + 256
                + 384
                + 256
                + 128;
            assert_eq!(sink.work, computed);
            assert_eq!(
                after.work_spent - before.work_spent,
                reference.work + computed
            );
            assert_eq!(after.payload_spent - before.payload_spent, sink.bytes);
            assert_eq!(
                (progress.response_bytes, progress.flushed_bytes),
                (sink.bytes, sink.bytes)
            );
            assert_eq!(
                after.allocator_attempts - before.allocator_attempts,
                reference.attempts
            );
            assert_eq!(after.peak_resident_bytes, reference.peak);
            assert_eq!(receipt.job.work_spent, job.snapshot().unwrap().work_spent);
            assert_eq!(
                receipt.job.payload_spent,
                job.snapshot().unwrap().payload_spent
            );
            println!(
                "actual connected n={n} unknowns={} frames={} scalar_values={} output_work={} bytes={} numerical_work={} allocator_attempts={} peak_resident={}",
                2 * n,
                sink.frames,
                sink.values,
                sink.work,
                sink.bytes,
                reference.work,
                reference.attempts,
                reference.peak
            );
            result = reference;
        } else {
            let (initial, _) = job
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
            let d = initial.descriptor();
            let (mut cursor, _) = job
                .begin_native_mna_adaptive_be_controller_v1(
                    permit.controller_mut(),
                    &shape,
                    &program,
                    initial,
                    p,
                    &NO,
                )
                .unwrap();
            let r = job
                .advance_native_mna_adaptive_be_controller_v1(
                    permit.controller_mut(),
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(
                cursor.status(),
                NativeMnaAdaptiveBeControllerStatusV1::Finished
            );
            let mid = cursor.older().unwrap();
            let fin = cursor.current();
            assert_eq!(r.trial.unwrap().checked_coordinates, 2 * n);
            for t in [mid, fin] {
                assert!(t.as_slice()[..n as usize].iter().all(|&v| v == 1.));
                assert!(t.as_slice()[n as usize..].iter().all(|&v| v == 0.));
            }
            let after = ctx.snapshot().unwrap();
            result = Reference {
                initial: d,
                midpoint: mid.descriptor(),
                final_state: fin.descriptor(),
                round: r,
                work: after.work_spent - before.work_spent,
                peak: after.peak_resident_bytes,
                attempts: after.allocator_attempts - before.allocator_attempts,
            };
            drop(cursor);
        }
        assert_eq!(
            live(&ctx),
            live0,
            "host or manual left extra owners/pins/reservations"
        );
    }
    drop(job);
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    result
}
#[test]
fn n3d_r_connected_small_full_stream() {
    let r = exercise(17, None);
    exercise(17, Some(r));
}
#[test]
#[ignore = "explicit supplementary real connected 100k/200k full bounded stream"]
fn n3d_r_connected_100k_full_stream() {
    let r = exercise(100_000, None);
    exercise(100_000, Some(r));
}
