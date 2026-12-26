//! File adapter used by the CLI, not by the calculation library.
use ruat::Result;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub fn read(path: &Path, limit: usize) -> Result<String> {
    let mut raw = Vec::new();
    File::open(path)
        .and_then(|f| f.take(limit as u64 + 1).read_to_end(&mut raw))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if raw.len() > limit {
        return Err(format!("{}: input exceeds byte limit", path.display()));
    }
    String::from_utf8(raw).map_err(|_| format!("{}: expected UTF-8", path.display()))
}

static SEQ: AtomicU64 = AtomicU64::new(0);
/// Publish a complete new name without clobbering an existing destination.
/// Both paths are siblings on the same filesystem. Unsupported hard links
/// fail closed instead of falling back to a potentially partial copy.
pub fn save_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let name = path.file_name().ok_or("missing output file name")?;
    if name
        .to_string_lossy()
        .to_ascii_lowercase()
        .starts_with(".ruat-stage-")
    {
        return Err("reserved staging file name".into());
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    for _ in 0..32 {
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let stage = parent.join(format!(".ruat-stage-{}-{seq}.tmp", std::process::id()));
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&stage) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: creating staging file: {e}", path.display())),
        };
        let staged = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        let commit = staged.and_then(|()| fs::hard_link(&stage, path));
        // On power loss an orphan may remain. Only this invocation's own
        // stage is ever removed, never a target name or any other stage.
        let _ = fs::remove_file(stage);
        return commit.map_err(|e|format!("{}: safe save refused (needs a new destination on a hard-link-capable filesystem): {e}",path.display()));
    }
    Err("could not reserve a staging file; original unaffected".into())
}

static NEXT_STAGE: AtomicU64 = AtomicU64::new(0);
fn stage_dir(parent: &Path) -> Result<PathBuf> {
    for _ in 0..32 {
        let ticket = NEXT_STAGE.fetch_add(1, Ordering::Relaxed);
        let stage = parent.join(format!(
            ".ruat-physics-stage-{}-{ticket}",
            std::process::id()
        ));
        let mut dir = fs::DirBuilder::new();
        dir.recursive(false);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut dir, 0o700);
        match dir.create(&stage) {
            Ok(()) => return Ok(stage),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("P_OUTPUT could not reserve output staging: {e}")),
        }
    }
    Err("P_OUTPUT no staging name available".into())
}

/// Complete, sync and close every staged member before creating the destination.
pub fn save_results(out: &Path, files: &[(&str, &[u8])]) -> Result<()> {
    save_results_with(out, files, |s, d| fs::hard_link(s, d))
}

fn save_results_with(
    out: &Path,
    files: &[(&str, &[u8])],
    mut link: impl FnMut(&Path, &Path) -> io::Result<()>,
) -> Result<()> {
    let name = out
        .file_name()
        .ok_or("P_OUTPUT expected a new directory name")?;
    if name
        .to_string_lossy()
        .to_ascii_lowercase()
        .starts_with(".ruat-physics-stage-")
    {
        return Err("P_OUTPUT reserved staging name".into());
    }
    if files.is_empty()
        || files.iter().any(|(s, _)| {
            s.is_empty()
                || !s
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                || *s == "."
                || *s == ".."
        })
    {
        return Err("P_OUTPUT invalid member".into());
    }
    let root = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    match fs::symlink_metadata(out) {
        Ok(_) => return Err("P_OUTPUT destination exists; nothing overwritten".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(format!("P_OUTPUT destination lookup: {e}")),
    }
    let reserve = stage_dir(root)?;
    let mut staged = Vec::with_capacity(files.len());
    let mut linked = Vec::with_capacity(files.len());
    let mut reserved = false;
    let result = (|| -> io::Result<()> {
        for &(name, bytes) in files {
            let temp = reserve.join(name);
            let mut file = File::create_new(&temp)?;
            staged.push(temp);
            file.write_all(bytes)?;
            file.sync_all()?;
        }
        // No overwrite and no copy fallback. result.json is the last
        // completion marker, not a promise of parent-directory durability.
        fs::create_dir(out)?;
        reserved = true;
        for (&(name, _), f) in files.iter().zip(&staged) {
            let dest = out.join(name);
            link(f, &dest)?;
            linked.push(dest);
        }
        Ok(())
    })();
    // When another writer inserts a file of its own, never recursively remove
    // the directory. Cleanup failures are visible, not a false success.
    let mut cleanup_failed = false;
    if result.is_err() && reserved {
        for f in linked.iter().rev() {
            cleanup_failed |= fs::remove_file(f).is_err();
        }
        cleanup_failed |= fs::remove_dir(out).is_err();
    }
    for f in staged.iter().rev() {
        cleanup_failed |= fs::remove_file(f).is_err();
    }
    cleanup_failed |= fs::remove_dir(&reserve).is_err();
    match result {
        Err(e) => Err(format!("P_OUTPUT cannot publish complete new results: {e}{}", if cleanup_failed {"; cleanup incomplete"} else {""})),
        Ok(()) if cleanup_failed => Err("P_OUTPUT results already published; failed to clean staging area; do not retry in place".into()),
        Ok(()) => Ok(()),
    }
}

#[cfg(test)]
mod publication_tests {
    use super::*;

    #[test]
    fn later_link_error_allows_same_name_retry_and_keeps_existing_results() {
        let out = std::env::temp_dir().join(format!("ruat-c28-late-{}", std::process::id()));
        let batch = [
            ("waveforms.csv", b"wave".as_slice()),
            ("result.json", b"summary".as_slice()),
        ];
        let failure = save_results_with(&out, &batch, |old, new| {
            if new.file_name().unwrap() == "result.json" {
                return Err(io::Error::other("fixture: second publish refused"));
            }
            fs::hard_link(old, new)
        })
        .unwrap_err();
        assert!(failure.contains("second publish refused"));
        assert!(!out.exists());
        save_results(&out, &batch).unwrap();
        assert!(save_results(&out, &[("result.json", b"different")]).is_err());
        assert_eq!(fs::read(out.join("result.json")).unwrap(), b"summary");
        fs::remove_file(out.join("result.json")).unwrap();
        fs::remove_file(out.join("waveforms.csv")).unwrap();
        fs::remove_dir(out).unwrap();
    }

    #[test]
    fn canonical_required_receipt_precedes_marker_and_failed_links_roll_back() {
        let out = std::env::temp_dir().join(format!("ruat-c55-receipt-{}", std::process::id()));
        let batch = [
            ("waveforms.csv", b"wave".as_slice()),
            ("audit.csv", b"audit".as_slice()),
            ("receipt.json", b"content-only receipt".as_slice()),
            ("result.json", b"summary".as_slice()),
        ];
        for refused in ["receipt.json", "result.json"] {
            let failure = save_results_with(&out, &batch, |old, new| {
                assert!(!out.join("result.json").exists());
                if new.file_name().unwrap() == refused {
                    return Err(io::Error::other("fixture: canonical publish refused"));
                }
                fs::hard_link(old, new)?;
                if new.file_name().unwrap() == "result.json" {
                    assert!(out.join("waveforms.csv").is_file());
                    assert!(out.join("audit.csv").is_file());
                    assert!(out.join("receipt.json").is_file());
                }
                Ok(())
            })
            .unwrap_err();
            assert!(failure.contains("canonical publish refused"));
            assert!(!out.exists());
        }
        save_results_with(&out, &batch, |old, new| {
            assert!(!out.join("result.json").exists());
            fs::hard_link(old, new)?;
            if new.file_name().unwrap() == "result.json" {
                assert!(out.join("receipt.json").is_file());
            }
            Ok(())
        })
        .unwrap();
        assert!(save_results(&out, &[("result.json", b"other")]).is_err());
        assert_eq!(fs::read(out.join("result.json")).unwrap(), b"summary");
        assert_eq!(
            fs::read(out.join("receipt.json")).unwrap(),
            b"content-only receipt"
        );
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn cleanup_preserves_unowned_files_and_reports_incomplete_rollback() {
        let out = std::env::temp_dir().join(format!("ruat-c28-foreign-{}", std::process::id()));
        let batch = [
            ("first", b"first".as_slice()),
            ("second", b"second".as_slice()),
        ];
        let failure = save_results_with(&out, &batch, |old, new| {
            if new.file_name().unwrap() == "second" {
                fs::File::create_new(out.join("other-process"))?.write_all(b"do not remove")?;
                return Err(io::Error::other("fixture: publish refused"));
            }
            fs::hard_link(old, new)
        })
        .unwrap_err();
        assert!(failure.contains("cleanup incomplete"));
        assert!(!out.join("first").exists());
        assert!(!out.join("second").exists());
        assert_eq!(
            fs::read(out.join("other-process")).unwrap(),
            b"do not remove"
        );
        fs::remove_file(out.join("other-process")).unwrap();
        fs::remove_dir(out).unwrap();
    }
}
