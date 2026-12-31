// Independent actual undriven native accepted histories: one physical audit,
// genuine current predictor, no synthetic history or solver shortcut.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
fn rec(k: u64, f: u64, t: u64) -> [u64; 5] {
    [k, f, t, u64::MAX, u64::MAX]
}
fn gmres(large: bool) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: if large { 32 } else { 4 },
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn policy() -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement,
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
fn context() -> (
    ResourceContextV1,
    NativeMnaTransientPermitV1,
    ResourceLimitsV1,
) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 1 << 30,
        work_credits: 100_000_000_000,
        payload_bytes: 512 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let (ctx, p) = create_native_mna_transient_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap();
    (ctx, p, limits)
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 256. * f64::EPSILON * b.abs(),
        "{a:?} expected {b:?}"
    );
}
fn check(
    a: &NativeMnaPhysicalAuditReceiptV1,
    tariff: u64,
    nodes: u64,
    devices: u64,
    controls: u64,
    w: [f64; 4],
) {
    let p = a.physical;
    assert_eq!(
        a.work.authorized,
        u128::from((16 + tariff) * devices + 3 * nodes + 16 * controls + 1)
    );
    assert_eq!(
        a.work.actions,
        u128::from(2 * devices + controls + 2 * nodes.div_ceil(256) + nodes + 1)
    );
    near(p.source_delivered_w, w[0]);
    near(p.resistor_absorbed_w, w[1]);
    near(p.capacitor_absorbed_w, w[2]);
    near(p.capacitor_stored_j, w[3]);
    near(p.inductor_absorbed_w, 0.);
    near(p.inductor_stored_j, 0.);
    assert!(
        p.max_kcl_relative <= 64. * f64::EPSILON
            && p.max_storage_relative <= 64. * f64::EPSILON
            && p.max_voltage_source_relative <= 64. * f64::EPSILON
    );
}
#[test]
fn undriven_real_current_predictor_constant_rail() {
    let (ctx, mut permit, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    let mut raw = Vec::new();
    raw.extend(rec(1, 1, 2));
    raw.extend(rec(0, 0, 2));
    raw.extend(rec(4, 0, 2));
    raw.extend([3, 2, 0, 1, 2]);
    let rp = job.import_u64(&raw, &NO).unwrap().0;
    let pp = job.import_f64(&[1., 1., 1., 6., 1.], &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(2, &rp, &pp, &NO).unwrap();
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let guess = job.import_f64(&[6., 1., 0., -5.], &NO).unwrap().0;
    let (initial, ir) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &guess, 0., gmres(false), policy(), &NO)
        .unwrap();
    assert_eq!(initial.as_slice(), [6., 1., 0., -5.]);
    check(&ir.physical, 256, 2, 4, 1, [6., 36., -30., 18.]);
    let (prev, be) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            initial.values(),
            &initial,
            1.,
            gmres(false),
            policy(),
            &NO,
        )
        .unwrap();
    for (&a, b) in prev.as_slice().iter().zip([3.5, 1., 0., -2.5]) {
        near(a, b)
    }
    check(&be.physical, 320, 2, 4, 1, [3.5, 12.25, -8.75, 6.125]);
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = be.physical.physical.energy else {
        panic!("BE receipt")
    };
    near(e.capacitor_change_j, -95. / 8.);
    near(e.capacitor_be_damping_j, 25. / 8.);
    let (cur, bdf) = job
        .accept_native_mna_bdf2_v1(
            &mut permit,
            &shape,
            prev.values(),
            &prev,
            &initial,
            2.,
            gmres(false),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(
        (bdf.previous_lineage_id, bdf.older_lineage_id),
        (
            prev.descriptor().lineage_id,
            initial.descriptor().lineage_id
        )
    );
    for (&a, b) in cur.as_slice().iter().zip([2., 1., 0., -1.]) {
        near(a, b)
    }
    check(&bdf.acceptance.physical, 640, 2, 4, 1, [2., 4., -2., 2.]);
    let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = bdf.acceptance.physical.physical.energy else {
        panic!("BDF2 receipt")
    };
    near(e.capacitor_change_j, -33. / 8.);
    near(e.capacitor_discrete_defect_j, 17. / 8.);
    near(e.capacitor_g_change_j, -9. / 4.);
    near(e.capacitor_g_dissipation_j, 1. / 4.);
    println!(
        "actual undriven physical states {:?} {:?} {:?}",
        initial.as_slice(),
        prev.as_slice(),
        cur.as_slice()
    );
}
#[test]
#[ignore = "explicit actual optimized 100k connected direct wide control-column scale gate"]
fn undriven_wide100k_equilibrium() {
    const N: u64 = 100_000;
    let p = N + 1;
    let d = 4 * N;
    let u = 2 * N + 2;
    let (ctx, mut permit, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    let mut raw = Vec::with_capacity((5 * d) as usize);
    let mut par = Vec::with_capacity((5 * N) as usize);
    raw.extend(rec(1, N, p));
    par.push(1.);
    for k in 0..N {
        raw.extend(rec(0, k, p));
        raw.extend(rec(4, k, p));
        raw.extend([3, p, k, N, p]);
        par.extend([1., 1., 1., 1.]);
    }
    for k in 1..N {
        raw.extend(rec(0, k - 1, k));
        par.push(1.);
    }
    let records = job.import_u64(&raw, &NO).unwrap().0;
    let parameters = job.import_f64(&par, &NO).unwrap().0;
    drop(raw);
    drop(par);
    let src = job
        .bind_native_mna_source_v1(p, &records, &parameters, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let s = shape.receipt().source;
    assert_eq!((s.nodes, s.devices, s.unknowns), (p, d, u));
    let ptr = shape.col_ptr().as_slice();
    let rows = shape.row_idx().as_slice();
    let rail = &rows[ptr[N as usize] as usize..ptr[p as usize] as usize];
    assert_eq!(rail.len(), (N + 1) as usize);
    for k in 0..N {
        assert_eq!(rail[k as usize], k)
    }
    assert_eq!(rail[N as usize], p);
    for i in 1..N as usize - 1 {
        let col = &rows[ptr[i] as usize..ptr[i + 1] as usize];
        assert!(
            col.binary_search(&((i - 1) as u64)).is_ok()
                && col.binary_search(&((i + 1) as u64)).is_ok()
        );
    }
    let mut x = vec![0.; u as usize];
    x[..p as usize].fill(1.);
    let guess = job.import_f64(&x, &NO).unwrap().0;
    let (mut older, ir) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &guess, 0., gmres(true), policy(), &NO)
        .unwrap();
    assert_eq!(older.as_slice(), x.as_slice());
    check(
        &ir.physical,
        256,
        p,
        d,
        N,
        [N as f64, N as f64, 0., N as f64 / 2.],
    );
    let (mut prev, be) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            older.values(),
            &older,
            0.5,
            gmres(true),
            policy(),
            &NO,
        )
        .unwrap();
    assert_eq!(prev.as_slice(), x.as_slice());
    check(
        &be.physical,
        320,
        p,
        d,
        N,
        [N as f64, N as f64, 0., N as f64 / 2.],
    );
    for (k, t) in [(2, 1.), (3, 1.5), (4, 2.)] {
        let next = if k == 3 {
            let (c, r) = job
                .accept_native_mna_be_v1(
                    &mut permit,
                    &shape,
                    prev.values(),
                    &prev,
                    t,
                    gmres(true),
                    policy(),
                    &NO,
                )
                .unwrap();
            check(
                &r.physical,
                320,
                p,
                d,
                N,
                [N as f64, N as f64, 0., N as f64 / 2.],
            );
            c
        } else {
            let (c, r) = job
                .accept_native_mna_bdf2_v1(
                    &mut permit,
                    &shape,
                    prev.values(),
                    &prev,
                    &older,
                    t,
                    gmres(true),
                    policy(),
                    &NO,
                )
                .unwrap();
            check(
                &r.acceptance.physical,
                640,
                p,
                d,
                N,
                [N as f64, N as f64, 0., N as f64 / 2.],
            );
            c
        };
        assert_eq!(next.as_slice(), x.as_slice());
        assert_eq!(next.descriptor().lineage_id, k + 1);
        older = prev;
        prev = next;
    }
    println!(
        "actual connected wide rail column {} contacts, nodes {p}, devices {d}, unknowns {u}, all {} genuine accepted scalar values over 5 states, work {:?}",
        rail.len(),
        5 * u,
        job.snapshot().unwrap().work_spent
    );
    drop(prev);
    drop(older);
    drop(guess);
    drop(shape);
    drop(parameters);
    drop(records);
    let ss = ctx.snapshot().unwrap();
    assert_eq!(
        (
            ss.live_owners,
            ss.live_pin_slots,
            ss.live_reservations,
            ss.committed_bytes,
            ss.pending_bytes
        ),
        (0, 0, 0, 0, 0)
    );
}
