//! Independent preregistered schema8 resource proof; actual Text6 only.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ledger_v1::*};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
type O = NativePhysicsTextGeneralTimedPlanObservationOptionsV1;
type F = NativePhysicsTextTimedPlanObservationFrameV1;
type C = NativePhysicsTextTimedPlanObservationCauseV1;
type P = NativePhysicsTextGeneralTimedPlanObservationProgressV1;
type Q = NativeMnaDrivenGeneralAcceptanceReceiptV1;
type Pull<'j> = NativeMnaDrivenGeneralTimedEventPullV1<'j>;
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextGeneralTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Stop = NativePhysicsTextTimedPlanConsumerStopV1;
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new(s: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n6a7b-r-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, s).unwrap();
        Self(p)
    }
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> u64 {
        std::fs::metadata(&self.0).unwrap().len()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn deck(nodes: u64) -> String {
    let mut s = format!(
        "NVMNATEXT6 {nodes} {} {} 2 3 1 {} 0\n[topology]\n",
        2 * nodes,
        2 * nodes,
        2 * nodes
    );
    for n in 0..nodes {
        s += &format!("V {n} gnd\nG {n} gnd\n");
    }
    s += "[parameters]\n";
    for n in 0..nodes {
        s += &format!("{} 2 V\n{} 1 S\n", 2 * n, 2 * n + 1);
    }
    s += "[programs]\n";
    for p in 0..2 {
        s += &format!("{p} {} 2\n[driven]\n", 2 * nodes);
        for n in 0..2 * nodes {
            s += &format!("{n}\n");
        }
        s += "[knots]\n0 s 2 s\n[amplitudes]\n";
        for _ in 0..2 * nodes {
            s += &format!("2 V {} S\n", p + 1);
        }
    }
    s += "[targets]\n0 s 1 s 1 s\n[methods]\nInitial BE Event\n[transitions]\n2 1\n[guess]\n";
    for _ in 0..nodes {
        s += "2 V\n";
    }
    for _ in 0..nodes {
        s += "-2 A\n";
    }
    s += "[end]\n";
    s
}
const FLOAT: &str = "NVMNATEXT6 1 1 1 2 3 1 1 0\n[topology]\nG 0 gnd\n[parameters]\n0 1 S\n[programs]\n0 1 2\n[driven]\n0\n[knots]\n0 s 2 s\n[amplitudes]\n1 S 1 S\n1 1 2\n[driven]\n0\n[knots]\n0 s 2 s\n[amplitudes]\n-0 S -0 S\n[targets]\n0 s 1 s 1 s\n[methods]\nInitial BE Event\n[transitions]\n2 1\n[guess]\n0 V\n[end]\n";
fn opt(fill: u64) -> O {
    let terminal = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: fill,
    };
    O {
        observation: NativePhysicsTextTimedPlanObservationOptionsV1 {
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
                pins: 256,
                reservations: 64,
                metadata_bytes: 8_000_000,
            },
            input_bytes: 65536,
            response_bytes: 1 << 20,
            selection: NativePhysicsObservationSelectionV2::All,
        },
        linear: NativeMnaGeneralLinearPolicyV1 {
            correction: NativeCscLuPolicyV1 {
                profile: NativeCscLuProfileV1::OrdinaryF64,
                ..terminal
            },
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
            terminal,
        },
    }
}
fn direct_opt(o: O) -> NativePhysicsTextGeneralTimedPlanOptionsV1 {
    NativePhysicsTextGeneralTimedPlanOptionsV1 {
        file: NativePhysicsTextTimedPlanOptionsV1 {
            limits: o.observation.limits,
            slots: o.observation.slots,
            input_bytes: o.observation.input_bytes,
        },
        linear: o.linear,
    }
}
#[derive(Default)]
struct Direct {
    snapshots: [Option<ResourceJobSnapshotV1>; 4],
    proofs: [Option<Q>; 2],
    fail: bool,
}
impl NativePhysicsTextGeneralTimedPlanConsumerV1 for Direct {
    #[inline(never)]
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.snapshots[0] = Some(s.job_snapshot().unwrap());
        let Pull::Advanced {
            acceptance,
            retired,
            ..
        } = s.step().unwrap().outcome
        else {
            panic!("real BE")
        };
        drop(retired);
        self.proofs[0] = Some(acceptance);
        self.snapshots[1] = Some(s.job_snapshot().unwrap());
        let prev = s.runner().current_descriptor();
        let older = s.runner().older_descriptor();
        let program = s.runner().active_program();
        if self.fail {
            assert!(s.step().is_err());
            assert_eq!(s.runner().current_descriptor(), prev);
            assert_eq!(s.runner().older_descriptor(), older);
            assert_eq!(s.runner().active_program(), program);
            self.snapshots[3] = Some(s.job_snapshot().unwrap());
            return Err(NativePhysicsTextTimedPlanConsumerStopV1);
        }
        let Pull::Event {
            acceptance,
            previous,
            retired,
            ..
        } = s.step().unwrap().outcome
        else {
            panic!("real Event")
        };
        drop(previous);
        drop(retired);
        self.proofs[1] = Some(acceptance.acceptance);
        self.snapshots[2] = Some(s.job_snapshot().unwrap());
        assert_eq!(
            s.runner().current_descriptor().state.time_bits,
            prev.state.time_bits
        );
        assert!(matches!(
            s.step().unwrap().outcome,
            Pull::Finished { last_step_index: 2 }
        ));
        assert_eq!(s.job_snapshot().unwrap(), self.snapshots[2].unwrap());
        Ok(())
    }
}
#[derive(Clone, Copy)]
struct Base {
    jobs: [Option<ResourceJobSnapshotV1>; 4],
    proofs: [Option<Q>; 3],
    final_job: ResourceJobSnapshotV1,
}
#[inline(never)]
fn baseline(t: &Temp, o: O, fail: bool) -> Base {
    let mut d = Direct {
        fail,
        ..Direct::default()
    };
    let r = run_native_physics_text_general_timed_plan_v1(t.path(), direct_opt(o), &mut d, &NO);
    let (initial, final_job) = if fail {
        let e = r.unwrap_err();
        assert!(matches!(
            e.cause,
            NativePhysicsTextGeneralTimedPlanCauseV1::Consumer {
                last_step_error: Some(_),
                ..
            }
        ));
        (e.initial.unwrap().acceptance, e.job.unwrap())
    } else {
        let r = r.unwrap();
        assert!(r.summary.terminal_confirmed && r.summary.exhausted);
        (r.initial.acceptance, r.job)
    };
    Base {
        jobs: d.snapshots,
        proofs: [Some(initial), d.proofs[0], d.proofs[1]],
        final_job,
    }
}
fn frame_fee(f: F) -> u128 {
    match f {
        F::Header => 384,
        F::StateBegin { ordinal } => 256 + if ordinal == 2 { 64 } else { 0 },
        F::LinearProof { .. } => 640,
        F::Observations { count, .. } => 128 + 8 * u128::from(count),
        F::StateEnd { .. } => 128,
        F::LinearFailurePrefix { .. } => 640,
        F::LinearFailureActive { .. } => 768,
        F::Failure { .. } => 256,
        F::End => 192,
    }
}
#[derive(Clone, Copy, Debug)]
struct Cut {
    frame: F,
    start: u64,
    end: u64,
    paid_before: u128,
    lower: u128,
    accepted: u64,
    emitted: u64,
    events: u64,
    active: Option<u64>,
    observed: u64,
    proofs: u64,
    prefix: bool,
    diag: bool,
    failure: bool,
}
fn cuts(raw: &[u8], base: &Base, unknowns: u64, fail: bool) -> Vec<Cut> {
    let mut at = 0;
    let mut paid = 0;
    let mut emitted = 0;
    let mut active = None;
    let mut observed = 0;
    let mut proofs = 0;
    let mut prefix = false;
    let mut diag = false;
    let mut failure = false;
    let mut result = Vec::new();
    for (i, b) in raw.split_inclusive(|x| *x == b'\n').enumerate() {
        assert_eq!(b.last(), Some(&b'\n'));
        assert!(b.len() <= 4096);
        let s = std::str::from_utf8(b).unwrap();
        assert!(s.starts_with("{\"schema\":8,"));
        let f = if i == 0 {
            F::Header
        } else if s.contains("\"kind\":\"state_begin\"") {
            F::StateBegin { ordinal: emitted }
        } else if s.contains("\"kind\":\"linear_proof\"") {
            F::LinearProof { ordinal: emitted }
        } else if s.contains("\"kind\":\"observations\"") {
            F::Observations {
                ordinal: emitted,
                start: observed,
                count: (unknowns - observed).min(32),
            }
        } else if s.contains("\"kind\":\"state_end\"") {
            F::StateEnd { ordinal: emitted }
        } else if s.contains("\"kind\":\"linear_failure_prefix\"") {
            F::LinearFailurePrefix {
                attempted_ordinal: Some(2),
            }
        } else if s.contains("\"kind\":\"linear_failure_active\"") {
            F::LinearFailureActive {
                attempted_ordinal: Some(2),
            }
        } else if s.contains("\"kind\":\"failure\"") {
            F::Failure {
                attempted_ordinal: Some(2),
            }
        } else {
            assert!(s.contains("\"kind\":\"end\""));
            F::End
        };
        let lower_idx = match f {
            F::LinearFailurePrefix { .. } | F::LinearFailureActive { .. } | F::Failure { .. } => 3,
            F::End => {
                if fail {
                    3
                } else {
                    2
                }
            }
            _ => emitted as usize,
        };
        let accepted = if lower_idx == 3 {
            2
        } else {
            lower_idx as u64 + 1
        };
        let end = at + b.len() as u64;
        result.push(Cut {
            frame: f,
            start: at,
            end,
            paid_before: paid,
            lower: base.jobs[lower_idx].unwrap().work_spent,
            accepted,
            emitted,
            events: u64::from(accepted == 3),
            active,
            observed,
            proofs,
            prefix,
            diag,
            failure,
        });
        match f {
            F::StateBegin { ordinal } => active = Some(ordinal),
            F::LinearProof { .. } => proofs += 1,
            F::Observations { count, .. } => observed += count,
            F::StateEnd { .. } => {
                emitted += 1;
                active = None;
                observed = 0;
            }
            F::LinearFailurePrefix { .. } => prefix = true,
            F::LinearFailureActive { .. } => diag = true,
            F::Failure { .. } => failure = true,
            _ => {}
        }
        paid += frame_fee(f);
        at = end;
    }
    result
}
fn assert_cut(p: P, c: Cut) {
    let x = p.common;
    assert_eq!(
        (
            x.accepted_prefix,
            x.emitted_prefix,
            x.committed_event_prefix,
            x.emitted_event_prefix
        ),
        (c.accepted, c.emitted, c.events, u64::from(c.emitted == 3))
    );
    assert_eq!(
        (
            x.active_ordinal,
            x.observations_emitted,
            x.state_begin_emitted
        ),
        (c.active, c.observed, c.active.is_some())
    );
    assert_eq!(
        (
            p.linear_proofs_flushed,
            p.failure_prefix_flushed,
            p.failure_active_flushed,
            x.failure_emitted
        ),
        (c.proofs, c.prefix, c.diag, c.failure)
    );
    assert!(!x.footer_emitted);
}
fn id(o: ResourceOwnerIdV1) -> String {
    format!("[{},{}]", o.slot, o.generation)
}
fn policy_profile(p: NativeCscLuProfileV1) -> &'static str {
    match p {
        NativeCscLuProfileV1::OrdinaryF64 => "ordinary_f64",
        NativeCscLuProfileV1::CertifiedPivots => "certified_pivots",
    }
}
fn policy_scaling(p: NativeCscLuScalingV1) -> &'static str {
    match p {
        NativeCscLuScalingV1::None => "none",
        NativeCscLuScalingV1::ExactPowerOfTwoRows => "exact_power_of_two_rows",
    }
}
fn canonical(c: &NativeMnaOpenCanonicalReceiptV1) -> String {
    let m = c.matrix;
    format!(
        "{{\"nnz\":{},\"prepaid\":{},\"ptr_owner\":{},\"row_owner\":{},\"value_owner\":{}}}",
        m.nnz,
        c.prepaid,
        id(m.ptr_owner),
        id(m.row_owner),
        id(m.value_owner)
    )
}
fn factor(f: &NativeCscLuFactorReceiptV1) -> String {
    let d = f.descriptor;
    let m = d.source;
    let (rank, rp) = match d.rank {
        NativeCscLuRankEvidenceV1::NumericalOnly { pivots } => ("numerical_only", pivots),
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots } => ("proven_non_singular", pivots),
    };
    format!(
        "{{\"source_nnz\":{},\"source_owners\":[{},{},{}],\"profile\":\"{}\",\"scaling\":\"{}\",\"fill_slots\":{},\"placements\":{},\"fill_insertions\":{},\"pivots\":{},\"rank\":\"{rank}\",\"rank_pivots\":{rp},\"factor_owner_ids\":[{},{}],\"factor_capacity_bytes\":[{},{}],\"prepaid\":{},\"authorized\":{}}}",
        m.nnz,
        id(m.ptr_owner),
        id(m.row_owner),
        id(m.value_owner),
        policy_profile(d.policy.profile),
        policy_scaling(d.policy.scaling),
        d.policy.fill_slots,
        d.placements,
        d.fill_insertions,
        d.pivots,
        id(d.factor_owner_ids[0]),
        id(d.factor_owner_ids[1]),
        d.factor_capacity_bytes[0],
        d.factor_capacity_bytes[1],
        f.work.prepaid,
        f.work.authorized
    )
}
fn ratio(q: NativeCscLuRatioV1) -> String {
    format!(
        "[{},{},{},{},{}]",
        q.row,
        q.numerator_mantissa,
        q.denominator_mantissa,
        q.numerator_exponent,
        q.denominator_exponent
    )
}
fn solve(s: &NativeCscLuSolveReceiptV1) -> String {
    let a = match s.audit {
        NativeCscLuAuditEvidenceV1::Rounded { row, ratio_bits } => {
            format!("{{\"kind\":\"rounded\",\"row\":{row},\"ratio_bits\":\"{ratio_bits:016x}\"}}")
        }
        NativeCscLuAuditEvidenceV1::Exact { lower, upper } => format!(
            "{{\"kind\":\"exact\",\"lower\":{},\"upper\":{}}}",
            ratio(lower),
            ratio(upper)
        ),
    };
    format!(
        "{{\"rhs_owner\":{},\"output_owner\":{},\"output_capacity_bytes\":{},\"audit\":{a},\"prepaid\":{},\"authorized\":{}}}",
        id(s.rhs_owner_id),
        id(s.output_owner_id),
        s.output_capacity_bytes,
        s.work.prepaid,
        s.work.authorized
    )
}
fn proof_json(o: u64, q: &Q) -> String {
    let NativeMnaVoltageGaugeOutcomeV1::Referenced { ground_root } = q.gauge.outcome else {
        panic!("genuine referenced gauge")
    };
    let ds = q.directions;
    let last=ds.last_completed.map_or_else(||"null".to_string(),|l|{
 let a=l.original_audit;
 format!("{{\"input_x_owner\":{},\"canonical\":{},\"rhs_owner\":{},\"factor\":{},\"solve\":{},\"original_audit\":{{\"checked_rows\":{},\"prepaid\":{},\"authorized\":{}}}}}",id(l.input.x_owner_id),canonical(&l.original_csc),id(l.negative_rhs.owner),factor(&l.factor),solve(&l.solve),a.checked_rows,a.work.prepaid,a.work.authorized)
 });
    format!(
        "{{\"schema\":8,\"kind\":\"linear_proof\",\"ordinal\":{o},\"gauge\":{{\"outcome\":\"referenced\",\"ground_root\":{ground_root},\"open_devices\":{},\"authorized\":{}}},\"canonical\":{},\"terminal_factor\":{},\"directions\":{{\"factor_prepaid\":{},\"solve_prepaid\":{},\"solver_prepaid\":{},\"last_completed\":{last}}}}}",
        q.gauge.open_devices,
        q.gauge.work.authorized,
        canonical(&q.canonical),
        factor(&q.terminal_factor),
        ds.factor_prepaid,
        ds.solve_prepaid,
        q.acceptance.acceptance.nonlinear.work.solver
    )
}
#[test]
fn n6a7b_r_actual_wide_receipt_and_exact_tariff() {
    let t = Temp::new(&deck(17));
    let o = opt(68);
    let b = baseline(&t, o, false);
    let mut out = Vec::new();
    let r = run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, &mut out, &NO)
        .unwrap();
    let p = r.progress;
    let cs = cuts(&out, &b, 34, false);
    assert_eq!(cs.len(), 17);
    let fees: u128 = cs.iter().map(|c| frame_fee(c.frame)).sum();
    assert_eq!(fees, 384 + 3 * (256 + 640 + 256 + 8 * 34 + 128) + 64 + 192);
    assert_eq!(r.file.job.work_spent - b.final_job.work_spent, fees);
    assert_eq!(
        r.file.job.payload_spent - b.final_job.payload_spent,
        out.len() as u64
    );
    assert_eq!(
        (
            r.file.job.pinned_bytes,
            r.file.job.pending_bytes,
            r.file.job.distinct_pins,
            r.file.job.live_reservations
        ),
        (
            b.final_job.pinned_bytes,
            b.final_job.pending_bytes,
            b.final_job.distinct_pins,
            b.final_job.live_reservations
        )
    );
    assert_eq!(
        (
            p.common.accepted_prefix,
            p.common.emitted_prefix,
            p.common.committed_event_prefix,
            p.common.emitted_event_prefix,
            p.common.attempted_pulls,
            p.linear_proofs_flushed
        ),
        (3, 3, 1, 1, 3, 3)
    );
    assert!(p.common.terminal_confirmed && p.common.exhausted && p.common.footer_emitted);
    assert!(!p.failure_prefix_flushed && !p.failure_active_flushed);
    assert_eq!(
        (p.common.response_bytes, p.common.flushed_bytes),
        (out.len() as u64, out.len() as u64)
    );
    let lines = std::str::from_utf8(&out).unwrap();
    let proofs: Vec<_> = lines
        .lines()
        .filter(|x| x.contains("\"kind\":\"linear_proof\""))
        .collect();
    assert_eq!(proofs.len(), 3);
    for (i, line) in proofs.into_iter().enumerate() {
        assert_eq!(line, proof_json(i as u64, b.proofs[i].as_ref().unwrap()));
    }
    assert!(b.proofs[2].unwrap().directions.last_completed.is_some());
    assert_eq!(lines.matches("\"count\":32,\"values\":").count(), 3);
    assert_eq!(
        lines
            .matches("\"first_index\":32,\"count\":2,\"values\":")
            .count(),
        3
    );
}
#[test]
fn n6a7b_r_actual_failure_tariff_and_real_prefix() {
    let t = Temp::new(FLOAT);
    let o = opt(1);
    let b = baseline(&t, o, true);
    let mut out = Vec::new();
    let e = run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, &mut out, &NO)
        .unwrap_err();
    assert!(e.output.is_none());
    let p = e.progress;
    let cs = cuts(&out, &b, 1, true);
    assert_eq!(cs.len(), 13);
    let fees: u128 = cs.iter().map(|c| frame_fee(c.frame)).sum();
    assert_eq!(
        fees,
        384 + 2 * (256 + 640 + 136 + 128) + 640 + 768 + 256 + 192
    );
    let f = e.file.unwrap();
    let job = f.job.unwrap();
    assert_eq!(job.work_spent - b.final_job.work_spent, fees);
    assert_eq!(
        job.payload_spent - b.final_job.payload_spent,
        out.len() as u64
    );
    assert_eq!(
        (
            p.common.accepted_prefix,
            p.common.emitted_prefix,
            p.common.committed_event_prefix,
            p.common.emitted_event_prefix,
            p.common.attempted_pulls,
            p.linear_proofs_flushed
        ),
        (2, 2, 0, 0, 2, 2)
    );
    assert!(
        p.failure_prefix_flushed
            && p.failure_active_flushed
            && p.common.failure_emitted
            && p.common.footer_emitted
    );
    assert!(!p.common.terminal_confirmed && !p.common.exhausted);
    let s = std::str::from_utf8(&out).unwrap();
    let prefix = s
        .lines()
        .find(|l| l.contains("\"kind\":\"linear_failure_prefix\""))
        .unwrap();
    assert!(prefix.contains("\"attempted_ordinal\":2"));
    assert!(prefix.contains("\"outcome\":\"floating\""));
    assert!(prefix.contains("\"canonical\":null,\"terminal_factor\":null"));
    let active = s
        .lines()
        .find(|l| l.contains("\"kind\":\"linear_failure_active\""))
        .unwrap();
    assert!(active.contains(
        "\"lane\":\"diagnostic\",\"active_direction\":null,\"cause\":{\"kind\":\"floating\"}"
    ));
}
#[inline(never)]
fn boundary(t: &Temp, o: O, c: Cut, raw: &[u8], mode: u8) {
    let mut o = o;
    match mode {
        0 => o.observation.response_bytes = c.start,
        1 => o.observation.response_bytes = c.end - 1,
        2 => o.observation.limits.payload_bytes = t.bytes() + c.end - 1,
        3 => o.observation.limits.work_credits = c.lower + c.paid_before + frame_fee(c.frame) - 1,
        _ => unreachable!(),
    }
    let mut out = Vec::new();
    let e = run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, &mut out, &NO)
        .unwrap_err();
    let er = e.output.unwrap();
    assert_eq!(er.frame, Some(c.frame), "{c:?} mode={mode}");
    match mode {
        0 | 1 => assert_eq!(
            er.cause,
            C::ResponseLimit {
                need: c.end,
                cap: o.observation.response_bytes
            }
        ),
        2 => assert!(
            matches!(er.cause,C::Ledger{error}if error.code==ResourceLedgerCodeV1::PayloadLimit&&error.need==Some(u128::from(t.bytes()+c.end))&&error.cap==Some(u128::from(t.bytes()+c.end-1)))
        ),
        3 => assert!(
            matches!(er.cause,C::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
        ),
        _ => unreachable!(),
    }
    assert_cut(e.progress, c);
    assert_eq!(
        (
            e.progress.common.response_bytes,
            e.progress.common.flushed_bytes
        ),
        (c.start, c.start)
    );
    assert_eq!(out, &raw[..c.start as usize]);
    let j = e.file.unwrap().job.unwrap();
    assert_eq!(j.payload_spent, t.bytes() + c.start);
    assert_eq!(
        j.work_spent,
        c.lower + c.paid_before + if mode == 3 { 0 } else { frame_fee(c.frame) }
    );
}
#[inline(never)]
fn full_meta(t: &Temp, o: O, fail: bool, out: &mut Vec<u8>) -> (P, ResourceJobSnapshotV1) {
    match run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, out, &NO) {
        Ok(r) => {
            assert!(!fail);
            (r.progress, r.file.job)
        }
        Err(e) => {
            assert!(fail && e.output.is_none());
            (e.progress, e.file.unwrap().job.unwrap())
        }
    }
}
#[inline(never)]
fn actual_cuts(t: &Temp, o: O, raw: &[u8], fail: bool) -> Vec<Cut> {
    let b = baseline(t, o, fail);
    cuts(raw, &b, if fail { 1 } else { 34 }, fail)
}
#[test]
fn n6a7b_r_every_frame_response_payload_work_one_short() {
    for fail in [false, true] {
        let t = Temp::new(&if fail { FLOAT.to_string() } else { deck(17) });
        let o = opt(if fail { 1 } else { 68 });
        let mut raw = Vec::new();
        let (p, j) = full_meta(&t, o, fail, &mut raw);
        for c in actual_cuts(&t, o, &raw, fail) {
            for mode in 0..4 {
                boundary(&t, o, c, &raw, mode)
            }
        }
        let mut exact = o;
        exact.observation.limits.work_credits = j.work_spent;
        exact.observation.limits.payload_bytes = j.payload_spent;
        exact.observation.response_bytes = p.common.response_bytes;
        let mut again = Vec::new();
        let (p2, _) = full_meta(&t, exact, fail, &mut again);
        assert_eq!(p2, p);
        assert_eq!(again, raw);
    }
}
struct Sink {
    data: Vec<u8>,
    limit: usize,
    flush_failure: bool,
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let n = if self.flush_failure {
            b.len()
        } else {
            b.len().min(self.limit.saturating_sub(self.data.len()))
        };
        if n == 0 {
            return Err(io::Error::other("actual partial write"));
        }
        self.data.extend_from_slice(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.flush_failure && self.data.len() > self.limit {
            Err(io::Error::other("actual flush failure"))
        } else {
            Ok(())
        }
    }
}
#[inline(never)]
fn sink_case(t: &Temp, o: O, c: Cut, raw: &[u8], flush: bool) {
    let mut sink = Sink {
        data: Vec::new(),
        limit: c.start as usize + if flush { 0 } else { 7 },
        flush_failure: flush,
    };
    let e = run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, &mut sink, &NO)
        .unwrap_err();
    let err = e.output.unwrap();
    assert_eq!((err.frame, err.cause), (Some(c.frame), C::OutputIo));
    assert_cut(e.progress, c);
    assert_eq!(
        (
            e.progress.common.response_bytes,
            e.progress.common.flushed_bytes
        ),
        (c.end, c.start)
    );
    assert_eq!(
        sink.data,
        &raw[..if flush {
            c.end as usize
        } else {
            c.start as usize + 7
        }]
    );
    let j = e.file.unwrap().job.unwrap();
    assert_eq!(j.payload_spent, t.bytes() + c.end);
    assert_eq!(j.work_spent, c.lower + c.paid_before + frame_fee(c.frame));
}
#[test]
fn n6a7b_r_each_frame_partial_write_and_flush_failure() {
    for fail in [false, true] {
        let t = Temp::new(&if fail { FLOAT.to_string() } else { deck(17) });
        let o = opt(if fail { 1 } else { 68 });
        let b = baseline(&t, o, fail);
        let mut raw = Vec::new();
        let _ =
            run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, &mut raw, &NO);
        for c in cuts(&raw, &b, if fail { 1 } else { 34 }, fail) {
            for flush in [false, true] {
                sink_case(&t, o, c, &raw, flush)
            }
        }
    }
}
#[test]
fn n6a7b_r_exact_metadata_quote_and_ingress_boundary() {
    let t = Temp::new(&deck(1));
    let mut o = opt(4);
    let q = quote_native_physics_text_general_timed_plan_observation_context_v1(o).unwrap();
    let roles = NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_OBSERVATION_METADATA_ROLES_V1;
    assert_eq!(roles.len(), 4);
    assert_eq!(q.metadata.shell_bytes, *roles.iter().max().unwrap() as u64);
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1
    );
    o.observation.slots.metadata_bytes = q.metadata.metadata_bytes;
    let mut raw = Vec::new();
    assert!(
        run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, &mut raw, &NO)
            .unwrap()
            .progress
            .common
            .footer_emitted
    );
    raw.clear();
    o.observation.slots.metadata_bytes -= 1;
    let e = run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, &mut raw, &NO)
        .unwrap_err();
    assert_eq!(e.progress, P::default());
    assert!(raw.is_empty() && e.output.is_none());
    assert!(
        matches!(e.file.unwrap().cause,NativePhysicsTextGeneralTimedPlanCauseV1::Ingress{cause:NativePhysicsCauseV1::Ledger{error}}if error.code==ResourceLedgerCodeV1::MetadataLimit)
    );
    let mut o = opt(4);
    o.observation.selection = NativePhysicsObservationSelectionV2::Range { start: 1, count: 2 };
    let e = run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, &mut raw, &NO)
        .unwrap_err();
    assert!(raw.is_empty());
    assert_eq!(e.progress.common.accepted_prefix, 1);
    assert_eq!(e.progress.common.emitted_prefix, 0);
    assert_eq!(e.progress.linear_proofs_flushed, 0);
    assert_eq!(
        e.output.unwrap().cause,
        C::ObserveRange {
            start: 1,
            count: 2,
            unknowns: 2
        }
    );
    let t = Temp::new(&(deck(1) + "trailing"));
    let e =
        run_native_physics_text_general_timed_plan_observation_v1(t.path(), opt(4), &mut raw, &NO)
            .unwrap_err();
    assert_eq!(e.progress, P::default());
    assert!(raw.is_empty() && e.output.is_none());
    assert_eq!(
        e.file.unwrap().stage,
        NativePhysicsTextTimedPlanStageV1::End
    );
}

use std::io::BufWriter;
// Previous independently frozen R carrier; generated to temporary file at runtime, no huge tracked blob.
fn chain_file(n: u64) -> Temp {
    let t = Temp::new("");
    let mut w = BufWriter::new(std::fs::File::create(t.path()).unwrap());
    let b = n / 2;
    let z = 9 * b - 1;
    let sources = 2 * n;
    writeln!(w, "NVMNATEXT6 {n} {z} {z} 2 4 1 {n} 0\n[topology]").unwrap();
    // Same actual N6a6 topology ordering, but the old diagonal extra G=1 for exact half pivots.
    for i in 0..n {
        writeln!(w, "G {i} gnd").unwrap();
    }
    for k in 0..b {
        let i = 2 * k;
        writeln!(w, "VCCS {i} gnd {} gnd\nVCCS {} gnd {i} gnd", i + 1, i + 1).unwrap();
        if k + 1 < b {
            writeln!(w, "VCCS {i} gnd {} gnd", i + 2).unwrap();
        }
        writeln!(w, "I gnd {i}\nI gnd {}", i + 1).unwrap();
    }
    for i in 0..n {
        writeln!(w, "G {i} gnd").unwrap();
    }
    writeln!(w, "[parameters]").unwrap();
    let mut at = 0;
    let mut ord = Vec::new();
    for _ in 0..n {
        writeln!(w, "{at} 1 S").unwrap();
        at += 1;
    }
    for k in 0..b {
        writeln!(w, "{at} 2 S\n{} 1 S", at + 1).unwrap();
        at += 2;
        if k + 1 < b {
            writeln!(w, "{at} 0.25 S").unwrap();
            at += 1;
        }
        ord.extend([at, at + 1]);
        writeln!(w, "{at} 0 A\n{} 0 A", at + 1).unwrap();
        at += 2;
    }
    for _ in 0..n {
        ord.push(at);
        writeln!(w, "{at} 1 S").unwrap();
        at += 1;
    }
    assert_eq!(at, z);
    assert_eq!(ord.len() as u64, sources);
    writeln!(w, "[programs]").unwrap();
    for p in 0..2 {
        writeln!(w, "{p} {sources} 2\n[driven]").unwrap();
        for i in &ord {
            writeln!(w, "{i}").unwrap();
        }
        writeln!(w, "[knots]\n0 s 2 s\n[amplitudes]").unwrap();
        for knot in 0..2 {
            for k in 0..b {
                let first = if p == 0 || knot == 0 {
                    "0"
                } else if k + 1 < b {
                    "6.5"
                } else {
                    "6"
                };
                let second = if p == 0 || knot == 0 { "0" } else { "4" };
                writeln!(w, "{first} A {second} A").unwrap();
            }
            for _ in 0..n {
                writeln!(w, "{} S", if p == 0 { "1" } else { "-0" }).unwrap();
            }
        }
    }
    writeln!(
        w,
        "[targets]\n0 s 1 s 1 s 2 s\n[methods]\nInitial BE Event BE\n[transitions]\n2 1\n[guess]"
    )
    .unwrap();
    for _ in 0..n {
        writeln!(w, "0 V").unwrap();
    }
    writeln!(w, "[end]").unwrap();
    w.flush().unwrap();
    drop(w);
    t
}
fn num(s: &str, k: &str) -> u64 {
    let needle = format!("\"{k}\":");
    let v = s.split_once(&needle).unwrap().1;
    let n = v.bytes().take_while(u8::is_ascii_digit).count();
    v[..n].parse().unwrap()
}
#[derive(Default)]
struct StreamScore {
    n: u64,
    bytes: u64,
    flushed: u64,
    frames: u64,
    ordinal: u64,
    index: u64,
    proofs: u64,
    chunks: u64,
    begun: bool,
    header: bool,
    footer: bool,
    buf: Vec<u8>,
}
impl StreamScore {
    fn line(&mut self, line: &[u8]) {
        self.frames += 1;
        assert!(line.len() <= 4096);
        let s = std::str::from_utf8(line).unwrap();
        assert!(s.starts_with("{\"schema\":8,"));
        if s.contains("\"kind\":\"header\"") {
            assert!(!self.header && !self.begun && self.frames == 1);
            self.header = true;
            assert!(s.contains("\"format\":\"NVMNATEXT6\""));
            return;
        }
        assert!(self.header && !self.footer);
        if s.contains("\"kind\":\"state_begin\"") {
            assert!(!self.begun && self.index == 0);
            assert_eq!(num(s, "ordinal"), self.ordinal);
            self.begun = true;
        } else if s.contains("\"kind\":\"linear_proof\"") {
            assert!(self.begun && self.index == 0);
            assert_eq!(self.proofs, self.ordinal);
            assert_eq!(num(s, "ordinal"), self.ordinal);
            assert!(s.contains("\"outcome\":\"referenced\""));
            assert_eq!(num(s, "nnz"), 5 * self.n / 2 - 1);
            let term = s.split_once("\"terminal_factor\":").unwrap().1;
            assert!(term.contains("\"rank\":\"proven_non_singular\""));
            assert_eq!(num(term, "pivots"), self.n);
            assert_eq!(num(term, "fill_insertions"), self.n / 2 - 1); // Both left and right pivots propagate the surviving directed link.
            assert_eq!(
                num(term, "placements"),
                num(term, "source_nnz") + num(term, "fill_insertions")
            );
            self.proofs += 1;
        } else if s.contains("\"kind\":\"observations\"") {
            assert!(self.begun);
            assert_eq!(self.proofs, self.ordinal + 1);
            assert_eq!(num(s, "ordinal"), self.ordinal);
            assert_eq!(num(s, "first_index"), self.index);
            let count = num(s, "count");
            assert_eq!(count, (self.n - self.index).min(32));
            let values = s.split_once("\"values\":[").unwrap().1;
            let bits = [0f64, 0., 1., 2.][self.ordinal as usize].to_bits();
            let mut got = 0;
            for v in values.split("{\"index\":").skip(1) {
                assert_eq!(
                    v.split_once(',').unwrap().0.parse::<u64>().unwrap(),
                    self.index + got
                );
                assert!(v.contains(&format!("\"unit\":\"V\",\"bits\":\"{bits:016x}\"")));
                got += 1;
            }
            assert_eq!(got, count);
            self.index += count;
            self.chunks += 1;
        } else if s.contains("\"kind\":\"state_end\"") {
            assert!(self.begun);
            assert_eq!(num(s, "ordinal"), self.ordinal);
            assert_eq!(self.index, self.n);
            assert_eq!(self.proofs, self.ordinal + 1);
            self.ordinal += 1;
            self.index = 0;
            self.begun = false;
        } else {
            assert!(s.contains("\"kind\":\"end\""));
            assert!(s.contains("\"outcome\":\"complete\",\"complete\":true"));
            assert_eq!(self.ordinal, 4);
            assert!(!self.begun);
            self.footer = true;
        }
    }
}
impl Write for StreamScore {
    fn write(&mut self, raw: &[u8]) -> io::Result<usize> {
        self.bytes += raw.len() as u64;
        for b in raw {
            self.buf.push(*b);
            assert!(self.buf.len() <= 4096);
            if *b == b'\n' {
                let line = std::mem::take(&mut self.buf);
                self.line(&line);
            }
        }
        Ok(raw.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        assert!(self.buf.is_empty());
        self.flushed = self.bytes;
        Ok(())
    }
}
#[test]
fn n6a7b_r_real_100k_connected_400k_streaming() {
    let n = 100_000;
    let t = chain_file(n);
    let mut o = opt(3 * n - 2);
    o.observation.input_bytes = t.bytes();
    o.observation.response_bytes = 128 << 20;
    o.observation.limits.resident_bytes = 768 << 20;
    o.observation.limits.work_credits = 1_000_000_000_000;
    o.observation.limits.payload_bytes = 256 << 20;
    o.observation.slots.owners = 512;
    o.observation.slots.pins = 512;
    o.observation.slots.reservations = 512;
    o.observation.slots.metadata_bytes =
        quote_native_physics_text_general_timed_plan_observation_context_v1(o)
            .unwrap()
            .metadata
            .metadata_bytes;
    let mut s = StreamScore {
        n,
        ..StreamScore::default()
    };
    let r = run_native_physics_text_general_timed_plan_observation_v1(t.path(), o, &mut s, &NO)
        .unwrap();
    let p = r.progress;
    assert!(s.header && s.footer);
    assert_eq!(
        (s.ordinal, s.proofs, s.chunks, s.frames),
        (4, 4, 12500, 12514)
    );
    assert_eq!(
        (
            p.common.accepted_prefix,
            p.common.emitted_prefix,
            p.common.committed_event_prefix,
            p.common.emitted_event_prefix,
            p.linear_proofs_flushed
        ),
        (4, 4, 1, 1, 4)
    );
    assert!(p.common.exhausted && p.common.terminal_confirmed && p.common.footer_emitted);
    assert!(!p.failure_prefix_flushed && !p.failure_active_flushed);
    assert_eq!(
        (p.common.response_bytes, p.common.flushed_bytes),
        (s.bytes, s.flushed)
    );
    assert_eq!(r.file.job.payload_spent, t.bytes() + s.bytes);
}
