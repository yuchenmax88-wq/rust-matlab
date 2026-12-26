#![forbid(unsafe_code)]
// Same audited atomic no-replace writer as existing RUAT exchange adapter.
#[allow(dead_code, reason = "Existing writer's read helper unused here")]
#[path = "../../../src/engineering_project/storage.rs"]
mod storage;
use ruat::{Result, Workspace, exchange::mat5::typed::TypedMat5, report::quote};
use ruat_mat7_exact::{Decoded, MAX_BYTES, MixedDecoded, decode, decode_mixed, encode};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::Read,
    path::Path,
    process::ExitCode,
};
const USAGE: &str = "P_MAT7_USAGE ruat-mat7-exact inspect INPUT.mat | import INPUT.mat NEW.ruws [NAME ...] | export INPUT.ruws NEW.mat [NAME ...]";
fn checked_path<'a>(arg: &'a OsString, extension: &str) -> Result<&'a Path> {
    let p = Path::new(arg);
    if p.extension().is_none_or(|x| x != extension) {
        return Err(USAGE.into());
    }
    Ok(p)
}
fn acquire(p: &Path, limit: usize) -> Result<Vec<u8>> {
    if !fs::symlink_metadata(p)
        .map_err(|_| "P_MAT7_IO source metadata")?
        .is_file()
    {
        return Err("P_MAT7_IO expected regular non-symlink source".into());
    }
    let mut f = File::open(p).map_err(|_| "P_MAT7_IO open source")?;
    let m = f.metadata().map_err(|_| "P_MAT7_IO source metadata")?;
    let stamp = m.modified().map_err(|_| "P_MAT7_IO source stamp")?;
    let n = usize::try_from(m.len()).map_err(|_| "P_MAT7_LIMIT source length")?;
    if !m.is_file() || n == 0 || n > limit {
        return Err("P_MAT7_LIMIT empty/oversized source".into());
    }
    let mut b = Vec::new();
    b.try_reserve_exact(n)
        .map_err(|_| "P_MAT7_LIMIT input allocation")?;
    if b.capacity() != n {
        return Err("P_MAT7_LIMIT input capacity".into());
    }
    b.resize(n, 0);
    f.read_exact(&mut b)
        .map_err(|_| "P_MAT7_IO truncated source")?;
    if f.read(&mut [0; 1])
        .map_err(|_| "P_MAT7_IO source recheck")?
        != 0
    {
        return Err("P_MAT7_IO source length changed".into());
    }
    let a = f.metadata().map_err(|_| "P_MAT7_IO source recheck")?;
    if a.len() != m.len() || a.modified().ok() != Some(stamp) {
        return Err("P_MAT7_IO source changed".into());
    }
    Ok(b)
}
fn info(d: &Decoded) -> String {
    let vars=d.mat.variables.iter().map(|v|format!(r#"{{"name":{},"rows":{},"cols":{},"class":"mxDOUBLE","kind":"{}","real_storage":{},"imaginary_storage":{},"clear_offset":{}}}"#,quote(&v.name),v.rows,v.cols,if v.imaginary_storage.is_some(){"complex"}else{"real"},quote(v.real_storage),v.imaginary_storage.map_or_else(||"null".into(),quote),v.byte_offset)).collect::<Vec<_>>().join(",");
    let members=d.members.iter().map(|m|format!(r#"{{"wire_header":{},"packed_offset":{},"packed":{},"expanded":{},"packed_sha256":{},"expanded_sha256":{},"calls":{},"work":{}}}"#,m.header,m.packed_offset,m.packed,m.expanded,quote(&m.packed_sha256),quote(&m.expanded_sha256),m.calls,m.work)).collect::<Vec<_>>().join(",");
    let l = &d.inflater;
    format!(
        concat!(
            r#""source_sha256":{},"clear_sha256":{},"source_bytes":{},"clear_bytes":{},"clear_capacity":{},"endian":{},"components":{},"members":[{}],"variables":[{}],"#,
            r#""ledger":{{"accepted_members":{},"attempts":{},"packed_bytes":{},"decoded_bytes":{},"consumed_bytes":{},"produced_bytes":{},"reserved_bytes":{},"calls":{},"work":{},"peak_buffers":{},"failed":{}}},"#,
            r#""adapter_prepaid_work":{},"total_prepaid_work":{},"transport_peak_bound":{},"codec_peak_bound":{},"scope":"unpadded zlib Level5 dense exact-mxDOUBLE 2D, one matrix per member","source_execution":false,"identity_authenticated":false"#
        ),
        quote(&d.source_sha256),
        quote(&d.clear_sha256),
        d.source_bytes,
        d.clear_bytes,
        d.clear_capacity,
        quote(d.source_endian),
        d.mat.components,
        members,
        vars,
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
        l.failed,
        d.adapter_prepaid_work,
        d.total_prepaid_work,
        d.transport_peak_bound,
        d.codec_peak_bound
    )
}
fn info_mixed(d: &MixedDecoded) -> String {
    let vars=d.mat.variables.iter().map(|v|format!(r#"{{"name":{},"rows":{},"cols":{},"class":"mxDOUBLE","kind":"{}","real_storage":{},"imaginary_storage":{},"clear_offset":{}}}"#,quote(&v.name),v.rows,v.cols,if v.imaginary_storage.is_some(){"complex"}else{"real"},quote(v.real_storage),v.imaginary_storage.map_or_else(||"null".into(),quote),v.byte_offset)).collect::<Vec<_>>().join(",");
    let members=d.members.iter().map(|m|format!(r#"{{"kind":{},"wire_offset":{},"wire_bytes":{},"wire_sha256":{},"packed_offset":{},"packed_bytes":{},"clear_offset":{},"clear_bytes":{},"clear_sha256":{},"calls":{},"work":{}}}"#,quote(m.kind),m.wire_offset,m.wire_bytes,quote(&m.wire_sha256),m.packed_offset.map_or_else(||"null".into(),|v|v.to_string()),m.packed_bytes.map_or_else(||"null".into(),|v|v.to_string()),m.clear_offset,m.clear_bytes,quote(&m.clear_sha256),m.calls,m.work)).collect::<Vec<_>>().join(",");
    let l = &d.inflater;
    format!(
        concat!(
            r#""source_sha256":{},"clear_sha256":{},"source_bytes":{},"clear_bytes":{},"clear_capacity":{},"endian":{},"components":{},"direct_members":{},"direct_bytes":{},"compressed_members":{},"members":[{}],"variables":[{}],"#,
            r#""ledger":{{"accepted_members":{},"attempts":{},"packed_bytes":{},"decoded_bytes":{},"consumed_bytes":{},"produced_bytes":{},"reserved_bytes":{},"calls":{},"work":{},"peak_buffers":{},"failed":{}}},"#,
            r#""adapter_prepaid_work":{},"total_prepaid_work":{},"transport_peak_bound":{},"codec_peak_bound":{},"scope":"mixed regular matrix and unpadded zlib Level5 dense exact-mxDOUBLE 2D","source_execution":false,"identity_authenticated":false"#
        ),
        quote(&d.source_sha256),
        quote(&d.clear_sha256),
        d.source_bytes,
        d.clear_bytes,
        d.clear_capacity,
        quote(d.source_endian),
        d.mat.components,
        d.direct_members,
        d.direct_bytes,
        d.compressed_members,
        members,
        vars,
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
        l.failed,
        d.adapter_prepaid_work,
        d.total_prepaid_work,
        d.transport_peak_bound,
        d.codec_peak_bound
    )
}
fn info_typed(d: &TypedMat5<'_>) -> String {
    let vars=d.variables().iter().map(|v|format!(
        r#"{{"name":{},"rows":{},"cols":{},"class":{},"storage":{},"logical":{},"width":{},"wire_offset":{},"wire_bytes":{},"plane_offset":{},"plane_bytes":{},"wire_sha256":{},"plane_sha256":{}}}"#,
        quote(&v.name),v.rows,v.cols,quote(v.class),quote(v.storage),v.logical,v.width,v.wire.start,v.wire.len(),v.plane.start,v.plane.len(),quote(&v.wire_sha256),quote(&v.plane_sha256)
    )).collect::<Vec<_>>().join(",");
    format!(
        r#""source_sha256":{},"source_bytes":{},"endian":{},"components":{},"variables":[{}],"scope":"regular uncompressed real dense rank2 canonical typed Level5 file-to-file only","native_conversion":false,"source_execution":false,"identity_authenticated":false"#,
        quote(d.source_sha256()),
        d.source_bytes(),
        quote(d.source_endian().label()),
        d.components(),
        vars
    )
}
fn execute(args: &[OsString]) -> Result<String> {
    match args {
        [cmd,src] if cmd=="inspect-typed"=>{
            let b=acquire(checked_path(src,"mat")?,MAX_BYTES)?;
            let d=TypedMat5::decode(&b)?;
            Ok(format!(r#"{{"schema":"ruat-mat5-typed-experimental/1","status":"ok","operation":"inspect",{}}}"#,info_typed(&d)))
        }
        [cmd,src,dst,names @ ..] if cmd=="extract-typed"=>{
            if names.len()>128{return Err("P_MAT5_TYPED_SELECTION too many selectors".into());}
            let src=checked_path(src,"mat")?;
            let dst=checked_path(dst,"mat")?;
            let names=names.iter().map(|v|v.to_str().ok_or_else(||"P_MAT5_TYPED_SELECTION invalid selector UTF-8".to_owned())).collect::<Result<Vec<_>>>()?;
            let b=acquire(src,MAX_BYTES)?;
            let d=TypedMat5::decode(&b)?;
            let x=d.extract(&names)?;
            let selected=x.selection.selected.iter().map(|s|quote(s)).collect::<Vec<_>>().join(",");
            let excluded=x.selection.excluded.iter().map(|s|quote(s)).collect::<Vec<_>>().join(",");
            let reply=format!(r#"{{"schema":"ruat-mat5-typed-experimental/1","status":"ok","operation":"extract",{},"target_sha256":{},"target_bytes":{},"target_endian":{},"selected":[{}],"excluded":[{}]}}"#,info_typed(&d),quote(&x.target_sha256),x.bytes.len(),quote(d.source_endian().label()),selected,excluded);
            storage::save_new(dst,&x.bytes).map_err(|e|format!("P_MAT5_TYPED_DEST {e}"))?;
            Ok(reply)
        }
        [cmd,..] if cmd=="inspect-typed"||cmd=="extract-typed" => Err("P_MAT5_TYPED_USAGE inspect-typed INPUT.mat | extract-typed INPUT.mat NEW.mat [NAME ...]".into()),
        [cmd,src] if cmd == "inspect-mixed" => {
            let b=acquire(checked_path(src,"mat")?,MAX_BYTES)?;
            let d=decode_mixed(&b)?;
            Ok(format!(r#"{{"schema":"ruat-mat7-mixed-experimental/1","status":"ok","operation":"inspect",{}}}"#,info_mixed(&d)))
        }
        [cmd,src,dst,names @ ..] if cmd == "import-mixed" => {
            if names.len()>128 { return Err("P_MAT7_SELECTION too many selectors".into()); }
            let src=checked_path(src,"mat")?;
            let dst=checked_path(dst,"ruws")?;
            let names=names.iter().map(|v|v.to_str().ok_or_else(||"P_MAT7_SELECTION invalid selector UTF-8".to_owned())).collect::<Result<Vec<_>>>()?;
            let b=acquire(src,MAX_BYTES)?;
            let d=decode_mixed(&b)?;
            drop(b);
            let p=d.import(&names)?;
            let metadata=info_mixed(&d);
            let scalar_bytes=d.mat.components*8;
            drop(d);
            let text=p.workspace.encode();
            if text.len()>Workspace::FILE_LIMIT || text.capacity()>2*Workspace::FILE_LIMIT {
                return Err("P_MAT7_LIMIT native workspace encoding".into());
            }
            let format=text.lines().next().ok_or("P_MAT7_WORKSPACE version")?;
            let selected=p.selection.selected.iter().map(|s|quote(s)).collect::<Vec<_>>().join(",");
            let excluded=p.selection.excluded.iter().map(|s|quote(s)).collect::<Vec<_>>().join(",");
            let workspace_peak_bound=2*scalar_bytes+text.capacity()+128*1024;
            let reply=format!(r#"{{"schema":"ruat-mat7-mixed-experimental/1","status":"ok","operation":"import",{},"workspace_format":{},"workspace_bytes":{},"workspace_capacity":{},"workspace_peak_bound":{},"selected":[{}],"excluded":[{}]}}"#,
                metadata,quote(format),text.len(),text.capacity(),workspace_peak_bound,selected,excluded);
            storage::save_new(dst,text.as_bytes()).map_err(|e|format!("P_MAT7_DEST {e}"))?;
            Ok(reply)
        }
        [cmd,..] if cmd == "inspect-mixed" || cmd == "import-mixed" => Err("P_MAT7_MIXED_USAGE inspect-mixed INPUT.mat | import-mixed INPUT.mat NEW.ruws [NAME ...]".into()),
        [cmd, src] if cmd == "inspect" => {
            let b = acquire(checked_path(src, "mat")?, MAX_BYTES)?;
            let d = decode(&b)?;
            Ok(format!(
                r#"{{"schema":"ruat-mat7-exact/1","status":"ok","operation":"inspect",{}}}"#,
                info(&d)
            ))
        }
        [cmd, src, dst, names @ ..] if cmd == "import" => {
            if names.len() > 128 {
                return Err("P_MAT7_SELECTION too many selectors".into());
            }
            let src = checked_path(src, "mat")?;
            let dst = checked_path(dst, "ruws")?;
            let names = names
                .iter()
                .map(|v| {
                    v.to_str()
                        .ok_or_else(|| "P_MAT7_SELECTION invalid selector UTF-8".to_owned())
                })
                .collect::<Result<Vec<_>>>()?;
            let b = acquire(src, MAX_BYTES)?;
            let d = decode(&b)?;
            drop(b);
            let p = d.import(&names)?;
            let metadata = info(&d);
            let scalar_bytes = d.mat.components * 8;
            drop(d);
            let text = p.workspace.encode();
            if text.len() > Workspace::FILE_LIMIT || text.capacity() > 2 * Workspace::FILE_LIMIT {
                return Err("P_MAT7_LIMIT native workspace encoding".into());
            }
            let format = text.lines().next().ok_or("P_MAT7_WORKSPACE version")?;
            let selected = p
                .selection
                .selected
                .iter()
                .map(|s| quote(s))
                .collect::<Vec<_>>()
                .join(",");
            let excluded = p
                .selection
                .excluded
                .iter()
                .map(|s| quote(s))
                .collect::<Vec<_>>()
                .join(",");
            let workspace_peak_bound = 2 * scalar_bytes + text.capacity() + 128 * 1024;
            // Validate the final output encoding and metadata before any publication.
            let reply = format!(
                r#"{{"schema":"ruat-mat7-exact/1","status":"ok","operation":"import",{},"workspace_format":{},"workspace_bytes":{},"workspace_capacity":{},"workspace_peak_bound":{},"selected":[{}],"excluded":[{}]}}"#,
                metadata,
                quote(format),
                text.len(),
                text.capacity(),
                workspace_peak_bound,
                selected,
                excluded
            );
            storage::save_new(dst, text.as_bytes()).map_err(|e| format!("P_MAT7_DEST {e}"))?;
            Ok(reply)
        }
        [cmd, src, dst, names @ ..] if cmd == "export" => {
            if names.len() > 128 {
                return Err("P_MAT7_SELECTION too many selectors".into());
            }
            let src = checked_path(src, "ruws")?;
            let dst = checked_path(dst, "mat")?;
            let names = names
                .iter()
                .map(|v| {
                    v.to_str()
                        .ok_or_else(|| "P_MAT7_SELECTION invalid selector UTF-8".to_owned())
                })
                .collect::<Result<Vec<_>>>()?;
            let b = acquire(src, Workspace::FILE_LIMIT)?;
            let text =
                std::str::from_utf8(&b).map_err(|_| "P_MAT7_WORKSPACE expected UTF-8 workspace")?;
            let ws = Workspace::parse(text).map_err(|e| format!("P_MAT7_WORKSPACE {e}"))?;
            drop(b);
            let output = encode(&ws, &names)?;
            let selected = output
                .selection
                .selected
                .iter()
                .map(|s| quote(s))
                .collect::<Vec<_>>()
                .join(",");
            let excluded = output
                .selection
                .excluded
                .iter()
                .map(|s| quote(s))
                .collect::<Vec<_>>()
                .join(",");
            // Complete the verified report before atomic new-only publication.
            let reply = format!(
                concat!(
                    r#"{{"schema":"ruat-mat7-exact/1","status":"ok","operation":"export","endian":"little","transport":"stored-deflate","target_class":"mxDOUBLE","mat_sha256":{},"clear_sha256":{},"bytes":{},"history_entries_omitted":{},"selected":[{}],"excluded":[{}],"writer_prepaid_work":{},"verification_prepaid_work":{},"total_prepaid_work":{},"source_execution":false,"identity_authenticated":false}}"#
                ),
                quote(&output.mat_sha256),
                quote(&output.clear_sha256),
                output.bytes.len(),
                output.history_entries_omitted,
                selected,
                excluded,
                output.writer_prepaid_work,
                output.verification_prepaid_work,
                output.total_prepaid_work
            );
            storage::save_new(dst, &output.bytes).map_err(|e| format!("P_MAT7_DEST {e}"))?;
            Ok(reply)
        }
        _ => Err(USAGE.into()),
    }
}
fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let typed = args
        .first()
        .is_some_and(|cmd| cmd == "inspect-typed" || cmd == "extract-typed");
    let mixed = args
        .first()
        .is_some_and(|cmd| cmd == "inspect-mixed" || cmd == "import-mixed");
    match execute(&args) {
        Ok(v) => {
            println!("{v}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!(
                r#"{{"schema":"{}","status":"error","message":{}}}"#,
                if typed {
                    "ruat-mat5-typed-experimental/1"
                } else if mixed {
                    "ruat-mat7-mixed-experimental/1"
                } else {
                    "ruat-mat7-exact/1"
                },
                quote(&e)
            );
            ExitCode::from(2)
        }
    }
}
