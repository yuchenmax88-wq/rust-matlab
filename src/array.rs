//! Built-in real array operations shared by numeric types and script dispatch.
use crate::{Matrix, Result, limits::MATRIX_ELEMENTS as LIMIT};
pub(crate) fn scalar(v: f64) -> Result<Matrix> {
    Matrix::fill(1, 1, v)
}
pub(crate) fn positive(x: f64) -> Result<usize> {
    if !(1.0..=LIMIT as f64).contains(&x) || x.fract() != 0.0 {
        return Err("expected integer in 1..100000".into());
    }
    Ok(x as usize)
}

pub(crate) fn real_function(name: &str, mut args: Vec<Matrix>) -> Result<Matrix> {
    if matches!(name, "spmv" | "cg") && args.len() == 3 {
        if args[0].dims().1 != 3 {
            return Err("expected triplets [row column value]".into());
        }
        let n = positive(args[1].scalar()?)?;
        let entries = args[0]
            .values()
            .as_chunks::<3>()
            .0
            .iter()
            .map(|e| Ok((positive(e[0])? - 1, positive(e[1])? - 1, e[2])))
            .collect::<Result<Vec<_>>>()?;
        let a = crate::CsrMatrix::from_triplets(n, n, &entries)?;
        if name == "spmv" {
            return a.product(&args[2]);
        }
        return a.solve_script_cg(&args[2], 1e-10);
    }
    if name == "linspace" && args.len() == 3 {
        let (a, b, n) = (
            args[0].scalar()?,
            args[1].scalar()?,
            positive(args[2].scalar()?)?,
        );
        if n == 1 {
            return scalar(b);
        }
        return Matrix::new(
            1,
            n,
            (0..n)
                .map(|i| {
                    let f = i as f64 / (n - 1) as f64;
                    (1. - f) * a + f * b
                })
                .collect(),
        );
    }
    if matches!(name, "eye" | "ones" | "zeros") && (1..=2).contains(&args.len()) {
        let r = positive(args[0].scalar()?)?;
        let c = if args.len() == 1 {
            r
        } else {
            positive(args[1].scalar()?)?
        };
        let mut m = Matrix::fill(r, c, if name == "ones" { 1. } else { 0. })?;
        if name == "eye" {
            for k in 0..r.min(c) {
                m[(k, k)] = 1.
            }
        }
        return Ok(m);
    }
    if args.len() != 1 {
        return Err(format!("unsupported function or argument count: {name}"));
    }
    let m = args.remove(0);
    let (r, c) = m.dims();
    match name {
        "sin" => m.map(f64::sin),
        "cos" => m.map(f64::cos),
        "exp" => m.map(f64::exp),
        "log" => m.map(f64::ln),
        "sqrt" => m.map(f64::sqrt),
        "abs" => m.map(f64::abs),
        "transpose" => Ok(m.transpose()),
        "inv" => m.power_script(-1.),
        "size" => Matrix::new(1, 2, vec![r as f64, c as f64]),
        "numel" => scalar((r * c) as f64),
        "sum" | "mean" => {
            let mean = name == "mean";
            if r == 1 {
                return scalar(reduce(m.values().iter().copied(), mean)?);
            }
            Matrix::new(
                1,
                c,
                (0..c)
                    .map(|j| reduce((0..r).map(|i| m[(i, j)]), mean))
                    .collect::<Result<_>>()?,
            )
        }
        "norm" if r == 1 || c == 1 => scalar(m.values().iter().fold(0f64, |x, y| x.hypot(*y))),
        _ => Err(format!("unsupported function or shape: {name}")),
    }
}

/// Explicit 2D axis selection; the one-argument reduction retains its old
/// first-nonsingleton behavior. Never transposes or changes the stored lanes.
#[derive(Clone, Copy)]
pub(crate) enum ReductionAxis {
    Rows,
    Columns,
}
impl ReductionAxis {
    pub(crate) fn from_scalar(value: f64) -> Result<Self> {
        match value {
            1. => Ok(Self::Rows),
            2. => Ok(Self::Columns),
            _ => Err("reduction dimension must be real scalar 1 or 2".into()),
        }
    }
}
pub(crate) fn reduce_axis(m: &Matrix, mean: bool, axis: ReductionAxis) -> Result<Matrix> {
    let (r, c) = m.dims();
    match axis {
        ReductionAxis::Rows => Matrix::new(
            1,
            c,
            (0..c)
                .map(|j| reduce((0..r).map(|i| m[(i, j)]), mean))
                .collect::<Result<_>>()?,
        ),
        ReductionAxis::Columns => Matrix::new(
            r,
            1,
            m.values()
                .chunks_exact(c)
                .map(|lane| reduce(lane.iter().copied(), mean))
                .collect::<Result<_>>()?,
        ),
    }
}

// Row vectors reduce to a scalar; each column of a multirow matrix shares
// this same value operation, including the two planes of a complex matrix.
fn reduce(mut lane: impl ExactSizeIterator<Item = f64>, mean: bool) -> Result<f64> {
    use crate::dyadic::{ExactSum, RoundingError};
    let count = lane.len();
    if count == 1 {
        return Ok(lane.next().expect("one element"));
    }
    let mut sum = ExactSum::default();
    let mut only_negative_zero = true;
    for x in lane {
        only_negative_zero &= x.to_bits() == (-0.0_f64).to_bits();
        sum.push(x);
    }
    if only_negative_zero {
        return Ok(-0.);
    }
    (if mean {
        sum.mean(count as u64)
    } else {
        sum.total()
    })
    .map_err(|error| match error {
        RoundingError::BelowRange => "nonzero mean is below the representable f64 range".into(),
        RoundingError::AboveRange => {
            "non-finite value: check domain, scale and division by zero".into()
        }
    })
}
