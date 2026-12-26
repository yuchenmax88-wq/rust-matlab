//! Explicit new-only publication for bounded physics results.
use ruat::{
    Result,
    physics::{PHYSICS_LIMIT, Physics, PhysicsRun},
};
use std::{
    ffi::{OsStr, OsString},
    fs,
    path::{Component, Path, PathBuf},
};

fn safe_parent(path: &Path) -> Result<PathBuf> {
    let root = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()
            .map_err(|e| format!("P_OUTPUT {e}"))?
            .join(path)
    };
    if root.components().any(|c| c == Component::ParentDir) {
        return Err("P_OUTPUT parent traversal is not a new local destination".into());
    }
    #[cfg(windows)]
    if matches!(root.components().next(),
        Some(Component::Prefix(p)) if !matches!(p.kind(), std::path::Prefix::Disk(_)))
    {
        return Err("P_OUTPUT expected an ordinary Windows disk path".into());
    }
    for ancestor in root.ancestors() {
        let m = fs::symlink_metadata(ancestor)
            .map_err(|e| format!("P_OUTPUT {}: {e}", ancestor.display()))?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if m.file_attributes() & 0x400 != 0 {
                return Err("P_OUTPUT redirected directory refused".into());
            }
        }
        if !m.is_dir() || m.file_type().is_symlink() {
            return Err("P_OUTPUT expected ordinary parent directory".into());
        }
    }
    Ok(root)
}

fn publish(path: &Path, files: &[(&str, &[u8])]) -> Result<()> {
    let name = path
        .file_name()
        .ok_or("P_OUTPUT expected a new directory name")?;
    let root = safe_parent(
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )?;
    crate::storage::save_results(&root.join(name), files)
}

pub(crate) fn execute(args: &[OsString]) -> Result<u8> {
    let usage = "physics [--backend sparse-experimental|sparse-ordered-experimental|sparse-free-experimental] FILE [NEW_OUTPUT_DIR]";
    let (_, tail) = args.split_first().ok_or(usage)?;
    let (sparse, paths) = if tail.first().is_some_and(|s| s == OsStr::new("--backend")) {
        let [_, name, rest @ ..] = tail else {
            return Err(usage.into());
        };
        if name != OsStr::new("sparse-experimental")
            && name != OsStr::new("sparse-ordered-experimental")
            && name != OsStr::new("sparse-free-experimental")
            && name != OsStr::new("sparse-hyper-experimental")
            && name != OsStr::new("sparse-certified-small-exact-trial")
            && name != OsStr::new("sparse-certified-experimental")
            && name != OsStr::new("sparse-original-trial")
        {
            return Err("P_BACKEND expected sparse-experimental or sparse-ordered-experimental; omit option for default".into());
        }
        (Some(name.as_os_str()), rest)
    } else {
        (None, tail)
    };
    let [input, remaining @ ..] = paths else {
        return Err(usage.into());
    };
    if remaining.len() > 1 || input == OsStr::new("--") {
        return Err(usage.into());
    }
    let text = super::read(Path::new(input), PHYSICS_LIMIT as u64)?;
    let model = Physics::parse(&text)?;
    let run = match sparse {
        None => model.simulate()?,
        Some(x) if x == OsStr::new("sparse-ordered-experimental") => {
            model.simulate_sparse_ordered_experimental()?
        }
        Some(x) if x == OsStr::new("sparse-hyper-experimental") => {
            model.simulate_sparse_hyper_experimental()?
        }
        Some(x) if x == OsStr::new("sparse-free-experimental") => {
            model.simulate_sparse_free_experimental()?
        }
        Some(x) if x == OsStr::new("sparse-certified-small-exact-trial") => {
            model.simulate_sparse_certified_small()?
        }
        Some(x) if x == OsStr::new("sparse-certified-experimental") => {
            model.simulate_sparse_certified()?
        }
        Some(x) if x == OsStr::new("sparse-original-trial") => model.simulate_original_trial()?,
        Some(_) => model.simulate_sparse_experimental()?,
    };
    finish_run(&run, remaining.first().map(Path::new))
}

pub(crate) fn finish_run(run: &PhysicsRun, out: Option<&Path>) -> Result<u8> {
    if let Some(out) = out {
        let (csv, receipt) = run.publication()?;
        let mut files = vec![
            ("waveforms.csv", csv.as_bytes()),
            ("audit.csv", run.audit_csv().as_bytes()),
        ];
        if let Some(value) = &receipt {
            files.push(("receipt.json", value.as_bytes()));
        }
        // Preserve result.json as the final publication marker. A v3 marker
        // never precedes its required content-only receipt.
        files.push(("result.json", run.json().as_bytes()));
        publish(out, &files)?;
    }
    println!("{}", run.json());
    Ok(3)
}
