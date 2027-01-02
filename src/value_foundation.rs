//! Private Value P0: typed, shape-aware, exact raw storage.
//! This is not a new public language, file format, or numerical kernel.
use crate::{CsrMatrix, Matrix, Numeric};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reject {
    Rank,
    Axis,
    ShapeOverflow,
    LogicalLimit,
    DenseLimit,
    SparseLimit,
    PayloadOverflow,
    PayloadLimit,
    ValidationLimit,
    Length,
    LogicalEncoding,
    NonFinite,
    SparseRank,
    SparseStructure,
    Index,
    LegacyType,
    LegacyShape,
    LegacySparseZero,
    Allocation,
    LegacyKernel,
}
type R<T> = Result<T, Reject>;
#[derive(Clone, Copy, Debug)]
pub(super) struct Policy {
    pub max_axis: u64,
    pub max_logical: u64,
    pub max_dense: u64,
    pub max_nnz: u64,
    pub max_payload: u64,
    pub max_validation: u64,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            max_axis: 100_000,
            max_logical: 10_000_000_000,
            max_dense: 100_000,
            max_nnz: 300_000,
            max_payload: 8 * 1024 * 1024,
            max_validation: 800_000,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Quote {
    pub payload_bytes: u64,
    pub validation_words: u64,
}
impl Quote {
    fn check(self, p: Policy) -> R<Self> {
        if self.payload_bytes > p.max_payload {
            return Err(Reject::PayloadLimit);
        }
        if self.validation_words > p.max_validation {
            return Err(Reject::ValidationLimit);
        }
        Ok(self)
    }
}
fn plus(a: u64, b: u64) -> R<u64> {
    a.checked_add(b).ok_or(Reject::PayloadOverflow)
}
fn times(a: u64, b: u64) -> R<u64> {
    a.checked_mul(b).ok_or(Reject::PayloadOverflow)
}
fn count(n: u64) -> R<usize> {
    usize::try_from(n).map_err(|_| Reject::PayloadOverflow)
}
fn reserve<T>(n: usize) -> R<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| Reject::Allocation)?;
    Ok(v)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Shape {
    rank: u8,
    axes: [u64; 8],
    logical: u64,
}
impl Shape {
    pub fn new(axes: &[u64], p: Policy) -> R<Self> {
        if axes.len() > 8 {
            return Err(Reject::Rank);
        }
        if axes.iter().any(|&d| d > p.max_axis) {
            return Err(Reject::Axis);
        }
        // Empty shape is internal scalar. Zero axis means no elements;
        // do not multiply nonzero axes first and spuriously overflow.
        let logical = if axes.contains(&0) {
            0
        } else {
            axes.iter()
                .try_fold(1_u64, |n, &d| n.checked_mul(d).ok_or(Reject::ShapeOverflow))?
        };
        if logical > p.max_logical {
            return Err(Reject::LogicalLimit);
        }
        let mut buf = [0; 8];
        buf[..axes.len()].copy_from_slice(axes);
        Ok(Self {
            rank: axes.len() as u8,
            axes: buf,
            logical,
        })
    }
    pub fn axes(&self) -> &[u64] {
        &self.axes[..usize::from(self.rank)]
    }
    pub fn logical(&self) -> u64 {
        self.logical
    }
    fn checked_for(&self, p: Policy) -> R<()> {
        if Self::new(self.axes(), p)? != *self {
            return Err(Reject::ShapeOverflow);
        }
        Ok(())
    }
    pub fn column_offset(&self, coords: &[u64]) -> R<u64> {
        if coords.len() != usize::from(self.rank)
            || self.logical == 0
            || coords.iter().zip(self.axes()).any(|(&x, &d)| x >= d)
        {
            return Err(Reject::Index);
        }
        let mut offset = 0u64;
        for (&i, &d) in coords.iter().zip(self.axes()).rev() {
            offset = offset
                .checked_mul(d)
                .and_then(|v| v.checked_add(i))
                .ok_or(Reject::ShapeOverflow)?;
        }
        if offset >= self.logical {
            return Err(Reject::Index);
        }
        Ok(offset)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DType {
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    F32,
    F64,
    C64,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    I8,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    I16,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    I32,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    I64,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    U8,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    U16,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    U32,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    U64,
    Logical,
}
impl DType {
    fn width(self) -> u64 {
        match self {
            Self::I8 | Self::U8 | Self::Logical => 1,
            Self::I16 | Self::U16 => 2,
            Self::F32 | Self::I32 | Self::U32 => 4,
            _ => 8,
        }
    }
    fn planes(self) -> u64 {
        if self == Self::C64 { 2 } else { 1 }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Endian {
    Little,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    Big,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FloatPolicy {
    Finite,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "typed storage taxonomy retained for future explicit exchange; dense experimental CLI has no constructor for this variant"
        )
    )]
    InertBits,
}
pub(super) fn dense_quote(shape: Shape, dtype: DType, p: Policy) -> R<Quote> {
    shape.checked_for(p)?;
    if shape.logical > p.max_dense {
        return Err(Reject::DenseLimit);
    }
    let words = times(shape.logical, dtype.planes())?;
    let axes = u64::from(shape.rank);
    Quote {
        payload_bytes: plus(times(words, dtype.width())?, times(axes, 8)?)?,
        validation_words: plus(words, axes)?,
    }
    .check(p)
}
fn word_le(word: &[u8], endian: Endian) -> [u8; 8] {
    let mut w = [0; 8];
    match endian {
        Endian::Little => w[..word.len()].copy_from_slice(word),
        Endian::Big => {
            for (d, s) in w.iter_mut().zip(word.iter().rev()) {
                *d = *s;
            }
        }
    }
    w
}
fn validate_words(dtype: DType, raw: &[u8], endian: Endian, policy: FloatPolicy) -> R<()> {
    let width = count(dtype.width())?;
    if !raw.len().is_multiple_of(width) {
        return Err(Reject::Length);
    }
    for word in raw.chunks_exact(width) {
        let w = word_le(word, endian);
        if dtype == DType::Logical && w[0] > 1 {
            return Err(Reject::LogicalEncoding);
        }
        if policy == FloatPolicy::Finite {
            let finite = match dtype {
                DType::F32 => {
                    f32::from_bits(u32::from_le_bytes(w[..4].try_into().unwrap())).is_finite()
                }
                DType::F64 | DType::C64 => f64::from_bits(u64::from_le_bytes(w)).is_finite(),
                _ => true,
            };
            if !finite {
                return Err(Reject::NonFinite);
            }
        }
    }
    Ok(())
}
fn canonical_bytes(dtype: DType, raw: &[u8], endian: Endian) -> R<Vec<u8>> {
    let mut out = reserve(raw.len())?;
    match endian {
        Endian::Little => out.extend_from_slice(raw),
        Endian::Big => {
            for w in raw.chunks_exact(count(dtype.width())?) {
                out.extend(w.iter().rev().copied());
            }
        }
    }
    Ok(out)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Word {
    bytes: [u8; 8],
    width: usize,
}
impl Word {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.width]
    }
}
#[derive(Clone)]
enum DenseStorage {
    F64(Vec<f64>),
    Wire(Vec<u8>),
    #[cfg(all(
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-foundation-experimental"
    ))]
    TrackedF64(crate::resource_context_v1::ledger_v1::TrackedF64V1),
    #[cfg(all(
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-foundation-experimental"
    ))]
    TrackedC64([crate::resource_context_v1::ledger_v1::TrackedF64V1; 2]),
}
impl std::fmt::Debug for DenseStorage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::F64(v) => f.debug_tuple("F64").field(v).finish(),
            Self::Wire(v) => f.debug_tuple("Wire").field(v).finish(),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedF64(v) => f
                .debug_struct("TrackedF64")
                .field("descriptor", &v.descriptor())
                .finish(),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedC64(v) => f
                .debug_struct("TrackedC64")
                .field("real", &v[0].descriptor())
                .field("imag", &v[1].descriptor())
                .finish(),
        }
    }
}
impl PartialEq for DenseStorage {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::F64(a), Self::F64(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
            }
            (Self::Wire(a), Self::Wire(b)) => a == b,
            // No implicit numerical read: tracked storage equality is owner identity.
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            (Self::TrackedF64(a), Self::TrackedF64(b)) => a.same_owner(b),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            (Self::TrackedC64(a), Self::TrackedC64(b)) => {
                a[0].same_owner(&b[0]) && a[1].same_owner(&b[1])
            }
            _ => false,
        }
    }
}
impl Eq for DenseStorage {}
fn reserve_dense<T>(n: usize) -> R<Vec<T>> {
    let v = reserve(n)?;
    if v.capacity() != n {
        return Err(Reject::PayloadLimit);
    }
    Ok(v)
}
impl DenseStorage {
    fn capacity_bytes(&self) -> R<u64> {
        match self {
            Self::F64(v) => times(
                u64::try_from(v.capacity()).map_err(|_| Reject::PayloadOverflow)?,
                8,
            ),
            Self::Wire(v) => u64::try_from(v.capacity()).map_err(|_| Reject::PayloadOverflow),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedF64(v) => Ok(v.capacity_bytes()),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedC64(v) => plus(
                v[0].capacity_bytes(),
                if v[0].same_owner(&v[1]) {
                    0
                } else {
                    v[1].capacity_bytes()
                },
            ),
        }
    }
    fn len_bytes(&self) -> R<u64> {
        match self {
            Self::F64(v) => times(
                u64::try_from(v.len()).map_err(|_| Reject::PayloadOverflow)?,
                8,
            ),
            Self::Wire(v) => u64::try_from(v.len()).map_err(|_| Reject::PayloadOverflow),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedF64(v) => times(v.len(), 8),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedC64(v) => times(plus(v[0].len(), v[1].len())?, 8),
        }
    }
    fn zero_copy_f64(&self) -> R<&[f64]> {
        match self {
            Self::F64(v) => Ok(v),
            Self::Wire(_) => Err(Reject::LegacyType),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedF64(_) | Self::TrackedC64(_) => Err(Reject::LegacyType),
        }
    }
    fn wire_bytes(&self) -> R<&[u8]> {
        match self {
            Self::Wire(v) => Ok(v),
            Self::F64(_) => Err(Reject::LegacyType),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedF64(_) | Self::TrackedC64(_) => Err(Reject::LegacyType),
        }
    }
    fn word(&self, words: u64, width: u64) -> R<Word> {
        match self {
            Self::F64(v) => {
                if width != 8 {
                    return Err(Reject::Length);
                }
                let x = v.get(count(words)?).ok_or(Reject::Index)?;
                Ok(Word {
                    bytes: x.to_bits().to_le_bytes(),
                    width: 8,
                })
            }
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedF64(_) | Self::TrackedC64(_) => Err(Reject::LegacyType),
            Self::Wire(v) => {
                let a = count(times(words, width)?)?;
                let b = a
                    .checked_add(count(width)?)
                    .ok_or(Reject::PayloadOverflow)?;
                let w = v.get(a..b).ok_or(Reject::Index)?;
                Ok(Word {
                    bytes: word_le(w, Endian::Little),
                    width: w.len(),
                })
            }
        }
    }
    #[cfg(test)]
    fn set_word(&mut self, words: u64, width: u64, word: &[u8]) -> R<()> {
        match self {
            Self::F64(v) => {
                if width != 8 || word.len() != 8 {
                    return Err(Reject::Length);
                }
                *v.get_mut(count(words)?).ok_or(Reject::Index)? =
                    f64::from_le_bytes(word.try_into().map_err(|_| Reject::Length)?);
            }
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            Self::TrackedF64(_) | Self::TrackedC64(_) => return Err(Reject::LegacyType),
            Self::Wire(v) => {
                let a = count(times(words, width)?)?;
                let b = a
                    .checked_add(count(width)?)
                    .ok_or(Reject::PayloadOverflow)?;
                v.get_mut(a..b).ok_or(Reject::Index)?.copy_from_slice(word);
            }
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Dense {
    shape: Shape,
    dtype: DType,
    storage: DenseStorage,
    float_policy: FloatPolicy,
    quote: Quote,
}
impl Dense {
    #[rustfmt::skip]    pub fn from_owned_f64(shape: Shape, values: Vec<f64>, p: Policy, #[cfg(feature="runtime-mixed-array-experimental")] array:bool) -> R<Self> { #[cfg(feature="runtime-mixed-array-experimental")] if array { shape.checked_array(p)?; } else if shape.axes().len()!=2 || shape.logical()==0 { return Err(Reject::LegacyShape); } #[cfg(not(feature="runtime-mixed-array-experimental"))]
        if shape.axes().len() != 2 || shape.logical() == 0 {
            return Err(Reject::LegacyShape);
        }
        let quote = dense_quote(shape, DType::F64, p)?;
        let n = count(shape.logical())?;
        if values.len() != n {
            return Err(Reject::Length);
        }
        if values.capacity() != n {
            return Err(Reject::PayloadLimit);
        }
        if values.iter().any(|v| !v.is_finite()) {
            return Err(Reject::NonFinite);
        }
        Ok(Self {
            shape,
            dtype: DType::F64,
            storage: DenseStorage::F64(values),
            float_policy: FloatPolicy::Finite,
            quote,
        })
    }
    /// Transfer a genuine tracked finite owner into existing Dense metadata.
    /// The host establishes the checked shape/length proof before invoking
    /// this path; the resource kernel preserves that count on successful output.
    #[cfg(all(
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-foundation-experimental"
    ))]
    pub(crate) fn from_proven_tracked_f64(
        shape: Shape,
        owner: crate::resource_context_v1::ledger_v1::TrackedF64V1,
    ) -> Self {
        assert_eq!(shape.logical(), owner.len(), "tracked dense length proof");
        let payload_bytes = shape
            .logical()
            .checked_mul(8)
            .expect("tracked dense byte proof");
        assert!(
            owner.capacity_bytes() >= payload_bytes,
            "tracked dense capacity proof"
        );
        Self {
            shape,
            dtype: DType::F64,
            storage: DenseStorage::TrackedF64(owner),
            float_policy: FloatPolicy::Finite,
            // Native ingress already paid validation; no second scan.
            quote: Quote {
                payload_bytes,
                validation_words: 0,
            },
        }
    }
    #[cfg(all(
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-foundation-experimental"
    ))]
    pub(crate) fn tracked_f64_owner(
        &self,
    ) -> Option<&crate::resource_context_v1::ledger_v1::TrackedF64V1> {
        match &self.storage {
            DenseStorage::TrackedF64(owner) => Some(owner),
            _ => None,
        }
    }
    #[cfg(all(
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-foundation-experimental"
    ))]
    pub(crate) fn from_proven_tracked_c64(
        shape: Shape,
        owners: [crate::resource_context_v1::ledger_v1::TrackedF64V1; 2],
    ) -> R<Self> {
        let n = shape.logical();
        let plane = times(n, 8)?;
        let bytes = times(n, 16)?;
        if owners
            .iter()
            .any(|v| v.len() != n || v.capacity_bytes() < plane)
        {
            return Err(Reject::Length);
        }
        // Validate actual unique physical capacity arithmetic too: logical
        // 16N payload is not a claim of two distinct resident owners.
        plus(
            owners[0].capacity_bytes(),
            if owners[0].same_owner(&owners[1]) {
                0
            } else {
                owners[1].capacity_bytes()
            },
        )?;
        Ok(Self {
            shape,
            dtype: DType::C64,
            storage: DenseStorage::TrackedC64(owners),
            float_policy: FloatPolicy::Finite,
            quote: Quote {
                payload_bytes: bytes,
                validation_words: 0,
            },
        })
    }
    #[cfg(all(
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-foundation-experimental"
    ))]
    pub(crate) fn tracked_c64_owners(
        &self,
    ) -> Option<&[crate::resource_context_v1::ledger_v1::TrackedF64V1; 2]> {
        match &self.storage {
            DenseStorage::TrackedC64(v) if self.dtype == DType::C64 => Some(v),
            _ => None,
        }
    }
    #[cfg(test)]
    pub fn from_wire(
        shape: Shape,
        dtype: DType,
        raw: &[u8],
        endian: Endian,
        float_policy: FloatPolicy,
        p: Policy,
    ) -> R<Self> {
        let quote = dense_quote(shape, dtype, p)?;
        let expected = times(times(shape.logical, dtype.planes())?, dtype.width())?;
        if raw.len() != count(expected)? {
            return Err(Reject::Length);
        }
        validate_words(dtype, raw, endian, float_policy)?;
        let storage = if dtype == DType::F64 && float_policy == FloatPolicy::Finite {
            let mut values = reserve_dense(count(shape.logical())?)?;
            values.extend(
                raw.as_chunks::<8>()
                    .0
                    .iter()
                    .map(|w| f64::from_le_bytes(word_le(w, endian))),
            );
            DenseStorage::F64(values)
        } else {
            let mut out = reserve_dense(raw.len())?;
            match endian {
                Endian::Little => out.extend_from_slice(raw),
                Endian::Big => {
                    for w in raw.chunks_exact(count(dtype.width())?) {
                        out.extend(w.iter().rev().copied());
                    }
                }
            }
            DenseStorage::Wire(out)
        };
        Ok(Self {
            shape,
            dtype,
            storage,
            float_policy,
            quote,
        })
    }
    #[cfg(test)]
    fn raw(&self) -> Vec<u8> {
        match &self.storage {
            DenseStorage::F64(v) => v.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect(),
            DenseStorage::Wire(v) => v.clone(),
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_) => {
                panic!("tracked numeric storage requires a genuine job pin")
            }
        }
    }
    pub fn quote(&self) -> Quote {
        self.quote
    }
    pub fn shape(&self) -> Shape {
        self.shape
    }
    pub fn finite_policy(&self) -> bool {
        self.float_policy == FloatPolicy::Finite
    }
    pub fn dtype(&self) -> DType {
        self.dtype
    }
    fn f64_at(&self, coords: &[u64]) -> R<&f64> {
        self.storage
            .zero_copy_f64()?
            .get(count(self.shape.column_offset(coords)?)?)
            .ok_or(Reject::Index)
    }
    pub fn word(&self, coords: &[u64], plane: u64) -> R<Word> {
        if plane >= self.dtype.planes() {
            return Err(Reject::Index);
        }
        let off = plus(
            times(plane, self.shape.logical)?,
            self.shape.column_offset(coords)?,
        )?;
        self.storage.word(off, self.dtype.width())
    }
    #[cfg(test)]
    pub fn flatten(self, p: Policy) -> R<Self> {
        let shape = Shape::new(&[self.shape.logical, 1], p)?;
        let quote = dense_quote(shape, self.dtype, p)?;
        Ok(Self {
            shape,
            quote,
            ..self
        })
    }
    pub fn copy_with_shape(&self, shape: Shape, p: Policy) -> R<Self> {
        #[cfg(all(
            feature = "runtime-scalable-value-experimental",
            feature = "runtime-foundation-experimental"
        ))]
        if matches!(
            &self.storage,
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_)
        ) {
            return Err(Reject::LegacyType);
        }
        if shape.logical() != self.shape.logical() {
            return Err(Reject::LegacyShape);
        }
        let quote = dense_quote(shape, self.dtype, p)?;
        let storage = match &self.storage {
            DenseStorage::F64(v) => {
                let mut out = reserve_dense(v.len())?;
                out.extend_from_slice(v);
                DenseStorage::F64(out)
            }
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_) => {
                return Err(Reject::LegacyType);
            }
            DenseStorage::Wire(v) => {
                let mut out = reserve_dense(v.len())?;
                out.extend_from_slice(v);
                DenseStorage::Wire(out)
            }
        };
        Ok(Self {
            shape,
            dtype: self.dtype,
            storage,
            float_policy: self.float_policy,
            quote,
        })
    }
    pub fn column(&self, col: u64, p: Policy) -> R<Self> {
        #[cfg(all(
            feature = "runtime-scalable-value-experimental",
            feature = "runtime-foundation-experimental"
        ))]
        if matches!(
            &self.storage,
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_)
        ) {
            return Err(Reject::LegacyType);
        }
        let [nr, nc] = self.shape.axes() else {
            return Err(Reject::LegacyShape);
        };
        let (nr, nc) = (*nr, *nc);
        if col >= nc {
            return Err(Reject::Index);
        }
        let shape = Shape::new(&[nr, 1], p)?;
        let quote = dense_quote(shape, self.dtype, p)?;
        let storage = match &self.storage {
            DenseStorage::F64(v) => {
                let a = times(col, nr)?;
                let z = plus(a, nr)?;
                let mut out = reserve_dense(count(nr)?)?;
                out.extend_from_slice(v.get(count(a)?..count(z)?).ok_or(Reject::Length)?);
                DenseStorage::F64(out)
            }
            #[cfg(all(
                feature = "runtime-scalable-value-experimental",
                feature = "runtime-foundation-experimental"
            ))]
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_) => {
                return Err(Reject::LegacyType);
            }
            DenseStorage::Wire(v) => {
                let bytes = times(times(nr, self.dtype.planes())?, self.dtype.width())?;
                let mut out = reserve_dense(count(bytes)?)?;
                let stride = times(nr, self.dtype.width())?;
                for plane in 0..self.dtype.planes() {
                    let off = plus(
                        times(times(plane, self.shape.logical)?, self.dtype.width())?,
                        times(col, stride)?,
                    )?;
                    out.extend_from_slice(
                        v.get(count(off)?..count(plus(off, stride)?)?)
                            .ok_or(Reject::Length)?,
                    );
                }
                DenseStorage::Wire(out)
            }
        };
        Ok(Self {
            shape,
            dtype: self.dtype,
            storage,
            float_policy: self.float_policy,
            quote,
        })
    }
    pub fn from_legacy_numeric(x: &Numeric, p: Policy) -> R<Self> {
        let (r, c) = x.dims();
        let shape = Shape::new(&[r as u64, c as u64], p)?;
        let dtype = if x.imaginary().is_some() {
            DType::C64
        } else {
            DType::F64
        };
        let quote = dense_quote(shape, dtype, p)?;
        if x.real()
            .values()
            .iter()
            .chain(x.imaginary().into_iter().flat_map(Matrix::values))
            .any(|v| !v.is_finite())
        {
            return Err(Reject::NonFinite);
        }
        let storage = if dtype == DType::F64 {
            let mut values = reserve_dense(count(shape.logical())?)?;
            for col in 0..c {
                for row in 0..r {
                    values.push(x.real()[(row, col)]);
                }
            }
            DenseStorage::F64(values)
        } else {
            let mut raw = reserve_dense(count(times(times(shape.logical, dtype.planes())?, 8)?)?)?;
            for m in std::iter::once(x.real()).chain(x.imaginary()) {
                for col in 0..c {
                    for row in 0..r {
                        raw.extend_from_slice(&m[(row, col)].to_bits().to_le_bytes());
                    }
                }
            }
            DenseStorage::Wire(raw)
        };
        Ok(Self {
            shape,
            dtype,
            storage,
            float_policy: FloatPolicy::Finite,
            quote,
        })
    }
    pub fn to_legacy_numeric(&self, p: Policy) -> R<Numeric> {
        #[cfg(all(
            feature = "runtime-scalable-value-experimental",
            feature = "runtime-foundation-experimental"
        ))]
        if matches!(
            &self.storage,
            DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_)
        ) {
            return Err(Reject::LegacyType);
        }
        if !matches!(self.dtype, DType::F64 | DType::C64) {
            return Err(Reject::LegacyType);
        }
        let [r, c] = self.shape.axes() else {
            return Err(Reject::LegacyShape);
        };
        if self.shape.logical == 0 || self.shape.logical > crate::limits::MATRIX_ELEMENTS as u64 {
            return Err(Reject::LegacyShape);
        }
        dense_quote(self.shape, self.dtype, p)?;
        if let DenseStorage::Wire(v) = &self.storage {
            validate_words(self.dtype, v, Endian::Little, FloatPolicy::Finite)?;
        }
        let (r, c) = (count(*r)?, count(*c)?);
        let plane = |part: u64| -> R<Matrix> {
            let mut row_major = reserve_dense(count(self.shape.logical)?)?;
            match &self.storage {
                DenseStorage::F64(v) => {
                    for i in 0..r {
                        for j in 0..c {
                            row_major.push(v[j * r + i]);
                        }
                    }
                }
                #[cfg(all(
                    feature = "runtime-scalable-value-experimental",
                    feature = "runtime-foundation-experimental"
                ))]
                DenseStorage::TrackedF64(_) | DenseStorage::TrackedC64(_) => {
                    return Err(Reject::LegacyType);
                }
                DenseStorage::Wire(_) => {
                    for i in 0..r {
                        for j in 0..c {
                            let w = self.word(&[i as u64, j as u64], part)?;
                            row_major.push(f64::from_le_bytes(
                                w.as_bytes().try_into().map_err(|_| Reject::Length)?,
                            ));
                        }
                    }
                }
            }
            Matrix::new(r, c, row_major).map_err(|_| Reject::LegacyKernel)
        };
        let re = plane(0)?;
        if self.dtype == DType::C64 {
            Numeric::complex(re, plane(1)?).map_err(|_| Reject::LegacyKernel)
        } else {
            Ok(re.into())
        }
    }
}

/// The private v6 carrier retains original one-based U64 coordinate pairs and
/// binary64 words. Raw count is distinct from a canonical sparse nnz.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Coo {
    pub shape: Shape,
    pub triples: Vec<[u64; 3]>,
    quote: Quote,
}
pub(super) fn coo_quote(shape: Shape, k: u64, p: Policy) -> R<Quote> {
    shape.checked_for(p)?;
    if shape.axes().len() != 2 || shape.logical() == 0 || k > 100000 || k > p.max_nnz {
        return Err(Reject::SparseLimit);
    }
    let words = plus(times(k, 3)?, 2)?;
    Quote {
        payload_bytes: times(words, 8)?,
        validation_words: words,
    }
    .check(p)
}
impl Coo {
    pub fn from_owned(shape: Shape, triples: Vec<[u64; 3]>, p: Policy) -> R<Self> {
        let quote = coo_quote(shape, triples.len() as u64, p)?;
        let [m, n] = shape.axes() else {
            return Err(Reject::SparseRank);
        };
        if triples.capacity() != triples.len()
            || triples.iter().any(|t| {
                t[0] == 0
                    || t[0] > *m
                    || t[1] == 0
                    || t[1] > *n
                    || !f64::from_bits(t[2]).is_finite()
            })
        {
            return Err(Reject::SparseStructure);
        }
        Ok(Self {
            shape,
            triples,
            quote,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Csc {
    shape: Shape,
    col_ptr: Vec<u64>,
    row_idx: Vec<u64>,
    raw: Vec<u8>,
    float_policy: FloatPolicy,
    quote: Quote,
}
pub(super) fn csc_quote(shape: Shape, nnz: u64, p: Policy) -> R<Quote> {
    shape.checked_for(p)?;
    let [_, cols] = shape.axes() else {
        return Err(Reject::SparseRank);
    };
    if nnz > p.max_nnz || nnz > shape.logical {
        return Err(Reject::SparseLimit);
    }
    let ptr = plus(*cols, 1)?;
    let rank = u64::from(shape.rank);
    // Portable logical payload, not allocator bytes or RSS.
    Quote {
        payload_bytes: times(plus(plus(ptr, times(nnz, 2)?)?, rank)?, 8)?,
        validation_words: plus(plus(ptr, times(nnz, 2)?)?, rank)?,
    }
    .check(p)
}
impl Csc {
    /// Adopt already-owned, strictly canonical sum-drop buffers without copies.
    /// The legacy wire/CSR adapters keep their previous explicit-zero policy.
    pub fn from_owned_sum_drop(
        shape: Shape,
        col_ptr: Vec<u64>,
        row_idx: Vec<u64>,
        raw: Vec<u8>,
        p: Policy,
    ) -> R<Self> {
        let nnz = row_idx.len() as u64;
        let quote = csc_quote(shape, nnz, p)?;
        let x = Self {
            shape,
            col_ptr,
            row_idx,
            raw,
            float_policy: FloatPolicy::Finite,
            quote,
        };
        x.validate_sum_drop(p)?;
        Ok(x)
    }
    #[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)]    pub fn validate_sum_drop(&self, p: Policy) -> R<()> { #[cfg(all(test, feature = "runtime-mixed-csc-experimental"))] CSC_VALIDATE_CALLS.with(|n|n.set(n.get()+1));
        let [rows, cols] = self.shape.axes() else {
            return Err(Reject::SparseRank);
        };
        let nnz = self.row_idx.len() as u64;
        if csc_quote(self.shape, nnz, p)? != self.quote
            || !self.finite_policy()
            || self.col_ptr.len() != count(plus(*cols, 1)?)?
            || self.raw.len() != count(times(nnz, 8)?)?
            || self.col_ptr.first() != Some(&0)
            || self.col_ptr.last() != Some(&nnz)
        {
            return Err(Reject::SparseStructure);
        }
        for pair in self.col_ptr.windows(2) {
            if pair[0] > pair[1] || pair[1] > nnz {
                return Err(Reject::SparseStructure);
            }
            let r = &self.row_idx[count(pair[0])?..count(pair[1])?];
            if r.iter().any(|x| x >= rows) || r.windows(2).any(|x| x[0] >= x[1]) {
                return Err(Reject::SparseStructure);
            }
        }
        if self.raw.as_chunks::<8>().0.iter().any(|w| {
            let x = f64::from_le_bytes(*w);
            !x.is_finite() || x == 0.
        }) {
            return Err(Reject::SparseStructure);
        }
        Ok(())
    }
    pub fn native_buffers(&self) -> (&[u64], &[u64], &[u8]) {
        (&self.col_ptr, &self.row_idx, &self.raw)
    }
    pub fn native_capacities(&self) -> [u64; 3] {
        [
            self.col_ptr.capacity() as u64 * 8,
            self.row_idx.capacity() as u64 * 8,
            self.raw.capacity() as u64,
        ]
    }

    pub fn from_wire(
        shape: Shape,
        col_ptr: &[u64],
        row_idx: &[u64],
        raw: &[u8],
        endian: Endian,
        float_policy: FloatPolicy,
        p: Policy,
    ) -> R<Self> {
        let nnz = row_idx.len() as u64;
        let quote = csc_quote(shape, nnz, p)?;
        let [rows, cols] = shape.axes() else {
            return Err(Reject::SparseRank);
        };
        if col_ptr.len() != count(plus(*cols, 1)?)? || raw.len() != count(times(nnz, 8)?)? {
            return Err(Reject::Length);
        }
        if col_ptr.first() != Some(&0) || col_ptr.last() != Some(&nnz) {
            return Err(Reject::SparseStructure);
        }
        for pair in col_ptr.windows(2) {
            if pair[0] > pair[1] || pair[1] > nnz {
                return Err(Reject::SparseStructure);
            }
            let r = &row_idx[count(pair[0])?..count(pair[1])?];
            if r.iter().any(|x| x >= rows) || r.windows(2).any(|x| x[0] >= x[1]) {
                return Err(Reject::SparseStructure);
            }
        }
        validate_words(DType::F64, raw, endian, float_policy)?;
        // Entire descriptor, pointer/index structure, and raw payload passed.
        let mut ptr = reserve(col_ptr.len())?;
        ptr.extend_from_slice(col_ptr);
        let mut ri = reserve(row_idx.len())?;
        ri.extend_from_slice(row_idx);
        Ok(Self {
            shape,
            col_ptr: ptr,
            row_idx: ri,
            raw: canonical_bytes(DType::F64, raw, endian)?,
            float_policy,
            quote,
        })
    }
    pub fn quote(&self) -> Quote {
        self.quote
    }
    pub fn shape(&self) -> Shape {
        self.shape
    }
    pub fn finite_policy(&self) -> bool {
        self.float_policy == FloatPolicy::Finite
    }
    // Exact adapter from the existing real canonical CSR. The constructor's
    // mathematical duplicate/zero handling stays in CsrMatrix::from_triplets.
    pub fn from_legacy_csr(csr: &CsrMatrix, p: Policy) -> R<Self> {
        let (r, c) = csr.dims();
        let shape = Shape::new(&[r as u64, c as u64], p)?;
        csc_quote(shape, csr.nnz() as u64, p)?;
        let mut t = reserve(csr.nnz())?;
        t.extend(csr.entries_for_value());
        t.sort_unstable_by_key(|&(i, j, _)| (j, i));
        let mut ptr = reserve(c.checked_add(1).ok_or(Reject::PayloadOverflow)?)?;
        let mut row = reserve(t.len())?;
        let mut raw = reserve(count(times(t.len() as u64, 8)?)?)?;
        let mut k = 0;
        ptr.push(0);
        for j in 0..c {
            while k < t.len() && t[k].1 == j {
                let (i, _, v) = t[k];
                row.push(i as u64);
                raw.extend_from_slice(&v.to_bits().to_le_bytes());
                k += 1;
            }
            ptr.push(k as u64);
        }
        if k != t.len() {
            return Err(Reject::SparseStructure);
        }
        Self::from_wire(
            shape,
            &ptr,
            &row,
            &raw,
            Endian::Little,
            FloatPolicy::Finite,
            p,
        )
    }
    pub fn stored_entries(&self) -> usize {
        self.row_idx.len()
    }
    #[cfg(test)]
    pub fn bits(&self) -> &[u8] {
        &self.raw
    }
    pub fn to_legacy_csr(&self, p: Policy) -> R<CsrMatrix> {
        let [r, c] = self.shape.axes() else {
            return Err(Reject::SparseRank);
        };
        let nnz = self.row_idx.len() as u64;
        self.shape.checked_for(p)?;
        if nnz > p.max_nnz {
            return Err(Reject::SparseLimit);
        }
        if *r == 0
            || *c == 0
            || *r > crate::limits::MATRIX_ELEMENTS as u64
            || *c > crate::limits::MATRIX_ELEMENTS as u64
            || nnz > crate::limits::SPARSE_ENTRIES as u64
        {
            return Err(Reject::LegacyShape);
        }
        // Adapter's own explicit logical preflight: two triplet buffers
        // (old constructor clones), CSR row offsets, col/value payload.
        let bytes = plus(times(nnz, 64)?, times(plus(*r, 1)?, 8)?)?;
        // The source's whole column-pointer traversal is charged as well.
        // This quote excludes the already-owned source and does not bound
        // allocator bytes or the legacy constructor's internal sort CPU.
        let words = plus(plus(times(nnz, 8)?, plus(*r, 1)?)?, plus(*c, 1)?)?;
        Quote {
            payload_bytes: bytes,
            validation_words: words,
        }
        .check(p)?;
        validate_words(DType::F64, &self.raw, Endian::Little, FloatPolicy::Finite)?;
        for w in self.raw.as_chunks::<8>().0 {
            if f64::from_bits(u64::from_le_bytes(*w)) == 0. {
                return Err(Reject::LegacySparseZero);
            }
        }
        let mut entries = reserve(count(nnz)?)?;
        for j in 0..count(*c)? {
            for k in count(self.col_ptr[j])?..count(self.col_ptr[j + 1])? {
                let start = k.checked_mul(8).ok_or(Reject::PayloadOverflow)?;
                let value = f64::from_bits(u64::from_le_bytes(
                    self.raw[start..start + 8].try_into().unwrap(),
                ));
                entries.push((count(self.row_idx[k])?, j, value));
            }
        }
        CsrMatrix::from_triplets(count(*r)?, count(*c)?, &entries).map_err(|_| Reject::LegacyKernel)
    }
}
pub(super) use views::{DenseBacking, ViewReject};
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Value {
    Dense(Arc<Dense>),
    DenseView(views::View),
    SparseCsc(Csc),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    TrackedCsc(
        Shape,
        crate::resource_context_v1::ledger_v1::TrackedCanonicalCscV1,
    ),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    TrackedLu(
        Shape,
        Arc<crate::resource_context_v1::ledger_v1::TrackedNativeCscLuFactorV1>,
    ),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    TrackedDenseLu(
        Shape,
        Arc<crate::resource_context_v1::ledger_v1::TrackedNativeDenseLuFactorV1>,
    ),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    TrackedDenseChol(
        Shape,
        Arc<crate::resource_context_v1::ledger_v1::TrackedNativeDenseCholFactorV1>,
    ),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    TrackedDenseQr(
        Shape,
        Arc<crate::resource_context_v1::ledger_v1::TrackedNativeDenseQrFactorV1>,
    ),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    TrackedDenseQrRanked(
        Shape,
        Arc<crate::resource_context_v1::ledger_v1::TrackedNativeDenseQrRankedFactorV2>,
    ),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    TrackedDenseQrCod(
        Shape,
        Arc<crate::resource_context_v1::ledger_v1::TrackedNativeDenseQrCodFactorV1>,
    ),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    TrackedQrResult(
        Shape,
        Arc<crate::resource_context_v1::ledger_v1::TrackedNativeDenseQrResultV1>,
    ),
    SparseCoo(Coo),
}
impl Value {
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn native_parts(&self) -> Option<(&Arc<Dense>, views::StridedLayout)> {
        match self {
            Self::Dense(d) => {
                let owner = d.tracked_f64_owner()?;
                let layout = views::StridedLayout::canonical(d.shape(), owner.len()).ok()?;
                Some((d, layout))
            }
            Self::DenseView(v) => v.tracked_parts(),
            _ => None,
        }
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn native_complex_owners(
        &self,
    ) -> Option<&[crate::resource_context_v1::ledger_v1::TrackedF64V1; 2]> {
        match self {
            Self::Dense(d) => d.tracked_c64_owners(),
            _ => None,
        }
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn native_view(&self, layout: views::StridedLayout) -> views::VResult<Self> {
        let (backing, _) = self.native_parts().ok_or(Reject::LegacyType)?;
        Ok(Self::DenseView(views::View::from_tracked_parts(
            Arc::clone(backing),
            layout,
        )?))
    }
    /// Borrow canonical finite real rank-2 F64 bytes from live owned storage
    /// or a contiguous view. No temporary Arc/view or materialization.
    pub fn dense_canonical_f64(&self, p: Policy, capacity_bound: u64) -> views::VResult<&[f64]> {
        let shape = self.shape();
        if shape.axes().len() != 2 || shape.logical() == 0 {
            return Err(Reject::LegacyShape.into());
        }
        let expected = count(shape.logical())?;
        let quote = dense_quote(shape, DType::F64, p)?;
        let values = match self {
            Self::Dense(d) => {
                if d.dtype() != DType::F64 || !d.finite_policy() {
                    return Err(Reject::LegacyType.into());
                }
                if d.quote() != quote {
                    return Err(ViewReject::Layout);
                }
                if d.storage.capacity_bytes()? > capacity_bound {
                    return Err(ViewReject::ResidentLimit);
                }
                d.storage.zero_copy_f64()?
            }
            Self::DenseView(v) => {
                if v.dtype() != DType::F64 || !v.finite_policy() {
                    return Err(Reject::LegacyType.into());
                }
                if v.quote() != quote {
                    return Err(ViewReject::Layout);
                }
                v.canonical_f64_span(views::ViewBudget {
                    value: p,
                    resident: capacity_bound,
                })?
            }
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedCsc(..)
            | Self::TrackedLu(..)
            | Self::TrackedDenseLu(..)
            | Self::TrackedDenseChol(..)
            | Self::TrackedDenseQr(..)
            | Self::TrackedDenseQrRanked(..)
            | Self::TrackedDenseQrCod(..)
            | Self::TrackedQrResult(..) => {
                return Err(Reject::LegacyType.into());
            }
            Self::SparseCsc(_) | Self::SparseCoo(_) => return Err(Reject::LegacyType.into()),
        };
        if values.len() != expected {
            return Err(ViewReject::Layout);
        }
        Ok(values)
    }
    #[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)]    pub fn from_owned_dense_f64(shape: Shape, values: Vec<f64>, p: Policy) -> R<Self> {
        Dense::from_owned_f64(shape, values, p, #[cfg(feature="runtime-mixed-array-experimental")] false).map(Self::dense)
    }
    pub fn dense_f64_at(&self, coords: &[u64]) -> R<&f64> {
        match self {
            Self::Dense(d) => d.f64_at(coords),
            Self::DenseView(v) => v.f64_at(coords).map_err(ViewReject::into_value),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedCsc(..)
            | Self::TrackedLu(..)
            | Self::TrackedDenseLu(..)
            | Self::TrackedDenseChol(..)
            | Self::TrackedDenseQr(..)
            | Self::TrackedDenseQrRanked(..)
            | Self::TrackedDenseQrCod(..)
            | Self::TrackedQrResult(..) => Err(Reject::LegacyType),
            Self::SparseCsc(_) | Self::SparseCoo(_) => Err(Reject::LegacyType),
        }
    }
    pub fn dense(v: Dense) -> Self {
        Self::Dense(Arc::new(v))
    }
    pub fn shape(&self) -> Shape {
        match self {
            Self::Dense(v) => v.shape(),
            Self::DenseView(v) => v.shape(),
            Self::SparseCsc(v) => v.shape(),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedCsc(shape, _)
            | Self::TrackedLu(shape, _)
            | Self::TrackedDenseLu(shape, _)
            | Self::TrackedDenseChol(shape, _)
            | Self::TrackedDenseQr(shape, _)
            | Self::TrackedDenseQrRanked(shape, _)
            | Self::TrackedDenseQrCod(shape, _)
            | Self::TrackedQrResult(shape, _) => *shape,
            Self::SparseCoo(v) => v.shape,
        }
    }
    pub fn quote(&self) -> Quote {
        match self {
            Self::Dense(v) => v.quote(),
            Self::DenseView(v) => v.quote(),
            Self::SparseCsc(v) => v.quote(),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedCsc(_, v) => {
                let bytes = u64::try_from(v.descriptor().logical_storage_bytes)
                    .expect("actual stored bytes");
                Quote {
                    payload_bytes: bytes,
                    validation_words: bytes / 8,
                }
            }
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedLu(_, v) => Quote {
                payload_bytes: v.descriptor().factor_capacity_bytes.iter().sum(),
                validation_words: 0,
            },
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedDenseLu(_, v) => Quote {
                payload_bytes: v.descriptor().factor_capacity_bytes.iter().sum(),
                validation_words: 0,
            },
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedDenseChol(_, v) => Quote {
                payload_bytes: v.descriptor().factor_capacity_bytes.iter().sum(),
                validation_words: 0,
            },
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedDenseQr(_, v) => Quote {
                payload_bytes: v.descriptor().factor_capacity_bytes.iter().sum(),
                validation_words: 0,
            },
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedDenseQrRanked(_, v) => Quote {
                payload_bytes: v.descriptor().common.factor_capacity_bytes.iter().sum(),
                validation_words: 0,
            },
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedDenseQrCod(_, v) => Quote {
                payload_bytes: v
                    .descriptor()
                    .secondary
                    .map_or(0, |s| s.factor_capacity_bytes.iter().sum()),
                validation_words: 0,
            },
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedQrResult(_, v) => Quote {
                payload_bytes: v.descriptor().output_capacity_bytes
                    + v.descriptor().residual_capacity_bytes,
                validation_words: 0,
            },
            Self::SparseCoo(v) => v.quote,
        }
    }
    fn as_view(&self, b: views::ViewBudget) -> views::VResult<views::View> {
        match self {
            Self::Dense(v) => views::View::from_shared(Arc::clone(v), b),
            Self::DenseView(v) => v.checked_clone(b),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedCsc(..)
            | Self::TrackedLu(..)
            | Self::TrackedDenseLu(..)
            | Self::TrackedDenseChol(..)
            | Self::TrackedDenseQr(..)
            | Self::TrackedDenseQrRanked(..)
            | Self::TrackedDenseQrCod(..)
            | Self::TrackedQrResult(..) => Err(Reject::LegacyType.into()),
            Self::SparseCsc(_) | Self::SparseCoo(_) => Err(Reject::LegacyType.into()),
        }
    }
    #[cfg(test)]
    pub fn dense_word(&self, coords: &[u64], plane: u64) -> R<Word> {
        match self {
            Self::Dense(v) => v.word(coords, plane),
            Self::DenseView(v) => v.word(coords, plane).map_err(ViewReject::into_value),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedCsc(..)
            | Self::TrackedLu(..)
            | Self::TrackedDenseLu(..)
            | Self::TrackedDenseChol(..)
            | Self::TrackedDenseQr(..)
            | Self::TrackedDenseQrRanked(..)
            | Self::TrackedDenseQrCod(..)
            | Self::TrackedQrResult(..) => Err(Reject::LegacyType),
            Self::SparseCsc(_) | Self::SparseCoo(_) => Err(Reject::LegacyType),
        }
    }
    pub fn dense_backing_info(&self, p: Policy) -> views::VResult<DenseBacking> {
        match self {
            Self::Dense(v) => views::View::from_shared(
                Arc::clone(v),
                views::ViewBudget {
                    value: p,
                    resident: u64::MAX,
                },
            )?
            .backing_info(p),
            Self::DenseView(v) => v.backing_info(p),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedCsc(..)
            | Self::TrackedLu(..)
            | Self::TrackedDenseLu(..)
            | Self::TrackedDenseChol(..)
            | Self::TrackedDenseQr(..)
            | Self::TrackedDenseQrRanked(..)
            | Self::TrackedDenseQrCod(..)
            | Self::TrackedQrResult(..) => Err(Reject::LegacyType.into()),
            Self::SparseCsc(_) | Self::SparseCoo(_) => Err(Reject::LegacyType.into()),
        }
    }
    pub fn shares_dense_backing(&self, other: &Self) -> bool {
        let ptr = |v: &Self| -> Option<*const Dense> {
            match v {
                Self::Dense(d) => Some(Arc::as_ptr(d)),
                Self::DenseView(v) => Some(v.backing_ptr()),
                #[cfg(feature = "runtime-scalable-value-experimental")]
                Self::TrackedCsc(..)
                | Self::TrackedLu(..)
                | Self::TrackedDenseLu(..)
                | Self::TrackedDenseChol(..)
                | Self::TrackedDenseQr(..)
                | Self::TrackedDenseQrRanked(..)
                | Self::TrackedDenseQrCod(..)
                | Self::TrackedQrResult(..) => None,
                Self::SparseCsc(_) | Self::SparseCoo(_) => None,
            }
        };
        matches!((ptr(self),ptr(other)),(Some(a),Some(b)) if a==b)
    }
    pub fn view_column(&self, col: u64, p: Policy, resident: u64) -> views::VResult<Self> {
        let b = views::ViewBudget { value: p, resident };
        Ok(Self::DenseView(self.as_view(b)?.column2(col, b)?))
    }
    pub fn view_flatten(&self, p: Policy, resident: u64) -> views::VResult<Self> {
        let b = views::ViewBudget { value: p, resident };
        let v = self.as_view(b)?;
        if v.shape().axes().len() != 2 {
            return Err(Reject::LegacyShape.into());
        }
        Ok(Self::DenseView(v.reshape(&[v.shape().logical(), 1], b)?))
    }
    pub fn view_to_numeric_checked(
        &self,
        p: Policy,
        capacity_bound: u64,
    ) -> views::VResult<(Numeric, u64)> {
        self.as_view(views::ViewBudget {
            value: p,
            resident: capacity_bound,
        })?
        .to_numeric_checked(p, capacity_bound)
    }
    #[cfg(test)]
    pub fn to_numeric(&self, p: Policy) -> R<Numeric> {
        match self {
            Self::Dense(v) => v.to_legacy_numeric(p),
            Self::DenseView(v) => v
                .to_numeric_checked(p, u64::MAX)
                .map(|(n, _)| n)
                .map_err(ViewReject::into_value),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::TrackedCsc(..)
            | Self::TrackedLu(..)
            | Self::TrackedDenseLu(..)
            | Self::TrackedDenseChol(..)
            | Self::TrackedDenseQr(..)
            | Self::TrackedDenseQrRanked(..)
            | Self::TrackedDenseQrCod(..)
            | Self::TrackedQrResult(..) => Err(Reject::LegacyType),
            Self::SparseCsc(_) | Self::SparseCoo(_) => Err(Reject::LegacyType),
        }
    }
}

#[path = "value_views.rs"]
pub(super) mod views;

#[cfg(test)]
mod tests {
    use super::*;
    fn bytes64(words: &[u64]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }
    fn words64(b: &[u8]) -> Vec<u64> {
        b.as_chunks::<8>()
            .0
            .iter()
            .map(|w| u64::from_le_bytes(*w))
            .collect()
    }
    fn f64raw(values: &[f64]) -> Vec<u8> {
        bytes64(&values.iter().map(|v| v.to_bits()).collect::<Vec<_>>())
    }
    fn exact(p: Policy, b: u64, w: u64) -> Policy {
        Policy {
            max_payload: b,
            max_validation: w,
            ..p
        }
    }
    #[test]
    fn value_p0_shape_typed_wire_and_numeric_roundtrip() {
        let p = Policy::default();
        let s = Shape::new(&[], p).unwrap();
        assert_eq!((s.logical(), s.column_offset(&[])), (1, Ok(0)));
        let empty = Shape::new(&[0, 3], p).unwrap();
        assert_eq!(empty.logical(), 0);
        assert_eq!(empty.column_offset(&[0, 0]), Err(Reject::Index));
        let e = Shape::new(&[2, 3, 4], p).unwrap();
        assert_eq!((e.logical(), e.column_offset(&[1, 2, 3])), (24, Ok(23)));
        assert_eq!(Shape::new(&[0; 9], p), Err(Reject::Rank));
        assert_eq!(Shape::new(&[100001, 0], p), Err(Reject::Axis));
        let big = Policy {
            max_axis: u64::MAX,
            max_logical: u64::MAX,
            ..p
        };
        assert_eq!(Shape::new(&[u64::MAX, 2], big), Err(Reject::ShapeOverflow));
        assert_eq!(Shape::new(&[u64::MAX, 2, 0], big).unwrap().logical(), 0);
        let a = Numeric::from(Matrix::new(2, 3, vec![1., -0., 3., 4., 5., 6.]).unwrap());
        let z = Dense::from_legacy_numeric(&a, exact(p, 64, 8)).unwrap();
        assert_eq!(
            z.quote(),
            Quote {
                payload_bytes: 64,
                validation_words: 8
            }
        );
        assert_eq!(
            words64(&z.raw()),
            [1., 4., -0., 5., 3., 6.]
                .iter()
                .map(|v: &f64| v.to_bits())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            Dense::from_legacy_numeric(&a, exact(p, 63, 8)),
            Err(Reject::PayloadLimit)
        );
        assert_eq!(
            Dense::from_legacy_numeric(&a, exact(p, 64, 7)),
            Err(Reject::ValidationLimit)
        );
        let back = z.to_legacy_numeric(p).unwrap();
        assert_eq!(f64raw(back.real().values()), f64raw(a.real().values()));
        let col = z.column(1, p).unwrap();
        assert_eq!(col.shape().axes(), &[2, 1]);
        assert_eq!(
            words64(&col.raw()),
            vec![(-0_f64).to_bits(), 5_f64.to_bits()]
        );
        let flat = z.flatten(p).unwrap();
        assert_eq!(flat.shape().axes(), &[6, 1]);
        let c = Numeric::complex(
            Matrix::new(2, 3, vec![1., -0., 3., 4., 5., 6.]).unwrap(),
            Matrix::new(2, 3, vec![-0., 2., 3., 6., -0., 1.]).unwrap(),
        )
        .unwrap();
        let d = Dense::from_legacy_numeric(&c, exact(p, 112, 14)).unwrap();
        assert_eq!(d.dtype(), DType::C64);
        assert_eq!(
            d.quote(),
            Quote {
                payload_bytes: 112,
                validation_words: 14
            }
        );
        let c2 = d.to_legacy_numeric(p).unwrap();
        assert_eq!(f64raw(c.real().values()), f64raw(c2.real().values()));
        assert_eq!(
            f64raw(c.imaginary().unwrap().values()),
            f64raw(c2.imaginary().unwrap().values())
        );
        let s = Shape::new(&[2, 2], p).unwrap();
        for (dtype, values) in [
            (
                DType::I64,
                [
                    i64::MIN as u64,
                    (1u64 << 53) + 1,
                    (-1_i64) as u64,
                    i64::MAX as u64,
                ],
            ),
            (DType::U64, [0, (1u64 << 53) + 1, 1u64 << 63, u64::MAX]),
        ] {
            let le = bytes64(&values);
            let be = values
                .iter()
                .flat_map(|v| v.to_be_bytes())
                .collect::<Vec<_>>();
            let a = Dense::from_wire(
                s,
                dtype,
                &le,
                Endian::Little,
                FloatPolicy::Finite,
                exact(p, 48, 6),
            )
            .unwrap();
            let b = Dense::from_wire(s, dtype, &be, Endian::Big, FloatPolicy::Finite, p).unwrap();
            assert_eq!(a, b);
            assert_eq!(a.raw(), le);
            assert_eq!(a.to_legacy_numeric(p), Err(Reject::LegacyType));
        }
        for (dtype, width) in [
            (DType::I8, 1),
            (DType::U8, 1),
            (DType::I16, 2),
            (DType::U16, 2),
            (DType::I32, 4),
            (DType::U32, 4),
        ] {
            let sh = Shape::new(&[2], p).unwrap();
            let raw = vec![0xff; 2 * width];
            let v =
                Dense::from_wire(sh, dtype, &raw, Endian::Little, FloatPolicy::Finite, p).unwrap();
            assert_eq!(v.raw(), raw);
            assert_eq!(v.to_legacy_numeric(p), Err(Reject::LegacyType));
        }
        let f32raw = [0u32, 0x80000000, 1, 0x7f7fffff]
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>();
        let f32be = [0u32, 0x80000000, 1, 0x7f7fffff]
            .iter()
            .flat_map(|x| x.to_be_bytes())
            .collect::<Vec<_>>();
        let f = Dense::from_wire(
            s,
            DType::F32,
            &f32raw,
            Endian::Little,
            FloatPolicy::Finite,
            p,
        )
        .unwrap();
        assert_eq!(
            f,
            Dense::from_wire(s, DType::F32, &f32be, Endian::Big, FloatPolicy::Finite, p).unwrap()
        );
        let f64raw = bytes64(&[0, 0x8000000000000000, 1, 0x7fefffffffffffff]);
        assert_eq!(
            Dense::from_wire(
                s,
                DType::F64,
                &f64raw,
                Endian::Little,
                FloatPolicy::Finite,
                p
            )
            .unwrap()
            .raw(),
            f64raw
        );
        let logical = Shape::new(&[2], p).unwrap();
        assert_eq!(
            Dense::from_wire(
                logical,
                DType::Logical,
                &[0, 1],
                Endian::Little,
                FloatPolicy::Finite,
                exact(p, 10, 3)
            )
            .unwrap()
            .quote(),
            Quote {
                payload_bytes: 10,
                validation_words: 3
            }
        );
        assert_eq!(
            Dense::from_wire(
                logical,
                DType::Logical,
                &[0, 2],
                Endian::Little,
                FloatPolicy::Finite,
                p
            ),
            Err(Reject::LogicalEncoding)
        );
        let raw = bytes64(&[0x7ff8000000000042, 0x7ff0000000000000, 0, 0]);
        assert_eq!(
            Dense::from_wire(s, DType::F64, &raw, Endian::Little, FloatPolicy::Finite, p),
            Err(Reject::NonFinite)
        );
        let inert = Dense::from_wire(
            s,
            DType::F64,
            &raw,
            Endian::Little,
            FloatPolicy::InertBits,
            p,
        )
        .unwrap();
        assert_eq!(inert.raw(), raw);
        assert_eq!(inert.to_legacy_numeric(p), Err(Reject::NonFinite));
        for axes in [&[][..], &[1][..], &[1, 1, 1][..], &[0, 3][..]] {
            let sh = Shape::new(axes, p).unwrap();
            let raw = vec![0; (sh.logical() * 8) as usize];
            let x = Dense::from_wire(sh, DType::F64, &raw, Endian::Little, FloatPolicy::Finite, p)
                .unwrap();
            assert_eq!(x.to_legacy_numeric(p), Err(Reject::LegacyShape));
        }
        let sh = Shape::new(&[2], p).unwrap();
        for dtype in [DType::I16, DType::U16, DType::I32, DType::U32] {
            let width = dtype.width() as usize;
            let raw = (1..=2 * width as u8).collect::<Vec<_>>();
            let be = raw
                .chunks_exact(width)
                .flat_map(|w| w.iter().rev().copied())
                .collect::<Vec<_>>();
            assert_eq!(
                Dense::from_wire(sh, dtype, &raw, Endian::Little, FloatPolicy::Finite, p).unwrap(),
                Dense::from_wire(sh, dtype, &be, Endian::Big, FloatPolicy::Finite, p).unwrap()
            );
        }
        let be = [0u64, 0x8000000000000000, 1, 0x7fefffffffffffff]
            .iter()
            .flat_map(|w| w.to_be_bytes())
            .collect::<Vec<_>>();
        assert_eq!(
            Dense::from_wire(s, DType::F64, &be, Endian::Big, FloatPolicy::Finite, p)
                .unwrap()
                .raw(),
            f64raw
        );
        assert_eq!(
            Dense::from_wire(
                s,
                DType::C64,
                &[0; 32],
                Endian::Little,
                FloatPolicy::Finite,
                p
            ),
            Err(Reject::Length)
        );
        let v = Dense::from_wire(
            s,
            DType::F64,
            &f64raw,
            Endian::Little,
            FloatPolicy::Finite,
            p,
        )
        .unwrap();
        assert_eq!(v.word(&[2, 0], 0), Err(Reject::Index));
        assert_eq!(v.word(&[0, 0], 1), Err(Reject::Index));
        println!("VALUE_P0 typed raw/endian/empty+rank/legacy bitwise controls complete");
    }
    #[test]
    fn value_p0_sparse_10b_logical_without_densifying() {
        let p = Policy::default();
        let sh = Shape::new(&[2, 3], p).unwrap();
        let raw = bytes64(&[0, (-0_f64).to_bits(), 7_f64.to_bits()]);
        let a = Csc::from_wire(
            sh,
            &[0, 2, 2, 3],
            &[0, 1, 1],
            &raw,
            Endian::Little,
            FloatPolicy::Finite,
            exact(p, 96, 12),
        )
        .unwrap();
        assert_eq!(
            (a.quote(), a.stored_entries(), a.bits()),
            (
                Quote {
                    payload_bytes: 96,
                    validation_words: 12
                },
                3,
                &raw[..]
            )
        );
        assert_eq!(a.to_legacy_csr(p).unwrap_err(), Reject::LegacySparseZero);
        assert_eq!(
            Csc::from_wire(
                sh,
                &[0, 2, 2, 3],
                &[0, 1, 1],
                &raw,
                Endian::Little,
                FloatPolicy::Finite,
                exact(p, 95, 12)
            ),
            Err(Reject::PayloadLimit)
        );
        assert_eq!(
            Csc::from_wire(
                sh,
                &[0, 2, 2, 3],
                &[0, 1, 1],
                &raw,
                Endian::Little,
                FloatPolicy::Finite,
                exact(p, 96, 11)
            ),
            Err(Reject::ValidationLimit)
        );
        for ptr in [[1, 2, 2, 3], [0, 2, 2, 2], [0, 3, 2, 3], [0, 4, 4, 3]] {
            assert_eq!(
                Csc::from_wire(
                    sh,
                    &ptr,
                    &[0, 1, 1],
                    &raw,
                    Endian::Little,
                    FloatPolicy::Finite,
                    p
                ),
                Err(Reject::SparseStructure)
            );
        }
        for rows in [[0, 0, 1], [1, 0, 1], [0, 2, 1]] {
            assert_eq!(
                Csc::from_wire(
                    sh,
                    &[0, 2, 2, 3],
                    &rows,
                    &raw,
                    Endian::Little,
                    FloatPolicy::Finite,
                    p
                ),
                Err(Reject::SparseStructure)
            );
        }
        assert_eq!(
            Csc::from_wire(
                sh,
                &[0, 2, 2, 3],
                &[0, 1, 1],
                &raw[..16],
                Endian::Little,
                FloatPolicy::Finite,
                p
            ),
            Err(Reject::Length)
        );
        let b = Csc::from_wire(
            sh,
            &[0, 1, 2, 3],
            &[0, 1, 0],
            &f64raw(&[2., 3., -1.]),
            Endian::Little,
            FloatPolicy::Finite,
            p,
        )
        .unwrap();
        let csr = b.to_legacy_csr(p).unwrap();
        let y = csr
            .product(&Matrix::new(3, 1, vec![1., 2., 4.]).unwrap())
            .unwrap();
        assert_eq!(y.values(), &[-2., 6.]);
        let value = Value::SparseCsc(b);
        assert_eq!(value.shape().axes(), &[2, 3]);
        assert_eq!(value.quote().payload_bytes, 96);
        assert_eq!(value.to_numeric(p), Err(Reject::LegacyType));
        let huge = Shape::new(&[100_000, 100_000], p).unwrap();
        let mut ptr = vec![0_u64; 100_001];
        for (i, q) in ptr.iter_mut().enumerate().skip(1) {
            *q = 1 + u64::from(i > 50_000) + u64::from(i >= 100_000);
        }
        let s = Csc::from_wire(
            huge,
            &ptr,
            &[0, 50_000, 99_999],
            &f64raw(&[2., -1., 3.]),
            Endian::Little,
            FloatPolicy::Finite,
            exact(p, 800072, 100009),
        )
        .unwrap();
        assert_eq!(
            (s.shape().logical(), s.stored_entries(), s.quote()),
            (
                10_000_000_000,
                3,
                Quote {
                    payload_bytes: 800072,
                    validation_words: 100009
                }
            )
        );
        assert_eq!(dense_quote(huge, DType::F64, p), Err(Reject::DenseLimit));
        let d = Value::dense(
            Dense::from_wire(
                Shape::new(&[1, 1], p).unwrap(),
                DType::F64,
                &f64raw(&[4.]),
                Endian::Little,
                FloatPolicy::Finite,
                p,
            )
            .unwrap(),
        );
        assert_eq!(d.to_numeric(p).unwrap().scalar().unwrap(), 4.);
        let be = [0u64, (-0_f64).to_bits(), 7_f64.to_bits()]
            .iter()
            .flat_map(|v| v.to_be_bytes())
            .collect::<Vec<_>>();
        assert_eq!(
            a,
            Csc::from_wire(
                sh,
                &[0, 2, 2, 3],
                &[0, 1, 1],
                &be,
                Endian::Big,
                FloatPolicy::Finite,
                p
            )
            .unwrap()
        );
        let nan = bytes64(&[0x7ff8000000000042]);
        let ns = Csc::from_wire(
            Shape::new(&[1, 1], p).unwrap(),
            &[0, 1],
            &[0],
            &nan,
            Endian::Little,
            FloatPolicy::InertBits,
            p,
        )
        .unwrap();
        assert_eq!(ns.to_legacy_csr(p).unwrap_err(), Reject::NonFinite);
        let wide = Shape::new(&[1, 100000], p).unwrap();
        let mut wp = vec![0_u64; 100001];
        wp[100000] = 1;
        let w = Csc::from_wire(
            wide,
            &wp,
            &[0],
            &f64raw(&[2.]),
            Endian::Little,
            FloatPolicy::Finite,
            p,
        )
        .unwrap();
        assert_eq!(
            w.to_legacy_csr(exact(p, 80, 100011)).unwrap().dims(),
            (1, 100000)
        );
        assert_eq!(
            w.to_legacy_csr(exact(p, 80, 100010)).unwrap_err(),
            Reject::ValidationLimit
        );
        assert_eq!(
            w.to_legacy_csr(Policy {
                max_axis: 99_999,
                ..p
            })
            .unwrap_err(),
            Reject::Axis
        );
        assert_eq!(
            w.to_legacy_csr(Policy { max_nnz: 0, ..p }).unwrap_err(),
            Reject::SparseLimit
        );
        println!(
            "VALUE_P0 sparse logical=10000000000 stored=3 payload=800072 validation_words=100009; no dense allocation"
        );
        println!(
            "VALUE_P0 sparse adapter wide-column traversal quote=80/100011; one-short refused"
        );
    }

    #[test]
    fn value_r4_borrowed_canonical_and_owned_adoption() {
        fn exact(words: &[u64]) -> Vec<f64> {
            let mut out = Vec::new();
            out.try_reserve_exact(words.len()).unwrap();
            out.extend(words.iter().copied().map(f64::from_bits));
            assert_eq!(out.capacity(), out.len());
            out
        }
        fn bits(v: &[f64]) -> Vec<u64> {
            v.iter().map(|x| x.to_bits()).collect()
        }
        let p = Policy::default();
        let shape = Shape::new(&[2, 3], p).unwrap();
        let words = [
            1_f64.to_bits(),
            4_f64.to_bits(),
            (-0_f64).to_bits(),
            5_f64.to_bits(),
            3_f64.to_bits(),
            6_f64.to_bits(),
        ];
        let raw = exact(&words);
        let ptr = raw.as_ptr();
        let a = Value::from_owned_dense_f64(shape, raw, p).unwrap();
        let all = a.dense_canonical_f64(p, 48).unwrap();
        assert_eq!(all.as_ptr(), ptr);
        assert_eq!(bits(all), words);
        let col = a.view_column(1, p, 48).unwrap();
        assert!(a.shares_dense_backing(&col));
        let sub = col.dense_canonical_f64(p, 48).unwrap();
        assert_eq!(sub.as_ptr(), all[2..].as_ptr());
        assert_eq!(bits(sub), [(-0_f64).to_bits(), 5_f64.to_bits()]);
        assert!(std::ptr::eq(col.dense_f64_at(&[0, 0]).unwrap(), &all[2]));
        assert_eq!(
            col.dense_canonical_f64(p, 47),
            Err(ViewReject::ResidentLimit)
        );
        let flat = col.view_flatten(p, 48).unwrap();
        assert_eq!(
            flat.dense_canonical_f64(p, 48).unwrap().as_ptr(),
            sub.as_ptr()
        );
        let sh = Shape::new(&[2, 2], p).unwrap();
        let extremes = [0, 0x8000000000000000, 1, 0x7fefffffffffffff];
        let x = exact(&extremes);
        let mut excessive = Vec::with_capacity(5);
        excessive.extend_from_slice(&x);
        assert!(excessive.capacity() > x.len());
        assert_eq!(
            Dense::from_owned_f64(
                sh,
                excessive,
                p,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                false
            ),
            Err(Reject::PayloadLimit)
        );
        assert_eq!(
            Dense::from_owned_f64(
                sh,
                vec![0.; 3],
                p,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                false
            ),
            Err(Reject::Length)
        );
        let wrong = Value::dense(
            Dense::from_wire(
                sh,
                DType::I64,
                &bytes64(&extremes),
                Endian::Little,
                FloatPolicy::Finite,
                p,
            )
            .unwrap(),
        );
        assert_eq!(
            wrong.dense_canonical_f64(p, 32),
            Err(ViewReject::Value(Reject::LegacyType))
        );
        let bad = exact(&[0, 0x7ff8000000000042, 0, 0]);
        assert_eq!(
            Dense::from_owned_f64(
                sh,
                bad,
                p,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                false
            ),
            Err(Reject::NonFinite)
        );
        let inert = Value::dense(
            Dense::from_wire(
                sh,
                DType::F64,
                &bytes64(&extremes),
                Endian::Little,
                FloatPolicy::InertBits,
                p,
            )
            .unwrap(),
        );
        assert_eq!(
            inert.dense_canonical_f64(p, 32),
            Err(ViewReject::Value(Reject::LegacyType))
        );
        let raw2 = exact(&extremes);
        let ptr2 = raw2.as_ptr();
        let v = Value::from_owned_dense_f64(sh, raw2, p).unwrap();
        let got = v.dense_canonical_f64(p, 32).unwrap();
        assert_eq!(got.as_ptr(), ptr2);
        assert_eq!(bits(got), extremes);
        let q = Shape::new(&[1, 1], p).unwrap();
        assert_ne!(
            Dense::from_owned_f64(
                q,
                vec![0.],
                p,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                false
            )
            .unwrap(),
            Dense::from_owned_f64(
                q,
                vec![-0.],
                p,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                false
            )
            .unwrap()
        );
        assert_eq!(
            Dense::from_owned_f64(
                Shape::new(&[1], p).unwrap(),
                vec![1.],
                p,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                false
            ),
            Err(Reject::LegacyShape)
        );
        assert_eq!(
            Dense::from_owned_f64(
                Shape::new(&[0, 1], p).unwrap(),
                vec![],
                p,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                false
            ),
            Err(Reject::LegacyShape)
        );
        eprintln!(
            "VALUE_R6 typed output pointer preserved, canonical view aliases retained 48 bytes; signed-zero Eq, invalid shape/length/capacity/type/nonfinite refused"
        );
    }
}

#[cfg(all(test, feature = "runtime-mixed-csc-experimental"))]
thread_local! {static CSC_VALIDATE_CALLS:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
#[cfg(all(test, feature = "runtime-mixed-csc-experimental"))]
pub(crate) fn take_csc_validate_calls() -> u64 {
    CSC_VALIDATE_CALLS.with(std::cell::Cell::take)
}

#[cfg(feature = "runtime-mixed-array-experimental")]
impl Shape {
    pub(crate) fn checked_array(&self, p: Policy) -> R<()> {
        let rank = usize::from(self.rank);
        if !(1..=8).contains(&rank) {
            return Err(Reject::Rank);
        }
        let axes = &self.axes[..rank];
        if axes.contains(&0) || self.axes[rank..].iter().any(|&x| x != 0) {
            return Err(Reject::Axis);
        }
        if Self::new(axes, p)? != *self {
            return Err(Reject::ShapeOverflow);
        }
        if self.logical > p.max_dense {
            return Err(Reject::DenseLimit);
        }
        Ok(())
    }
}
#[cfg(feature = "runtime-mixed-array-experimental")]
impl Value {
    /// Native physical owner borrow and verified affine metadata; no scan/copy.
    pub(crate) fn array_backing(&self, p: Policy) -> views::VResult<(&[f64], DenseBacking)> {
        match self {
            Self::Dense(d) => views::array_owned_info(d, p),
            Self::DenseView(v) => v.array_info(p),
            _ => Err(Reject::LegacyType.into()),
        }
    }
    pub(crate) fn array_f64_span(&self, p: Policy, cap: u64) -> views::VResult<&[f64]> {
        let (lanes, info) = self.array_backing(p)?;
        if info.capacity > cap {
            return Err(ViewReject::ResidentLimit);
        }
        views::array_span_from_info(lanes, info)
    }
}

#[cfg(all(test, feature = "runtime-mixed-array-experimental"))]
impl Shape {
    pub(crate) fn forged_array_test(rank: u8, axes: [u64; 8], logical: u64) -> Self {
        Self {
            rank,
            axes,
            logical,
        }
    }
}

#[cfg(feature = "runtime-mixed-array-experimental")]
impl Value {
    pub(crate) fn view_slice_nd(
        &self,
        axis: usize,
        start: u64,
        len: u64,
        step: i64,
        p: Policy,
        resident: u64,
    ) -> views::VResult<Self> {
        let b = views::ViewBudget { value: p, resident };
        Ok(Self::DenseView(
            self.as_view(b)?.slice(axis, start, len, step, b)?,
        ))
    }
    pub(crate) fn view_permute_nd(
        &self,
        order: &[usize],
        p: Policy,
        resident: u64,
    ) -> views::VResult<Self> {
        let b = views::ViewBudget { value: p, resident };
        Ok(Self::DenseView(self.as_view(b)?.permute(order, b)?))
    }
    pub(crate) fn view_reshape_nd(
        &self,
        axes: &[u64],
        p: Policy,
        resident: u64,
    ) -> views::VResult<Self> {
        let b = views::ViewBudget { value: p, resident };
        Ok(Self::DenseView(self.as_view(b)?.reshape(axes, b)?))
    }
}

#[cfg(feature = "runtime-mixed-array-experimental")]
impl Value {
    pub(crate) fn checked_array_span(lanes: &[f64], info: DenseBacking) -> views::VResult<&[f64]> {
        views::array_span_from_info(lanes, info)
    }
    pub(crate) fn materialize_array(
        &self,
        p: Policy,
        resident: u64,
        cap: u64,
        #[cfg(test)] note: impl FnMut(bool),
    ) -> views::VResult<(Self, u64, u64, u64)> {
        let shape = self.shape();
        shape.checked_array(p)?;
        let b = views::ViewBudget { value: p, resident };
        let needed = times(shape.logical(), 8)?;
        if cap != needed {
            return Err(ViewReject::Layout);
        }
        let view = self.as_view(b)?;
        let values = view.gather_native_f64(
            b,
            #[cfg(test)]
            note,
        )?;
        let copied = u64::try_from(std::mem::size_of_val(values.as_slice()))
            .map_err(|_| ViewReject::Overflow)?;
        let ptr = values.as_ptr();
        let result = Self::dense(Dense::from_owned_f64(shape, values, p, true)?);
        let (lanes, info) = result.array_backing(p)?;
        if copied != needed
            || info.capacity != needed
            || lanes.as_ptr() != ptr
            || result.shares_dense_backing(self)
        {
            return Err(ViewReject::Layout);
        }
        Ok((result, shape.logical(), copied, info.capacity))
    }
}

/// Private feature-only adoption observer: actual finite check remains inside Dense.
#[cfg(feature = "runtime-sparse-llt-solve-experimental")]
pub(super) enum MeteredDenseAdoptEventV1 {
    BeforeMetadata,
    BeforeWord { index: usize },
    WordCompleted { index: usize },
    BeforeBuild,
}
#[cfg(feature = "runtime-sparse-llt-solve-experimental")]
pub(super) enum MeteredDenseAdoptErrorV1<E> {
    Observer(E),
    Metadata,
    NonFinite { index: usize, raw_word: u64 },
}
#[cfg(feature = "runtime-sparse-llt-solve-experimental")]
impl Dense {
    pub(super) fn from_owned_f64_metered<E>(
        axes: [u64; 2],
        values: Vec<f64>,
        p: Policy,
        observe: &mut impl FnMut(MeteredDenseAdoptEventV1) -> std::result::Result<(), E>,
    ) -> std::result::Result<Self, MeteredDenseAdoptErrorV1<E>> {
        use MeteredDenseAdoptErrorV1 as Error;
        use MeteredDenseAdoptEventV1 as Event;
        observe(Event::BeforeMetadata).map_err(Error::Observer)?;
        let shape = Shape::new(&axes, p).map_err(|_| Error::Metadata)?;
        shape.checked_array(p).map_err(|_| Error::Metadata)?;
        let quote = dense_quote(shape, DType::F64, p).map_err(|_| Error::Metadata)?;
        let n = count(shape.logical()).map_err(|_| Error::Metadata)?;
        if values.len() != n || values.capacity() != n {
            return Err(Error::Metadata);
        }
        // Observer pays BEFORE the actual read. Finite check here is mandatory,
        // and cannot be overridden by an approving observer.
        let mut index = 0;
        while index < n {
            observe(Event::BeforeWord { index }).map_err(Error::Observer)?;
            let v = values[index];
            if !v.is_finite() {
                return Err(Error::NonFinite {
                    index,
                    raw_word: v.to_bits(),
                });
            }
            observe(Event::WordCompleted { index }).map_err(Error::Observer)?;
            index += 1;
        }
        observe(Event::BeforeBuild).map_err(Error::Observer)?;
        Ok(Self {
            shape,
            dtype: DType::F64,
            storage: DenseStorage::F64(values),
            float_policy: FloatPolicy::Finite,
            quote,
        })
    }
}

#[cfg(test)]
#[path = "value_foundation/n7e0_complex_dense_r.rs"]
mod n7e0_complex_dense_r;
