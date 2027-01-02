//! Neutral affine, reserve, normalization and finite scan substrate (QR lane).
//! No public provider/strategy; one native Value/Handle model.
pub(crate) struct NativeAffine<'a> {
    pub owner: &'a [f64],
    pub rows: usize,
    pub cols: usize,
    pub offset: u64,
    pub strides: [i64; 2],
}
impl NativeAffine<'_> {
    pub fn read(&self, i: usize, j: usize) -> Option<f64> {
        if i >= self.rows || j >= self.cols {
            return None;
        }
        let row = (i as i128).checked_mul(i128::from(self.strides[0]))?;
        let col = (j as i128).checked_mul(i128::from(self.strides[1]))?;
        let pos = i128::from(self.offset).checked_add(row)?.checked_add(col)?;
        self.owner.get(usize::try_from(pos).ok()?).copied()
    }
}
#[derive(Clone, Copy)]
pub(crate) enum ReserveError {
    Alloc,
    Capacity,
}
pub(crate) fn exact_reserve<T>(n: usize) -> Result<Vec<T>, ReserveError> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| ReserveError::Alloc)?;
    if v.capacity() != n {
        return Err(ReserveError::Capacity);
    }
    Ok(v)
}
#[derive(Clone, Copy)]
pub(crate) enum NormError {
    NonFinite(u64),
    Erasure(u64),
}
pub(crate) fn normalize(v: f64, scale: f64) -> Result<f64, NormError> {
    let z = v / scale;
    if !z.is_finite() {
        Err(NormError::NonFinite(z.to_bits()))
    } else if v != 0.0 && z == 0.0 {
        Err(NormError::Erasure(z.to_bits()))
    } else {
        Ok(z)
    }
}
pub(crate) enum ScanEvent {
    Chunk(usize),
    Word {
        index: usize,
        bits: u64,
        finite: bool,
    },
}
/// Callback receives actual ordered chunks and each checked physical word.
/// No per-column metadata path or early successful termination.
pub(crate) fn scan_owner<C, E>(
    a: &NativeAffine<'_>,
    c: &mut C,
    observe: impl FnMut(&mut C, ScanEvent) -> Result<(), E>,
) -> Result<(), E> {
    scan_words(a.owner, c, observe)
}
pub(crate) fn scan_words<C, E>(
    owner: &[f64],
    c: &mut C,
    mut observe: impl FnMut(&mut C, ScanEvent) -> Result<(), E>,
) -> Result<(), E> {
    for (chunk, words) in owner.chunks(256).enumerate() {
        let start = chunk * 256;
        observe(c, ScanEvent::Chunk(start))?;
        for (i, &word) in words.iter().enumerate() {
            let finite = word.is_finite();
            observe(
                c,
                ScanEvent::Word {
                    index: start + i,
                    bits: word.to_bits(),
                    finite,
                },
            )?;
        }
    }
    Ok(())
}
