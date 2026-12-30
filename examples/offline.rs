//! Generate a single offline HTML workbench from the local Rust source.
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn encode(bytes: &[u8]) -> String {
    let table = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::new();
    for row in bytes.chunks(3) {
        let x = (u32::from(row[0]) << 16)
            | (u32::from(*row.get(1).unwrap_or(&0)) << 8)
            | u32::from(*row.get(2).unwrap_or(&0));
        for j in 0..4 {
            output.push(if j > row.len() {
                '='
            } else {
                table[((x >> (18 - 6 * j)) & 63) as usize] as char
            });
        }
    }
    output
}

const RELEASE_NOTICE: &str = "licenses/RUAT-DISTRIBUTION-LICENSES-v1.txt";

fn redirected(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_type().is_symlink() || meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn license_input(path: &str) -> std::io::Result<Vec<u8>> {
    let p = Path::new(path);
    for parent in p.ancestors().skip(1).filter(|p| !p.as_os_str().is_empty()) {
        let meta = fs::symlink_metadata(parent)?;
        if !meta.is_dir() || redirected(&meta) {
            return Err(std::io::Error::other("redirected release notice directory"));
        }
    }
    let meta = fs::symlink_metadata(p)?;
    if !meta.is_file() || redirected(&meta) || meta.len() == 0 || meta.len() > 8 * 1024 * 1024 {
        return Err(std::io::Error::other(
            "expected bounded plain release notice input",
        ));
    }
    use std::io::Read;
    let mut data = Vec::new();
    fs::File::open(p)?
        .take(8 * 1024 * 1024 + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 != meta.len() {
        return Err(std::io::Error::other("release notice input changed"));
    }
    Ok(data)
}

fn digest_matches(data: &[u8], expected: &str) -> bool {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let want = expected.as_bytes();
    want.len() == 64
        && ruat::content_digest::sha256(data)
            .iter()
            .enumerate()
            .all(|(i, b)| {
                want[2 * i] == HEX[usize::from(*b >> 4)]
                    && want[2 * i + 1] == HEX[usize::from(*b & 15)]
            })
}

fn checked_notice() -> std::io::Result<String> {
    let root = license_input("LICENSE")?;
    let upstream = license_input("licenses/libm-0.2.15-LICENSE.txt")?;
    let notice = license_input(RELEASE_NOTICE)?;
    let derivative = String::from_utf8(license_input("src/physics/unified/historical_exp.rs")?)
        .map_err(|_| std::io::Error::other("invalid source notice UTF-8"))?;
    const START: &str = "/* origin: FreeBSD /usr/src/lib/msun/src/s_expm1.c */\n/*\n";
    let mut matches = derivative.match_indices(START);
    let at = matches
        .next()
        .map(|(i, _)| i)
        .ok_or_else(|| std::io::Error::other("missing Sun permission notice"))?;
    if matches.next().is_some() {
        return Err(std::io::Error::other("duplicate Sun permission notice"));
    }
    let tail = &derivative[at..];
    let end = tail[START.len()..]
        .find("\n */\n")
        .map(|n| START.len() + n + "\n */\n".len())
        .ok_or_else(|| std::io::Error::other("incomplete Sun permission notice"))?;
    if !digest_matches(
        &root,
        "2d74d85f7125831be255473b5c6e19e14ac823c6649a90e2286283be36b427e3",
    ) || !digest_matches(
        &upstream,
        "3823dda7cf046602f4b4e77ec8e227863dc4736037cc85bb33d9f19febe16bb7",
    ) || !digest_matches(
        &tail.as_bytes()[..end],
        "3ba10cd82fbae064287ee39dc35eac5bbfe75eec6fa2d0b9ce946bc224b793f1",
    ) || !digest_matches(
        &notice,
        "c004fa15d8d6b878b9705c4c55ba3d5ab97239925cdc005e06fd0794c924652b",
    ) {
        return Err(std::io::Error::other(
            "release notice differs from independently reviewed profile",
        ));
    }
    let text = String::from_utf8(notice)
        .map_err(|_| std::io::Error::other("invalid distribution notice UTF-8"))?;
    // Static HTML text only. Never insert the notice in script/JS or use innerHTML.
    Ok(text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\u{27}', "&#x27;"))
}

fn main() -> std::io::Result<()> {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    std::env::set_current_dir(&here)?;
    let notice = checked_notice()?;
    let target = "wasm32-unknown-unknown";
    let folder = "target/wasm32-unknown-unknown/release-size";
    if !Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--profile",
            "release-size",
            "--lib",
            "--target-dir",
            "target",
            "--target",
            target,
        ])
        .status()?
        .success()
    {
        return Err(std::io::Error::other(
            "install wasm32-unknown-unknown with rustup first",
        ));
    }
    let module = "target/ruat-workbench.wasm";
    if !Command::new("rustc")
        .args([
            "--edition=2024",
            "--target",
            target,
            "--crate-type",
            "cdylib",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=s",
            "-C",
            "strip=symbols",
            "--extern",
            &format!("ruat={folder}/libruat.rlib"),
            "ui/bridge.rs",
            "-o",
            module,
        ])
        .status()?
        .success()
    {
        return Err(std::io::Error::other("Wasm bridge did not build"));
    }
    let mut doc =
        fs::read_to_string("ui/workbench.html")?.replace("%%MODULE%%", &encode(&fs::read(module)?));
    let filter = fs::read_to_string("projects/filter.ruat")?;
    doc = doc
        .replace(
            "%%filter%%",
            &ruat::report::quote(&filter).replace('<', "\\u003c"),
        )
        .replace("%%version%%", env!("CARGO_PKG_VERSION"));
    for name in ["fit", "solve", "signal", "frequency", "sparse"] {
        let src = fs::read_to_string(format!("examples/{name}.m"))?;
        doc = doc.replace(
            &format!("%%{name}%%"),
            &ruat::report::quote(&src).replace('<', "\\u003c"),
        );
    }
    if doc.matches("%%DISTRIBUTION_LICENSE_TEXT%%").count() != 1 {
        return Err(std::io::Error::other(
            "missing or repeated distribution license position",
        ));
    }
    let doc = doc.replace("%%DISTRIBUTION_LICENSE_TEXT%%", &notice);
    fs::write("target/RUAT.html", doc)?;
    println!("Built target/RUAT.html");
    let viewer_module = "target/native-physics-viewer.wasm";
    if !Command::new("rustc")
        .args([
            "--edition=2024",
            "--target",
            target,
            "--crate-type",
            "cdylib",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=s",
            "-C",
            "strip=symbols",
            "--extern",
            &format!("ruat={folder}/libruat.rlib"),
            "ui/native_physics_viewer_bridge.rs",
            "-o",
            viewer_module,
        ])
        .status()?
        .success()
    {
        return Err(std::io::Error::other(
            "Native physics viewer Wasm bridge did not build",
        ));
    }
    let template = fs::read_to_string("ui/native_physics_viewer.html")?;
    if template.matches("%%MODULE%%").count() != 1
        || template.matches("%%DISTRIBUTION_LICENSE_TEXT%%").count() != 1
    {
        return Err(std::io::Error::other(
            "missing or repeated viewer template marker",
        ));
    }
    let viewer = template
        .replace("%%MODULE%%", &encode(&fs::read(viewer_module)?))
        .replace("%%DISTRIBUTION_LICENSE_TEXT%%", &notice);
    fs::write("target/NativePhysicsViewer.html", viewer)?;
    println!("Built target/NativePhysicsViewer.html");
    Ok(())
}
