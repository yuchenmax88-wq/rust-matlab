use ruat_zlib_bounded::{Batch, Fault, Policy};
// Independently constructed stored blocks, no compressor dependency or DEFLATE code generation at runtime.
fn zlib(parts: &[&[u8]]) -> Vec<u8> {
    let mut b = vec![0x78, 0x01];
    let (mut a, mut c) = (1u32, 0u32);
    for (i, p) in parts.iter().enumerate() {
        let n = p.len() as u16;
        b.push(u8::from(i + 1 == parts.len()));
        b.extend_from_slice(&n.to_le_bytes());
        b.extend_from_slice(&(!n).to_le_bytes());
        b.extend_from_slice(p);
        for &x in *p {
            a = (a + u32::from(x)) % 65521;
            c = (c + a) % 65521;
        }
    }
    b.extend_from_slice(&((c << 16) | a).to_be_bytes());
    b
}
#[test]
fn exact_caps_and_work_are_charged() {
    let body = [17; 64];
    let z = zlib(&[&body]);
    let mut p = Policy::narrow();
    p.expanded_member = 64;
    p.expanded_total = 64;
    p.work = 4096 + 2 * z.len() + 4 * 65 + 4096;
    let mut b = Batch::new(p).unwrap();
    let v = b.decode(&z).unwrap();
    assert_eq!(v, body);
    assert_eq!(v.capacity(), v.len());
    let l = b.ledger();
    assert_eq!(l.decoded_bytes, 64);
    assert_eq!(l.work, p.work);
    assert_eq!(l.consumed_bytes, z.len());
    assert_eq!(l.produced_bytes, 64);
    assert_eq!(l.calls, 1);
    assert_eq!(l.reserved_bytes, 65);
    let mut short = Batch::new(Policy {
        work: p.work - 1,
        ..p
    })
    .unwrap();
    assert_eq!(short.decode(&z), Err(Fault::WorkLimit));
    assert_eq!(short.ledger().calls, 0);
    assert_eq!(short.decode(&z), Err(Fault::Poisoned));
    let mut short = Batch::new(Policy {
        expanded_member: 63,
        expanded_total: 63,
        work: Policy::narrow().work,
        ..p
    })
    .unwrap();
    assert_eq!(short.decode(&z), Err(Fault::OutputLimit));
    assert_eq!(short.ledger().decoded_bytes, 0);
    assert_eq!(short.ledger().produced_bytes, 64);
}
#[test]
fn exact_block_and_total_call_budgets() {
    let x = [0];
    let a = zlib(&[x.as_slice(); 128]);
    let mut b = Batch::new(Policy::narrow()).unwrap();
    for _ in 0..4 {
        assert_eq!(b.decode(&a).unwrap(), [0; 128]);
    }
    assert_eq!(b.ledger().calls, 512);
    assert_eq!(b.decode(&zlib(&[&x])), Err(Fault::BlockLimit));
    assert_eq!(b.ledger().accepted_members, 4);
    let mut b = Batch::new(Policy::narrow()).unwrap();
    assert_eq!(
        b.decode(&zlib(&[x.as_slice(); 129])),
        Err(Fault::BlockLimit)
    );
    assert_eq!(b.ledger().calls, 128);
    assert!(b.ledger().failed);
}
#[test]
fn no_suffix_concat_or_bad_adler_and_truncated() {
    let r = zlib(&[b"X"]);
    for tail in [b"\0".as_slice(), r.as_slice()] {
        let mut b = Batch::new(Policy::narrow()).unwrap();
        assert_eq!(
            b.decode(&[r.as_slice(), tail].concat()),
            Err(Fault::Trailing)
        );
        assert!(b.ledger().failed);
    }
    let mut x = r.clone();
    *x.last_mut().unwrap() ^= 1;
    let mut b = Batch::new(Policy::narrow()).unwrap();
    assert_eq!(b.decode(&x), Err(Fault::Checksum));
    for end in 0..r.len() {
        assert!(
            Batch::new(Policy::narrow())
                .unwrap()
                .decode(&r[..end])
                .is_err(),
            "{end}"
        );
    }
}
#[test]
fn limits_no_raise_and_batch_allocation() {
    let a = zlib(&[b"ABCD"]);
    let p = Policy {
        expanded_member: 4,
        expanded_total: 8,
        packed_member: a.len(),
        packed_total: 2 * a.len(),
        members: 2,
        ..Policy::narrow()
    };
    let mut b = Batch::new(p).unwrap();
    assert_eq!(b.decode(&a).unwrap(), b"ABCD");
    assert_eq!(b.decode(&a).unwrap(), b"ABCD");
    assert_eq!(b.ledger().accepted_members, 2);
    assert_eq!(b.ledger().decoded_bytes, 8);
    assert_eq!(b.decode(&a), Err(Fault::Limit));
    assert!(
        Batch::new(Policy {
            ratio: 65,
            ..Policy::narrow()
        })
        .is_err()
    );
}
