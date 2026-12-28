//! Run with: cargo run --example native_dense_bridge --features runtime-foundation-experimental,runtime-scalable-value-experimental
#[cfg(all(
    feature = "runtime-foundation-experimental",
    feature = "runtime-scalable-value-experimental"
))]
#[allow(clippy::result_large_err)] // fixed native diagnostics, no heap allocation
fn main() -> Result<(), ruat::runtime_experimental::host::native_dense_v1::NativeDenseErrorV1> {
    use ruat::resource_context_v1::ledger_v1::{LedgerSlotsV1, create_resource_context_v1};
    use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
    use ruat::runtime_experimental::host::native_dense_v1::{
        NativeDenseErrorV1, NativeDenseHandleV1,
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let limits = ResourceLimitsV1 {
        resident_bytes: 8 * 1024 * 1024,
        work_credits: 4_000_000,
        payload_bytes: 4 * 1024 * 1024,
        disk_bytes: 0,
        workers: 1,
    };
    let context = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 4,
            reservations: 4,
            pins: 4,
            metadata_bytes: 65536,
        },
        &cancel,
    )
    .map_err(NativeDenseErrorV1::Ledger)?;
    let job = context
        .open_job(limits, &cancel)
        .map_err(NativeDenseErrorV1::Ledger)?;
    let input = (0..200_002)
        .map(|i| (i % 257) as f64 - 128.0)
        .collect::<Vec<_>>();
    let (source, ingress) = job
        .import_f64(&input, &cancel)
        .map_err(NativeDenseErrorV1::Arithmetic)?;
    drop(input);
    let value = NativeDenseHandleV1::from_pinned([100_001, 2], &source)?;
    let reshaped = value.reshape([2, 100_001])?;
    assert!(value.same_backing(&reshaped));
    drop(source);
    let (scaled, receipt) = reshaped.scale(&job, -2.0, &cancel)?;
    let pinned = scaled.pin(&job, &cancel)?;
    let checksum: f64 = pinned.as_f64().iter().sum();
    println!(
        "shape={:?} logical={} shared_reshape=true result_checksum={} ingress_payload={} scale_work={} actual_owner_bytes={} context_peak={}",
        scaled.descriptor().shape,
        scaled.descriptor().logical_elements,
        checksum,
        ingress.payload_bytes,
        receipt.work_credits,
        receipt.actual_capacity_bytes,
        context
            .snapshot()
            .map_err(NativeDenseErrorV1::Ledger)?
            .peak_resident_bytes
    );
    Ok(())
}
#[cfg(not(all(
    feature = "runtime-foundation-experimental",
    feature = "runtime-scalable-value-experimental"
)))]
fn main() {
    eprintln!("enable runtime-foundation-experimental and runtime-scalable-value-experimental");
}
