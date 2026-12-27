#![cfg(feature = "runtime-factor-dispatch-experimental")]
// Public synthetic direct-vs-tagged regression. No private data or instrumentation.
use lu::LuLimitsV1 as Limits;
use ruat::runtime_experimental::host::decomposition_v1 as d;
use ruat::runtime_experimental::host::{Handle, InputSpec, JobLimits, RepeatPlan, execute_repeat};
use ruat::runtime_experimental::host::{chol_v1 as chol, factor_v1 as lu, qr_v1 as qr};
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicBool, Ordering},
};
include!("fixtures/dispatcher_wrapper_public_table.inc.rs");
fn hx(w: [u8; 32]) -> String {
    w.iter().map(|b| format!("{b:02x}")).collect()
}
fn words(h: &Handle) -> Vec<u64> {
    h.array_f64_span()
        .unwrap()
        .iter()
        .map(|x| x.to_bits())
        .collect()
}
fn hexwords(w: &[u64]) -> String {
    w.iter()
        .map(|v| format!("{v:016x}"))
        .collect::<Vec<_>>()
        .join(",")
}
type Key = (&'static str, [u64; 2], u64, [i64; 2], bool);
#[derive(Default)]
struct Bank {
    parents: BTreeMap<&'static str, Handle>,
    views: BTreeMap<Key, Handle>,
}
fn check_descriptor(c: &CarrierDef, h: &Handle, parent: &Handle) {
    let d = h.array_descriptor().unwrap();
    let mut ax = [0u64; 8];
    ax[..2].copy_from_slice(&c.shape);
    let mut pa = [0u64; 8];
    pa[..2].copy_from_slice(&c.parent);
    let mut st = [0i64; 8];
    st[..2].copy_from_slice(&c.strides);
    assert_eq!(
        (
            d.rank,
            d.axes,
            d.logical,
            d.parent_rank,
            d.parent_axes,
            d.strides,
            d.offset_elements,
            d.backing_bytes,
            d.read_only_view
        ),
        (
            2,
            ax,
            c.shape[0] * c.shape[1],
            2,
            pa,
            st,
            c.offset,
            c.capacity,
            c.view
        )
    );
    assert!(h.shares_backing(parent));
    assert_eq!(h.same_handle(parent), !c.view);
    assert_eq!(words(parent), c.raw);
    for j in 0..c.shape[1] {
        for i in 0..c.shape[0] {
            assert_eq!(
                h.array_f64_at(&[i + 1, j + 1]).unwrap().to_bits(),
                c.visible[(i + j * c.shape[0]) as usize]
            );
        }
    }
}
impl Bank {
    fn get(&mut self, c: &CarrierDef) -> Handle {
        if let std::collections::btree_map::Entry::Vacant(slot) = self.parents.entry(c.owner) {
            let v = c
                .raw
                .iter()
                .copied()
                .map(f64::from_bits)
                .collect::<Vec<_>>()
                .into_boxed_slice()
                .into_vec();
            let ptr = v.as_ptr();
            assert_eq!(v.capacity(), v.len());
            let h = Handle::dense_f64_nd(&c.parent, v).unwrap();
            assert_eq!(h.array_f64_span().unwrap().as_ptr(), ptr);
            slot.insert(h);
        }
        let parent = &self.parents[c.owner];
        let key = (c.owner, c.shape, c.offset, c.strides, c.view);
        if let Some(h) = self.views.get(&key) {
            check_descriptor(c, h, parent);
            return h.clone();
        }
        let mut h = parent.clone();
        if c.view {
            let pos = [c.offset % c.parent[0] + 1, c.offset / c.parent[0] + 1];
            let canonical = [1, c.parent[0] as i64];
            for i in 0..2 {
                assert_eq!(c.strides[i] % canonical[i], 0);
                let step = c.strides[i] / canonical[i];
                assert_ne!(step, 0);
                if pos[i] != 1 || c.shape[i] != c.parent[i] || step != 1 {
                    h = h.slice_nd(i as u64 + 1, pos[i], c.shape[i], step).unwrap();
                }
            }
            if h.same_handle(parent) {
                h = h.reshape_nd(&c.shape).unwrap();
            }
        }
        check_descriptor(c, &h, parent);
        self.views.insert(key, h.clone());
        h
    }
    fn check(&self, c: &CarrierDef, h: &Handle) {
        check_descriptor(c, h, &self.parents[c.owner]);
    }
}
fn owned(x: &Handle, shape: [u64; 2], a: &Handle, b: &Handle) {
    let d = x.array_descriptor().unwrap();
    let mut ax = [0u64; 8];
    ax[..2].copy_from_slice(&shape);
    let mut st = [0i64; 8];
    st[..2].copy_from_slice(&[1, shape[0] as i64]);
    assert_eq!(
        (
            d.rank,
            d.axes,
            d.logical,
            d.parent_rank,
            d.parent_axes,
            d.strides,
            d.offset_elements,
            d.backing_bytes,
            d.read_only_view
        ),
        (
            2,
            ax,
            shape[0] * shape[1],
            2,
            ax,
            st,
            0,
            8 * shape[0] * shape[1],
            false
        )
    );
    assert!(!x.shares_backing(a) && !x.shares_backing(b) && !x.same_handle(a) && !x.same_handle(b));
}
macro_rules! limits {
    ($q:expr) => {
        Limits {
            resident_bytes: $q.resident_bytes,
            work: $q.work,
            payload_bytes: $q.payload_bytes,
            response_bytes: $q.response_bytes,
        }
    };
}
macro_rules! meta {
    (lu,$f:expr,$e:expr) => {{
        assert_eq!(
            ($f.eps().to_bits(), $f.algorithm(), $f.profile()),
            ($e.threshold, "dense-lu-pp-suffix-v1", "ordinary-f64-v1")
        );
        format!("eps={:016x};n={}", $f.eps().to_bits(), $f.n())
    }};
    (qr,$f:expr,$e:expr) => {{
        assert_eq!(
            (
                $f.rank_threshold().to_bits(),
                $f.initial_max_norm().to_bits(),
                $f.algorithm(),
                $f.profile(),
                $f.condition_status()
            ),
            (
                $e.threshold,
                $e.initial,
                "dense-qr-cp-householder-v1",
                "ordinary-f64-v1",
                "not_estimated"
            )
        );
        assert_eq!($f.numerical_rank(), $f.n());
        format!(
            "rank_threshold={:016x};initial={:016x};m={};n={};rank={};condition={}",
            $f.rank_threshold().to_bits(),
            $f.initial_max_norm().to_bits(),
            $f.m(),
            $f.n(),
            $f.numerical_rank(),
            $f.condition_status()
        )
    }};
    (chol,$f:expr,$e:expr) => {{
        assert_eq!(
            (
                $f.threshold().to_bits(),
                $f.algorithm(),
                $f.profile(),
                $f.condition_status()
            ),
            (
                $e.threshold,
                "dense-chol-llt-v1",
                "ordinary-f64-v1",
                "not_estimated"
            )
        );
        format!(
            "threshold={:016x};n={};condition={}",
            $f.threshold().to_bits(),
            $f.n(),
            $f.condition_status()
        )
    }};
}
macro_rules! unpack {
    (lu,$o:expr) => {
        ($o, None::<Handle>)
    };
    (chol,$o:expr) => {
        ($o, None::<Handle>)
    };
    (qr,$o:expr) => {{
        let (x, r) = $o;
        (x, Some(r))
    }};
}
macro_rules! fmeta {
    ($backend:ident,$f:expr,$e:expr,$a:expr,$shape:expr) => {{
        assert_eq!($f.shape(), $shape);
        assert_eq!($f.source_descriptor(), $a.array_descriptor().unwrap());
        assert!(
            $f.source_same_handle($a)
                && $f.source_shares_backing($a)
                && $f.source_handle().same_handle($a)
        );
        assert_eq!(hx($f.source_digest()), $e.source);
        assert_eq!(hx($f.factor_digest()), $e.factor);
        assert_eq!($f.scale().to_bits(), $e.scale);
        meta!($backend, $f, $e)
    }};
}
const CHARGE: d::DispatchChargeV1 = d::DispatchChargeV1 {
    resident_bytes: 0,
    work: 256,
    payload_bytes: 2048,
    response_bytes: 0,
};
fn selection(name: &str) -> d::SelectionV1 {
    let algo = match name {
        "lu" => d::AlgorithmV1::DenseLuPpSuffixV1,
        "qr" => d::AlgorithmV1::DenseQrCpHouseholderV1,
        "chol" => d::AlgorithmV1::DenseCholLltV1,
        _ => panic!("bad reference route"),
    };
    d::SelectionV1::new(algo, d::ProfileV1::OrdinaryF64V1).unwrap()
}
fn aggregate(l: Limits) -> Limits {
    Limits {
        work: l.work.checked_add(256).unwrap(),
        payload_bytes: l.payload_bytes.checked_add(2048).unwrap(),
        ..l
    }
}
fn effective(l: Limits) -> Limits {
    Limits {
        work: l.work - 256,
        payload_bytes: l.payload_bytes - 2048,
        ..l
    }
}
fn qtot(l: Limits) -> d::AggregateTotalsV1 {
    d::AggregateTotalsV1 {
        resident_bytes: l.resident_bytes,
        work: l.work + 256,
        payload_bytes: l.payload_bytes + 2048,
        response_bytes: l.response_bytes,
    }
}
fn unwrap_out(o: d::SolveOutputV1, name: &str) -> (Handle, Option<Handle>) {
    match o {
        d::SolveOutputV1::Square { solution } => {
            assert_ne!(name, "qr");
            (solution, None)
        }
        d::SolveOutputV1::LeastSquares {
            solution,
            transformed_residual_norm,
        } => {
            assert_eq!(name, "qr");
            (solution, Some(transformed_residual_norm))
        }
    }
}
macro_rules! tag_error {
    (lu,$e:expr) => {
        d::DispatchErrorV1::Lu($e)
    };
    (qr,$e:expr) => {
        d::DispatchErrorV1::Qr($e)
    };
    (chol,$e:expr) => {
        d::DispatchErrorV1::Chol($e)
    };
}
macro_rules! factor_detail {
    (lu,$q:expr) => {
        d::FactorQuoteDetailV1::Lu($q)
    };
    (qr,$q:expr) => {
        d::FactorQuoteDetailV1::Qr($q)
    };
    (chol,$q:expr) => {
        d::FactorQuoteDetailV1::Chol($q)
    };
}
macro_rules! solve_detail {
    (lu,$q:expr) => {
        d::SolveQuoteDetailV1::Lu($q)
    };
    (qr,$q:expr) => {
        d::SolveQuoteDetailV1::Qr($q)
    };
    (chol,$q:expr) => {
        d::SolveQuoteDetailV1::Chol($q)
    };
}
macro_rules! f_receipt {
    (lu,$q:expr) => {
        d::FactorReceiptDetailV1::Lu($q)
    };
    (qr,$q:expr) => {
        d::FactorReceiptDetailV1::Qr($q)
    };
    (chol,$q:expr) => {
        d::FactorReceiptDetailV1::Chol($q)
    };
}
macro_rules! s_receipt {
    (lu,$q:expr) => {
        d::SolveReceiptDetailV1::Lu($q)
    };
    (qr,$q:expr) => {
        d::SolveReceiptDetailV1::Qr($q)
    };
    (chol,$q:expr) => {
        d::SolveReceiptDetailV1::Chol($q)
    };
}
macro_rules! tagged_inner {
    (lu,$f:expr) => {{
        assert!($f.as_qr().is_none() && $f.as_cholesky().is_none());
        $f.as_lu().unwrap()
    }};
    (qr,$f:expr) => {{
        assert!($f.as_lu().is_none() && $f.as_cholesky().is_none());
        $f.as_qr().unwrap()
    }};
    (chol,$f:expr) => {{
        assert!($f.as_lu().is_none() && $f.as_qr().is_none());
        $f.as_cholesky().unwrap()
    }};
}
fn tagged_meta(f: &d::FactorHandleV1, sel: d::SelectionV1, a: &Handle, e: FExpected) {
    assert_eq!(f.selection(), sel);
    assert_eq!(
        f.shape(),
        [
            a.array_descriptor().unwrap().axes[0],
            a.array_descriptor().unwrap().axes[1]
        ]
    );
    assert_eq!(f.scale().to_bits(), e.scale);
    assert_eq!(hx(f.source_digest()), e.source);
    assert_eq!(hx(f.factor_digest()), e.factor);
    assert!(
        f.source_same_handle(a) && f.source_shares_backing(a) && f.source_handle().same_handle(a)
    );
    // Tagged source must contain the exact existing descriptor.
    assert_eq!(
        f.source_descriptor(),
        d::SourceDescriptorV1::Dense(a.array_descriptor().unwrap())
    );
    assert_eq!(f.condition_status(), d::ConditionStatusV1::NotEstimated);
    assert_eq!(f.condition_status().name(), "not_estimated");
}
macro_rules! compare_route {
    ($backend:ident,$c:expr,$route:expr,$bank:expr,$a:expr,$counts:expr) => {{
        let c = $c;
        let r = $route;
        let a = $a;
        let bnk = &mut $bank;
        let name = r.name;
        let e = r.factor;
        let sel = selection(name);
        let flag = AtomicBool::new(false);
        let q = $backend::factor_quote(a);
        let tq = d::factor_quote(sel, a);
        println!("D_BASE|{}|{}|FQ|{:?}", c.label, name, q);
        let (dl, al) = if let Ok(ref q) = q {
            assert_ne!(e.status, 2);
            let tq = tq.unwrap();
            let l = limits!(q);
            assert_eq!(
                (tq.selection, tq.detail, tq.totals, tq.charge),
                (sel, factor_detail!($backend, *q), qtot(l), CHARGE)
            );
            (l, aggregate(l))
        } else {
            let er = q.as_ref().err().unwrap();
            assert_eq!(e.status, 2);
            assert_eq!(er.code, e.code);
            assert_eq!(tq.err().unwrap(), tag_error!($backend, *er));
            (effective(Limits::default()), Limits::default())
        };
        let z = $backend::factor(a, dl, &flag);
        let tz = d::factor(sel, a, al, &flag);
        bnk.check(&c.a, a);
        if e.status != 0 {
            assert!(r.solves.is_empty());
            let err = z.err().expect("unexpected direct factor success");
            assert_eq!(err.code, e.code);
            assert_eq!(tz.err().unwrap(), tag_error!($backend, err));
            println!("D_BASE|{}|{}|FE|{:?}", c.label, name, err);
            $counts.0[e.status as usize] += 1;
        } else {
            let (f, receipt) = z.unwrap();
            let (tf, tr) = tz.unwrap();
            let ex = fmeta!($backend, f, e, a, c.a.shape);
            tagged_meta(&tf, sel, a, e);
            let _ = fmeta!($backend, tagged_inner!($backend, tf), e, a, c.a.shape);
            assert_eq!(
                (
                    tr.selection,
                    tr.detail,
                    tr.charge,
                    tr.reserved_work_total,
                    tr.numeric_resident_bytes()
                ),
                (
                    sel,
                    f_receipt!($backend, receipt),
                    CHARGE,
                    receipt.reserved_work + 256,
                    receipt.factor_numeric_resident_bytes
                )
            );
            let copy = tf.clone();
            let moved = d::FactorHandleV1::from(f.clone());
            tagged_meta(&copy, sel, a, e);
            tagged_meta(&moved, sel, a, e);
            let _ = fmeta!($backend, tagged_inner!($backend, moved), e, a, c.a.shape);
            println!("D_BASE|{}|{}|FR|{:?}", c.label, name, receipt);
            println!(
                "D_BASE|{}|{}|FM|{}|{}|{:016x}|{}|{:?}|{}|{}|{}",
                c.label,
                name,
                hx(f.source_digest()),
                hx(f.factor_digest()),
                f.scale().to_bits(),
                ex,
                f.source_descriptor(),
                f.source_same_handle(a),
                f.source_shares_backing(a),
                f.source_handle().same_handle(a)
            );
            $counts.0[0] += 1;
            if c.label == "common-spd" {
                for (k, short) in [
                    (
                        "B",
                        Limits {
                            resident_bytes: al.resident_bytes - 1,
                            ..al
                        },
                    ),
                    (
                        "W",
                        Limits {
                            work: al.work - 1,
                            ..al
                        },
                    ),
                    (
                        "P",
                        Limits {
                            payload_bytes: al.payload_bytes - 1,
                            ..al
                        },
                    ),
                ] {
                    let er = $backend::factor(a, effective(short), &flag).err().unwrap();
                    assert_eq!(
                        d::factor(sel, a, short, &flag).err().unwrap(),
                        tag_error!($backend, er)
                    );
                    println!("D_BASE|{}|{}|FCAP{}|{:?}", c.label, name, k, er);
                }
                flag.store(true, Ordering::Release);
                let er = $backend::factor(a, dl, &flag).err().unwrap();
                assert_eq!(er.code, "R_CANCELLED");
                assert_eq!(
                    d::factor(sel, a, al, &flag).err().unwrap(),
                    tag_error!($backend, er)
                );
                // Valid overhead but concrete backing-short retains direct Entry cancel precedence.
                let short = Limits {
                    resident_bytes: al.resident_bytes - 1,
                    ..al
                };
                assert_eq!(
                    d::factor(sel, a, short, &flag).err().unwrap(),
                    tag_error!($backend, er)
                );
                println!("D_BASE|{}|{}|FCANCEL|{:?}", c.label, name, er);
                flag.store(false, Ordering::Release);
            }
            let mut prior = Vec::<(Handle, Vec<u64>)>::new();
            for (si, s) in r.solves.iter().enumerate() {
                let carrier = &c.b[s.index];
                let b = bnk.get(carrier);
                let q = f.solve_quote(&b);
                let tq = tf.solve_quote(&b);
                println!("D_BASE|{}|{}|{}|SQ|{:?}", c.label, name, s.label, q);
                let (sl, sa) = if let Ok(ref q) = q {
                    assert_ne!(s.status, 2);
                    let tq = tq.unwrap();
                    let l = limits!(q);
                    assert_eq!(
                        (tq.selection, tq.detail, tq.totals, tq.charge),
                        (sel, solve_detail!($backend, *q), qtot(l), CHARGE)
                    );
                    (l, aggregate(l))
                } else {
                    let er = q.as_ref().err().unwrap();
                    assert_eq!(s.status, 2);
                    assert_eq!(er.code, s.code);
                    assert_eq!(tq.err().unwrap(), tag_error!($backend, *er));
                    (effective(Limits::default()), Limits::default())
                };
                if c.label == "common-spd" && si == 0 {
                    for (k, short) in [
                        (
                            "B",
                            Limits {
                                resident_bytes: sa.resident_bytes - 1,
                                ..sa
                            },
                        ),
                        (
                            "W",
                            Limits {
                                work: sa.work - 1,
                                ..sa
                            },
                        ),
                        (
                            "P",
                            Limits {
                                payload_bytes: sa.payload_bytes - 1,
                                ..sa
                            },
                        ),
                    ] {
                        let er = f.solve(&b, effective(short), &flag).err().unwrap();
                        assert_eq!(
                            tf.solve(&b, short, &flag).err().unwrap(),
                            tag_error!($backend, er)
                        );
                        println!("D_BASE|{}|{}|{}|SCAP{}|{:?}", c.label, name, s.label, k, er);
                    }
                    flag.store(true, Ordering::Release);
                    let er = f.solve(&b, sl, &flag).err().unwrap();
                    assert_eq!(er.code, "R_CANCELLED");
                    assert_eq!(
                        tf.solve(&b, sa, &flag).err().unwrap(),
                        tag_error!($backend, er)
                    );
                    let short = Limits {
                        resident_bytes: sa.resident_bytes - 1,
                        ..sa
                    };
                    assert_eq!(
                        tf.solve(&b, short, &flag).err().unwrap(),
                        tag_error!($backend, er)
                    );
                    println!("D_BASE|{}|{}|{}|SCANCEL|{:?}", c.label, name, s.label, er);
                    flag.store(false, Ordering::Release);
                }
                let z = f.solve(&b, sl, &flag);
                let tz = if si.is_multiple_of(2) {
                    tf.solve(&b, sa, &flag)
                } else {
                    copy.solve(&b, sa, &flag)
                };
                bnk.check(carrier, &b);
                bnk.check(&c.a, a);
                tagged_meta(&tf, sel, a, e);
                tagged_meta(&copy, sel, a, e);
                if s.status != 0 {
                    let err = z.err().expect("unexpected direct solve success");
                    assert_eq!(err.code, s.code);
                    assert_eq!(tz.err().unwrap(), tag_error!($backend, err));
                    println!("D_BASE|{}|{}|{}|SE|{:?}", c.label, name, s.label, err);
                    $counts.1[s.status as usize] += 1;
                } else {
                    let (out, receipt) = z.unwrap();
                    let (tout, tr) = tz.unwrap();
                    let (x, rr) = unpack!($backend, out);
                    let (tx, trr) = unwrap_out(tout, name);
                    assert_eq!(
                        (
                            tr.selection,
                            tr.detail,
                            tr.charge,
                            tr.reserved_work_total,
                            tr.numeric_resident_bytes()
                        ),
                        (
                            sel,
                            s_receipt!($backend, receipt),
                            CHARGE,
                            receipt.reserved_work + 256,
                            receipt.solve_numeric_resident_bytes
                        )
                    );
                    owned(&x, [c.a.shape[1], carrier.shape[1]], a, &b);
                    owned(&tx, [c.a.shape[1], carrier.shape[1]], a, &b);
                    assert!(!x.shares_backing(&tx));
                    assert_eq!(
                        tx.array_descriptor().unwrap(),
                        x.array_descriptor().unwrap()
                    );
                    let w = words(&x);
                    assert_eq!(w, s.x);
                    assert_eq!(words(&tx), w);
                    // Moved already-computed direct factor accepted with same exact solve,
                    // no implicit route changes or output carrier conversion.
                    if si == 0 {
                        let (mo, mr) = moved.solve(&b, sa, &flag).unwrap();
                        assert_eq!(mr, tr);
                        let (mx, mrr) = unwrap_out(mo, name);
                        assert_eq!(words(&mx), w);
                        assert_eq!(mrr.as_ref().map(words), rr.as_ref().map(words));
                    }
                    println!("D_BASE|{}|{}|{}|SR|{:?}", c.label, name, s.label, receipt);
                    println!(
                        "D_BASE|{}|{}|{}|SX|{:?}|{}",
                        c.label,
                        name,
                        s.label,
                        tx.array_descriptor().unwrap(),
                        hexwords(&w)
                    );
                    prior.push((tx.clone(), w));
                    match (rr, trr) {
                        (Some(rr), Some(trr)) => {
                            owned(&rr, [1, carrier.shape[1]], a, &b);
                            owned(&trr, [1, carrier.shape[1]], a, &b);
                            assert!(!trr.shares_backing(&tx) && !rr.shares_backing(&trr));
                            let w = words(&rr);
                            assert_eq!(w, s.res);
                            assert_eq!(words(&trr), w);
                            assert_eq!(
                                trr.array_descriptor().unwrap(),
                                rr.array_descriptor().unwrap()
                            );
                            println!(
                                "D_BASE|{}|{}|{}|SS|{:?}|{}",
                                c.label,
                                name,
                                s.label,
                                trr.array_descriptor().unwrap(),
                                hexwords(&w)
                            );
                            prior.push((trr, w));
                        }
                        (None, None) => assert!(s.res.is_empty()),
                        _ => panic!("output kind changed"),
                    }
                    $counts.1[0] += 1;
                }
                for (h, w) in &prior {
                    assert_eq!(words(h), *w);
                }
            }
        }
    }};
}
#[test]
fn actual_dispatch_frozen_direct_comparison() {
    let mut counts = ([0usize; 3], [0usize; 3]);
    for c in CASES {
        let mut bank = Bank::default();
        let a = bank.get(&c.a);
        for r in c.routes {
            match r.name {
                "lu" => compare_route!(lu, c, r, bank, &a, counts),
                "qr" => compare_route!(qr, c, r, bank, &a, counts),
                "chol" => compare_route!(chol, c, r, bank, &a, counts),
                _ => panic!("unknown route"),
            }
        }
    }
    assert_eq!(CASES.len(), 9);
    let expected = ([19, 6, 2], [46, 3, 3]);
    assert_eq!(counts, expected);
    println!("D_BASE_TOTAL|{:?}|{:?}", counts.0, counts.1);
}
fn identity(n: u64) -> Handle {
    let mut v = vec![0.; (n * n) as usize];
    for i in 0..n as usize {
        v[i * (n as usize + 1)] = 1.;
    }
    Handle::dense_f64_nd(&[n, n], v).unwrap()
}
fn big_inputs(n: u64, p: u64, pr: u64, pc: u64) -> (Handle, Handle, Handle) {
    let a = identity(n);
    let b = Handle::dense_f64_nd(&[pr, pc], vec![1.; (pr * pc) as usize]).unwrap();
    let bv = b
        .slice_nd(1, 1, n, 1)
        .unwrap()
        .slice_nd(2, 1, p, 1)
        .unwrap();
    let d = bv.array_descriptor().unwrap();
    assert_eq!(d.axes[..2], [n, p]);
    assert_eq!(d.backing_bytes, 8 * pr * pc);
    assert_eq!(d.parent_axes[..2], [pr, pc]);
    assert!(bv.shares_backing(&b) && !bv.same_handle(&b));
    (a, b, bv)
}
fn wrapper(
    e: d::DispatchErrorV1,
    code: &str,
    location: (&str, &str),
    alg: Option<d::AlgorithmV1>,
    budget: (Option<&str>, Option<u64>, Option<u64>),
    reason: Option<&str>,
) {
    let (stage, phase) = location;
    let (resource, need, cap) = budget;
    assert_eq!(e.code(), code);
    let d::DispatchErrorV1::Wrapper(w) = e else {
        panic!("expected wrapper error {e:?}")
    };
    assert_eq!(w.code, code);
    assert_eq!(format!("{:?}", w.stage), stage);
    assert_eq!(format!("{:?}", w.phase), phase);
    assert_eq!(w.algorithm, alg);
    assert_eq!(
        w.resource.as_ref().map(|v| format!("{v:?}")),
        resource.map(str::to_owned)
    );
    assert_eq!((w.need, w.cap), (need, cap));
    assert_eq!(
        w.name_reason.as_ref().map(|v| format!("{v:?}")),
        reason.map(str::to_owned)
    );
}
#[test]
fn actual_dispatch_selection_and_wrapper_precedence() {
    let valid = [
        ("lu", "dense-lu-pp-suffix-v1"),
        ("qr", "dense-qr-cp-householder-v1"),
        ("chol", "dense-chol-llt-v1"),
    ];
    let capabilities = d::capabilities();
    assert_eq!(capabilities.len(), 3);
    assert_eq!(capabilities.as_ptr(), d::capabilities().as_ptr());
    let long = "x".repeat(1 << 20);
    let a32 = "x".repeat(32);
    let a33 = "x".repeat(33);
    let p16 = "x".repeat(16);
    let p17 = "x".repeat(17);
    for bad in [
        "",
        "AUTO",
        "auto",
        "DENSE-LU-PP-SUFFIX-V1",
        " dense-lu-pp-suffix-v1",
        "dense-lu-pp-suffix-v1 ",
        "dense-lu-pp-suffix-v2",
        "\0",
        "全自动",
        a32.as_str(),
        a33.as_str(),
        long.as_str(),
    ] {
        let e = d::SelectionV1::try_from_names(bad, &long).err().unwrap();
        assert!(format!("{e:?}").len() < 512);
        wrapper(
            e,
            "R_A04_DISPATCH_ALGORITHM",
            ("Selection", "Selection"),
            None,
            (None, None, None),
            Some(if bad.len() > 32 { "TooLong" } else { "Unknown" }),
        );
    }
    for (name, canonical) in valid {
        let sel = selection(name);
        assert_eq!(
            d::SelectionV1::try_from_names(canonical, "ordinary-f64-v1").unwrap(),
            sel
        );
        assert_eq!(
            (sel.algorithm().name(), sel.profile().name()),
            (canonical, "ordinary-f64-v1")
        );
        let mut rows = d::capabilities().iter().filter(|c| c.selection == sel);
        let row = rows.next().unwrap();
        assert!(rows.next().is_none());
        assert_eq!(row.carrier, d::CarrierV1::DenseFiniteF64AffineRank2);
        assert_eq!(row.rhs_shape, d::RhsShapeV1::SourceRows);
        assert_eq!(row.condition_status, d::ConditionStatusV1::NotEstimated);
        assert_eq!(
            row.source_shape,
            if name == "qr" {
                d::SourceShapeV1::Tall
            } else {
                d::SourceShapeV1::Square
            }
        );
        assert_eq!(
            row.outcome,
            if name == "qr" {
                d::OutcomeV1::LeastSquares
            } else {
                d::OutcomeV1::Square
            }
        );
        for bad in [
            "",
            "Ordinary-F64-V1",
            "ordinary-f64-v1 ",
            "ordinary-f64-v2",
            "ordinary-f64-v1\0",
            p16.as_str(),
            p17.as_str(),
            long.as_str(),
        ] {
            wrapper(
                d::SelectionV1::try_from_names(canonical, bad)
                    .err()
                    .unwrap(),
                "R_A04_DISPATCH_PROFILE",
                ("Selection", "Selection"),
                Some(sel.algorithm()),
                (None, None, None),
                Some(if bad.len() > 16 { "TooLong" } else { "Unknown" }),
            );
        }
        let a = identity(1);
        let (f, _) = d::factor(sel, &a, Limits::default(), &AtomicBool::new(false)).unwrap();
        let malformed = Handle::dense_f64_nd(&[1], vec![1.]).unwrap();
        let flag = AtomicBool::new(true);
        for (l, code, resource, need, cap) in [
            (
                Limits {
                    resident_bytes: 8_388_609,
                    work: 40_000_001,
                    payload_bytes: 0,
                    response_bytes: 0,
                },
                "R_A04_DISPATCH_CAPABILITY",
                "Resident",
                8_388_609,
                8_388_608,
            ),
            (
                Limits {
                    work: 40_000_001,
                    payload_bytes: 16_777_217,
                    ..Limits::default()
                },
                "R_A04_DISPATCH_CAPABILITY",
                "Work",
                40_000_001,
                40_000_000,
            ),
            (
                Limits {
                    payload_bytes: 16_777_217,
                    response_bytes: 2_097_153,
                    ..Limits::default()
                },
                "R_A04_DISPATCH_CAPABILITY",
                "Payload",
                16_777_217,
                16_777_216,
            ),
            (
                Limits {
                    response_bytes: 2_097_153,
                    ..Limits::default()
                },
                "R_A04_DISPATCH_CAPABILITY",
                "Response",
                2_097_153,
                2_097_152,
            ),
            (
                Limits {
                    work: 255,
                    payload_bytes: 2047,
                    ..Limits::default()
                },
                "R_A04_DISPATCH_WRAPPER_WORK_LIMIT",
                "Work",
                256,
                255,
            ),
            (
                Limits {
                    work: 256,
                    payload_bytes: 2047,
                    ..Limits::default()
                },
                "R_A04_DISPATCH_WRAPPER_PAYLOAD_LIMIT",
                "Payload",
                2048,
                2047,
            ),
        ] {
            wrapper(
                d::factor(sel, &malformed, l, &flag).err().unwrap(),
                code,
                ("Factor", "Admission"),
                Some(sel.algorithm()),
                (Some(resource), Some(need), Some(cap)),
                None,
            );
            wrapper(
                f.solve(&malformed, l, &flag).err().unwrap(),
                code,
                ("Solve", "Admission"),
                Some(sel.algorithm()),
                (Some(resource), Some(need), Some(cap)),
                None,
            );
        }
        let l = Limits {
            resident_bytes: 0,
            work: 256,
            payload_bytes: 2048,
            response_bytes: 0,
        };
        for e in [
            d::factor(sel, &malformed, l, &flag).err().unwrap(),
            f.solve(&malformed, l, &flag).err().unwrap(),
        ] {
            assert_eq!(e.code(), "R_CANCELLED");
            assert!(!matches!(e, d::DispatchErrorV1::Wrapper(_)));
        }
    }
    println!(
        "D_WRAPPER|name-priority,exact-case,bounds,invalid-upper-before-short,short-before-entry,entry-direct|3"
    );
}
#[test]
fn actual_dispatch_hard_boundary() {
    assert!(CASES.iter().any(|c| c.label == "common-spd"));
    let flag = AtomicBool::new(false);
    let sel = selection("lu");
    let (a, b, bv) = big_inputs(108, 731, 111, 801);
    let (f, _) = lu::factor(&a, Limits::default(), &flag).unwrap();
    let (tf, _) = d::factor(sel, &a, Limits::default(), &flag).unwrap();
    let q = f.solve_quote(&bv).unwrap();
    let tq = tf.solve_quote(&bv).unwrap();
    assert_eq!(
        (
            q.resident_bytes,
            q.work,
            q.payload_bytes,
            q.response_bytes,
            q.poll
        ),
        (1_530_360, 39_999_744, 1_531_896, 0, 158_979)
    );
    assert_eq!(
        (tq.selection, tq.detail, tq.totals, tq.charge),
        (sel, d::SolveQuoteDetailV1::Lu(q), qtot(limits!(q)), CHARGE)
    );
    assert_eq!(tq.totals.work, 40_000_000);
    println!("D_BOUND|hard-exact|SQ|{:?}", q);
    let (x, r) = f.solve(&bv, limits!(q), &flag).unwrap();
    let (t, tr) = tf.solve(&bv, aggregate(limits!(q)), &flag).unwrap();
    let (tx, rr) = unwrap_out(t, "lu");
    assert!(rr.is_none());
    assert_eq!(
        (
            tr.selection,
            tr.detail,
            tr.charge,
            tr.reserved_work_total,
            tr.numeric_resident_bytes()
        ),
        (
            sel,
            d::SolveReceiptDetailV1::Lu(r),
            CHARGE,
            40_000_000,
            1_530_360
        )
    );
    assert_eq!(words(&x).len(), 78_948);
    assert!(words(&x).iter().all(|w| *w == 1f64.to_bits()));
    assert_eq!(words(&tx), words(&x));
    assert!(words(&b).iter().all(|w| *w == 1f64.to_bits()));
    owned(&tx, [108, 731], &a, &bv);
    println!("D_BOUND|hard-exact|SR|{:?}", r);
    println!(
        "D_BOUND|hard-exact|SX|all-3ff0000000000000|78948|{:?}",
        tx.array_descriptor().unwrap()
    );
    flag.store(true, Ordering::Release);
    let e = f.solve(&bv, limits!(q), &flag).err().unwrap();
    assert_eq!(
        tf.solve(&bv, aggregate(limits!(q)), &flag).err().unwrap(),
        d::DispatchErrorV1::Lu(e)
    );
    println!("D_BOUND|hard-exact|SCANCEL|{:?}", e);
    flag.store(false, Ordering::Release);
    let (a, _, bv) = big_inputs(104, 787, 106, 907);
    let (f, _) = lu::factor(&a, Limits::default(), &flag).unwrap();
    let (tf, _) = d::factor(sel, &a, Limits::default(), &flag).unwrap();
    let q = f.solve_quote(&bv).unwrap();
    assert_eq!(
        (
            q.resident_bytes,
            q.work,
            q.payload_bytes,
            q.response_bytes,
            q.poll
        ),
        (1_597_808, 39_999_745, 1_599_344, 0, 164_863)
    );
    println!("D_BOUND|hard-plus1|SQ|{:?}", q);
    wrapper(
        tf.solve_quote(&bv).err().unwrap(),
        "R_A04_DISPATCH_AGGREGATE_WORK_LIMIT",
        ("SolveQuote", "Admission"),
        Some(sel.algorithm()),
        (Some("Work"), Some(40_000_001), Some(40_000_000)),
        None,
    );
    let e = f
        .solve(&bv, effective(Limits::default()), &flag)
        .err()
        .unwrap();
    assert_eq!(e.code, "R_A04_WORK_LIMIT");
    assert_eq!(
        tf.solve(&bv, Limits::default(), &flag).err().unwrap(),
        d::DispatchErrorV1::Lu(e)
    );
    println!("D_BOUND|hard-plus1|SE|{:?}", e);
}
fn repeat(h: &Handle, shape: [u64; 2], cap: u64, k: f64) -> Handle {
    let p = shape[1];
    let r = RepeatPlan::compile(
        "Initial=X;\nrepeat(N,1)\nX=gemm_f64(X,K);\nend\nY=X;\n",
        &[
            InputSpec::dense("X", shape, cap, false),
            InputSpec::dense("K", [p, p], 8 * p * p, false),
            InputSpec::dense("N", [1, 1], 8, false),
        ],
    )
    .unwrap();
    let mut v = vec![0.; (p * p) as usize];
    for i in 0..p as usize {
        v[i * (p as usize + 1)] = k;
    }
    let q = Handle::dense([p, p], v).unwrap();
    let n = Handle::dense([1, 1], vec![1.]).unwrap();
    let x = execute_repeat(
        &r,
        &vec![("X".into(), h.clone()), ("K".into(), q), ("N".into(), n)],
        &[],
        JobLimits::default(),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(x.get("Initial").unwrap().same_handle(h));
    let y = x.get("Y").unwrap().clone();
    assert!(!y.shares_backing(h));
    y
}
macro_rules! pipe_compare {
    ($backend:ident,$a:expr,$b:expr,$r:expr) => {{
        let sel = selection(stringify!($backend));
        let flag = AtomicBool::new(false);
        let (f, _) = $backend::factor($a, Limits::default(), &flag).unwrap();
        let (tf, _) = d::factor(sel, $a, Limits::default(), &flag).unwrap();
        assert!(tf.source_same_handle($a));
        assert_eq!(
            (tf.source_digest(), tf.factor_digest()),
            (f.source_digest(), f.factor_digest())
        );
        let (o, rr) = f.solve($b, Limits::default(), &flag).unwrap();
        let (t, tr) = tf.solve($b, Limits::default(), &flag).unwrap();
        assert_eq!(tr.detail, s_receipt!($backend, rr));
        let (x, r) = unpack!($backend, o);
        let (tx, tr) = unwrap_out(t, stringify!($backend));
        let w = words(&x);
        assert_eq!(w, $r.x);
        assert_eq!(words(&tx), w);
        let y = repeat(&tx, [3, 1], 24, 0.5);
        assert_eq!(
            words(&y),
            w.iter()
                .map(|w| (f64::from_bits(*w) * 0.5).to_bits())
                .collect::<Vec<_>>()
        );
        match (r, tr) {
            (Some(r), Some(tr)) => {
                assert_eq!(words(&tr), $r.res);
                assert_eq!(words(&r), $r.res);
                let y = repeat(&tr, [1, 1], 8, 0.5);
                assert_eq!(
                    words(&y),
                    $r.res
                        .iter()
                        .map(|w| (f64::from_bits(*w) * 0.5).to_bits())
                        .collect::<Vec<_>>()
                );
            }
            (None, None) => {}
            _ => panic!("route changed"),
        }
        println!(
            "D_PIPE|{}|{}|{}|{:?}",
            stringify!($backend),
            hx(tf.source_digest()),
            hx(tf.factor_digest()),
            rr
        );
    }};
}
#[test]
fn actual_dispatch_native_pipeline() {
    let c = CASES
        .iter()
        .find(|c| c.label == "common-spd")
        .expect("public common SPD fixture");
    let mut bnk = Bank::default();
    let a = bnk.get(&c.a);
    let b = bnk.get(&c.b[0]);
    let aa = repeat(&a, [3, 3], 72, 2.0);
    let bb = repeat(&b, [3, 1], 24, 2.0);
    for r in c.routes {
        let s = &r.solves[0];
        match r.name {
            "lu" => pipe_compare!(lu, &aa, &bb, s),
            "qr" => pipe_compare!(qr, &aa, &bb, s),
            "chol" => pipe_compare!(chol, &aa, &bb, s),
            _ => unreachable!(),
        }
    }
    bnk.check(&c.a, &a);
    bnk.check(&c.b[0], &b);
}
macro_rules! bad_native {
    ($backend:ident,$sel:expr,$a:expr,$b:expr,$code:expr) => {{
        let flag = AtomicBool::new(false);
        let l = Limits::default();
        let (f, _) = $backend::factor($a, effective(l), &flag).unwrap();
        let (tf, _) = d::factor($sel, $a, l, &flag).unwrap();
        let e = $backend::factor_quote($b).err().unwrap();
        assert_eq!(e.code, $code);
        assert_eq!(
            d::factor_quote($sel, $b).err().unwrap(),
            tag_error!($backend, e)
        );
        let e = $backend::factor($b, effective(l), &flag).err().unwrap();
        assert_eq!(e.code, $code);
        assert_eq!(
            d::factor($sel, $b, l, &flag).err().unwrap(),
            tag_error!($backend, e)
        );
        let e = f.solve_quote($b).err().unwrap();
        assert_eq!(e.code, $code);
        assert_eq!(tf.solve_quote($b).err().unwrap(), tag_error!($backend, e));
        let e = f.solve($b, effective(l), &flag).err().unwrap();
        assert_eq!(e.code, $code);
        assert_eq!(
            tf.solve($b, l, &flag).err().unwrap(),
            tag_error!($backend, e)
        );
    }};
}
#[test]
fn actual_dispatch_native_type_layout_errors() {
    let a = identity(1);
    let b =
        Handle::csc_canonical([1, 1], vec![0, 1], vec![0], 1f64.to_le_bytes().to_vec()).unwrap();
    let rank1 = Handle::dense_f64_nd(&[1], vec![1.]).unwrap();
    bad_native!(lu, selection("lu"), &a, &b, "R_A04_TYPE");
    bad_native!(qr, selection("qr"), &a, &b, "R_A04_QR_TYPE");
    bad_native!(chol, selection("chol"), &a, &b, "R_A04_CHOL_TYPE");
    bad_native!(lu, selection("lu"), &a, &rank1, "R_A04_SHAPE");
    bad_native!(qr, selection("qr"), &a, &rank1, "R_A04_QR_SHAPE");
    bad_native!(chol, selection("chol"), &a, &rank1, "R_A04_CHOL_SHAPE");
    println!("D_WRAPPER_TYPE|24|exact tagged direct preflight");
}
