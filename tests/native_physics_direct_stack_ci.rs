#![cfg(feature = "runtime-scalable-value-experimental")]
// External public API direct-stack regression, independently authored RC ramp.
use ruat::{
    native_physics::*,
    resource_context_v1::{ResourceLimitsV1, ledger_v1::*},
};
use std::{
    cell::Cell,
    io::{self, Write},
    path::PathBuf,
    process::Command,
    rc::Rc,
    sync::atomic::AtomicBool,
    thread,
};
const BINARY: &[u8] = &[
    78, 86, 77, 78, 65, 48, 48, 49, 1, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0,
    0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0,
    0, 0, 0, 240, 63, 0, 0, 0, 0, 0, 0, 240, 63, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 192, 88,
    64, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 24, 64, 0, 0, 0, 0, 0, 0,
    240, 63, 0, 0, 0, 0, 0, 0, 28, 64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 63, 0, 0, 0,
    0, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 4, 64, 0, 0, 0, 0, 0, 0, 16, 64, 0, 0, 0, 0, 0, 0, 22, 64, 0,
    0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1,
    0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
const TEXT: &[u8] = &[
    78, 86, 77, 78, 65, 84, 69, 88, 84, 49, 32, 49, 32, 51, 32, 52, 32, 49, 32, 50, 32, 54, 32, 50,
    13, 10, 91, 116, 111, 112, 111, 108, 111, 103, 121, 93, 13, 10, 82, 32, 48, 32, 103, 110, 100,
    35, 32, 114, 101, 115, 105, 115, 116, 111, 114, 32, 99, 111, 109, 109, 101, 110, 116, 13, 10,
    67, 32, 48, 32, 103, 110, 100, 13, 10, 73, 32, 103, 110, 100, 32, 48, 13, 10, 91, 112, 97, 114,
    97, 109, 101, 116, 101, 114, 115, 93, 13, 10, 48, 32, 49, 48, 48, 48, 32, 109, 206, 169, 13,
    10, 49, 32, 49, 48, 48, 48, 48, 48, 48, 32, 206, 188, 70, 32, 48, 32, 86, 13, 10, 50, 32, 57,
    57, 48, 48, 48, 32, 109, 65, 13, 10, 91, 100, 114, 105, 118, 101, 110, 93, 13, 10, 50, 13, 10,
    91, 107, 110, 111, 116, 115, 93, 13, 10, 48, 32, 115, 13, 10, 54, 48, 48, 48, 32, 109, 115, 13,
    10, 91, 97, 109, 112, 108, 105, 116, 117, 100, 101, 115, 93, 13, 10, 49, 32, 65, 13, 10, 55,
    48, 48, 48, 48, 48, 48, 32, 194, 181, 65, 13, 10, 91, 116, 97, 114, 103, 101, 116, 115, 93, 13,
    10, 48, 32, 115, 13, 10, 49, 32, 115, 13, 10, 50, 32, 115, 13, 10, 50, 53, 48, 48, 32, 109,
    115, 13, 10, 52, 32, 115, 13, 10, 53, 46, 53, 32, 115, 13, 10, 91, 109, 101, 116, 104, 111,
    100, 115, 93, 13, 10, 73, 110, 105, 116, 105, 97, 108, 32, 66, 69, 32, 66, 68, 70, 50, 32, 66,
    68, 70, 50, 32, 66, 69, 32, 66, 68, 70, 50, 13, 10, 91, 103, 117, 101, 115, 115, 93, 13, 10,
    48, 32, 86, 13, 10, 48, 32, 65, 13, 10, 91, 101, 110, 100, 93,
];
const CHILD: &str = "NV_N2D3A_DIRECT_STACK_CHILD";
struct Sink {
    raw: Vec<u8>,
    calls: Rc<Cell<usize>>,
    caller: thread::ThreadId,
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        assert_eq!(self.caller, thread::current().id());
        self.calls.set(self.calls.get() + 1);
        self.raw.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        assert_eq!(self.caller, thread::current().id());
        Ok(())
    }
}
fn options() -> NativePhysicsOptionsV1 {
    NativePhysicsOptionsV1 {
        limits: ResourceLimitsV1 {
            resident_bytes: 134217728,
            work_credits: 1000000000,
            payload_bytes: 33554432,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            pins: 128,
            reservations: 48,
            metadata_bytes: 1000000,
        },
        observe: 0,
        input_bytes: 65536,
        response_bytes: 1048576,
    }
}
#[inline(never)]
fn verify(path: PathBuf, text: bool) {
    let cancel = AtomicBool::new(false);
    let mut sink = Sink {
        raw: Vec::new(),
        calls: Rc::new(Cell::new(0)),
        caller: thread::current().id(),
    };
    let r = if text {
        run_native_physics_text_v1(&path, options(), &mut sink, &cancel)
    } else {
        run_native_physics_v1(&path, options(), &mut sink, &cancel)
    };
    let r = match &r {
        Ok(r) => r,
        Err(e) => panic!(
            "native direct failed: {:?} {:?}, accepted {}",
            e.stage, e.cause, e.accepted_prefix
        ),
    };
    assert_eq!(
        (r.accepted_prefix, r.emitted_prefix, r.response_bytes),
        (6, 6, sink.raw.len() as u64)
    );
    assert_eq!(
        r.job.payload_spent,
        sink.raw.len() as u64 + if text { TEXT.len() } else { BINARY.len() } as u64
    );
    assert!(sink.calls.get() >= 8);
    let content = std::str::from_utf8(&sink.raw).unwrap();
    let rows: Vec<_> = content.lines().collect();
    assert_eq!(rows.len(), 8);
    for (line, want) in rows[1..7].iter().zip([0., 1., 2., 2.5, 4., 5.5]) {
        assert!(line.contains("\"kind\":\"accepted\""));
        let value = line
            .split_once("\"value\":")
            .unwrap()
            .1
            .split(',')
            .next()
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert!((value - want).abs() <= 64. * f64::EPSILON * want.abs().max(1.));
    }
    assert!(rows[7].contains("\"kind\":\"end\""));
    std::fs::remove_file(path).unwrap();
}
#[test]
fn direct_stack_child() {
    let Ok(fmt) = std::env::var(CHILD) else {
        return;
    };
    let text = fmt == "text";
    assert!(text || fmt == "binary");
    let path =
        std::env::temp_dir().join(format!("nv-n2d3a-direct-{}-{fmt}.deck", std::process::id()));
    std::fs::write(&path, if text { TEXT } else { BINARY }).unwrap();
    let requested = if cfg!(debug_assertions) {
        2 * 1024 * 1024
    } else {
        1024 * 1024
    };
    thread::Builder::new()
        .stack_size(requested)
        .spawn(move || verify(path, text))
        .unwrap()
        .join()
        .unwrap();
}
#[test]
fn public_native_physics_direct_stack_smoke() {
    if std::env::var_os(CHILD).is_some() {
        return;
    }
    for fmt in ["binary", "text"] {
        let result = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "direct_stack_child", "--nocapture"])
            .env(CHILD, fmt)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{fmt} direct stack child failed: {} {} {}",
            result.status,
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
}
