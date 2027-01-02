//! Exact root pair class/metadata and counterfeit seeds. Child structured.rs.
use super::*;
use std::mem::size_of as z;
fn spec(kind: Kind, axes: &[u64]) -> NativeInputSpec {
    let shape = Shape::new(axes, native_layout::POLICY).unwrap();
    NativeInputSpec {
        desc: Desc {
            kind,
            shape,
            nnz: 0,
        },
        layout: if kind == Kind::DenseF64 {
            Some(native_layout::from_shape(shape, ROOT).unwrap())
        } else {
            None
        },
    }
}
#[test]
fn n7e1_r_exact_root_pair_metadata_actual_unique_physical_classes() {
    let role = QR_PAIR_ANALYSIS_ROLE
        + z::<Vec<PairClasses>>()
        + 2 * z::<std::collections::btree_map::Iter<'static, String, (NativeInputSpec, Span)>>()
        + z::<String>()
        + z::<[Class; 2]>()
        + 3 * z::<usize>()
        + z::<u64>()
        + z::<&mut BTreeMap<usize, (u128, u128)>>()
        + z::<&Vec<PairClasses>>()
        + z::<&[PairClasses]>()
        + z::<
            std::iter::Chain<
                std::slice::Iter<'static, PairClasses>,
                std::slice::Iter<'static, PairClasses>,
            >,
        >()
        + z::<std::collections::btree_map::Values<'static, String, Class>>();
    assert_eq!(COMPLEX_ROOT_PAIR_ROLE, role);
    assert_eq!(
        COMPLEX_ROOT_PAIR_ROW_BYTES,
        z::<PairClasses>() as u64 + 100 + 1024
    );
    assert!(z::<OwnerAnalysis>() <= 512);
    for shared in [true, false] {
        let i = spec(Kind::DenseC64, &[257, 1]);
        let inputs: Vec<(String, NativeInputSpec)> = vec![("C".into(), i), ("D".into(), i)];
        let seeds = BTreeMap::from([
            (
                "C".into(),
                OwnerSeed {
                    class: 0,
                    bytes: 4112,
                },
            ),
            (
                "D".into(),
                OwnerSeed {
                    class: usize::from(!shared),
                    bytes: 4112,
                },
            ),
        ]);
        let specs: Specs = inputs
            .iter()
            .map(|(n, s)| (n.clone(), (*s, ROOT)))
            .collect();
        let a = OwnerAnalysis::new(&specs, &seeds).unwrap();
        let roots = if shared { 1 } else { 2 };
        assert_eq!(a.root_pairs.len(), roots);
        assert_eq!(a.root_pairs.capacity(), roots);
        assert_eq!(root_pair_count(&specs, &seeds).unwrap(), roots);
        assert_eq!((a.peak, a.slots), (4112 * roots as u128, 2 * roots as u128));
        let mut seen = std::collections::BTreeSet::new();
        for row in &a.root_pairs {
            assert_eq!(
                (row.components[0].bytes, row.components[1].bytes),
                (2056, 2056)
            );
            for c in &row.components {
                assert!(seen.insert(c.id));
                assert_eq!(c.physical_slots, 1);
                assert!(c.root.as_ref().unwrap().capacity() <= 50);
                assert!(!seeds.values().any(|r| r.class == c.id));
            }
        }
        assert_eq!(seen.len(), 2 * roots);
        for (src, constructs) in [("Z=C;", 0u64), ("X=real(C); Y=imag(D); E=complex(X,Y);", 1)] {
            let cap = 16 * 1024 * 1024;
            let lex = lexical_metadata(src, cap).unwrap();
            let tokens = lex_mode(src, true).unwrap();
            let base = program_metadata(&tokens, lex, 2, cap).unwrap();
            let p = StructuredProgram::compile_profiled(
                src,
                inputs.clone(),
                super::super::super::native_limits(),
                NativeBindingPolicy::FreshInputsFrozen,
                &seeds,
                0,
                cap,
                GemmProfile::OrdinaryF64V1,
            )
            .unwrap();
            assert_eq!(
                p.metadata,
                base + constructs * (z::<PairClasses>() as u64 + 100)
                    + roots as u64 * COMPLEX_ROOT_PAIR_ROW_BYTES
                    + role as u64
            );
            assert_eq!(
                (p.quote.resident, p.quote.owners, p.quote.work),
                (4112 * roots as u128, 2 * roots as u128, 0)
            );
        }
    }
}
#[test]
fn n7e1_r_actual_malformed_root_seeds_same_class_kind_shape_bytes_refuse() {
    let c = spec(Kind::DenseC64, &[2, 3]);
    let wrong_shape = spec(Kind::DenseC64, &[3, 2]);
    let real = spec(Kind::DenseF64, &[2, 3]);
    for (a, b, bytes_a, bytes_b) in [
        (c, wrong_shape, 96, 96),
        (real, c, 48, 96),
        (c, real, 96, 48),
        (c, c, 96, 95),
    ] {
        let specs: Specs = BTreeMap::from([("A".into(), (a, ROOT)), ("B".into(), (b, ROOT))]);
        let seeds = BTreeMap::from([
            (
                "A".into(),
                OwnerSeed {
                    class: 0,
                    bytes: bytes_a,
                },
            ),
            (
                "B".into(),
                OwnerSeed {
                    class: 0,
                    bytes: bytes_b,
                },
            ),
        ]);
        assert!(
            OwnerAnalysis::new(&specs, &seeds).is_err(),
            "same class cannot authenticate differing kinds/shapes/extents"
        );
    }
}
