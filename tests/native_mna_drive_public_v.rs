//! Public immutable authored V/I exact-knot provider. No interpolation,
//! physical solve, time acceptance, or performance claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

fn context() -> (ResourceContextV1, ResourceLimitsV1) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 800_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 64,
            reservations: 32,
            pins: 64,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap();
    (ctx, limits)
}
fn record(tag: u64, from: u64, to: u64) -> [u64; 5] {
    [tag, from, to, u64::MAX, u64::MAX]
}
fn no_change(before: ResourceContextSnapshotV1, after: ResourceContextSnapshotV1, paid: u128) {
    assert_eq!(after.work_spent - before.work_spent, paid);
    assert_eq!(after.committed_bytes, before.committed_bytes);
    assert_eq!(after.pending_bytes, before.pending_bytes);
    assert_eq!(after.peak_resident_bytes, before.peak_resident_bytes);
    assert_eq!(after.payload_spent, before.payload_spent);
    assert_eq!(after.live_owners, before.live_owners);
    assert_eq!(after.live_pin_slots, before.live_pin_slots);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(after.allocator_attempts, before.allocator_attempts);
    assert_eq!(after.allocator_returns, before.allocator_returns);
    assert_eq!(after.accepted_allocations, before.accepted_allocations);
    assert_eq!(after.health, before.health);
}
fn fixed64(w: WorkPrepayReceiptV1) {
    assert_eq!(
        (
            w.prepaid,
            w.authorized,
            w.unused,
            w.actions,
            w.refills,
            w.barriers
        ),
        (64, 64, 0, 1, 1, 1)
    );
}
fn check_bind(
    job: &JobBudgetV1,
    ctx: &ResourceContextV1,
    program: &NativeMnaDriveProgramV1<'_, '_>,
    r: NativeMnaDriveBindReceiptV1,
    before: ResourceContextSnapshotV1,
    job_before: ResourceJobSnapshotV1,
) {
    let d = r.descriptor;
    assert_eq!(d, program.descriptor());
    assert_eq!(d.schema_version, 1);
    fixed64(r.metadata_work);
    let total =
        16 * u128::from(d.source_count) + 8 * u128::from(d.knot_count) + u128::from(d.value_count);
    assert_eq!(r.scan_work.authorized, total);
    assert_eq!(r.scan_work.prepaid, total);
    assert_eq!(r.scan_work.unused, 0);
    assert_eq!(
        r.scan_work.actions,
        u128::from(d.source_count + d.knot_count + d.value_count.div_ceil(256))
    );
    assert_eq!(r.scan_work.barriers, 2);
    no_change(before, ctx.snapshot().unwrap(), 64 + r.scan_work.prepaid);
    let now = job.snapshot().unwrap();
    assert_eq!(now.pinned_bytes, job_before.pinned_bytes);
    assert_eq!(now.distinct_pins, job_before.distinct_pins);
    assert_eq!(
        now.work_spent - job_before.work_spent,
        64 + r.scan_work.prepaid
    );
}
fn check_sample(
    ctx: &ResourceContextV1,
    program: &NativeMnaDriveProgramV1<'_, '_>,
    sample: &NativeMnaDriveSampleV1<'_, '_, '_>,
    r: NativeMnaDriveSampleReceiptV1,
    before: ResourceContextSnapshotV1,
    expected_index: u64,
    visits: u128,
) {
    let d = sample.descriptor();
    assert_eq!(d, r.descriptor);
    assert_eq!(d.program, program.descriptor());
    assert_eq!(d.knot_index, expected_index);
    assert_eq!(d.row_start, expected_index * d.program.source_count);
    assert_eq!(d.row_len, d.program.source_count);
    assert_eq!(
        d.knot_time_bits,
        program.times()[expected_index as usize].to_bits()
    );
    let start = d.row_start as usize;
    let end = start + d.row_len as usize;
    let expected = &program.values()[start..end];
    assert_eq!(sample.values().as_ptr(), expected.as_ptr());
    assert_eq!(sample.values().len(), expected.len());
    for (a, b) in sample.values().iter().zip(expected) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
    assert_eq!(
        sample.record_ordinals().as_ptr(),
        program.record_ordinals().as_ptr()
    );
    fixed64(r.time_validation);
    assert_eq!(r.lookup_work.authorized, 8 * visits + 16);
    assert_eq!(r.lookup_work.actions, visits + 1);
    assert_eq!(r.lookup_work.barriers, 1);
    assert_eq!(
        r.lookup_work.prepaid,
        r.lookup_work.authorized + u128::from(r.lookup_work.unused)
    );
    no_change(before, ctx.snapshot().unwrap(), 64 + r.lookup_work.prepaid);
}
fn no_resident(ctx: &ResourceContextV1) {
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
}

#[test]
fn public_drive_mixed_nonuniform_exact_and_typed_miss() {
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Nonadjacent selected authored ideal V and I, with an unselected
    // resistor between them. Data authority does not solve this network.
    let mut raw = Vec::new();
    raw.extend(record(1, 0, 2));
    raw.extend(record(0, 0, 1));
    raw.extend(record(2, 2, 1));
    let (records, _) = job.import_u64(&raw, &NO).unwrap();
    let (params, _) = job.import_f64(&[1., 2., 3.], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(2, &records, &params, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let (ordinals, _) = job.import_u64(&[0, 2], &NO).unwrap();
    let (times, _) = job.import_f64(&[-2.5, -0., 1.75, 9.], &NO).unwrap();
    let (values, _) = job
        .import_f64(&[-1., 2., -0., -3., 4., 5., 6., -7.], &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let jbefore = job.snapshot().unwrap();
    let (program, r) = job
        .bind_native_mna_drive_program_v1(&structure, &ordinals, &times, &values, &NO)
        .unwrap();
    check_bind(&job, &ctx, &program, r, before, jbefore);
    let s = structure.receipt();
    let d = program.descriptor();
    assert_eq!(d.source, s.source);
    assert_eq!(d.structure_owner_ids, s.owner_ids);
    assert_eq!(d.branch_kind_owner_id, s.branch_kind_owner_id);
    assert_eq!(
        d.drive_owner_ids,
        [ordinals.owner_id(), times.owner_id(), values.owner_id()]
    );
    assert_eq!((d.source_count, d.knot_count, d.value_count), (2, 4, 8));
    assert_eq!(
        d.drive_capacity_bytes,
        [
            ordinals.capacity_bytes(),
            times.capacity_bytes(),
            values.capacity_bytes()
        ]
    );
    let base_bytes = records.capacity_bytes()
        + params.capacity_bytes()
        + structure.col_ptr().capacity_bytes()
        + structure.row_idx().capacity_bytes()
        + structure.branch_kinds().unwrap().capacity_bytes();
    assert_eq!(
        d.distinct_input_bytes,
        u128::from(
            base_bytes
                + ordinals.capacity_bytes()
                + times.capacity_bytes()
                + values.capacity_bytes()
        )
    );
    assert_eq!(
        program.record_ordinals().as_ptr(),
        ordinals.as_slice().as_ptr()
    );
    assert_eq!(program.times().as_ptr(), times.as_slice().as_ptr());
    assert_eq!(program.values().as_ptr(), values.as_slice().as_ptr());

    let before = ctx.snapshot().unwrap();
    // k=4 visits 2 then 1; +/-0 compare equal while both words survive.
    let (sample, r) = job
        .sample_native_mna_drive_program_v1(&program, 0., &NO)
        .unwrap();
    check_sample(&ctx, &program, &sample, r, before, 1, 2);
    assert_eq!(sample.descriptor().target_time_bits, 0);
    assert_eq!(sample.descriptor().knot_time_bits, (-0_f64).to_bits());
    assert_eq!(sample.values()[0].to_bits(), (-0_f64).to_bits());
    assert_eq!(sample.values()[1], -3.);
    let before = ctx.snapshot().unwrap();
    let (sample, r) = job
        .sample_native_mna_drive_program_v1(&program, 1.75, &NO)
        .unwrap();
    check_sample(&ctx, &program, &sample, r, before, 2, 1);
    assert_eq!(sample.values(), &[4., 5.]);

    let before = ctx.snapshot().unwrap();
    let error = job
        .sample_native_mna_drive_program_v1(&program, 0.5, &NO)
        .unwrap_err();
    assert_eq!(error.stage, NativeMnaDriveStageV1::Lookup);
    assert_eq!(
        error.cause,
        NativeMnaDriveCauseV1::Input {
            operand: NativeMnaDriveOperandV1::TargetTime,
            code: NativeMnaDriveCodeV1::NoKnot,
            index: None,
            raw_word: Some(0.5f64.to_bits()),
        }
    );
    fixed64(error.completed.time_validation.unwrap());
    let w = error.active_work.unwrap();
    assert_eq!((w.authorized, w.actions, w.barriers), (16, 2, 0));
    no_change(before, ctx.snapshot().unwrap(), 64 + w.prepaid);

    // A genuine resistor ordinal is invalid even with a shape-correct
    // clock/table alias. Refuse only after the paid actual tag read.
    let (r_ord, _) = job.import_u64(&[1], &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    let error = job
        .bind_native_mna_drive_program_v1(&structure, &r_ord, &times, &times, &NO)
        .unwrap_err();
    assert_eq!(error.stage, NativeMnaDriveStageV1::Ordinals);
    assert_eq!(
        error.cause,
        NativeMnaDriveCauseV1::Input {
            operand: NativeMnaDriveOperandV1::Ordinals,
            code: NativeMnaDriveCodeV1::UnsupportedDevice,
            index: Some(0),
            raw_word: Some(0),
        }
    );
    fixed64(error.completed.metadata_work.unwrap());
    let w = error.active_work.unwrap();
    assert_eq!((w.authorized, w.actions, w.barriers), (16, 1, 1));
    no_change(before, ctx.snapshot().unwrap(), 64 + w.prepaid);
    // Valid independent current source, same genuine actual owner for
    // clock and values. Count capacities once and borrow the same row.
    let (i_ord, _) = job.import_u64(&[2], &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    let jbefore = job.snapshot().unwrap();
    let (alias, r) = job
        .bind_native_mna_drive_program_v1(&structure, &i_ord, &times, &times, &NO)
        .unwrap();
    check_bind(&job, &ctx, &alias, r, before, jbefore);
    assert_eq!(
        alias.descriptor().distinct_input_bytes,
        u128::from(base_bytes + i_ord.capacity_bytes() + times.capacity_bytes())
    );
    assert_eq!(
        alias.descriptor().drive_owner_ids[1],
        alias.descriptor().drive_owner_ids[2]
    );
    let before = ctx.snapshot().unwrap();
    let (row, r) = job
        .sample_native_mna_drive_program_v1(&alias, 0., &NO)
        .unwrap();
    check_sample(&ctx, &alias, &row, r, before, 1, 2);
    assert_eq!(row.values()[0].to_bits(), (-0_f64).to_bits());
    drop(i_ord);
    drop(r_ord);
    drop(values);
    drop(times);
    drop(ordinals);
    drop(structure);
    drop(params);
    drop(records);
    no_resident(&ctx);
}

#[test]
#[ignore = "explicit 100k authored source and 300k-value zero-copy drive gate; run with --ignored"]
fn public_drive_100k_sources_three_knots() {
    const N: u64 = 100_000;
    let (ctx, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Each node has a real independent current source and resistor.
    // The selected source ordinals are actual authored odd positions;
    // unlisted resistors remain ordinary structure/base parameters.
    let mut raw = Vec::with_capacity((10 * N) as usize);
    let mut params = Vec::with_capacity((2 * N) as usize);
    let mut ord = Vec::with_capacity(N as usize);
    for i in 0..N {
        raw.extend(record(0, i, N));
        raw.extend(record(2, N, i));
        params.extend([1., 0.]);
        ord.push(2 * i + 1);
    }
    let (records, _) = job.import_u64(&raw, &NO).unwrap();
    let (parameters, _) = job.import_f64(&params, &NO).unwrap();
    let (ordinals, _) = job.import_u64(&ord, &NO).unwrap();
    drop(raw);
    drop(params);
    drop(ord);
    let source = job
        .bind_native_mna_source_v1(N, &records, &parameters, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    assert_eq!(
        (
            structure.receipt().source.nodes,
            structure.receipt().source.devices,
            structure.receipt().structural_nnz
        ),
        (N, 2 * N, N)
    );
    let (times, _) = job.import_f64(&[-1.25, 0.5, 3.75], &NO).unwrap();
    let mut table = Vec::with_capacity((3 * N) as usize);
    for row in 0..3 {
        for i in 0..N {
            table.push(match row {
                0 => -(i as f64),
                1 => i as f64 * 0.5,
                _ => (i + 1) as f64,
            });
        }
    }
    let (values, _) = job.import_f64(&table, &NO).unwrap();
    drop(table);
    let before = ctx.snapshot().unwrap();
    let jbefore = job.snapshot().unwrap();
    let (program, r) = job
        .bind_native_mna_drive_program_v1(&structure, &ordinals, &times, &values, &NO)
        .unwrap();
    check_bind(&job, &ctx, &program, r, before, jbefore);
    let d = program.descriptor();
    assert_eq!((d.source_count, d.knot_count, d.value_count), (N, 3, 3 * N));
    let total_bytes = records.capacity_bytes()
        + parameters.capacity_bytes()
        + structure.col_ptr().capacity_bytes()
        + structure.row_idx().capacity_bytes()
        + ordinals.capacity_bytes()
        + times.capacity_bytes()
        + values.capacity_bytes();
    assert_eq!(d.distinct_input_bytes, u128::from(total_bytes));
    for (i, &ord) in program.record_ordinals().iter().enumerate() {
        assert_eq!(ord, 2 * i as u64 + 1);
    }
    let before = ctx.snapshot().unwrap();
    let (sample, r) = job
        .sample_native_mna_drive_program_v1(&program, 3.75, &NO)
        .unwrap();
    check_sample(&ctx, &program, &sample, r, before, 2, 2);
    assert_eq!(sample.descriptor().row_start, 2 * N);
    assert_eq!(
        sample.values().as_ptr(),
        values.as_slice()[2 * N as usize..].as_ptr()
    );
    for (i, &v) in sample.values().iter().enumerate() {
        assert_eq!(v, (i + 1) as f64);
    }
    println!(
        "Authored drive exact knot: selected={N}, values={}, row_start={}, actual borrowed row, descriptor owner IDs verified; no integration/performance claim",
        d.value_count,
        sample.descriptor().row_start
    );
    drop(values);
    drop(times);
    drop(ordinals);
    drop(structure);
    drop(parameters);
    drop(records);
    no_resident(&ctx);
}
