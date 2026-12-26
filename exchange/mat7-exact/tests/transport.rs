//! Independent synthetic RFC1950 + Level5 transport fixtures, not MATLAB exports.
use ruat::{Matrix, Workspace, exchange::mat5::Mat5};
use ruat_mat7_exact::{decode, encode};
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

#[test]
fn export_exact_real_complex_selected_roundtrip_and_determinism() {
    let source = Workspace::parse(concat!(
        "ruat-workspace 2\n",
        "var\tA\t2\t3\t1,-0,5e-324,1.7976931348623157e308,-2,2.2250738585072014e-308\n",
        "complex\tLong_name\t2\t2\t1,2,-0,-4\t-0,0,5e-324,-3\n",
        "var\tZ\t1\t1\t9\n",
        "history\tnever_evaluate_this()\n"
    ))
    .unwrap();
    let out = encode(&source, &["Long_name", "A"]).unwrap();
    assert_eq!(out.selection.selected, ["A", "Long_name"]);
    assert_eq!(out.selection.excluded, ["Z"]);
    assert_eq!(out.history_entries_omitted, 1);
    assert!(out.total_prepaid_work <= 48 * 1024 * 1024);
    assert_eq!(
        out.total_prepaid_work,
        out.writer_prepaid_work + out.verification_prepaid_work
    );
    assert_eq!(
        out.bytes,
        encode(&source, &["A", "Long_name"]).unwrap().bytes
    );
    // Direct wire framing: two regular top-level tags without guessed padding.
    let n = u32::from_le_bytes(out.bytes[132..136].try_into().unwrap()) as usize;
    let second = 136 + n;
    assert_eq!(
        u32::from_le_bytes(out.bytes[second..second + 4].try_into().unwrap()),
        15
    );
    let read = decode(&out.bytes).unwrap();
    assert_eq!(read.members[1].header, second);
    let recovered = read.import(&[]).unwrap().workspace;
    assert!(recovered.history().is_empty());
    assert!(recovered.numeric("Z").is_err());
    for name in ["A", "Long_name"] {
        let expected = source.numeric(name).unwrap();
        let actual = recovered.numeric(name).unwrap();
        assert_eq!(actual.dims(), expected.dims());
        for (a, b) in std::iter::once(actual.real())
            .chain(actual.imaginary())
            .zip(std::iter::once(expected.real()).chain(expected.imaginary()))
        {
            assert_eq!(
                a.values().iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                b.values().iter().map(|v| v.to_bits()).collect::<Vec<_>>()
            );
        }
    }
    assert!(
        encode(&source, &["A", "A"])
            .unwrap_err()
            .contains("P_MAT5_SELECTION")
    );
    assert!(
        encode(&source, &["Missing"])
            .unwrap_err()
            .contains("P_MAT5_SELECTION")
    );
    assert!(
        encode(&Workspace::default(), &[])
            .unwrap_err()
            .contains("P_MAT5_SELECTION")
    );
}

#[test]
fn export_real_multi_block_matrix() {
    let mut ws = Workspace::default();
    let vals: Vec<f64> = (0..9000).map(|i| (i as f64 - 5000.) / 256.).collect();
    ws.insert("A", Matrix::new(1, vals.len(), vals.clone()).unwrap())
        .unwrap();
    let out = encode(&ws, &[]).unwrap();
    let n = u32::from_le_bytes(out.bytes[132..136].try_into().unwrap()) as usize;
    let member = &out.bytes[136..136 + n];
    assert_eq!(&member[..3], &[0x78, 1, 0]); // first stored block not last
    assert_eq!(member[2 + 5 + 65535], 1);
    let w = decode(&out.bytes).unwrap().import(&[]).unwrap().workspace;
    assert_eq!(w.get("A").unwrap().values(), vals);
}

#[test]
fn actual_export_cli_new_only_source_unchanged_and_history_not_executed() {
    let t = Temp::new();
    let raw = b"ruat-workspace 2\nvar\tA\t1\t2\t-0,1\ncomplex\tB\t1\t2\t3,4\t-0,5\nhistory\tunknown_function()\n";
    fs::write(t.0.join("input.ruws"), raw).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ruat-mat7-exact"))
            .current_dir(&t.0)
            .args(args)
            .output()
            .unwrap()
    };
    let success = run(&["export", "input.ruws", "new.mat", "B", "A"]);
    assert!(
        success.status.success(),
        "{}",
        String::from_utf8_lossy(&success.stdout)
    );
    assert!(String::from_utf8_lossy(&success.stdout).contains(r#""history_entries_omitted":1"#));
    assert!(success.stderr.is_empty());
    let bytes = fs::read(t.0.join("new.mat")).unwrap();
    assert!(run(&["inspect", "new.mat"]).status.success());
    assert!(
        run(&["import", "new.mat", "recovered.ruws"])
            .status
            .success()
    );
    let recovered = fs::read_to_string(t.0.join("recovered.ruws")).unwrap();
    assert!(!recovered.contains("history"));
    assert_eq!(
        run(&["export", "input.ruws", "new.mat"]).status.code(),
        Some(2)
    );
    assert_eq!(fs::read(t.0.join("new.mat")).unwrap(), bytes);
    assert_eq!(
        run(&["export", "input.ruws", "bad.mat", "Missing"])
            .status
            .code(),
        Some(2)
    );
    assert!(!t.0.join("bad.mat").exists());
    assert_eq!(fs::read(t.0.join("input.ruws")).unwrap(), raw);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(t.0.join("input.ruws"), t.0.join("link.ruws")).unwrap();
        assert_eq!(
            run(&["export", "link.ruws", "link.mat"]).status.code(),
            Some(2)
        );
        assert!(!t.0.join("link.mat").exists());
    }
    assert!(fs::read_dir(&t.0).unwrap().all(|e| {
        !e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".ruat-stage-")
    }));
}

#[test]
fn export_combined_work_ceiling_is_not_relaxed_at_native_scalar_limit() {
    let mut ws = Workspace::default();
    let values: Vec<f64> = (0..100_000).map(|i| (i % 17) as f64 - 8.).collect();
    ws.insert("A", Matrix::new(1, values.len(), values.clone()).unwrap())
        .unwrap();
    let ok = encode(&ws, &[]).unwrap();
    assert!(ok.total_prepaid_work <= 48 * 1024 * 1024);
    assert_eq!(decode(&ok.bytes).unwrap().mat.components, 100_000);
    let real = Matrix::new(1, values.len(), values.clone()).unwrap();
    let imaginary = Matrix::new(1, values.len(), values).unwrap();
    ws.insert_numeric("A", ruat::Numeric::complex(real, imaginary).unwrap())
        .unwrap();
    let err = encode(&ws, &[]).unwrap_err();
    assert!(
        err.contains("P_MAT7_EXPORT_VERIFY") && err.contains("WorkLimit"),
        "{err}"
    );
}

#[test]
fn mixed_transport_is_explicit_and_accounts_for_direct_and_zlib_bytes() {
    use ruat_mat7_exact::decode_mixed;
    for e in [Order::Le, Order::Be] {
        let x = array(e, "X", 6);
        let y = array(e, "Y", 6);
        let z = array(e, "Z", 6);
        let packed_y = member(e, &y);
        for first_direct in [true, false] {
            let mut raw = head(e);
            if first_direct {
                raw.extend(&x);
                raw.extend(&packed_y);
            } else {
                raw.extend(&packed_y);
                raw.extend(&x);
            }
            raw.extend(&z);
            let d = decode_mixed(&raw).unwrap();
            assert_eq!(
                (d.direct_members, d.compressed_members, d.direct_bytes),
                (2, 1, x.len() + z.len())
            );
            assert_eq!(d.mat.components, 6);
            let mut wire = 128;
            let mut clear = 128;
            for m in &d.members {
                assert_eq!(m.wire_offset, wire);
                assert_eq!(m.clear_offset, clear);
                wire += m.wire_bytes;
                clear += m.clear_bytes;
                if m.kind == "miMATRIX" {
                    assert_eq!(m.wire_sha256, m.clear_sha256);
                    assert_eq!(
                        (m.packed_offset, m.packed_bytes, m.calls, m.work),
                        (None, None, 0, 0)
                    );
                } else {
                    assert_eq!(m.packed_offset, Some(m.wire_offset + 8));
                    assert_eq!(m.packed_bytes, Some(m.wire_bytes - 8));
                    assert!(m.calls > 0 && m.work > 0);
                }
            }
            assert_eq!(wire, raw.len());
            assert_eq!(clear, d.clear_bytes);
            assert_eq!(d.inflater.decoded_bytes, y.len());
            assert_eq!(d.inflater.packed_bytes, packed_y.len() - 8);
            assert_eq!(
                d.total_prepaid_work,
                d.adapter_prepaid_work + d.inflater.work
            );
            let w = d.import(&["Y"]).unwrap().workspace;
            assert_eq!(w.get("Y").unwrap().values(), [1., 255.]);
            assert!(w.get("X").is_err());
            assert!(decode(&raw).unwrap_err().contains("P_MAT7_TOP"));
            assert!(Mat5::decode_exact(&raw).is_err());
        }
        let all_direct = [head(e), x.clone(), z.clone()].concat();
        let all_zlib = [head(e), member(e, &x), member(e, &z)].concat();
        assert!(decode_mixed(&all_direct).is_err());
        assert!(decode_mixed(&all_zlib).is_err());
        assert!(Mat5::decode_exact(&all_direct).is_ok());
        assert!(decode(&all_zlib).is_ok());
    }
}

#[test]
fn mixed_transport_negative_members_cannot_hide_behind_selection() {
    use ruat_mat7_exact::decode_mixed;
    let e = Order::Le;
    let x = array(e, "X", 6);
    let y = array(e, "Y", 6);
    let bad_class = array(e, "Z", 5);
    let valid = [head(e), x.clone(), member(e, &y)].concat();
    let mut corrupt = zlib(&array(e, "Z", 6));
    let last = corrupt.len() - 1;
    corrupt[last] ^= 1;
    let mut suffix = zlib(&array(e, "Z", 6));
    suffix.push(0);
    let mut bad_length = array(e, "Z", 6);
    bad_length[4..8].copy_from_slice(&u32(e, u32::MAX));
    let malformed = [
        [valid.clone(), member(e, &x)].concat(),
        [valid.clone(), bad_class.clone()].concat(),
        [valid.clone(), member(e, &bad_class)].concat(),
        [valid.clone(), bad_length].concat(),
        [valid.clone(), packed(e, &corrupt)].concat(),
        [valid.clone(), packed(e, &suffix)].concat(),
        [
            valid.clone(),
            member(e, &[array(e, "Z", 6), array(e, "W", 6)].concat()),
        ]
        .concat(),
        [valid.clone(), member(e, &member(e, &array(e, "Z", 6)))].concat(),
        [valid.clone(), vec![0]].concat(),
        [valid.clone(), tag(e, 8, &[1, 2, 3, 4], false)].concat(),
        [valid.clone(), {
            let mut t = tag(e, 14, &[1, 2, 3], false);
            *t.last_mut().unwrap() = 1;
            t
        }]
        .concat(),
    ];
    for (i, raw) in malformed.into_iter().enumerate() {
        assert!(decode_mixed(&raw).is_err(), "malformed case {i}");
    }
    let mut many = valid.clone();
    for _ in 0..127 {
        many.extend(&x);
    }
    assert!(decode_mixed(&many).unwrap_err().contains("MIXED_LIMIT"));
}
