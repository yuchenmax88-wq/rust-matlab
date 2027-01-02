//! Exact actual pair table metadata, not logical nonexistent plane owners.
//! Child native_program/structured.rs.
use super::*;
use std::mem::size_of as z;
#[test]
fn n7e0_r_actual_pair_table_metadata_constructor_count() {
    let src = "C=complex(A,B); D=C; X=real(D); Y=imag(C); E=complex(X,Y);";
    let cap = 16 * 1024 * 1024;
    let lex = lexical_metadata(src, cap).unwrap();
    let tokens = lex_mode(src, true).unwrap();
    let base = program_metadata(&tokens, lex, 2, cap).unwrap();
    let shape = Shape::new(&[257, 1], native_layout::POLICY).unwrap();
    let spec = NativeInputSpec {
        desc: Desc {
            kind: Kind::DenseF64,
            shape,
            nnz: 0,
        },
        layout: Some(native_layout::from_shape(shape, ROOT).unwrap()),
    };
    for shared in [false, true] {
        let input = vec![("A".into(), spec), ("B".into(), spec)];
        let owners = BTreeMap::from([
            (
                "A".into(),
                OwnerSeed {
                    class: 0,
                    bytes: 2056,
                },
            ),
            (
                "B".into(),
                OwnerSeed {
                    class: usize::from(!shared),
                    bytes: 2056,
                },
            ),
        ]);
        let p = StructuredProgram::compile_profiled(
            src,
            input,
            super::super::super::native_limits(),
            NativeBindingPolicy::FreshInputsFrozen,
            &owners,
            0,
            cap,
            GemmProfile::OrdinaryF64V1,
        )
        .unwrap();
        assert_eq!(p.complex_counts().unwrap(), [2, 1, 1]);
        let pair_role = z::<Vec<PairClasses>>()
            + 3 * z::<Class>()
            + z::<PairClasses>()
            + z::<&[PairClasses]>()
            + z::<&[Class]>()
            + z::<BTreeMap<usize, (u128, u128)>>()
            + z::<(usize, (u128, u128))>()
            + z::<(u128, u128)>()
            + 2 * z::<u128>()
            + z::<usize>();
        assert_eq!(QR_PAIR_ANALYSIS_ROLE, pair_role);
        assert_eq!(
            p.metadata,
            base + 2 * z::<PairClasses>() as u64 + pair_role as u64 + 2 * 96
        );
        assert_eq!(
            (p.quote.resident, p.quote.owners, p.quote.work),
            if shared { (2056, 1, 0) } else { (4112, 2, 0) }
        );
    }
}
