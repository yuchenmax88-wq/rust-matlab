//! Independent synthetic RFC1950 + Level5 transport fixtures, not MATLAB exports.
use ruat::exchange::mat5::Mat5;
use ruat_mat7_exact::decode;
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
#[derive(Clone, Copy)]
enum Order {
    Le,
    Be,
}
fn u32(e: Order, v: u32) -> [u8; 4] {
    match e {
        Order::Le => v.to_le_bytes(),
        Order::Be => v.to_be_bytes(),
    }
}
fn head(e: Order) -> Vec<u8> {
    let t = b"MATLAB 5.0 MAT-file, independent bounded compressed synthetic";
    let mut b = vec![b' '; 128];
    b[..t.len()].copy_from_slice(t);
    b[116..124].fill(0);
    b[124..].copy_from_slice(match e {
        Order::Le => b"\0\x01IM",
        Order::Be => b"\x01\0MI",
    });
    b
}
fn tag(e: Order, k: u32, data: &[u8], small: bool) -> Vec<u8> {
    let mut out = Vec::new();
    if small {
        assert!((1..=4).contains(&data.len()));
        out.extend(u32(e, ((data.len() as u32) << 16) | k));
        out.extend(data);
        out.resize(8, 0)
    } else {
        out.extend(u32(e, k));
        out.extend(u32(e, data.len() as u32));
        out.extend(data);
        out.resize(out.len().next_multiple_of(8), 0)
    }
    out
}
fn array(e: Order, name: &str, flag: u32) -> Vec<u8> {
    let f = [u32(e, flag), u32(e, 0)].concat();
    let dims = [u32(e, 1), u32(e, 2)].concat();
    let bytes = [
        tag(e, 6, &f, false),
        tag(e, 5, &dims, false),
        tag(e, 1, name.as_bytes(), true),
        tag(e, 2, &[1, 255], true),
    ]
    .concat();
    tag(e, 14, &bytes, false)
}
fn zlib(v: &[u8]) -> Vec<u8> {
    assert!(v.len() < 65536);
    let n = v.len() as u16;
    let mut out = vec![0x78, 1, 1];
    out.extend(n.to_le_bytes());
    out.extend((!n).to_le_bytes());
    out.extend(v);
    let (mut a, mut b) = (1u32, 0u32);
    for &x in v {
        a = (a + u32::from(x)) % 65521;
        b = (b + a) % 65521;
    }
    out.extend(((b << 16) | a).to_be_bytes());
    out
}
fn packed(e: Order, z: &[u8]) -> Vec<u8> {
    [u32(e, 15).as_slice(), &u32(e, z.len() as u32), z].concat()
}
fn member(e: Order, v: &[u8]) -> Vec<u8> {
    packed(e, &zlib(v))
}
fn error(b: &[u8], what: &str) {
    assert!(decode(b).unwrap_err().contains(what))
}
#[test]
fn exact_unpadded_members_both_orders_pass_through_b63_whole_codec() {
    for e in [Order::Le, Order::Be] {
        let v = array(e, "X", 6);
        let mut raw = head(e);
        let a = member(e, &v);
        assert_ne!(a.len() % 8, 0);
        let second = raw.len() + a.len();
        raw.extend(a);
        raw.extend(member(e, &array(e, "Y", 6)));
        let d = decode(&raw).unwrap();
        assert_eq!(d.members[1].header, second);
        assert_eq!(d.mat.components, 4);
        assert_eq!(d.inflater.accepted_members, 2);
        assert_eq!(d.inflater.calls, 2);
        assert_eq!(d.inflater.packed_bytes, d.inflater.consumed_bytes);
        let w = d.import(&["Y"]).unwrap().workspace;
        assert_eq!(w.get("Y").unwrap().values(), [1., 255.]);
        assert!(w.get("X").is_err());
        assert!(Mat5::decode(&raw).is_err());
        assert!(Mat5::decode_exact(&raw).is_err());
    }
}
#[test]
fn reject_nested_opaque_and_late_invalid_without_selection_bypass() {
    let e = Order::Le;
    let h = head(e);
    let m = array(e, "X", 6);
    let good = member(e, &m);
    let z = zlib(&m);
    let mut b = [
        h.as_slice(),
        &good,
        &member(e, &[m.as_slice(), m.as_slice()].concat()),
    ]
    .concat();
    error(&b, "P_MAT7_INNER");
    b = [h.as_slice(), &good, &member(e, &good)].concat();
    error(&b, "P_MAT7_INNER");
    b = [h.as_slice(), &good, &member(e, &array(e, "Y", 9))].concat();
    error(&b, "P_MAT5_STORAGE");
    b = [h.as_slice(), &good, &good].concat();
    error(&b, "P_MAT5_NAME");
    b = [
        h.as_slice(),
        &good,
        &packed(e, &[z.as_slice(), b"\0"].concat()),
    ]
    .concat();
    error(&b, "Trailing");
    b = [h.as_slice(), &good, b"\0"].concat();
    error(&b, "P_MAT7_FRAME");
}
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "ruat-mat7-optin-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn real_cli_atomic_and_data_only() {
    let e = Order::Le;
    let x = [head(e), member(e, &array(e, "A", 6))].concat();
    let t = Temp::new();
    fs::write(t.0.join("src.mat"), &x).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ruat-mat7-exact"))
            .current_dir(&t.0)
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&["inspect", "src.mat"]).status.success());
    assert!(
        run(&["import", "src.mat", "new.ruws", "A"])
            .status
            .success()
    );
    let out = fs::read(t.0.join("new.ruws")).unwrap();
    assert!(out.starts_with(b"ruat-workspace 1\nvar\tA\t1\t2\t1.0,255.0"));
    assert_eq!(
        run(&["import", "src.mat", "new.ruws"]).status.code(),
        Some(2)
    );
    assert_eq!(fs::read(t.0.join("new.ruws")).unwrap(), out);
    let invalid = [x.clone(), member(e, &array(e, "Bad", 0x206))].concat();
    fs::write(t.0.join("bad.mat"), invalid).unwrap();
    assert_eq!(
        run(&["import", "bad.mat", "discard.ruws", "A"])
            .status
            .code(),
        Some(2)
    );
    assert!(!t.0.join("discard.ruws").exists());
    assert_eq!(fs::read(t.0.join("src.mat")).unwrap(), x);
}
