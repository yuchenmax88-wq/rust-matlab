use super::read;
use ruat::{Matrix, Result, Workspace};
use std::{
    ffi::OsString,
    fs,
    io::{self, BufRead, Write},
    path::Path,
};

mod csv {
    //! A saved numeric component must fit the same bounded reader as an ordinary CSV.
    use ruat::{Matrix, Result};
    use std::fmt::Write;

    pub(super) const INPUT_LIMIT: usize = 4 * 1024 * 1024;

    fn render(m: &Matrix, scientific: bool, cap: usize) -> Option<String> {
        let (_, cols) = m.dims();
        let mut csv = String::new();
        for (i, x) in m.values().iter().enumerate() {
            if scientific {
                write!(&mut csv, "{x:e}").ok()?;
            } else {
                write!(&mut csv, "{x}").ok()?;
            }
            csv.push(if (i + 1) % cols == 0 { '\n' } else { ',' });
            if csv.len() > cap {
                return None;
            }
        }
        Some(csv)
    }
    pub(super) fn component(m: &Matrix) -> Result<String> {
        render(m, false, INPUT_LIMIT)
            .or_else(|| render(m, true, INPUT_LIMIT))
            .ok_or_else(|| "numeric component exceeds its CSV input limit".into())
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn inclusive_legacy_size_and_exact_fallback() {
            let values = vec![
                -0.0,
                f64::from_bits(1),
                f64::MAX,
                -f64::MIN_POSITIVE,
                1.2345678901234567,
                -1.0,
            ];
            let m = Matrix::new(2, 3, values.clone()).unwrap();
            let old = m.csv();
            assert_eq!(render(&m, false, old.len()), Some(old.clone()));
            assert!(render(&m, false, old.len() - 1).is_none());
            let compact = render(&m, true, old.len() - 1).unwrap();
            let restored = Matrix::from_csv(&compact).unwrap();
            assert_eq!(restored.dims(), (2, 3));
            for (a, b) in restored.values().iter().zip(values) {
                assert_eq!(a.to_bits(), b.to_bits());
            }
        }
    }
}

pub fn script(path: &Path, data: Option<&OsString>) -> Result<Workspace> {
    let mut w = Workspace::default();
    if let Some(csv) = data {
        w.insert(
            "data",
            Matrix::from_csv(&read(Path::new(csv), csv::INPUT_LIMIT as u64)?)?,
        )?;
    }
    evaluate_script(w, &read(path, 128 * 1024)?)
}

pub(crate) fn evaluate_script(mut workspace: Workspace, source: &str) -> Result<Workspace> {
    workspace.eval(source)?;
    Ok(workspace)
}
pub fn calc(args: &[OsString]) -> Result<u8> {
    if !(2..=4).contains(&args.len()) {
        return Err("calc SCRIPT.m [NEW_DIRECTORY [INPUT.csv]]".into());
    }
    let w = script(Path::new(&args[1]), args.get(3))?;
    export(&w, args.get(2))
}

pub fn resume(args: &[OsString]) -> Result<u8> {
    if !(2..=4).contains(&args.len()) {
        return Err("resume FILE [SCRIPT [NEW_DIRECTORY]]".into());
    }
    let (text, workbench) = super::read_numeric_document(Path::new(&args[1]))?;
    let mut ws = if workbench {
        ruat::engineering_project::EngineeringProject::open(&text)?
            .into_workspace()
            .ok_or("no saved workspace in project")?
    } else if text.trim_start_matches('\u{feff}').lines().next() == Some("ruat 2") {
        ruat::Project::parse(&text)?
            .into_workspace()
            .ok_or("no saved workspace in project")?
    } else {
        Workspace::parse(&text)?
    };
    if let Some(script) = args.get(2) {
        ws.eval(&read(Path::new(script), 128 * 1024)?)?;
    }
    export(&ws, args.get(3))
}

fn export(w: &Workspace, output: Option<&OsString>) -> Result<u8> {
    let json = w.json();
    if let Some(out) = output {
        let dir = Path::new(out);
        save_export(dir, w, &json, |f, bytes| f.write_all(bytes))?;
    }
    println!("{json}");
    Ok(0)
}
/// A new directory is visible while files are written; on an ordinary write
/// error remove only the names this call created. No claim of crash durability.
fn save_export(
    dir: &Path,
    w: &Workspace,
    json: &str,
    mut write: impl FnMut(&mut fs::File, &[u8]) -> io::Result<()>,
) -> Result<()> {
    fs::create_dir(dir).map_err(|e| format!("new output directory: {e}"))?;
    let mut created = Vec::new();
    let mut put = |name: &str, data: &str| -> Result<()> {
        let path = dir.join(name);
        let mut file = fs::File::create_new(&path).map_err(|e| format!("{name}: {e}"))?;
        created.push(path);
        write(&mut file, data.as_bytes()).map_err(|e| format!("{name}: {e}"))
    };
    let result = (|| {
        for (i, (name, m)) in w.variables().iter().enumerate() {
            put(&format!("{i:03}_{name}.csv"), &csv::component(m.real())?)?;
            if let Some(im) = m.imaginary() {
                put(&format!("{i:03}_{name}_imag.csv"), &csv::component(im)?)?
            }
        }
        put("workspace.json", json)?;
        put("workspace.ruws", &w.encode())
    })();
    if let Err(error) = result {
        let mut cleanup_failed = false;
        for created in created.into_iter().rev() {
            cleanup_failed |= fs::remove_file(created).is_err();
        }
        cleanup_failed |= fs::remove_dir(dir).is_err();
        return Err(if cleanup_failed {
            format!("{error}; could not completely clean new output directory")
        } else {
            error
        });
    }
    Ok(())
}

pub fn repl() -> Result<u8> {
    let mut w = Workspace::default();
    let mut lines = io::stdin().lock().lines();
    println!("RUAT    :vars    :history    :clear    :quit");
    loop {
        print!(">> ");
        io::stdout().flush().map_err(|e| e.to_string())?;
        let Some(line) = lines.next() else { break };
        let line = line.map_err(|e| e.to_string())?;
        match line.trim() {
            "" => continue,
            ":quit" => break,
            ":clear" => w = Workspace::default(),
            ":vars" => {
                for (name, m) in w.variables() {
                    println!("{name}  {:?}", m.dims())
                }
            }
            ":history" => {
                for row in w.history() {
                    println!("{row}")
                }
            }
            cmd => match w.eval(cmd) {
                Ok(values) => {
                    for s in values {
                        println!("{s}")
                    }
                }
                Err(e) => eprintln!("{e}"),
            },
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_short_write_rolls_back_only_the_new_export() {
        let id = format!("ruat-c22-console-{}", std::process::id());
        let dir = std::env::temp_dir().join(id);
        let mut w = Workspace::default();
        w.eval("x=1;y=2;").unwrap();
        let mut calls = 0;
        let error = save_export(&dir, &w, &w.json(), |f, b| {
            calls += 1;
            if calls == 2 {
                f.write_all(&b[..1])?;
                return Err(io::Error::other("synthetic short write"));
            }
            f.write_all(b)
        })
        .unwrap_err();
        assert!(error.contains("synthetic short write"));
        assert!(!dir.exists());
    }
}
