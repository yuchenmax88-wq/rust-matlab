use ruat::exchange::mat5::{Mat5, typed::TypedMat5};

#[derive(Clone, Copy)]
enum Order {
    Little,
    Big,
}
fn u32(e: Order, x: u32) -> [u8; 4] {
    match e {
        Order::Little => x.to_le_bytes(),
        Order::Big => x.to_be_bytes(),
    }
}
fn head(e: Order) -> Vec<u8> {
    let mut h = vec![b' '; 128];
    let desc = b"MATLAB 5.0 MAT-file, synthetic typed exact";
    h[..desc.len()].copy_from_slice(desc);
    h[116..124].fill(0);
    h[124..].copy_from_slice(match e {
        Order::Little => b"\0\x01IM",
        Order::Big => b"\x01\0MI",
    });
    h
}
fn tag(e: Order, kind: u32, bytes: &[u8]) -> Vec<u8> {
    let mut b = [
        u32(e, kind).as_slice(),
        u32(e, bytes.len() as u32).as_slice(),
        bytes,
    ]
    .concat();
    b.resize(b.len().next_multiple_of(8), 0);
    b
}
fn raw(e: Order, width: usize, words: &[u64]) -> Vec<u8> {
    words
        .iter()
        .flat_map(|&v| match e {
            Order::Little => v.to_le_bytes()[..width].to_vec(),
            Order::Big => v.to_be_bytes()[8 - width..].to_vec(),
        })
        .collect()
}
fn matrix(e: Order, name: &str, flag: u32, kind: u32, width: usize, values: &[u64]) -> Vec<u8> {
    let data = [
        tag(e, 6, &[u32(e, flag), u32(e, 0)].concat()),
        tag(e, 5, &[u32(e, 1), u32(e, values.len() as u32)].concat()),
        tag(e, 1, name.as_bytes()),
        tag(e, kind, &raw(e, width, values)),
    ]
    .concat();
    tag(e, 14, &data)
}
#[test]
fn exact_typed_file_to_file_preserves_class_words_and_order() {
    let classes = [
        (
            6,
            9,
            8,
            "Double",
            vec![0x8000000000000000, 1, 0x7fefffffffffffff],
        ),
        (7, 7, 4, "Single", vec![0x80000000, 1, 0x7f7fffff]),
        (8, 1, 1, "Int8", vec![0x80, 0x7f]),
        (9, 2, 1, "Uint8", vec![0, 0xff]),
        (10, 3, 2, "Int16", vec![0x8000, 0x7fff]),
        (11, 4, 2, "Uint16", vec![0, 0xffff]),
        (12, 5, 4, "Int32", vec![0x80000000, 0x7fffffff]),
        (13, 6, 4, "Uint32", vec![0, 0xffffffff]),
        (
            14,
            12,
            8,
            "Int64",
            vec![0x8000000000000000, 0x7fffffffffffffff],
        ),
        (15, 13, 8, "Uint64", vec![0, 0x0020000000000001, u64::MAX]),
        (0x209, 2, 1, "Logical", vec![0, 1, 0]),
    ];
    for e in [Order::Little, Order::Big] {
        let mats = classes
            .iter()
            .map(|(f, k, w, n, v)| matrix(e, n, *f, *k, *w, v))
            .collect::<Vec<_>>();
        let mut source = head(e);
        for mat in &mats {
            source.extend(mat);
        }
        let d = TypedMat5::decode(&source).unwrap();
        assert_eq!(d.variables().len(), 11);
        assert!(Mat5::decode(&source).is_err());
        assert!(Mat5::decode_exact(&source).is_err());
        assert_eq!(d.extract(&[]).unwrap().bytes, source);
        let chosen = d.extract(&["Uint64", "Single", "Logical"]).unwrap();
        let expected = [head(e), mats[1].clone(), mats[9].clone(), mats[10].clone()].concat();
        assert_eq!(chosen.bytes, expected);
        assert_eq!(chosen.selection.selected, ["Single", "Uint64", "Logical"]);
        let x = TypedMat5::decode(&chosen.bytes).unwrap();
        for (v, idx) in x.variables().iter().zip([1, 9, 10]) {
            let (_, _, w, _, raw_words) = &classes[idx];
            assert_eq!(v.width, *w);
            assert_eq!(&chosen.bytes[v.plane.clone()], &raw(e, *w, raw_words));
        }
        assert!(x.variables()[2].logical);
        assert!(d.extract(&["Missing"]).is_err());
        assert!(d.extract(&["Single", "Single"]).is_err());
    }
}
#[test]
fn typed_whole_carrier_refuses_unsupported_or_late_malformed_before_selection() {
    let e = Order::Little;
    let valid = matrix(e, "X", 6, 9, 8, &[0, 1]);
    let base = [head(e), valid.clone()].concat();
    assert!(Mat5::decode(&base).is_ok());
    let errors = [
        matrix(e, "Y", 7, 9, 8, &[0]),
        matrix(e, "Y", 0x209, 2, 1, &[2]),
        matrix(e, "Y", 7, 7, 4, &[0x7f800000]),
        matrix(e, "Y", 6, 9, 8, &[0x7ff0000000000000]),
        matrix(e, "Y", 0x806, 9, 8, &[0]),
        matrix(e, "Y", 0x406, 9, 8, &[0]),
        matrix(e, "Y", 16, 9, 8, &[0]),
        matrix(e, "X", 8, 1, 1, &[1]),
        tag(e, 15, &[1, 2, 3]),
        vec![1, 2, 3],
    ];
    for bad in errors {
        let bytes = [base.clone(), bad].concat();
        assert!(TypedMat5::decode(&bytes).is_err());
    }
    let mut pad = matrix(e, "Y", 8, 1, 1, &[1]);
    *pad.last_mut().unwrap() = 1;
    assert!(TypedMat5::decode(&[base.clone(), pad].concat()).is_err());
    let mut many = base;
    for i in 0..128 {
        many.extend(matrix(e, &format!("N{i}"), 8, 1, 1, &[0]));
    }
    assert!(
        TypedMat5::decode(&many)
            .unwrap_err()
            .contains("TYPED_LIMIT")
    );
}
