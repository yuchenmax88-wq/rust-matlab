use super::super::ResourceLimitsV1;
use super::index_csc_reference_model as model;
use super::*;
use ResourceLedgerCodeV1 as Code;
use ResourceLedgerDimensionV1 as Dim;
use ResourceLedgerLayerV1 as Layer;
use model::*;
fn id(slot: u32, generation: u64) -> ResourceOwnerIdV1 {
    ResourceOwnerIdV1 { slot, generation }
}
fn req(e: ResourceLedgerErrorV1, n: u64) -> ResourceLedgerErrorV1 {
    ResourceLedgerErrorV1 {
        requested_capacity: n.checked_mul(8),
        ..e
    }
}
fn bad<T, E: std::fmt::Debug + PartialEq>(got: Result<T, E>, want: E) {
    match got {
        Err(e) => assert_eq!(e, want),
        Ok(_) => panic!("unexpected success"),
    }
}
fn check_u(
    g: &PinnedU64V1<'_>,
    r: U64AllocationReceiptV1,
    n: u64,
    w: u128,
    owner: ResourceOwnerIdV1,
) -> u64 {
    let a = r.actual_capacity_bytes;
    assert_eq!(r.owner, owner);
    assert_eq!(g.owner_id(), owner);
    assert_eq!(r.requested_elements, n);
    assert_eq!(r.requested_bytes, 8 * n);
    assert_eq!(r.initialized_elements, n);
    assert_eq!(r.work_credits, w);
    assert!(r.actual_capacity_elements >= n);
    assert_eq!(a, 8 * r.actual_capacity_elements);
    assert_eq!(g.capacity_bytes(), a);
    assert_eq!(g.capacity_elements(), r.actual_capacity_elements);
    assert_eq!(g.len(), n);
    assert_eq!(
        g.descriptor(),
        U64VectorDescriptorV1 {
            owner,
            shape: [n, 1],
            logical_elements: n,
            capacity_elements: r.actual_capacity_elements,
            capacity_bytes: a
        }
    );
    a
}
fn check_f(
    g: &PinnedF64V1<'_>,
    r: F64AllocationReceiptV1,
    n: u64,
    w: u128,
    owner: ResourceOwnerIdV1,
) -> u64 {
    let a = r.actual_capacity_bytes;
    assert_eq!(r.owner, owner);
    assert_eq!(g.owner_id(), owner);
    assert_eq!(r.requested_elements, n);
    assert_eq!(r.requested_bytes, 8 * n);
    assert_eq!(r.initialized_elements, n);
    assert_eq!(r.work_credits, w);
    assert!(r.actual_capacity_elements >= n);
    assert_eq!(a, 8 * r.actual_capacity_elements);
    assert_eq!(g.capacity_bytes(), a);
    assert_eq!(g.capacity_elements(), r.actual_capacity_elements);
    assert_eq!(g.len(), n);
    a
}
fn start(l: ResourceLimitsV1, s: LedgerSlotsV1) -> (ResourceContextV1, ResourceContextSnapshotV1) {
    let c = make(l, s);
    let cm = model_context(c.metadata_quote().metadata_bytes, 0);
    (c, cm)
}
fn pay_payload(c: &mut ResourceContextSnapshotV1, j: &mut ResourceJobSnapshotV1, n: u64) {
    c.payload_spent += n;
    j.payload_spent += n;
}
#[test]
fn public_u64_progression_first_overflow_and_mixed_identity() {
    let l = limits(10000, 10000, 10000, 0, 1);
    let (c, mut cm) = start(l, slots(1, 3, 1, 3));
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    for (n, start, step, index, need) in [
        (u64::MAX, u64::MAX - 2, 2, 2, u128::from(u64::MAX) + 2),
        (u64::MAX, 0, 2, 1u64 << 63, 1u128 << 64),
        (2, 1, u64::MAX, 1, 1u128 << 64),
    ] {
        bad(
            j.allocate_u64_progression(n, start, step, &NO),
            U64ErrorV1::Progression(U64ProgressionErrorV1 {
                index,
                need,
                cap: u128::from(u64::MAX),
                requested_bytes: 8 * u128::from(n),
                actual_capacity_bytes: None,
            }),
        );
    }
    bad(
        j.allocate_u64_progression(u64::MAX, 1, u64::MAX, &YES),
        U64ErrorV1::Ledger(req(plain(Code::Cancelled), u64::MAX)),
    );
    let n = u64::MAX;
    bad(
        j.allocate_u64_progression(n, 1, 0, &NO),
        U64ErrorV1::Ledger(req(
            ResourceLedgerErrorV1 {
                dimension: Some(Dim::ResidentBytes),
                need: Some(8 * u128::from(n)),
                cap: Some(isize::MAX as u128),
                ..plain(Code::Representation)
            },
            n,
        )),
    );
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    let (u, r) = j.allocate_u64_progression(3, u64::MAX - 4, 2, &NO).unwrap();
    let a = check_u(&u, r, 3, 9, id(0, 1));
    allocated(&mut cm, &mut jm, 9, a, false);
    assert_eq!(u.as_slice(), [u64::MAX - 4, u64::MAX - 2, u64::MAX]);
    let shared = u.share();
    let dup = ok(j.pin_u64(&shared, &NO));
    assert!(shared.same_owner(&u.share()));
    assert_eq!(dup.as_slice().as_ptr(), u.as_slice().as_ptr());
    assert_job(&j, &jm);
    let (f, r) = j.allocate_f64_fill(3, -0.0, &NO).unwrap();
    let b = check_f(&f, r, 3, 3, id(1, 1));
    allocated(&mut cm, &mut jm, 3, b, false);
    let (z, r) = ok(j.allocate_zeroed(0, &NO));
    let d = r.actual_capacity_bytes;
    assert_eq!(d, 0);
    assert_eq!(z.owner_id(), id(2, 1));
    allocated(&mut cm, &mut jm, 0, d, false);
    assert_job(&j, &jm);
    assert_state(&c, &cm);
    drop(z);
    unpinned(&mut cm, &mut jm, d);
    released_owner(&mut cm, d);
    let (q, r) = j
        .allocate_u64_progression(0, u64::MAX, u64::MAX, &NO)
        .unwrap();
    let d = check_u(&q, r, 0, 0, id(2, 2));
    assert_eq!(d, 0);
    allocated(&mut cm, &mut jm, 0, d, false);
    assert!(q.is_empty());
    drop(q);
    unpinned(&mut cm, &mut jm, d);
    released_owner(&mut cm, d);
    drop(dup);
    assert_job(&j, &jm);
    drop(u);
    unpinned(&mut cm, &mut jm, a);
    drop(shared);
    released_owner(&mut cm, a);
    drop(f);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
#[test]
fn public_u64_f64_ingress_external_data_and_paid_failure() {
    let l = limits(1 << 20, 1 << 20, 1 << 20, 0, 1);
    let (c, mut cm) = start(l, slots(1, 2, 1, 2));
    let j = ok(c.open_job(l, &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    let external = [u64::MAX, 0, 7, 1 << 63, 42];
    let (u, r) = j.import_u64(&external, &NO).unwrap();
    assert_eq!(r.payload_bytes, 40);
    let a = check_u(&u, r.allocation, 5, 10, id(0, 1));
    allocated(&mut cm, &mut jm, 10, a, false);
    pay_payload(&mut cm, &mut jm, 40);
    assert_eq!(u.as_slice(), external);
    assert_ne!(u.as_slice().as_ptr(), external.as_ptr());
    let raw = [
        0x8000000000000000,
        1,
        0x7fefffffffffffff,
        0x3ff4000000000000,
    ];
    let values = raw.map(f64::from_bits);
    let (f, r) = j.import_f64(&values, &NO).unwrap();
    assert_eq!(r.payload_bytes, 32);
    let b = check_f(&f, r.allocation, 4, 12, id(1, 1));
    allocated(&mut cm, &mut jm, 12, b, false);
    pay_payload(&mut cm, &mut jm, 32);
    assert_eq!(
        f.as_slice().iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        raw
    );
    assert_ne!(f.as_slice().as_ptr(), values.as_ptr());
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    drop(f);
    unpinned(&mut cm, &mut jm, b);
    released_owner(&mut cm, b);
    drop(u);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    let mut input = vec![1.25; 513];
    input[257] = f64::from_bits(0x7ff8000000000042);
    let e = match j.import_f64(&input, &NO) {
        Err(F64ErrorV1::Input(e)) => e,
        _ => panic!("expected source nonfinite"),
    };
    let a = e.actual_capacity_bytes.unwrap();
    assert!(a >= 4104);
    assert_eq!(a % 8, 0);
    assert_eq!(
        e,
        F64InputErrorV1 {
            operand: F64InputOperandV1::Source,
            code: F64InputCodeV1::NonFinite,
            need: None,
            cap: None,
            index: Some(257),
            raw_word: Some(0x7ff8000000000042),
            requested_bytes: 4104,
            actual_capacity_bytes: Some(a)
        }
    );
    cm.allocator_attempts += 1;
    cm.allocator_returns += 1;
    cm.accepted_allocations += 1;
    cm.peak_resident_bytes = cm.peak_resident_bytes.max(a);
    jm.peak_resident_bytes = jm.peak_resident_bytes.max(a);
    cm.work_spent += 1536;
    jm.work_spent += 1536;
    pay_payload(&mut cm, &mut jm, 4096);
    assert_eq!(input[257].to_bits(), 0x7ff8000000000042);
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    let (z, r) = j.import_u64(&[], &NO).unwrap();
    assert_eq!(r.payload_bytes, 0);
    let a = check_u(&z, r.allocation, 0, 0, id(0, 3));
    allocated(&mut cm, &mut jm, 0, a, false);
    drop(z);
    unpinned(&mut cm, &mut jm, a);
    released_owner(&mut cm, a);
    assert_job(&j, &jm);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}

#[test]
fn public_ingress_work_payload_preflight_order() {
    let l = limits(1024, 10, 64, 0, 2);
    let (c, mut cm) = start(l, slots(2, 2, 1, 2));
    let j = ok(c.open_job(limits(1024, 5, 16, 0, 1), &NO));
    opened(&mut cm, 1);
    let mut jm = model_job();
    bad(
        j.import_u64(&[1; 6], &NO),
        U64ErrorV1::Ledger(req(
            bound(Code::WorkLimit, Dim::WorkCredits, Layer::Context, 12, 10),
            6,
        )),
    );
    bad(
        j.import_u64(&[1; 3], &NO),
        U64ErrorV1::Ledger(req(
            bound(Code::WorkLimit, Dim::WorkCredits, Layer::Job, 6, 5),
            3,
        )),
    );
    // Satisfy work floor with one element, but only 7 payload credits remain.
    ok(j.debit_payload(9, &NO));
    pay_payload(&mut cm, &mut jm, 9);
    bad(
        j.import_u64(&[1], &NO),
        U64ErrorV1::Ledger(req(
            bound(Code::PayloadLimit, Dim::PayloadBytes, Layer::Job, 17, 16),
            1,
        )),
    );
    assert_state(&c, &cm);
    assert_job(&j, &jm);
    let j2 = ok(c.open_job(limits(1024, 5, 64, 0, 1), &NO));
    opened(&mut cm, 1);
    let mut jm2 = model_job();
    ok(j2.debit_payload(48, &NO));
    pay_payload(&mut cm, &mut jm2, 48);
    bad(
        j2.import_u64(&[1], &NO),
        U64ErrorV1::Ledger(req(
            bound(
                Code::PayloadLimit,
                Dim::PayloadBytes,
                Layer::Context,
                65,
                64,
            ),
            1,
        )),
    );
    bad(
        j2.import_f64(&[f64::NAN], &YES),
        F64ErrorV1::Ledger(req(plain(Code::Cancelled), 1)),
    );
    assert_state(&c, &cm);
    assert_job(&j2, &jm2);
    drop(j2);
    closed(&mut cm, 1);
    drop(j);
    closed(&mut cm, 1);
    assert_state(&c, &cm);
}
