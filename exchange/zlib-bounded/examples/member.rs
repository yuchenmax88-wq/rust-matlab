//! Research probe for frozen independent bytes; no publication or format parser.
use ruat_zlib_bounded::{Batch, Policy};
use std::{
    io::{self, Read, Write},
    process::ExitCode,
};
fn main() -> ExitCode {
    let mut b = Vec::new();
    if io::stdin()
        .take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut b)
        .is_err()
    {
        return ExitCode::from(2);
    }
    let mut batch = Batch::new(Policy::narrow()).unwrap();
    let result = batch.decode(&b);
    let l = batch.ledger();
    eprintln!(
        "accepted={} attempts={} packed={} decoded={} consumed={} produced={} reserved={} calls={} work={} peak={} failed={}",
        l.accepted_members,
        l.attempts,
        l.packed_bytes,
        l.decoded_bytes,
        l.consumed_bytes,
        l.produced_bytes,
        l.reserved_bytes,
        l.calls,
        l.work,
        l.peak_buffers,
        l.failed
    );
    match result {
        Ok(v) => {
            if io::stdout().write_all(&v).is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
        Err(e) => {
            eprintln!("{e:?}");
            ExitCode::from(2)
        }
    }
}
