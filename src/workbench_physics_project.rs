use ruat::engineering_project::mixed_workspace::{
    CANONICAL_MIXED_HEADER, CANONICAL_MIXED_LIMIT, MIXED_HEADER, MixedWorkspace,
};
use ruat::engineering_project::sampled_feedback::result::{self, ResultProject};
use ruat::{
    Result,
    engineering_project::native_physics::{
        BIND_LIMIT, LIMIT, LOCK_LIMIT, NativePhysicsProject as P,
    },
    physics::{
        PHYSICS_LIMIT, PHYSICS_V3_AUDIT_LIMIT, PHYSICS_V3_RECEIPT_LIMIT, PHYSICS_V3_RESULT_LIMIT,
        check_canonical_result_pin,
    },
};
use std::{ffi::OsString, fs, io::ErrorKind, path::Path};
fn input(p: &OsString, cap: usize) -> Result<String> {
    let m = fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() == 0 || m.len() > cap as u64 {
        return Err("expected bounded, ordinary native input".into());
    }
    super::storage::read(Path::new(p), cap)
}
fn save_new(p: &OsString, b: &str) -> Result<u8> {
    match fs::symlink_metadata(p) {
        Ok(_) => return Err("destination exists; not replaced".into()),
        Err(e) if e.kind() == ErrorKind::NotFound => (),
        Err(e) => return Err(e.to_string()),
    }
    super::save_new(Path::new(p), b.as_bytes())?;
    Ok(0)
}
pub(super) fn execute(action: &str, args: &[OsString]) -> Result<u8> {
    use result::comparison;
    use ruat::engineering_project::sampled_feedback::{
        ClosedProject, LIMIT as CLOSED_LIMIT, SMALL,
    };
    let text = |a: &OsString| a.clone().into_string().map_err(|_| "C20_PIN non-UTF-8");
    match (action, args) {
        ("physical-project-feedback-extract", [file, role, out, rid, tail @ ..])
            if tail.len() <= 1 =>
        {
            let role = role
                .to_str()
                .filter(|s| s.len() <= 32)
                .ok_or("C21_ROLE invalid role")?;
            let rid = rid.to_str().ok_or("C19_PIN invalid expected identity")?;
            let bytes = input(
                file,
                if tail.is_empty() {
                    result::RESULT_LIMIT
                } else {
                    comparison::CHECK_LIMIT
                },
            )?;
            let (value, code) = match tail {
                [] => ResultProject::recover_source(&bytes, rid, role)?,
                [reference] => comparison::recover(
                    &bytes,
                    rid,
                    reference
                        .to_str()
                        .ok_or("C20_REFERENCE_PIN invalid expected reference")?,
                    role,
                )?,
                _ => unreachable!(),
            };
            save_new(out, value)?;
            return Ok(code);
        }
        ("physical-project-feedback-compare", [res, rid, reference, rpin, dest]) => {
            let r = input(res, result::RESULT_LIMIT)?;
            let f = input(reference, comparison::REFERENCE_LIMIT)?;
            let (bytes, verdict) = comparison::create(&r, &text(rid)?, &f, &text(rpin)?)?;
            save_new(dest, &bytes)?;
            return Ok(verdict);
        }
        ("physical-project-feedback-comparison-report", [res, rid, rpin])
        | ("physical-project-feedback-comparison-waves", [res, rid, rpin, _]) => {
            let raw = input(res, comparison::CHECK_LIMIT)?;
            let v = comparison::reopen(&raw, &text(rid)?, &text(rpin)?)?;
            if let Some(o) = args.get(3) {
                save_new(o, &v.waves.csv())?;
            } else {
                println!("{}", v.report);
            }
            return Ok(v.exit);
        }
        ("physical-project-feedback-pack", [plant, graph, bindings, out]) => {
            let (p, g, b) = (
                input(plant, LIMIT)?,
                input(graph, SMALL)?,
                input(bindings, SMALL)?,
            );
            return save_new(out, &ClosedProject::pack(&p, &g, &b)?.encode());
        }
        (
            "physical-project-feedback-seal" | "physical-project-feedback-capture",
            [source, view, out],
        ) => {
            let s = input(source, CLOSED_LIMIT)?;
            let v = input(view, SMALL)?;
            let bytes = if action.ends_with("-seal") {
                result::seal(&s, &v)?
            } else {
                result::capture(&s, &v)?
            };
            save_new(out, &bytes)?;
            return Ok(3);
        }
        ("physical-project-feedback-id", [file])
        | ("physical-project-feedback-check-pin", [file, _]) => {
            let bytes = input(file, result::RESULT_LIMIT)?;
            let p = ResultProject::open(&bytes)?;
            if let Some(pin) = args.get(1) {
                p.require_pin(pin.to_str().ok_or("C19_PIN not UTF-8")?)?;
            }
            let id = p.content_id()?;
            let (r, _) = p.recheck()?;
            println!(
                r#"{{"schema":"ruat-content-id/1","identity":"{id}","algorithm":"SHA-256","matches_supplied_pin":{},"author_authenticated":false,"numerical_status":"unchecked"}}"#,
                args.len() == 2
            );
            return Ok(r.exit());
        }
        ("physical-project-feedback-report", [file, pin @ ..]) if pin.len() <= 1 => {
            let s = input(file, result::RESULT_LIMIT)?;
            let p = ResultProject::open(&s)?;
            if let Some(x) = pin.first() {
                p.require_pin(x.to_str().ok_or("C19_PIN not UTF-8")?)?;
            }
            let (report, _) = p.recheck()?;
            println!("{}", report.json());
            return Ok(report.exit());
        }
        (
            "physical-project-feedback-workspace" | "physical-project-feedback-waves",
            [file, out, pin @ ..],
        ) if pin.len() <= 1 => {
            let s = input(file, result::RESULT_LIMIT)?;
            let p = ResultProject::open(&s)?;
            if let Some(x) = pin.first() {
                p.require_pin(x.to_str().ok_or("C19_PIN not UTF-8")?)?;
            }
            let (report, snap) = p.recheck()?;
            if action.ends_with("-workspace") {
                save_new(out, snap)?;
            } else {
                save_new(out, &report.waves.csv())?;
            }
            return Ok(report.exit());
        }
        ("physical-project-feedback-run", [file]) => {
            let p = input(file, CLOSED_LIMIT)?;
            let csv = ClosedProject::open(&p)?.run()?;
            print!("{csv}");
            return Ok(3);
        }
        (name, _) if name.starts_with("physical-project-feedback-") => {
            return Err(
                "C7_ARGS expected feedback-pack, run, capture, report, workspace or waves (see workbench help)"
                    .into(),
            );
        }
        _ => (),
    }
    if let ("physical-project-pack-mixed-v3", [db, deck, map, out]) = (action, args) {
        let (db, deck, map) = (
            input(db, LOCK_LIMIT)?,
            input(deck, PHYSICS_LIMIT)?,
            input(map, BIND_LIMIT)?,
        );
        return save_new(
            out,
            &MixedWorkspace::pack_canonical(&db, &deck, &map)?.encode(),
        );
    }
    if let ("physical-project-migrate-v3", [old, out]) = (action, args) {
        let raw = input(old, LIMIT)?;
        return save_new(out, &MixedWorkspace::migrate_canonical(&raw)?);
    }
    if let ("physical-project-result-check", [dir, pin]) = (action, args) {
        let root = Path::new(dir);
        let directory = fs::symlink_metadata(root).map_err(|e| e.to_string())?;
        if !directory.is_dir() || directory.file_type().is_symlink() {
            return Err("P_RESULT_ID ordinary results directory required".into());
        }
        let bytes = |name, cap| input(&root.join(name).into_os_string(), cap);
        let result = bytes("result.json", PHYSICS_V3_RESULT_LIMIT)?;
        let audit = bytes("audit.csv", PHYSICS_V3_AUDIT_LIMIT)?;
        let wave = bytes("waveforms.csv", ruat::limits::WAVE_BYTES)?;
        let receipt = bytes("receipt.json", PHYSICS_V3_RECEIPT_LIMIT)?;
        let report = check_canonical_result_pin(
            &result,
            &audit,
            &wave,
            &receipt,
            pin.to_str()
                .ok_or("P_RESULT_ID invalid expected identity")?,
        )?;
        println!("{report}");
        return Ok(3);
    }
    if let ("physical-project-pack-mixed", [db, deck, map, out]) = (action, args) {
        let (db, deck, map) = (
            input(db, LOCK_LIMIT)?,
            input(deck, PHYSICS_LIMIT)?,
            input(map, BIND_LIMIT)?,
        );
        return save_new(out, &MixedWorkspace::pack(&db, &deck, &map)?.encode());
    }
    if let ("physical-project-migrate", [legacy, deck, links, dest]) = (action, args) {
        let (old, deck, links) = (
            input(legacy, LOCK_LIMIT)?,
            input(deck, PHYSICS_LIMIT)?,
            input(links, BIND_LIMIT)?,
        );
        return save_new(dest, &P::migrate(&old, &deck, &links)?.encode());
    }
    let Some((file, tail)) = args.split_first() else {
        return Err("missing native workspace".into());
    };
    let bytes = input(file, CANONICAL_MIXED_LIMIT)?;
    let canonical = bytes.lines().next() == Some(CANONICAL_MIXED_HEADER);
    // Old readers' original LIMIT and diagnostic still apply even though
    // we inspect a bounded additional new-format framing allowance.
    if !canonical && bytes.len() > LIMIT {
        return Err("expected bounded, ordinary native input".into());
    }
    if canonical || bytes.lines().next() == Some(MIXED_HEADER) {
        let project = if canonical {
            MixedWorkspace::open_canonical(&bytes)?
        } else {
            MixedWorkspace::open(&bytes)?
        };
        return match (action, tail) {
            ("physical-project-inspect", []) => {
                println!("{}", project.inspect()?);
                Ok(0)
            }
            ("physical-project-save-as", [out]) => save_new(out, &project.encode()),
            ("physical-project-unpack-data", [out]) => save_new(out, project.database_bytes()),
            ("physical-project-run", [] | [_]) => {
                crate::physics_cli::finish_run(&project.run_native()?, tail.first().map(Path::new))
            }
            _ if canonical => Err("canonical mixed v3 does not support that operation".into()),
            _ => Err("mixed v2 has a database, not a v1 legacy equation; invalid operation".into()),
        };
    }
    let project = P::open(&bytes)?;
    match (action, tail) {
        ("physical-project-inspect", []) => {
            println!("{}", project.inspect()?);
            Ok(0)
        }
        ("physical-project-save-as", [out]) => save_new(out, &project.encode()),
        ("physical-project-unpack-lock", [out]) => save_new(out, project.legacy_bytes()),
        ("physical-project-run", [] | [_]) => {
            crate::physics_cli::finish_run(&project.run_native()?, tail.first().map(Path::new))
        }
        _ => Err("invalid native physical workspace operation".into()),
    }
}
