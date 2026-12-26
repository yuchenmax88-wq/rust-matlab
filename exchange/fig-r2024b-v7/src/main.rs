#![forbid(unsafe_code)]
use ruat_fig_r2024b_v7::{MAX_INPUT_BYTES, WINDOWS_V7_PROFILE};
use std::{
    fmt::Write as _,
    io::{self, Read, Write as _},
    process::ExitCode,
};
fn run() -> Result<String, &'static str> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args != ["project-xy", "--profile", WINDOWS_V7_PROFILE, "--stdin"] {
        return Err(
            "usage: ruat-fig-r2024b-v7 project-xy --profile r2024b-windows-v7-passive-v1 --stdin < FILE.fig",
        );
    }
    let mut input = Vec::new();
    io::stdin()
        .lock()
        .take((MAX_INPUT_BYTES + 1) as u64)
        .read_to_end(&mut input)
        .map_err(|_| "input-io")?;
    if input.len() > MAX_INPUT_BYTES {
        return Err("input-size");
    }
    render_v7(&input)
}
fn main() -> ExitCode {
    match run() {
        Ok(s) => {
            if io::stdout().lock().write_all(s.as_bytes()).is_ok() {
                ExitCode::SUCCESS
            } else {
                eprintln!("P_FIG: output-io");
                ExitCode::from(2)
            }
        }
        Err(code) => {
            eprintln!("P_FIG: {code}");
            ExitCode::from(2)
        }
    }
}
fn render_v7(input: &[u8]) -> Result<String, &'static str> {
    use ruat_fig_r2024b_v7::{WINDOWS_V7_PROFILE, project_v7_xy};
    let v = project_v7_xy(input).map_err(|e| e.0)?;
    let mut out = format!(
        r#"{{"schema":"ruat.fig.xy.v7.bits/1","profile":"{}","source_sha256":"{}","source_execution":false,"rendering":false,"members":["#,
        WINDOWS_V7_PROFILE, v.source_sha256
    );
    for (i, m) in v.members.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write!(out,r#"{{"member":{},"tag_offset":{},"packed_bytes":[{},{}],"packed_sha256":"{}","expanded_bytes":{},"expanded_sha256":"{}"}}"#,i+1,m.tag_offset,m.packed.start,m.packed.end,m.packed_sha256,m.expanded_bytes,m.expanded_sha256).map_err(|_|"format")?;
    }
    let [x, y] = v.decoded_spans;
    write!(
        out,
        r#"],"data_member":{},"x_decoded_bytes":[{},{}],"y_decoded_bytes":[{},{}],"pairs":["#,
        v.data_member, x.start, x.end, y.start, y.end
    )
    .map_err(|_| "format")?;
    for (i, (xb, yb)) in v.pairs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write!(out, r#"["{xb:016x}","{yb:016x}"]"#).map_err(|_| "format")?;
    }
    let d = v.decompression;
    writeln!(out,r#"],"decoder":{{"accepted_members":{},"packed_bytes":{},"decoded_bytes":{},"consumed_bytes":{},"produced_bytes":{},"reserved_bytes":{},"calls":{},"logical_work":{},"peak_decoder_buffers":{}}}}}"#,d.accepted_members,d.packed_bytes,d.decoded_bytes,d.consumed_bytes,d.produced_bytes,d.reserved_bytes,d.calls,d.work,d.peak_buffers).map_err(|_|"format")?;
    Ok(out)
}
