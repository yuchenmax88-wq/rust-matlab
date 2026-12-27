//! Separate immutable canonical CSC host inputs. Existing InputKind stays unchanged.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MixedCscInputSpecV1 {
    pub(super) name: String,
    pub(super) axes: [u64; 2],
    pub(super) kind: CscSpecKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CscSpecKind {
    Dense { cap: u64, view: bool },
    Csc { max_nnz: u64, cap: u64 },
}
impl MixedCscInputSpecV1 {
    pub fn dense(
        name: impl Into<String>,
        axes: [u64; 2],
        max_backing_bytes: u64,
        allow_column: bool,
    ) -> Self {
        Self {
            name: name.into(),
            axes,
            kind: CscSpecKind::Dense {
                cap: max_backing_bytes,
                view: allow_column,
            },
        }
    }
    pub fn csc(
        name: impl Into<String>,
        axes: [u64; 2],
        max_nnz: u64,
        max_backing_bytes: u64,
    ) -> Self {
        Self {
            name: name.into(),
            axes,
            kind: CscSpecKind::Csc {
                max_nnz,
                cap: max_backing_bytes,
            },
        }
    }
    pub(super) fn checked(&self) -> H<Guard> {
        if let CscSpecKind::Dense { cap, view } = self.kind {
            return InputSpec::dense(&self.name, self.axes, cap, view).checked();
        }
        if !crate::identifier(&self.name) {
            return Err(bad("R_A03B_NAME"));
        }
        let CscSpecKind::Csc { max_nnz, cap } = self.kind else {
            unreachable!()
        };
        let sh = shape(self.axes)?;
        csc_quote(sh, max_nnz, Policy::default()).map_err(|_| bad("R_A03B_SHAPE"))?;
        let min = csc_min_backing(self.axes[1], max_nnz).ok_or_else(|| bad("R_A03B_LAYOUT"))?;
        if cap < min || cap > CAP || cap % 8 != 0 {
            return Err(bad("R_A03B_LAYOUT"));
        }
        Ok(Guard {
            d: Desc {
                kind: Kind::CscF64,
                shape: sh,
                nnz: max_nnz,
            },
            cap,
            view: false,
        })
    }
    pub(super) fn cap(&self) -> u64 {
        match self.kind {
            CscSpecKind::Dense { cap, .. } | CscSpecKind::Csc { cap, .. } => cap,
        }
    }
}
pub(super) fn csc_min_backing(cols: u64, nnz: u64) -> Option<u64> {
    cols.checked_add(1)?
        .checked_mul(8)?
        .checked_add(nnz.checked_mul(16)?)
}
pub(super) fn csc_guards(specs: &[MixedCscInputSpecV1]) -> H<BTreeMap<String, Guard>> {
    if specs.len() > 128 {
        return Err(bad("R_A03B_BINDINGS"));
    }
    let mut result = BTreeMap::new();
    for s in specs {
        if result.insert(s.name.clone(), s.checked()?).is_some() {
            return Err(bad("R_A03B_NAME"));
        }
    }
    Ok(result)
}
impl Handle {
    /// Adopt exact-capacity canonical zero-based CSC buffers. Raw values are
    /// finite nonzero IEEE binary64 words in little-endian order. No duplicate
    /// summation, sorting, numeric copy, conversion or canonicalization.
    pub fn csc_canonical(
        axes: [u64; 2],
        ptr: Vec<u64>,
        rows: Vec<u64>,
        raw_le_f64: Vec<u8>,
    ) -> H<Self> {
        let sh = shape(axes)?;
        csc_quote(sh, rows.len() as u64, Policy::default()).map_err(|_| bad("R_A03B_SHAPE"))?;
        let capacity = ptr
            .capacity()
            .checked_mul(8)
            .and_then(|x| {
                rows.capacity()
                    .checked_mul(8)
                    .and_then(|y| x.checked_add(y))
            })
            .and_then(|x| x.checked_add(raw_le_f64.capacity()))
            .and_then(|x| u64::try_from(x).ok())
            .ok_or_else(|| bad("R_A03B_LAYOUT"))?;
        if ptr.capacity() != ptr.len()
            || rows.capacity() != rows.len()
            || raw_le_f64.capacity() != raw_le_f64.len()
            || capacity > CAP
        {
            return Err(bad("R_A03B_LAYOUT"));
        }
        let before = (ptr.as_ptr(), rows.as_ptr(), raw_le_f64.as_ptr());
        let c = Csc::from_owned_sum_drop(sh, ptr, rows, raw_le_f64, Policy::default())
            .map_err(|_| bad("R_A03B_STRUCTURE"))?;
        let h = Self(Arc::new(Value::SparseCsc(c)));
        let (p, r, v) = h.as_csc()?;
        if (p.as_ptr(), r.as_ptr(), v.as_ptr()) != before || super::capacity(&h.0)? != capacity {
            return Err(bad("R_A03B_LAYOUT"));
        }
        Ok(h)
    }
}
#[cfg(test)]
#[cfg_attr(
    feature = "runtime-mixed-csc-experimental",
    expect(
        clippy::items_after_test_module,
        reason = "append feature-only implementation without relocating legacy source spans"
    )
)]
mod tests {
    use super::*;
    fn words(xs: &[f64]) -> Vec<u8> {
        xs.iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>()
            .into_boxed_slice()
            .into_vec()
    }
    fn good(p: Vec<u64>, r: Vec<u64>, v: Vec<u8>) -> H<Handle> {
        Handle::csc_canonical([3, 2], p, r, v)
    }
    #[test]
    fn csc_canonical_owned_and_empty() {
        let p = vec![0, 2, 3];
        let r = vec![0, 2, 1];
        let v = words(&[0.5, 1., -0.5]);
        let before = (p.as_ptr(), r.as_ptr(), v.as_ptr());
        let a = good(p, r, v).unwrap();
        let (p, r, v) = a.as_csc().unwrap();
        assert_eq!((p.as_ptr(), r.as_ptr(), v.as_ptr()), before);
        assert_eq!(
            (p, r, v),
            (
                &[0, 2, 3][..],
                &[0, 2, 1][..],
                words(&[0.5, 1., -0.5]).as_slice()
            )
        );
        let d = a.descriptor().unwrap();
        assert_eq!(
            (
                d.kind,
                d.shape,
                d.stored_entries,
                d.backing_bytes,
                d.column_view
            ),
            (ValueKind::Csc, [3, 2], 3, 72, false)
        );
        let empty = good(vec![0, 0, 0], vec![], vec![]).unwrap();
        assert_eq!(empty.descriptor().unwrap().backing_bytes, 24);
        assert!(empty.as_csc().unwrap().1.is_empty());
        assert!(a.same_handle(&a.clone()) && a.shares_backing(&a.clone()));
        let twin = good(vec![0, 2, 3], vec![0, 2, 1], words(&[0.5, 1., -0.5])).unwrap();
        assert!(!a.same_handle(&twin) && !a.shares_backing(&twin));
    }
    #[test]
    fn csc_canonical_constructor_order_and_controls() {
        for (p, r, v) in [
            (vec![0, 3], vec![0, 2, 1], words(&[0.5, 1., -0.5])),
            (vec![1, 2, 3], vec![0, 2, 1], words(&[0.5, 1., -0.5])),
            (vec![0, 3, 2], vec![0, 2, 1], words(&[0.5, 1., -0.5])),
            (vec![0, 4, 3], vec![0, 2, 1], words(&[0.5, 1., -0.5])),
            (vec![0, 2, 3], vec![0, 3, 1], words(&[0.5, 1., -0.5])),
            (vec![0, 2, 3], vec![2, 0, 1], words(&[0.5, 1., -0.5])),
            (vec![0, 2, 3], vec![0, 0, 1], words(&[0.5, 1., -0.5])),
            (vec![0, 2, 3], vec![0, 2, 1], words(&[0.5, 1.])),
            (vec![0, 2, 3], vec![0, 2, 1], words(&[0.5, 0., -0.5])),
            (vec![0, 2, 3], vec![0, 2, 1], words(&[0.5, -0., -0.5])),
            (vec![0, 2, 3], vec![0, 2, 1], words(&[0.5, f64::NAN, -0.5])),
            (
                vec![0, 2, 3],
                vec![0, 2, 1],
                words(&[0.5, f64::INFINITY, -0.5]),
            ),
        ] {
            assert_eq!(good(p, r, v).unwrap_err().code, "R_A03B_STRUCTURE");
        }
        assert_eq!(
            Handle::csc_canonical([0, 2], vec![], vec![], vec![])
                .unwrap_err()
                .code,
            "R_A03B_SHAPE"
        );
        let mut p = Vec::with_capacity(4);
        p.extend([0, 2, 3]);
        assert_eq!(
            good(p, vec![0, 2, 1], words(&[0.5, 1., -0.5]))
                .unwrap_err()
                .code,
            "R_A03B_LAYOUT"
        );
    }
    #[test]
    fn csc_spec_declared_upper_capacity_and_kind() {
        let a = MixedCscInputSpecV1::csc("A", [3, 2], 4, 88);
        let g = a.checked().unwrap();
        assert_eq!(
            (g.d.kind, g.d.nnz, g.cap, g.view),
            (Kind::CscF64, 4, 88, false)
        );
        assert_eq!(
            MixedCscInputSpecV1::csc("A", [3, 2], 7, 136)
                .checked()
                .unwrap_err()
                .code,
            "R_A03B_SHAPE"
        );
        assert_eq!(
            MixedCscInputSpecV1::csc("A", [3, 2], 4, 80)
                .checked()
                .unwrap_err()
                .code,
            "R_A03B_LAYOUT"
        );
        assert_eq!(
            MixedCscInputSpecV1::csc("A", [3, 2], 0, 24)
                .checked()
                .unwrap()
                .cap,
            24
        );
        assert_eq!(
            MixedCscInputSpecV1::csc("A", [3, 2], 3, 88)
                .checked()
                .unwrap()
                .cap,
            88
        );
        let d = MixedCscInputSpecV1::dense("H", [1, 3], 24, false);
        assert_eq!(
            d.checked().unwrap(),
            InputSpec::dense("H", [1, 3], 24, false).checked().unwrap()
        );
        assert_eq!(csc_guards(&[a.clone(), d.clone()]).unwrap().len(), 2);
        assert_eq!(csc_guards(&[a.clone(), a]).unwrap_err().code, "R_A03B_NAME");
        assert_eq!(d.cap(), 24);
    }
}

/// Only explicit new CSC-profile ingress may call this full canonical check.
pub(super) fn verify_csc_ingress(
    h: &Handle,
    g: Guard,
    receipt: &mut super::super::csc_proof::CscIngress,
) -> H<()> {
    use super::super::csc_proof;
    let Value::SparseCsc(c) = h.0.as_ref() else {
        return Err(bad("R_A03B_TYPE"));
    };
    if g.d.kind != Kind::CscF64 {
        return Err(bad("R_A03B_TYPE"));
    }
    if c.shape() != g.d.shape || c.stored_entries() as u64 > g.d.nnz {
        return Err(bad("R_A03B_SHAPE"));
    }
    let cap = csc_proof::full_capacity(c, ROOT).map_err(|_| bad("R_A03B_LAYOUT"))?;
    if g.view || cap > g.cap || cap > CAP {
        return Err(bad("R_A03B_LAYOUT"));
    }
    #[cfg(test)]
    csc_proof::observer::update(|o| o.ingress_scans += 1);
    c.validate_sum_drop(Policy::default())
        .map_err(|_| bad("R_A03B_STRUCTURE"))?;
    receipt.validated(c).map_err(inner)
}
