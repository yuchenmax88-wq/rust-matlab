#![cfg(feature = "mat5-mxdouble-experimental")]
//! Independent synthetic format contracts; no real MATLAB/user carrier metadata.
use ruat::{
    Matrix, Numeric, Workspace,
    exchange::mat5::{self, Endian, Mat5},
};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
fn u16(e: Endian, v: u16) -> [u8; 2] {
    match e {
        Endian::Little => v.to_le_bytes(),
        Endian::Big => v.to_be_bytes(),
    }
}
fn u32(e: Endian, v: u32) -> [u8; 4] {
    match e {
        Endian::Little => v.to_le_bytes(),
        Endian::Big => v.to_be_bytes(),
    }
}
fn u64(e: Endian, v: u64) -> [u8; 8] {
    match e {
        Endian::Little => v.to_le_bytes(),
        Endian::Big => v.to_be_bytes(),
    }
}
fn h(e: Endian) -> Vec<u8> {
    let mut a = vec![b' '; 128];
    let d = b"MATLAB 5.0 MAT-file, independent synthetic exact mxDOUBLE test";
    a[..d.len()].copy_from_slice(d);
    a[116..124].fill(0);
    a[124..126].copy_from_slice(&u16(e, 0x100));
    a[126..].copy_from_slice(match e {
        Endian::Little => b"IM",
        Endian::Big => b"MI",
    });
    a
}
fn tag(a: &mut Vec<u8>, e: Endian, k: u16, b: &[u8], small: bool) {
    if small {
        assert!((1..=4).contains(&b.len()));
        a.extend_from_slice(&u32(e, (b.len() as u32) << 16 | u32::from(k)));
        a.extend_from_slice(b);
        a.resize(a.len().next_multiple_of(8), 0)
    } else {
        a.extend_from_slice(&u32(e, k.into()));
        a.extend_from_slice(&u32(e, b.len() as u32));
        a.extend_from_slice(b);
        a.resize(a.len().next_multiple_of(8), 0)
    }
}
fn add(
    a: &mut Vec<u8>,
    e: Endian,
    name: &str,
    r: u32,
    c: u32,
    flag: u32,
    planes: &[(u16, &[u8], bool)],
) {
    let mut b = vec![];
    let mut f = vec![];
    f.extend(u32(e, flag));
    f.extend(u32(e, 0));
    tag(&mut b, e, 6, &f, false);
    let d = [u32(e, r), u32(e, c)].concat();
    tag(&mut b, e, 5, &d, false);
    tag(&mut b, e, 1, name.as_bytes(), name.len() <= 4);
    for &(k, data, small) in planes {
        tag(&mut b, e, k, data, small)
    }
    tag(a, e, 14, &b, false)
}
fn bits(m: &Matrix) -> Vec<u64> {
    m.values().iter().map(|x| x.to_bits()).collect()
}
fn refusal(a: &[u8], k: &str) {
    let d = Mat5::decode_exact(a).unwrap_err();
    assert!(d.starts_with(k), "{d}")
}
#[test]
fn both_byte_orders_compact_and_complex_shape_bits() {
    for e in [Endian::Little, Endian::Big] {
        let mut a = h(e);
        add(&mut a, e, "A", 2, 3, 6, &[(2, &[1, 4, 2, 5, 3, 6], false)]);
        let q = [u16(e, 0x8000), u16(e, 0x7fff)].concat();
        add(&mut a, e, "B", 1, 2, 6, &[(3, &q, true)]);
        let r = [u64(e, 0x8000000000000000), u64(e, 1)].concat();
        let i = [u64(e, 0x7fefffffffffffff), u64(e, 0x8000000000000000)].concat();
        add(
            &mut a,
            e,
            "C",
            1,
            2,
            0x806,
            &[(9, &r, false), (9, &i, false)],
        );
        assert!(Mat5::decode(&a).is_err());
        let m = Mat5::decode_exact(&a).unwrap();
        assert_eq!(m.source_endian, e);
        assert_eq!(m.components, 12);
        assert_eq!(m.variables[0].real_storage, "miUINT8");
        assert_eq!(m.variables[1].real_storage, "miINT16");
        assert_eq!(m.variables[2].imaginary_storage, Some("miDOUBLE"));
        let w = m.import_exact(&[]).unwrap().workspace;
        assert_eq!(w.get("A").unwrap().values(), &[1., 2., 3., 4., 5., 6.]);
        assert_eq!(w.get("B").unwrap().values(), &[-32768., 32767.]);
        let c = w.numeric("C").unwrap();
        assert_eq!(bits(c.real()), &[0x8000000000000000, 1]);
        assert_eq!(
            bits(c.imaginary().unwrap()),
            &[0x7fefffffffffffff, 0x8000000000000000]
        );
        let old = mat5::encode(&w, &["A", "B"]).unwrap();
        let new = mat5::encode_exact(&w, &["A", "B"]).unwrap();
        assert_eq!(old.bytes, new.bytes);
        assert!(mat5::encode(&w, &[]).is_err());
        let packed = mat5::encode_exact(&w, &[]).unwrap();
        let w2 = Mat5::decode_exact(&packed.bytes)
            .unwrap()
            .import_exact(&[])
            .unwrap()
            .workspace;
        assert_eq!(w.encode(), w2.encode());
        assert!(Mat5::decode(&packed.bytes).is_err());
    }
}
#[test]
fn reject_attribute_and_unrepresented_storage_before_any_selection() {
    for e in [Endian::Little, Endian::Big] {
        let good = |a: &mut Vec<u8>| add(a, e, "Good", 1, 1, 6, &[(2, &[17], true)]);
        for flag in [9, 6 | 0x200, 6 | 0x400, 6 | 0x1000, 5] {
            let mut a = h(e);
            good(&mut a);
            add(&mut a, e, "Bad", 1, 1, flag, &[(2, &[0], true)]);
            refusal(&a, "P_MAT5_STORAGE");
        }
        for k in [1, 6, 7, 12, 13] {
            let mut a = h(e);
            good(&mut a);
            add(&mut a, e, "Bad", 1, 1, 6, &[(k, &[0; 8], false)]);
            refusal(&a, "P_MAT5_STORAGE");
        }
        let mut a = h(e);
        good(&mut a);
        add(
            &mut a,
            e,
            "Bad",
            1,
            2,
            0x806,
            &[(2, &[0, 1], true), (2, &[1], true)],
        );
        refusal(&a, "P_MAT5_FRAME");
        let mut a = h(e);
        good(&mut a);
        let nan = u64(e, f64::NAN.to_bits());
        add(
            &mut a,
            e,
            "Bad",
            1,
            1,
            0x806,
            &[(2, &[1], true), (9, &nan, false)],
        );
        refusal(&a, "P_MAT5_NONFINITE");
        let mut a = h(e);
        good(&mut a);
        a.push(0);
        refusal(&a, "P_MAT5_FRAME");
    }
}
#[test]
fn expanded_components_not_wire_size_and_workspace_history() {
    let e = Endian::Little;
    let z = vec![0; 100000];
    let mut a = h(e);
    add(
        &mut a,
        e,
        "Limit",
        1000,
        100,
        0x806,
        &[(2, &z, false), (2, &z, false)],
    );
    assert_eq!(Mat5::decode_exact(&a).unwrap().components, 200000);
    add(&mut a, e, "Extra", 1, 1, 6, &[(2, &[1], true)]);
    refusal(&a, "P_MAT5_LIMIT");
    let mut a = h(e);
    add(&mut a, e, "Over", 100001, 1, 6, &[(2, &[], false)]);
    refusal(&a, "P_MAT5_LIMIT");
    let mut ws = Workspace::default();
    ws.eval("R=7;").unwrap();
    let a = Matrix::new(1, 1, vec![-0.]).unwrap();
    let b = Matrix::new(1, 1, vec![-0.]).unwrap();
    ws.insert_numeric("Z", Numeric::complex(a, b).unwrap())
        .unwrap();
    let mat = mat5::encode_exact(&ws, &[]).unwrap();
    assert_eq!(mat.history_entries_omitted, 1);
    let round = Mat5::decode_exact(&mat.bytes)
        .unwrap()
        .import_exact(&[])
        .unwrap()
        .workspace;
    assert!(round.history().is_empty());
    let z = round.numeric("Z").unwrap();
    assert_eq!(bits(z.real()), [0x8000000000000000]);
    assert_eq!(bits(z.imaginary().unwrap()), [0x8000000000000000]);
}
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static X: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "ruat-mat5-exact-{}-{}",
            std::process::id(),
            X.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn opt_in_cli_new_only_and_default_refusals() {
    let d = Scratch::new();
    let mut a = h(Endian::Little);
    add(
        &mut a,
        Endian::Little,
        "A",
        1,
        2,
        0x806,
        &[(2, &[1, 2], true), (3, &[0xff, 0xff, 0, 0], true)],
    );
    fs::write(d.0.join("source.mat"), &a).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ruat"))
            .current_dir(&d.0)
            .args(args)
            .output()
            .unwrap()
    };
    assert_eq!(
        run(&["mat5", "inspect", "source.mat"]).status.code(),
        Some(2)
    );
    let ok = run(&[
        "mat5",
        "--mxdouble-experimental",
        "import",
        "source.mat",
        "new.ruws",
    ]);
    assert!(ok.status.success());
    let first = fs::read(d.0.join("new.ruws")).unwrap();
    assert!(first.starts_with(b"ruat-workspace 2\n"));
    assert_eq!(
        run(&[
            "mat5",
            "--mxdouble-experimental",
            "import",
            "source.mat",
            "new.ruws"
        ])
        .status
        .code(),
        Some(2)
    );
    assert_eq!(fs::read(d.0.join("new.ruws")).unwrap(), first);
    assert!(
        run(&[
            "mat5",
            "--mxdouble-experimental",
            "export",
            "new.ruws",
            "new.mat"
        ])
        .status
        .success()
    );
    assert!(
        run(&[
            "mat5",
            "--mxdouble-experimental",
            "import",
            "new.mat",
            "again.ruws"
        ])
        .status
        .success()
    );
    assert_eq!(fs::read(d.0.join("again.ruws")).unwrap(), first);
    assert_eq!(fs::read(d.0.join("source.mat")).unwrap(), a);
}
