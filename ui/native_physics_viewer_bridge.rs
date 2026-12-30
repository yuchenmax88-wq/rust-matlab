//! Standalone recorded-result WASM bridge. No solve or legacy workspace exports.
use ruat::{native_physics_preview::*, native_physics_series::NativePhysicsSeriesUnitV1};
use std::cell::RefCell;

struct Viewer {
    chunk: [u8; NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1],
    preview: Option<NativePhysicsPreviewV1>,
}
thread_local! {
    static VIEWER: RefCell<Viewer> = const { RefCell::new(Viewer {
        chunk: [0; NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1],
        preview: None,
    }) };
}
fn status(p: &NativePhysicsPreviewV1) -> u32 {
    p.status() as u32
}
fn invalid() -> u32 {
    NativePhysicsPreviewStatusV1::Invalid as u32
}
fn unit(u: NativePhysicsSeriesUnitV1) -> u64 {
    match u {
        NativePhysicsSeriesUnitV1::Volt => 0,
        NativePhysicsSeriesUnitV1::Ampere => 1,
    }
}

// SAFETY: unique prefixed symbols, same standalone cdylib boundary as the
// existing offline bridge. No raw pointer is dereferenced by Rust.
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_chunk_capacity() -> u32 {
    NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 as u32
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_input_ptr() -> u32 {
    VIEWER.with_borrow_mut(|v| v.chunk.as_mut_ptr() as usize as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_reset(
    index: u64,
    point_budget: u32,
    file_bytes: u64,
    input_cap: u64,
    viewport_bytes: u64,
) -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.preview = None;
        let p = NativePhysicsPreviewV1::new(NativePhysicsPreviewOptionsV1 {
            index,
            point_budget,
            file_bytes,
            input_bytes: input_cap,
            viewport_bytes,
        });
        let result = status(&p);
        v.preview = Some(p);
        result
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_feed(len: u32) -> u32 {
    VIEWER.with_borrow_mut(|v| {
        let Viewer { chunk, preview } = v;
        let Some(p) = preview.as_mut() else {
            return invalid();
        };
        if u64::from(len) > NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 as u64 {
            return p.refuse_oversized_chunk(len) as u32;
        }
        p.feed(&chunk[..len as usize]) as u32
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_finish() -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.preview
            .as_mut()
            .map_or_else(invalid, |p| p.finish() as u32)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_cancel() -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.preview
            .as_mut()
            .map_or_else(invalid, |p| p.cancel() as u32)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_status() -> u32 {
    VIEWER.with_borrow(|v| v.preview.as_ref().map_or_else(invalid, status))
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_error_code() -> u32 {
    VIEWER.with_borrow(|v| {
        v.preview.as_ref().map_or(
            NativePhysicsPreviewErrorCodeV1::InvalidOptions as u32,
            |p| p.error().map_or(0, |e| e.code as u32),
        )
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_error_offset() -> u64 {
    VIEWER.with_borrow(|v| {
        v.preview
            .as_ref()
            .and_then(NativePhysicsPreviewV1::error)
            .map_or(0, |e| e.offset)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_header_present() -> u32 {
    VIEWER.with_borrow(|v| {
        u32::from(
            v.preview
                .as_ref()
                .and_then(NativePhysicsPreviewV1::header)
                .is_some(),
        )
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_header_field(field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.preview
            .as_ref()
            .and_then(NativePhysicsPreviewV1::header)
            .map_or(0, |h| match field {
                0 => h.nodes,
                1 => h.unknowns,
                2 => h.targets,
                3 => h.observe_start,
                4 => h.observe_count,
                5 => h.index,
                6 => unit(h.unit),
                _ => 0,
            })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_progress_field(field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.preview.as_ref().map_or(0, |p| {
            let r = p.progress();
            match field {
                0 => r.received_bytes,
                1 => r.processed_bytes,
                2 => r.committed_bytes,
                3 => r.frames,
                4 => r.complete_prefix,
                5 => u64::from(r.retained_points),
                6 => r.capacity_bytes,
                7 => u64::from(r.bins),
                8 => r.mode as u64,
                _ => 0,
            }
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_point_count() -> u32 {
    VIEWER.with_borrow(|v| {
        v.preview
            .as_ref()
            .map_or(0, |p| p.progress().retained_points)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_point_field(slot: u32, field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.preview
            .as_ref()
            .and_then(|p| p.point(slot))
            .map_or(0, |p| match field {
                0 => p.ordinal,
                1 => p.time_bits,
                2 => p.index,
                3 => unit(p.unit),
                4 => p.value_bits,
                _ => 0,
            })
    })
}
