//! Test-only exact comparison against a normally compiled, independently
//! supplied trusted request. This is not a runtime/import/authentication API.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MismatchKind {
    SourceBytes,
    Profile,
    InputSignature,
    Descriptor,
    Span,
    OpTag,
    Operands,
    LiteralBits,
    Bindings,
    Predicate,
    Guards,
    #[cfg(feature = "runtime-foundation-experimental")]
    Specs,
    Structure,
    #[cfg(feature = "runtime-foundation-experimental")]
    CallSite,
    Identity,
    TrustedCompile,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Mismatch {
    pub(super) kind: MismatchKind,
    pub(super) route: String,
    pub(super) index: Option<usize>,
}
pub(super) type CompareResult = Result<(), Mismatch>;
pub(super) fn mismatch(kind: MismatchKind, route: &str, index: Option<usize>) -> Mismatch {
    Mismatch {
        kind,
        route: route.to_owned(),
        index,
    }
}
pub(super) fn require(
    ok: bool,
    kind: MismatchKind,
    route: &str,
    index: Option<usize>,
) -> CompareResult {
    if ok {
        Ok(())
    } else {
        Err(mismatch(kind, route, index))
    }
}
pub(super) fn ordered<T: PartialEq>(
    a: &[T],
    e: &[T],
    kind: MismatchKind,
    route: &str,
) -> CompareResult {
    if let Some(i) = a.iter().zip(e).position(|(a, e)| a != e) {
        return Err(mismatch(kind, route, Some(i)));
    }
    require(a.len() == e.len(), kind, route, Some(a.len().min(e.len())))
}
struct DeferredIdentity {
    route: String,
    index: Option<usize>,
    actual: Option<[u8; 32]>,
    expected: Option<[u8; 32]>,
}
/// Copy only fixed metadata into a queue. Do not compare it until *all* direct
/// structure across the root and every nested region has matched.
#[derive(Default)]
pub(super) struct Comparison {
    identities: Vec<DeferredIdentity>,
}
impl Comparison {
    pub(super) fn identity(
        &mut self,
        route: &str,
        index: Option<usize>,
        actual: Option<[u8; 32]>,
        expected: Option<[u8; 32]>,
    ) {
        self.identities.push(DeferredIdentity {
            route: route.to_owned(),
            index,
            actual,
            expected,
        });
    }
    pub(super) fn finish(self) -> CompareResult {
        for x in self.identities {
            require(
                x.actual == x.expected,
                MismatchKind::Identity,
                &x.route,
                x.index,
            )?;
        }
        Ok(())
    }
}
fn compare_op(
    a: &Op,
    e: &Op,
    policy: Policy,
    span: Span,
    route: &str,
    index: usize,
    comparison: &mut Comparison,
) -> CompareResult {
    use MismatchKind::*;
    let at = Some(index);
    let tag = || Err(mismatch(OpTag, route, at));
    // Match every expected variant explicitly. A later Op variant requires a
    // new direct rule, and never implicitly compares Debug/hash representations.
    macro_rules! operands {
        ($pat:pat => $same:expr) => {
            match a {
                $pat => require($same, Operands, route, at),
                _ => tag(),
            }
        };
    }
    match e {
        #[cfg(feature = "runtime-mixed-array-experimental")]
        Op::ArrayTransform { source, transform } => {
            operands!(Op::ArrayTransform{source:a,transform:b}=>source==a&&transform==b)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::ScaleF64(i, bits) => operands!(Op::ScaleF64(j,b)=>i==j&&bits==b),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeLiteral { shape, words } => {
            operands!(Op::NativeLiteral{shape:s,words:w}=>shape==s&&words==w)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeFill { shape, bits } => {
            operands!(Op::NativeFill{shape:s,bits:b}=>shape==s&&bits==b)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeBinary { left, right, kind } => {
            operands!(Op::NativeBinary{left:a,right:b,kind:k}=>left==a&&right==b&&kind==k)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeIndex { source, plan, view } => {
            operands!(Op::NativeIndex{source:a,plan:b,view:v}=>source==a&&plan==b&&view==v)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeDynamicIndex { source, plan } => {
            operands!(Op::NativeDynamicIndex{source:a,plan:p}=>source==a&&plan==p)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeIndexAssign { source, rhs, plan } => {
            operands!(Op::NativeIndexAssign{source:a,rhs:b,plan:p}=>source==a&&rhs==b&&plan==p)
        }
        Op::CowSet(i, edit) => {
            operands!(Op::CowSet(j,other) => i==j && edit.row==other.row && edit.col==other.col && edit.bits==other.bits)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeCscLu { matrix, policy } => {
            operands!(Op::NativeCscLu{matrix:m,policy:p}=>matrix==m&&policy==p)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeCscSolve {
            matrix,
            factor,
            rhs,
            policy,
        } => {
            operands!(Op::NativeCscSolve{matrix:m,factor:f,rhs:r,policy:p}=>matrix==m&&factor==f&&rhs==r&&policy==p)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeDenseLu(m) => operands!(Op::NativeDenseLu(n)=>m==n),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeDenseSolve {
            matrix,
            factor,
            rhs,
        } => operands!(Op::NativeDenseSolve{matrix:m,factor:f,rhs:r}=>matrix==m&&factor==f&&rhs==r),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeDenseChol(m) => operands!(Op::NativeDenseChol(n)=>m==n),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeDenseCholSolve {
            matrix,
            factor,
            rhs,
        } => {
            operands!(Op::NativeDenseCholSolve{matrix:m,factor:f,rhs:r}=>matrix==m&&factor==f&&rhs==r)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeDenseQr(m) => operands!(Op::NativeDenseQr(n)=>m==n),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeDenseQrRanked(m) => operands!(Op::NativeDenseQrRanked(n)=>m==n),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeComplex { real, imag } => {
            operands!(Op::NativeComplex{real:r,imag:i}=>real==r&&imag==i)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeComplexProject { source, imag } => {
            operands!(Op::NativeComplexProject{source:s,imag:i}=>source==s&&imag==i)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeFft { source, inverse } => {
            operands!(Op::NativeFft{source:s,inverse:i}=>source==s&&inverse==i)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeQrCodFactor {
            matrix,
            factor,
            capacity,
        } => {
            operands!(Op::NativeQrCodFactor{matrix:m,factor:f,capacity:k}=>matrix==m&&factor==f&&capacity==k)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeQrCodSolve {
            matrix,
            factor,
            cod,
            rhs,
        } => {
            operands!(Op::NativeQrCodSolve{matrix:m,factor:f,cod:c,rhs:r}=>matrix==m&&factor==f&&cod==c&&rhs==r)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeDenseQrSolve {
            matrix,
            factor,
            rhs,
        } => {
            operands!(Op::NativeDenseQrSolve{matrix:m,factor:f,rhs:r}=>matrix==m&&factor==f&&rhs==r)
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        Op::NativeQrProject { pair, residual } => {
            operands!(Op::NativeQrProject{pair:p,residual:r}=>pair==p&&residual==r)
        }
        Op::NativeCoo(i) => operands!(Op::NativeCoo(j)=>i==j),
        Op::NativeSpmv(i, j) => operands!(Op::NativeSpmv(k,m)=>i==k&&j==m),
        Op::Input(i) => operands!(Op::Input(j)=>i==j),
        Op::Literal(expected) => match a {
            Op::Literal(actual) => {
                require(actual.shape == expected.shape, Descriptor, route, at)?;
                let expected_lanes = expected
                    .lanes(policy, span)
                    .map_err(|_| mismatch(TrustedCompile, route, at))?;
                let actual_lanes = actual
                    .lanes(policy, span)
                    .map_err(|_| mismatch(LiteralBits, route, at))?;
                require(
                    actual_lanes.len() == expected_lanes.len()
                        && actual_lanes
                            .iter()
                            .zip(expected_lanes)
                            .all(|(a, e)| a.to_bits() == e.to_bits()),
                    LiteralBits,
                    route,
                    at,
                )?;
                comparison.identity(
                    route,
                    at,
                    Some(actual.raw_le_sha),
                    Some(expected.raw_le_sha),
                );
                Ok(())
            }
            _ => tag(),
        },
        Op::Flatten(i) => operands!(Op::Flatten(j)=>i==j),
        Op::Column(i, j) => operands!(Op::Column(k,m)=>i==k&&j==m),
        Op::Scalar(i, r, c) => operands!(Op::Scalar(j,x,y)=>i==j&&r==x&&c==y),
        Op::MakeCsc { source, rows, cols } => {
            operands!(Op::MakeCsc{source:a,rows:b,cols:c}=>source==a&&rows==b&&cols==c)
        }
        Op::Spmv { matrix, rhs } => operands!(Op::Spmv{matrix:a,rhs:b}=>matrix==a&&rhs==b),
        Op::GemmF64 {
            left,
            right,
            profile,
        } => match a {
            Op::GemmF64 {
                left: a,
                right: b,
                profile: p,
            } => {
                require(p == profile, Profile, route, at)?;
                require(left == a && right == b, Operands, route, at)
            }
            _ => tag(),
        },
    }
}
pub(super) fn compare_numeric_structure(
    a: &Plan,
    e: &Plan,
    policy: Policy,
    route: &str,
    comparison: &mut Comparison,
) -> CompareResult {
    use MismatchKind::*;
    require(
        a.source.as_bytes() == e.source.as_bytes(),
        SourceBytes,
        route,
        None,
    )?;
    require(a.version == e.version, Profile, route, None)?;
    ordered(&a.inputs, &e.inputs, InputSignature, route)?;
    require(
        a.inst.len() == e.inst.len(),
        Structure,
        route,
        Some(a.inst.len().min(e.inst.len())),
    )?;
    for (index, (a, e)) in a.inst.iter().zip(&e.inst).enumerate() {
        require(a.desc == e.desc, Descriptor, route, Some(index))?;
        // Report semantic operation differences before position-only differences.
        compare_op(&a.op, &e.op, policy, e.span, route, index, comparison)?;
        require(a.span == e.span, Span, route, Some(index))?;
    }
    ordered(&a.binds, &e.binds, Bindings, route)?;
    comparison.identity(route, None, Some(a.source_digest), Some(e.source_digest));
    comparison.identity(route, None, Some(a.seal), Some(e.seal));
    comparison.identity(route, None, a.compiler_witness, e.compiler_witness);
    Ok(())
}
pub(super) fn compare_trusted_numeric(
    candidate: &Plan,
    source: &str,
    inputs: &[(String, Desc)],
    limits: Limits,
    version: u32,
) -> CompareResult {
    use MismatchKind::*;
    let route = "numeric";
    require(
        candidate.source.as_bytes() == source.as_bytes(),
        SourceBytes,
        route,
        None,
    )?;
    require(candidate.version == version, Profile, route, None)?;
    let expected = compile_signature_version(source, inputs.to_vec(), limits, version)
        .map_err(|_| mismatch(TrustedCompile, route, None))?;
    let mut comparison = Comparison::default();
    compare_numeric_structure(candidate, &expected, limits.value, route, &mut comparison)?;
    comparison.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reset() {
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
    }
    fn one_numeric_compile() {
        assert_compiler_issued(1);
        assert_eq!(take_control_issues(), 0);
    }
    #[test]
    fn runtime_a03e0b2b2_direct_numeric_all_expected_ops() {
        let l = Limits::default();
        let d = dense_desc(1, 1, l.value, ROOT).unwrap();
        let td = Desc {
            kind: Kind::CooF64,
            shape: Shape::new(&[2, 2], l.value).unwrap(),
            nnz: 2,
        };
        let xd = dense_desc(2, 1, l.value, ROOT).unwrap();
        for (version, source, inputs) in [
            (
                1,
                "Keep=Q;A=[1,2;3,4];B=A(:);C=A(:,2);D=B(2);T=[1 1 2;2 2 3];S=sparse(T,2,2);X=[4;5];Y=spmv(S,X);",
                vec![("Q".into(), d)],
            ),
            (4, "A=[1,2;3,4];Y=gemm_f64(A,A);", vec![]),
            (
                5,
                "A=[1,2;3,4];Y=cow_set_f64(A,1,1,-0);Z=[-0,5e-324];",
                vec![],
            ),
            (
                6,
                "S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);",
                vec![("T".into(), td), ("X".into(), xd)],
            ),
            (7, "A=[1,2;3,4];Y=gemm_f64(A,A);", vec![]),
        ] {
            reset();
            let p = compile_signature_version(source, inputs.clone(), l, version).unwrap();
            one_numeric_compile();
            compare_trusted_numeric(&p, source, &inputs, l, version).unwrap();
            one_numeric_compile();
        }
    }
    #[test]
    fn runtime_a03e0b2b2_direct_numeric_categories_actual_bits_and_identity_last() {
        let l = Limits::default();
        let inputs = vec![
            ("A".into(), dense_desc(1, 1, l.value, ROOT).unwrap()),
            ("B".into(), dense_desc(1, 1, l.value, ROOT).unwrap()),
        ];
        let source = "C=A;Z=[-0,5e-324];";
        reset();
        let p = compile_signature_version(source, inputs.clone(), l, 5).unwrap();
        one_numeric_compile();
        let literal = p
            .inst
            .iter()
            .position(|i| matches!(i.op, Op::Literal(_)))
            .unwrap();
        for (variant, kind, index) in [
            (0, MismatchKind::InputSignature, Some(0)),
            (1, MismatchKind::Descriptor, Some(0)),
            (2, MismatchKind::Span, Some(literal)),
            (3, MismatchKind::OpTag, Some(0)),
            (4, MismatchKind::Operands, Some(0)),
            (5, MismatchKind::LiteralBits, Some(literal)),
            (6, MismatchKind::Bindings, Some(0)),
            (7, MismatchKind::Identity, None),
        ] {
            let mut a = p.clone();
            match variant {
                0 => a.inputs[0].0 = "Other".into(),
                1 => a.inst[0].desc = dense_desc(2, 1, l.value, ROOT).unwrap(),
                2 => a.inst[literal].span.start += 1,
                3 => a.inst[0].op = Op::Flatten(0),
                4 => a.inst[0].op = Op::Input(1),
                5 => {
                    let i = &mut a.inst[literal];
                    let Op::Literal(v) = &mut i.op else { panic!() };
                    *v = Literal::from_owned(v.shape, vec![0., 5e-324], l.value, i.span).unwrap();
                    a.seal = fingerprint(&a);
                    a.compiler_witness = Some(a.seal);
                }
                6 => a.binds[0].1 = 1,
                7 => a.compiler_witness = None,
                _ => unreachable!(),
            }
            let err = compare_trusted_numeric(&a, source, &inputs, l, 5).unwrap_err();
            assert_eq!(err, mismatch(kind, "numeric", index));
            one_numeric_compile();
        }
        let mut a = p.clone();
        a.source_digest[0] ^= 1;
        let i = &mut a.inst[literal];
        let Op::Literal(v) = &mut i.op else { panic!() };
        *v = Literal::from_owned(v.shape, vec![-0., 0.], l.value, i.span).unwrap();
        assert_eq!(
            compare_trusted_numeric(&a, source, &inputs, l, 5).unwrap_err(),
            mismatch(MismatchKind::LiteralBits, "numeric", Some(literal))
        );
        one_numeric_compile();
        assert_eq!(
            compare_trusted_numeric(&p, "C=B;Z=[-0,5e-324];", &inputs, l, 5)
                .unwrap_err()
                .kind,
            MismatchKind::SourceBytes
        );
        assert_eq!(take_compiler_observations(), (0, 0, 0));
        assert_eq!(take_source_ownership_count(), 0);
        assert_eq!(
            compare_trusted_numeric(&p, source, &inputs, l, 4)
                .unwrap_err()
                .kind,
            MismatchKind::Profile
        );
        assert_eq!(take_compiler_observations(), (0, 0, 0));
        assert_eq!(take_source_ownership_count(), 0);
        let mut a = p.clone();
        a.source = Arc::from("Z=missing;");
        assert_eq!(
            compare_trusted_numeric(&a, "Z=missing;", &inputs, l, 5)
                .unwrap_err()
                .kind,
            MismatchKind::TrustedCompile
        );
        let (_, _, evals) = take_compiler_observations();
        assert_eq!(evals, 0);
        assert_eq!(take_control_issues(), 0);
        assert_eq!(take_source_ownership_count(), 1);
    }
}
