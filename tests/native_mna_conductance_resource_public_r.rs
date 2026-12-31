//! N5a1 independent domain/resource proof. Exact existing R comparator, new G source only.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
const W: u128 = 1_000_000;
fn limits(w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 2 << 20,
        work_credits: w,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 1,
        owners: 64,
        pins: 96,
        reservations: 32,
        metadata_bytes: 1_000_000,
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
fn fail<T, E>(r: Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("unexpected published authority"),
        Err(e) => e,
    }
}
fn words(tag: u64) -> [u64; 10] {
    [1, 0, 1, X, X, tag, 0, 1, X, X]
}
fn source_errors(cap: Option<u128>) -> u128 {
    let c =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(W)), slots(), &NO).unwrap();
    let j = c.open_job(limits(cap.unwrap_or(W)), &NO).unwrap();
    let r = j.import_u64(&words(10), &NO).unwrap().0;
    let p = j.import_f64(&[2., 1.], &NO).unwrap().0;
    let before = j.snapshot().unwrap().work_spent;
    let base = live(&c);
    if cap.is_some() {
        let e = fail(j.bind_native_mna_source_v2(1, &r, &p, &NO));
        assert!(
            matches!(e,NativeMnaErrorV1::Ledger{phase:NativeMnaPhaseV1::SourceBind,stage:NativeMnaStageV1::Validate,index:None,error,work} if error.code==ResourceLedgerCodeV1::WorkLimit&&work.prepaid==0&&work.authorized==0)
        );
        assert_eq!(j.snapshot().unwrap().work_spent, before);
        assert_eq!(live(&c), base);
        return before;
    }
    let e = fail(j.bind_native_mna_source_v1(1, &r, &p, &NO));
    assert!(
        matches!(e,NativeMnaErrorV1::Input{phase:NativeMnaPhaseV1::SourceBind,stage:NativeMnaStageV1::Validate,operand:NativeMnaOperandV1::Record,code:NativeMnaInputCodeV1::Kind,index:Some(1),field:Some(0),raw_word:Some(10),need:None,cap:None,work} if work.authorized==32&&work.prepaid==32&&work.actions==2&&work.unused==0)
    );
    assert_eq!(j.snapshot().unwrap().work_spent - before, 32);
    assert_eq!(live(&c), base);
    let e = fail(j.compile_linear_dc_v2(1, &r, &p, &NO));
    assert!(
        matches!(e,NativeDcCompileErrorV2::Input{operand:NativeDcCompileOperandV2::Record,code:NativeDcCompileCodeV2::Kind,index:Some(1),raw_word:Some(10),work,..} if work.authorized==32&&work.actions==2)
    );
    assert_eq!(live(&c), base);
    for g in [0., -0., -1., -f64::from_bits(1)] {
        let pn = j.import_f64(&[2., g], &NO).unwrap().0;
        let b = live(&c);
        let w = j.snapshot().unwrap().work_spent;
        let e = fail(j.bind_native_mna_source_v2(1, &r, &pn, &NO));
        assert!(
            matches!(e,NativeMnaErrorV1::Input{phase:NativeMnaPhaseV1::SourceBind,stage:NativeMnaStageV1::Validate,operand:NativeMnaOperandV1::Parameters,code:NativeMnaInputCodeV1::NonPositiveConductance,index:Some(1),field:None,raw_word:Some(bits),need:None,cap:None,work} if bits==g.to_bits()&&work.prepaid==32&&work.authorized==32&&work.actions==2)
        );
        assert_eq!(j.snapshot().unwrap().work_spent - w, 32);
        assert_eq!(live(&c), b);
        drop(pn);
        assert_eq!(live(&c), base);
    }
    let a = j.bind_native_mna_source_v2(1, &r, &p, &NO).unwrap();
    assert_eq!(
        a.receipt().descriptor.source_owner_ids,
        [r.owner_id(), p.owner_id()]
    );
    assert_eq!(a.receipt().work.authorized, 32);
    assert_eq!(a.receipt().work.actions, 2);
    assert_eq!(
        a.receipt().distinct_input_bytes,
        u128::from(r.capacity_bytes() + p.capacity_bytes())
    );
    assert_eq!(live(&c), base);
    drop(p);
    drop(r);
    assert_eq!(live(&c).0, 0);
    assert_eq!(live(&c).2, 0);
    before
}
#[test]
fn n5a1_r_source_domain_old_paths_and_one_short() {
    let w = source_errors(None);
    source_errors(Some(w + 31));
}
#[derive(Debug, PartialEq, Eq)]
struct Evidence {
    structure: WorkPrepayReceiptV1,
    evaluate: WorkPrepayReceiptV1,
    physical: WorkPrepayReceiptV1,
    layout: [u64; 4],
}
fn actual(tag: u64) -> Evidence {
    let c =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(limits(W)), slots(), &NO).unwrap();
    let j = c.open_job(limits(W), &NO).unwrap();
    let r = j.import_u64(&words(tag), &NO).unwrap().0;
    let p = j.import_f64(&[2., 1.], &NO).unwrap().0;
    let base = live(&c);
    let s = j.bind_native_mna_source_v2(1, &r, &p, &NO).unwrap();
    if tag == 0 {
        let old = j.bind_native_mna_source_v1(1, &r, &p, &NO).unwrap();
        assert_eq!(old.receipt(), s.receipt());
    }
    let d = s.receipt().descriptor;
    assert_eq!(
        (
            d.nodes,
            d.devices,
            d.unknowns,
            d.branch_unknowns,
            d.voltage_sources,
            d.storage_devices
        ),
        (1, 2, 2, 1, 1, 0)
    );
    assert_eq!(s.receipt().work.authorized, 32);
    assert_eq!(live(&c), base);
    let a = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let sr = a.receipt();
    assert_eq!((sr.terms, sr.structural_nnz, sr.max_col_len), (3, 3, 2));
    assert_eq!(sr.lengths, [3, 3, 3, 1]);
    assert_eq!(sr.requested_bytes, [48, 24, 24, 8]);
    assert_eq!(a.col_ptr().as_slice(), &[0, 2, 3]);
    assert_eq!(a.row_idx().as_slice(), &[0, 1, 0]);
    assert_eq!(a.source_records().owner_id(), r.owner_id());
    assert_eq!(a.source_parameters().owner_id(), p.owner_id());
    assert_eq!(a.branch_kinds().unwrap().as_slice(), &[1]);
    assert_eq!(live(&c).2, base.2 + 3);
    let x = j.import_f64(&[2., -2.], &NO).unwrap().0;
    let b = live(&c);
    let e = j
        .evaluate_native_mna_mode_v1(&a, &x, NativeMnaEvaluationModeV1::Initial, &NO)
        .unwrap();
    let er = e.receipt();
    assert_eq!(e.residual().as_slice(), &[0., 0.]);
    assert_eq!(e.jacobian_values().as_slice(), &[1., 1., 1.]);
    assert_eq!(er.descriptor.structure_owner_ids, sr.owner_ids);
    assert_eq!(er.descriptor.numeric_coordinate_owner_ids, sr.owner_ids);
    assert_eq!(er.descriptor.x_owner_id, x.owner_id());
    assert_eq!(live(&c).2, b.2 + 3);
    let be = live(&c);
    let q = j.audit_native_mna_physical_v1(&e, &NO).unwrap();
    assert_eq!(
        (
            q.physical.source_delivered_w,
            q.physical.resistor_absorbed_w,
            q.physical.max_kcl_a,
            q.physical.power_balance_w
        ),
        (4., 4., 0., 0.)
    );
    assert_eq!(q.physical.energy, None);
    assert_eq!(live(&c), be);
    let out = Evidence {
        structure: sr.work,
        evaluate: er.work,
        physical: q.work,
        layout: sr.lengths,
    };
    drop(e);
    assert_eq!(live(&c), b);
    drop(x);
    drop(a);
    assert_eq!(live(&c), base);
    drop(r);
    drop(p);
    assert_eq!(live(&c), (0, 0, 0, 0, 0));
    out
}
#[test]
fn n5a1_r_constant_g_same_actual_structure_evaluation_and_physical_cost() {
    assert_eq!(actual(10), actual(0));
}
