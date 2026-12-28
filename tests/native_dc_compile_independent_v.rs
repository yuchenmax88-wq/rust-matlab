//! Native tracked unnormalized linear-DC compiler, independent exact CSC oracle.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
struct Case {
    label: &'static str,
    n: u64,
    records: &'static [u64],
    params: &'static [u64],
    unknowns: u64,
    voltage_sources: u64,
    terms: u64,
    ptr: &'static [u64],
    rows: &'static [u64],
    values: &'static [u64],
    rhs: &'static [u64],
}
const CASES: &[Case] = include!("fixtures/native-dc-compile-v2/table.rs");
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 256 << 20,
        work_credits: 2_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn context() -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 16,
            reservations: 8,
            pins: 24,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap()
}
fn words(xs: &[f64]) -> Vec<u64> {
    xs.iter().map(|v| v.to_bits()).collect()
}
fn check_receipt(
    r: NativeDcCompileReceiptV2,
    n: u64,
    d: u64,
    devices: u64,
    v: u64,
    t: u64,
    m: u64,
) {
    assert_eq!(
        (
            r.nodes,
            r.unknowns,
            r.devices,
            r.voltage_sources,
            r.terms,
            r.nnz
        ),
        (n, d, devices, v, t, m)
    );
    assert_eq!(r.lengths, [d, d, t, d + 1, m, m, d]);
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        r.requested_bytes,
        [
            u128::from(d) * 32,
            u128::from(d) * 8,
            u128::from(t) * 56,
            u128::from(d + 1) * 8,
            u128::from(m) * 8,
            u128::from(m) * 8,
            u128::from(d) * 8
        ]
    );
    for (&a, &b) in r.actual_capacity_bytes.iter().zip(r.requested_bytes.iter()) {
        assert!(u128::from(a) >= b);
    }
    assert_eq!(
        r.work.prepaid,
        r.work.authorized + u128::from(r.work.unused)
    );
    assert!(r.work.unused <= 4095);
}
#[test]
fn independent_exact_csc_stamp() {
    for c in CASES {
        let ctx = context();
        let j = ctx.open_job(limits(), &NO).unwrap();
        let (t, _) = j.import_u64(c.records, &NO).unwrap();
        let data = c
            .params
            .iter()
            .copied()
            .map(f64::from_bits)
            .collect::<Vec<_>>();
        let (p, _) = j.import_f64(&data, &NO).unwrap();
        let b = ctx.snapshot().unwrap();
        let a = j
            .compile_linear_dc_v2(c.n, &t, &p, &NO)
            .unwrap_or_else(|e| panic!("{} {e:?}", c.label));
        let r = a.receipt();
        check_receipt(
            r,
            c.n,
            c.unknowns,
            c.params.len() as u64,
            c.voltage_sources,
            c.terms,
            c.values.len() as u64,
        );
        assert_eq!(r.source_owner_ids, [t.owner_id(), p.owner_id()]);
        assert_eq!(a.source_records().owner_id(), t.owner_id());
        assert_eq!(a.source_parameters().owner_id(), p.owner_id());
        let v = a.canonical_csc(&NO).unwrap();
        assert_eq!(v.col_ptr(), c.ptr);
        assert_eq!(v.row_idx(), c.rows);
        assert_eq!(words(v.values()), c.values);
        assert_eq!(words(a.rhs().as_slice()), c.rhs);
        assert_eq!(a.rhs().owner_id(), r.owner_ids[3]);
        let after = ctx.snapshot().unwrap();
        assert_eq!(
            after.committed_bytes,
            b.committed_bytes + r.actual_capacity_bytes[3..].iter().sum::<u64>()
        );
        assert_eq!(after.live_owners, b.live_owners + 4);
        assert_eq!(after.live_pin_slots, b.live_pin_slots + 4);
        println!(
            "DC_COMPILE {} n={} unknowns={} terms={} nnz={} work={}",
            c.label,
            c.n,
            c.unknowns,
            c.terms,
            c.values.len(),
            r.work.authorized
        );
        drop(a);
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, b.committed_bytes);
        assert_eq!(after.live_owners, b.live_owners);
        assert_eq!(after.live_pin_slots, b.live_pin_slots);
        assert_eq!(t.as_slice(), c.records);
        assert_eq!(words(p.as_slice()), c.params);
        drop(t);
        drop(p);
        drop(j);
        assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    }
}
#[test]
fn invalid_dynamic_topology() {
    const S: u64 = u64::MAX;
    let ctx = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    for (n, records, params, operand, code, index, raw, need, cap) in [
        (
            0,
            &[0, 0, 1, S, S][..],
            &[1.][..],
            "Nodes",
            "Shape",
            None,
            None,
            Some(1),
            Some(0),
        ),
        (
            1,
            &[][..],
            &[][..],
            "Parameters",
            "Shape",
            None,
            None,
            Some(1),
            Some(0),
        ),
        (
            1,
            &[0, 0, 1, S][..],
            &[1.][..],
            "Topology",
            "Shape",
            None,
            None,
            Some(5),
            Some(4),
        ),
        (
            1,
            &[4, 0, 1, S, S][..],
            &[1.][..],
            "Record",
            "Kind",
            Some(0),
            Some(4),
            None,
            None,
        ),
        (
            1,
            &[0, 2, 1, S, S][..],
            &[1.][..],
            "Record",
            "Port",
            Some(0),
            Some(2),
            Some(2),
            Some(1),
        ),
        (
            1,
            &[0, 0, 0, S, S][..],
            &[1.][..],
            "Record",
            "Port",
            Some(0),
            Some(0),
            None,
            None,
        ),
        (
            1,
            &[0, 0, 1, 0, S][..],
            &[1.][..],
            "Record",
            "Sense",
            Some(0),
            Some(0),
            None,
            None,
        ),
        (
            1,
            &[3, 0, 1, 2, 0][..],
            &[1.][..],
            "Record",
            "Sense",
            Some(0),
            Some(2),
            Some(2),
            Some(1),
        ),
        (
            1,
            &[3, 0, 1, 0, 0][..],
            &[1.][..],
            "Record",
            "Sense",
            Some(0),
            Some(0),
            None,
            None,
        ),
        (
            1,
            &[0, 0, 1, S, S][..],
            &[0.][..],
            "Parameters",
            "NonPositiveResistance",
            Some(0),
            Some(0),
            None,
            None,
        ),
        (
            1,
            &[0, 0, 1, S, S][..],
            &[-1.][..],
            "Parameters",
            "NonPositiveResistance",
            Some(0),
            Some((-1f64).to_bits()),
            None,
            None,
        ),
    ] {
        let (t, _) = j.import_u64(records, &NO).unwrap();
        let (p, _) = j.import_f64(params, &NO).unwrap();
        let before = ctx.snapshot().unwrap();
        match j.compile_linear_dc_v2(n, &t, &p, &NO) {
            Err(NativeDcCompileErrorV2::Input {
                operand: o,
                code: c,
                index: i,
                raw_word: r,
                need: a,
                cap: b,
                ..
            }) => {
                assert_eq!(format!("{o:?}"), operand);
                assert_eq!(format!("{c:?}"), code);
                assert_eq!((i, r, a, b), (index, raw, need, cap));
            }
            Err(e) => panic!("{e:?}"),
            Ok(_) => panic!("invalid topology accepted"),
        }
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.live_owners, before.live_owners);
        assert_eq!(after.live_pin_slots, before.live_pin_slots);
        assert_eq!(after.allocator_attempts, before.allocator_attempts);
    }
    let (t, _) = j.import_u64(&[0, 0, 1, S, S], &NO).unwrap();
    let (p, _) = j.import_f64(&[1.], &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    match j.compile_linear_dc_v2(1, &t, &p, &YES) {
        Err(NativeDcCompileErrorV2::Ledger { stage, error, .. }) => {
            assert_eq!(format!("{stage:?}"), "Entry");
            assert_eq!(error.code, ResourceLedgerCodeV1::Cancelled);
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("cancelled compile accepted"),
    }
    assert_eq!(ctx.snapshot().unwrap(), before);
}
#[test]
#[ignore = "supervised actual 100k+ generic equation compilation, not solve"]
fn actual_dynamic_band_100003() {
    const S: u64 = u64::MAX;
    let n = 100_003u64;
    let count = 3 * n - 1;
    let mut records = Vec::with_capacity((5 * count) as usize);
    let mut params = Vec::with_capacity(count as usize);
    let mut add = |rec: [u64; 5], x: f64| {
        records.extend(rec);
        params.push(x);
    };
    for i in 0..n {
        add([0, i, n, S, S], 1.);
    }
    for i in 0..n - 1 {
        add([0, i, i + 1, S, S], 2.);
    }
    for i in 0..n {
        add([2, n, i, S, S], if i % 2 == 0 { 1. } else { -2. });
    }
    let ctx = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let (t, _) = j.import_u64(&records, &NO).unwrap();
    let (p, _) = j.import_f64(&params, &NO).unwrap();
    drop(records);
    drop(params);
    let before = ctx.snapshot().unwrap();
    let start = std::time::Instant::now();
    let a = j.compile_linear_dc_v2(n, &t, &p, &NO).unwrap();
    let ms = start.elapsed().as_millis();
    let r = a.receipt();
    check_receipt(r, n, n, count, 0, 5 * n - 4, 3 * n - 2);
    let v = a.canonical_csc(&NO).unwrap();
    let mut slot = 0usize;
    for c in 0..n {
        assert_eq!(v.col_ptr()[c as usize], slot as u64);
        if c > 0 {
            assert_eq!((v.row_idx()[slot], v.values()[slot]), (c - 1, -0.5));
            slot += 1;
        }
        assert_eq!(
            (v.row_idx()[slot], v.values()[slot]),
            (c, if c == 0 || c + 1 == n { 1.5 } else { 2. })
        );
        slot += 1;
        if c + 1 < n {
            assert_eq!((v.row_idx()[slot], v.values()[slot]), (c + 1, -0.5));
            slot += 1;
        }
        assert_eq!(
            a.rhs().as_slice()[c as usize],
            if c % 2 == 0 { 1. } else { -2. }
        );
    }
    assert_eq!(v.col_ptr()[n as usize], slot as u64);
    let after = ctx.snapshot().unwrap();
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + r.actual_capacity_bytes[3..].iter().sum::<u64>()
    );
    println!(
        "DC_COMPILE_LARGE n={n} devices={count} terms={} nnz={} actual_role_bytes={:?} peak={} retained={} work_auth={} work_prepaid={} ms={ms}",
        r.terms,
        r.nnz,
        r.actual_capacity_bytes,
        after.peak_resident_bytes,
        after.committed_bytes,
        r.work.authorized,
        r.work.prepaid
    );
    drop(a);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
    drop(t);
    drop(p);
    drop(j);
    assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
}
